function s = trim(text)
%TRIM Remove the blanks at the end of a text, as Fortran TRIM does.
%
%   s = ricemath.fortranio.trim('ab   ')
%
%Inputs
%   text: text (character row or cell array of them; no unit)
%
%Outputs
%   s: character row, or cell array of the size of text.
%
%Errors
%   ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.
s = ricemath.fortranio.internal.each('trim', 'cell', text, 'text');
end
