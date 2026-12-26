function x = parse_real_free_f32(text)
%PARSE_REAL_FREE_F32 Read a real number in list-directed form, as a single.
%
%   x = ricemath.fortranio.parse_real_free_f32('0.1')
%
%Inputs
%   text: text (character row or cell array of them; no unit)
%
%Outputs
%   x: single, same size as text.
%
%Errors
%   ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.
x = ricemath.fortranio.internal.each('parse_real_free_f32', 'single', text, 'text');
end
