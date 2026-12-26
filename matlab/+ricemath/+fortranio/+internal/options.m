function v = options(s)
%OPTIONS Turn an options struct into the vector of the gateway. Internal.
if isempty(s)
    v = [];
    return
end
if ~isstruct(s)
    error('ricemath:fortranio:invalid_input', 'options: must be a struct');
end
names = {'abs_tol', 'rel_tol', 'printed_digits', 'nan_equal', 'exact_blanks'};
v = zeros(1, 5);
for k = 1:5
    if isfield(s, names{k}), v(k) = double(s.(names{k})); end
end
extra = setdiff(fieldnames(s), names);
if ~isempty(extra)
    error('ricemath:fortranio:invalid_input', 'options: unknown field %s', extra{1});
end
end
