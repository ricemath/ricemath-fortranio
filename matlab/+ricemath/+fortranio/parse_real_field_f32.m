function x = parse_real_field_f32(text, w, d, scale, blanks_zero)
%PARSE_REAL_FIELD_F32 Read an Fw.d field as a single.
%
%   x = ricemath.fortranio.parse_real_field_f32('  1234', 6, 2)
%
%Inputs
%   text: text (character row or cell array of them; no unit)
%   w: field width in characters
%   d: digits after the point when the text has no point
%   scale: scale factor P (optional, default 0)
%   blanks_zero: true: blanks count as zeros (optional, default false)
%
%Outputs
%   x: single, same size as text.
%
%Errors
%   ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.
if nargin < 4, scale = 0; end
if nargin < 5, blanks_zero = false; end
x = ricemath.fortranio.internal.each('parse_real_field_f32', 'single', text, 'text', w, d, scale, blanks_zero);
end
