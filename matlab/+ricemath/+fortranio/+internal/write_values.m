function records = write_values(op, varargin)
%WRITE_VALUES Run a write operation and split the text into records. Internal.
%   Arguments: leading text arguments, then values (a cell array), then trailing numbers.
if strcmp(op, 'format_write')
    lead = varargin(1); values = varargin{2}; tail = {};
else
    lead = {}; values = varargin{1}; tail = varargin(2:end);
end
if ~iscell(values)
    error('ricemath:fortranio:invalid_input', 'values: must be a cell array');
end
n = numel(values);
codes = zeros(1, n); ii = zeros(1, n, 'int64'); rr = zeros(1, n); mm = zeros(1, n); tt = cell(1, n);
for k = 1:n
    v = values{k};
    tt{k} = '';
    if ischar(v) && size(v, 1) <= 1
        codes(k) = 7; tt{k} = v;
    elseif islogical(v) && isscalar(v)
        codes(k) = 6; ii(k) = int64(v);
    elseif isa(v, 'int32') && isscalar(v)
        codes(k) = 0; ii(k) = int64(v);
    elseif isa(v, 'int64') && isscalar(v)
        codes(k) = 1; ii(k) = v;
    elseif isa(v, 'single') && isscalar(v)
        codes(k) = 2 + 2 * ~isreal(v); rr(k) = double(real(v)); mm(k) = double(imag(v));
    elseif isa(v, 'double') && isscalar(v)
        codes(k) = 3 + 2 * ~isreal(v); rr(k) = real(v); mm(k) = imag(v);
    else
        error('ricemath:fortranio:invalid_input', 'values: entry %d has no Fortran kind (use int32, int64, single, double, logical or text)', k);
    end
end
s = ricemath_fortranio_mex(op, lead{:}, codes, ii, rr, mm, tt, tail{:});
records = strsplit(s, "\n", 'CollapseDelimiters', false);
records = records(1:end-1);
end
