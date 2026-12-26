function records = records_read(data, marker, big_endian)
%RECORDS_READ Split the bytes of an unformatted sequential file into records.
%
%   r = ricemath.fortranio.records_read(uint8([4 0 0 0 1 2 3 4 4 0 0 0]))
%
%Inputs
%   data: uint8 array: the bytes of the file
%   marker: length marker size in bytes: 4 or 8 (optional, default 4)
%   big_endian: true: marker is big endian (optional, default false)
%
%Outputs
%   records: column cell array; each cell is a uint8 row with the bytes of one record.
%
%Errors
%   ricemath:fortranio:invalid_input for a damaged file; the message has the byte position.
if nargin < 2, marker = 4; end
if nargin < 3, big_endian = false; end
records = ricemath_fortranio_mex('records_read', data, marker, double(logical(big_endian)));
end
