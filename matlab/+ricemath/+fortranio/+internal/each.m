function out = each(op, cls, a, aname, varargin)
%EACH Call the gateway for each element of a. Internal: not part of the interface.
%   Text input is a character row or a cell array of them; number input is a real array.
%   Extra arguments are scalars or arrays of the size of a.
if ischar(a) && size(a, 1) <= 1
    items = {a};
    wrap = false;
elseif iscell(a)
    items = a;
    wrap = true;
elseif (isnumeric(a) || islogical(a)) && isreal(a)
    items = num2cell(double(a));
    wrap = numel(a) ~= 1;
else
    error('ricemath:fortranio:invalid_input', '%s: must be a character row, a cell array of them, or a real array', aname);
end
n = numel(items);
for j = 1:numel(varargin)
    if numel(varargin{j}) ~= 1 && numel(varargin{j}) ~= n
        error('ricemath:fortranio:length', '%s: argument %d must be one value or the size of the first argument', aname, j + 1);
    end
end
if strcmp(cls, 'cell')
    out = cell(size(items));
else
    out = zeros(size(items), cls);
end
for k = 1:n
    p = cell(1, numel(varargin));
    for j = 1:numel(varargin)
        if numel(varargin{j}) == 1, p{j} = varargin{j}(1); else, p{j} = varargin{j}(k); end
    end
    v = ricemath_fortranio_mex(op, items{k}, p{:});
    if strcmp(cls, 'cell'), out{k} = v; else, out(k) = v; end
end
if strcmp(cls, 'cell') && ~wrap
    out = out{1};
end
end
