function values = format_read(format, records, kinds)
%FORMAT_READ Read values from text records with a FORMAT.
%
%   v = ricemath.fortranio.format_read('(I3,F7.2)', '  5   0.50', {'int8', 'real8'})
%
%Inputs
%   format: FORMAT text, for example '(I5,F8.3)'
%   records: character row with one record per line, or a cell array of records
%   kinds: cell array with one entry per value: 'int4', 'int8', 'real4', 'real8', 'complex4', 'complex8', 'logical' or 'text:W'
%
%Outputs
%   values: cell array with one value per kind (int32, int64, single, double, complex, logical or character row).
%
%Errors
%   ricemath:fortranio:invalid_input for a bad FORMAT or a bad input field; the message has the position.
values = ricemath.fortranio.internal.read_values('format_read', format, ...
    ricemath.fortranio.internal.records_text(records), kinds);
end
