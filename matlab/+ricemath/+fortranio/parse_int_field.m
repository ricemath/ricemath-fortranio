function n = parse_int_field(text, w, blanks_zero)
%PARSE_INT_FIELD Read an Iw field as an int64.
%
%   n = ricemath.fortranio.parse_int_field(' -12', 4)
%
%Inputs
%   text: text (character row or cell array of them; no unit)
%   w: field width in characters
%   blanks_zero: true: blanks count as zeros (optional)
%
%Outputs
%   n: int64, same size as text.
%
%Errors
%   ricemath:fortranio:invalid_input for a bad digit; ricemath:fortranio:overflow above the int64 range.
if nargin < 3, blanks_zero = false; end
n = ricemath.fortranio.internal.each('parse_int_field', 'int64', text, 'text', w, blanks_zero);
end
