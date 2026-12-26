function x = parse_real_free(text)
%PARSE_REAL_FREE Read a real number in list-directed form, as a double.
%
%   x = ricemath.fortranio.parse_real_free('1.5-3')
%
%Inputs
%   text: text (character row or cell array of them; no unit)
%
%Outputs
%   x: double, same size as text.
%
%Errors
%   ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.
x = ricemath.fortranio.internal.each('parse_real_free', 'double', text, 'text');
end
