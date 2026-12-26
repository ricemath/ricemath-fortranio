function records = list_write(values, line_length)
%LIST_WRITE Write values in list-directed form.
%
%   r = ricemath.fortranio.list_write({int64(1), 2.5})
%
%Inputs
%   values: cell array of int32, int64, single, double, complex, logical or character row values
%   line_length: longest output line in characters (optional, default 80)
%
%Outputs
%   records: cell array of character rows, one for each line.
%
%Errors
%   ricemath:fortranio:invalid_input for a value of a class that has no Fortran kind.
if nargin < 2, line_length = 80; end
records = ricemath.fortranio.internal.write_values('list_write', values, line_length);
end
