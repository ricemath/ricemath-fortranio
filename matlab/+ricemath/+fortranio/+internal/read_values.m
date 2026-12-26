function [values, defaulted] = read_values(op, varargin)
%READ_VALUES Run a read operation and build the cell array of values. Internal.
%   The last argument is the cell array of kinds.
kinds = varargin{end};
if ~iscell(kinds)
    error('ricemath:fortranio:invalid_input', 'kinds: must be a cell array');
end
codes = zeros(1, numel(kinds));
widths = zeros(1, numel(kinds));
names = {'int4', 'int8', 'real4', 'real8', 'complex4', 'complex8', 'logical'};
for k = 1:numel(kinds)
    kd = kinds{k};
    if ~ischar(kd), error('ricemath:fortranio:invalid_input', 'kinds: each entry must be text'); end
    if strncmp(kd, 'text:', 5)
        codes(k) = 7;
        widths(k) = str2double(kd(6:end));
        if ~(widths(k) >= 0), error('ricemath:fortranio:invalid_input', 'kinds: bad text width in %s', kd); end
    else
        idx = find(strcmp(kd, names));
        if isempty(idx), error('ricemath:fortranio:invalid_input', 'kinds: unknown kind %s', kd); end
        codes(k) = idx - 1;
    end
end
args = [varargin(1:end-1), {codes, widths}];
if strcmp(op, 'list_read')
    [ii, rr, mm, tt, dd] = ricemath_fortranio_mex(op, args{:});
    defaulted = logical(dd);
else
    [ii, rr, mm, tt] = ricemath_fortranio_mex(op, args{:});
    defaulted = [];
end
values = cell(1, numel(kinds));
for k = 1:numel(kinds)
    switch codes(k)
        case 0, values{k} = int32(ii(k));
        case 1, values{k} = ii(k);
        case 2, values{k} = single(rr(k));
        case 3, values{k} = rr(k);
        case 4, values{k} = single(complex(rr(k), mm(k)));
        case 5, values{k} = complex(rr(k), mm(k));
        case 6, values{k} = ii(k) ~= 0;
        otherwise, values{k} = tt{k};
    end
end
end
