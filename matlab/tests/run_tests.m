function run_tests(mexdir, repo)
%RUN_TESTS Test the package under Octave: coverage of the C library, replay of the fixtures, errors, arrays, README.
%   run_tests(mexdir, repo): mexdir has the built MEX file; repo is the root of the repository.
addpath(mexdir);
addpath(fullfile(repo, 'matlab'));
count = 0;
count = count + coverage(repo);
count = count + replay_numbers(repo);
count = count + replay_format_write(repo);
count = count + errors_have_kind_and_argument();
count = count + arrays_work_by_element();
count = count + round_trips();
count = count + readme_example(repo);
printf('matlab tests: %d checks passed\n', count);
end

function check(ok, varargin)
if ~ok
    error('test failed: %s', sprintf(varargin{:}));
end
end

function bits = hexbits(h, cls)
bytes = uint8(hex2dec(reshape(h, 2, []).'));
bits = typecast(flipud(bytes(:)).', cls);
end

function n = coverage(repo)
% Given each C function, when the test runs, then its .m file exists or the README names the reason.
header = fileread(fullfile(repo, 'capi', 'include', 'ricemath_fortranio.h'));
names = regexp(header, '^(?:int32_t|void) rm_fortranio_(\w+)\(', 'tokens', 'lineanchors');
readme = fileread(fullfile(repo, 'matlab', 'README.md'));
map = struct('format_parse', 'format_read', 'format_free', 'format_read', 'records_new', 'records_read', ...
    'records_next', 'records_read', 'records_free', 'records_read', 'writer_new', 'records_write', ...
    'writer_write', 'records_write', 'writer_bytes', 'records_write', 'writer_free', 'records_write');
check(numel(names) > 20, 'header parse found %d functions', numel(names));
for k = 1:numel(names)
    c = names{k}{1};
    m = c;
    if isfield(map, c), m = map.(c); end
    file = fullfile(repo, 'matlab', '+ricemath', '+fortranio', [m '.m']);
    check(exist(file, 'file') == 2 || ~isempty(strfind(readme, ['`' c '`'])), 'C function %s has no .m file', c);
    if exist(file, 'file') == 2
        h = help(['ricemath.fortranio.' m]);
        check(~isempty(strfind(h, 'Inputs')) && ~isempty(strfind(h, 'Outputs')) && ~isempty(strfind(h, 'Errors')), ...
            'help of %s lacks a part', m);
    end
end
n = numel(names);
end

function n = replay_numbers(repo)
% Given the fixtures of gfortran, when they are replayed, then each result agrees bit for bit.
lines = strsplit(fileread(fullfile(repo, 'tests', 'data', 'numread.out')), "\n");
n = 0;
F = @ricemath.fortranio.parse_real_free;
for k = 1:numel(lines)
    p = strsplit(lines{k}, '|', 'CollapseDelimiters', false);
    if numel(p) < 3, continue; end
    want = p{end};
    iserr = strcmp(want, 'ERR');
    switch p{1}
        case 'FREE', fn = @() typecast(ricemath.fortranio.parse_real_free(p{2}), 'uint64'); cls = 'uint64';
        case 'FREE4', fn = @() typecast(ricemath.fortranio.parse_real_free_f32(p{2}), 'uint32'); cls = 'uint32';
        case 'FIELD'
            args = {p{6}, str2double(p{4}), str2double(p{5}), str2double(p{3}), strcmp(p{2}, 'Z')};
            fn = @() typecast(ricemath.fortranio.parse_real_field(args{:}), 'uint64'); cls = 'uint64';
        case 'INT', fn = @() ricemath.fortranio.parse_int_field(p{4}, str2double(p{3}), strcmp(p{2}, 'Z')); cls = 'int64';
        case 'RADIX', fn = @() ricemath.fortranio.parse_radix_field(p{4}, str2double(p{3}), str2double(p{2})); cls = 'uint64';
        case 'LOGICAL', fn = @() ricemath.fortranio.parse_logical_field(p{3}, str2double(p{2})); cls = 'logical';
        case 'FIXED', check_digits(p, 0); n = n + 1; continue
        case 'EXP', check_digits(p, 1); n = n + 1; continue
        otherwise, continue
    end
    if iserr
        id = '';
        try
            fn();
        catch err
            id = err.identifier;
        end
        check(strncmp(id, 'ricemath:fortranio:', 19), 'no error for %s', lines{k});
    else
        got = fn();
        if strcmp(want, 'NAN')
            check(isnan(typecast(got, 'double')) || isnan(typecast(got, 'single')), 'NaN expected: %s', lines{k});
            n = n + 1;
            continue
        end
        switch p{1}
            case {'FREE', 'FIELD'}, w = hexbits(want, 'uint64'); isnan_ok = isnan(typecast(got, 'double')) && isnan(typecast(w, 'double'));
            case 'FREE4', w = hexbits(want, 'uint32'); isnan_ok = isnan(typecast(got, 'single')) && isnan(typecast(w, 'single'));
            case 'INT', w = int64(str2double(want)); isnan_ok = false;
            case 'RADIX', w = hexbits(want, 'uint64'); isnan_ok = false;
            otherwise, w = strcmp(want, 'T'); isnan_ok = false;
        end
        check(isnan_ok || got == w, 'fixture differs: %s', lines{k});
    end
    n = n + 1;
end
check(n > 900, 'only %d number fixtures', n);
end

function check_digits(p, isexp)
x = typecast(flipud(uint8(hex2dec(reshape(p{2}, 2, []).'))).', 'double');
d = str2double(p{3});
if isexp
    [m, e] = ricemath.fortranio.digits_exp(x, d);
    parts = strsplit(p{4}, 'E');
    check(strcmp(m, strrep(parts{1}, '.', '')) && e == str2double(parts{2}), 'EXP differs: %s got %s E%d', strjoin(p, '|'), m, e);
else
    got = ricemath.fortranio.digits_fixed(x, d);
    check(strcmp(got, regexprep(p{4}, '\.$', '')), 'FIXED differs: %s got %s', strjoin(p, '|'), got);
end
end

function n = replay_format_write(repo)
% Given the FORMAT fixtures, when every eighth case is replayed, then a one-record result agrees with gfortran.
lines = strsplit(fileread(fullfile(repo, 'tests', 'data', 'fmtwrite.out')), "\n");
% Group the lines: an ERR line is a case that fails; index 1 starts a group; the next indexes continue it.
cases = {};
for k = 1:numel(lines)
    q = strfind(lines{k}, '|');
    if numel(q) < 2, continue; end
    fmt = lines{k}(1:q(1)-1);
    spec = lines{k}(q(1)+1:q(2)-1);
    rest = lines{k}(q(2)+1:end);
    q3 = strfind(rest, '|');
    if isempty(q3), q3 = numel(rest) + 1; end
    idx = rest(1:q3(1)-1);
    text = rest(min(q3(1)+1, numel(rest)+1):end);
    if strcmp(idx, 'ERR')
        cases{end+1} = {fmt, spec, {}, true};
    elseif strcmp(idx, '1')
        cases{end+1} = {fmt, spec, {text}, false};
    else
        cases{end}{3}{end+1} = text;
    end
end
n = 0;
for c = 8:8:numel(cases)
    fmt = ['(' cases{c}{1} ')'];
    spec = cases{c}{2};
    want = cases{c}{3};
    iserr = cases{c}{4};
    vals = {};
    if ~strcmp(spec, 'NONE')
        items = strsplit(spec, ';');
        for j = 1:numel(items)
            c = strfind(items{j}, ':');
            kd = items{j}(1:c(1)-1); x = items{j}(c(1)+1:end);
            switch kd
                case 'I4', vals{end+1} = int32(str2double(x));
                case 'I8', vals{end+1} = int64(str2double(x));
                case 'R4', vals{end+1} = typecast(hexbits(x, 'uint32'), 'single');
                case 'R8', vals{end+1} = typecast(hexbits(x, 'uint64'), 'double');
                case 'L', vals{end+1} = strcmp(x, 'T');
                case 'A', vals{end+1} = x;
            end
        end
    end
    id = '';
    r = {};
    try
        r = ricemath.fortranio.format_write(fmt, vals);
    catch err
        id = err.identifier;
    end
    if iserr
        check(strncmp(id, 'ricemath:fortranio:', 19), 'no error for %s %s', fmt, spec);
        n = n + 1;
        continue
    end
    check(isempty(id), 'error %s for %s %s', id, fmt, spec);
    r = strip_empty(cellfun(@deblank, r(:).', 'UniformOutput', false));
    want = strip_empty(cellfun(@deblank, want, 'UniformOutput', false));
    check(isequal(r, want), 'format_write differs: %s %s got [%s]', fmt, spec, strjoin(r, '/'));
    n = n + 1;
end
check(n > 50, 'only %d format fixtures', n);
end

function n = errors_have_kind_and_argument()
% Given input that the library rejects, when a function is called, then the error has its kind and argument name.
try
    ricemath.fortranio.parse_real_free('abc');
    check(false, 'no error');
catch err
    check(strcmp(err.identifier, 'ricemath:fortranio:invalid_input'), 'id %s', err.identifier);
    check(~isempty(strfind(err.message, 'text:')), 'message has no argument name: %s', err.message);
end
try
    ricemath.fortranio.parse_int_field('99999999999999999999', 20);
    check(false, 'no error');
catch err
    check(strcmp(err.identifier, 'ricemath:fortranio:overflow'), 'id %s', err.identifier);
end
try
    ricemath.fortranio.parse_real_free(42);
    check(false, 'no error');
catch err
    check(strcmp(err.identifier, 'ricemath:fortranio:invalid_input') && ~isempty(strfind(err.message, 'text')), 'message %s', err.message);
end
try
    ricemath.fortranio.format_write('(I3', {int64(1)});
    check(false, 'no error');
catch err
    check(strcmp(err.identifier, 'ricemath:fortranio:invalid_input'), 'id %s', err.identifier);
end
try
    ricemath.fortranio.compare_arrays([1 2], [1 2 3]);
    check(false, 'no error');
catch err
    check(strncmp(err.identifier, 'ricemath:fortranio:', 19) && ~isempty(strfind(err.message, 'b:')), 'message %s', err.message);
end
n = 5;
end

function n = arrays_work_by_element()
x = ricemath.fortranio.parse_real_free({'1', '2.5'; '1e3', '-4'});
check(isequal(x, [1 2.5; 1000 -4]), 'cell array result');
s = ricemath.fortranio.digits_fixed([0.25 0.5 1.5], 1);
check(isequal(s, {'0.2', '0.5', '1.5'}), 'digits array');
t = ricemath.fortranio.trim({'a  ', 'b '});
check(isequal(t, {'a', 'b'}), 'trim array');
[m, e] = ricemath.fortranio.digits_exp([12345 0.5], 2);
check(isequal(m, {'12', '50'}) && isequal(e, [4 -1]) || isequal(e, [4 0]), 'digits_exp array');
n = 4;
end

function n = round_trips()
b = ricemath.fortranio.records_write({uint8([1 2 3]), uint8([9])}, 8, true);
r = ricemath.fortranio.records_read(b, 8, true);
check(isequal(r, {uint8([1 2 3]); uint8(9)}), 'records round trip');
v = ricemath.fortranio.format_read('(I3,A3)', {' 12abc'}, {'int4', 'text:3'});
check(v{1} == int32(12) && strcmp(v{2}, 'abc'), 'format_read');
[eq, rep] = ricemath.fortranio.compare_text('1.0', '1.1');
check(~eq && ischar(rep), 'compare_text');
[eq, rep] = ricemath.fortranio.compare_arrays_f32(single([1 2]), single([1 2]));
check(eq, 'compare_arrays_f32');
n = 4;
end

function n = readme_example(repo)
% Given the README, when its example runs, then the printed output is the output shown.
text = fileread(fullfile(repo, 'matlab', 'README.md'));
code = regexp(text, '```matlab\n(.*?)```', 'tokens', 'once'){1};
want = regexp(text, 'Output:\n\n```text\n(.*?)```', 'tokens', 'once'){1};
got = evalc(code);
check(strcmp(strtrim(strrep(got, "\n\n", "\n")), strtrim(strrep(want, "\n\n", "\n"))), 'README output differs:\n%s', got);
n = 1;
end

function i = next_index(line, keylen)
% Index of a record of a fixture line: the digits after the key (they end before the next bar).
rest = line(keylen + 1:end);
q = strfind(rest, '|');
i = str2double(rest(1:q(1)-1));
end

function c = strip_empty(c)
% Fortran may end the output with empty records; the Rust result may not.
while ~isempty(c) && isempty(c{end})
    c(end) = [];
end
end
