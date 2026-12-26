function records = format_write(format, values)
%FORMAT_WRITE Write values with a FORMAT.
%
%   r = ricemath.fortranio.format_write('(I3,F7.2)', {int64(5), 0.5})
%
%Inputs
%   format: FORMAT text, for example '(I3,F7.2)'
%   values: cell array of int32, int64, single, double, complex, logical or character row values
%
%Outputs
%   records: cell array of character rows, one for each record.
%
%Errors
%   ricemath:fortranio:invalid_input for a bad FORMAT or a value the FORMAT cannot write.
records = ricemath.fortranio.internal.write_values('format_write', format, values);
end
