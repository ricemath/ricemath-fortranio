function [first, second] = each2(op, a, aname, p)
%EACH2 Call a gateway operation with two outputs for each element of a real array. Internal.
if ~((isnumeric(a) || islogical(a)) && isreal(a))
    error('ricemath:fortranio:invalid_input', '%s: must be a real array', aname);
end
n = numel(a);
if numel(p) ~= 1 && numel(p) ~= n
    error('ricemath:fortranio:length', '%s: the count must be one value or the size of the first argument', aname);
end
first = cell(size(a));
second = zeros(size(a));
for k = 1:n
    if numel(p) == 1, q = p; else, q = p(k); end
    [first{k}, second(k)] = ricemath_fortranio_mex(op, double(a(k)), q);
end
if n == 1
    first = first{1};
end
end
