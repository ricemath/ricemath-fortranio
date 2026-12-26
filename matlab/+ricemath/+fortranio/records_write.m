function data = records_write(records, marker, big_endian)
%RECORDS_WRITE Join records into the bytes of an unformatted sequential file.
%
%   d = ricemath.fortranio.records_write({uint8([1 2 3 4])})
%
%Inputs
%   records: cell array of uint8 arrays, one for each record
%   marker: length marker size in bytes: 4 or 8 (optional, default 4)
%   big_endian: true: marker is big endian (optional, default false)
%
%Outputs
%   data: uint8 row: the bytes of the file.
%
%Errors
%   ricemath:fortranio:invalid_input when records is not a cell array of uint8 arrays.
if nargin < 2, marker = 4; end
if nargin < 3, big_endian = false; end
data = ricemath_fortranio_mex('records_write', records, marker, double(logical(big_endian)));
end
