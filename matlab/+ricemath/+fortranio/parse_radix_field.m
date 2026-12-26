function n = parse_radix_field(text, w, radix, blanks_zero)
%PARSE_RADIX_FIELD Read a Bw, Ow or Zw field as a uint64.
%
%   n = ricemath.fortranio.parse_radix_field('ff', 2, 16)
%
%Inputs
%   text: text (character row or cell array of them; no unit)
%   w: field width in characters
%   radix: 2, 8 or 16
%   blanks_zero: true: blanks count as zeros (optional)
%
%Outputs
%   n: uint64, same size as text.
%
%Errors
%   ricemath:fortranio:invalid_input for a bad digit; ricemath:fortranio:overflow above 64 bits.
if nargin < 4, blanks_zero = false; end
n = ricemath.fortranio.internal.each('parse_radix_field', 'uint64', text, 'text', w, radix, blanks_zero);
end
