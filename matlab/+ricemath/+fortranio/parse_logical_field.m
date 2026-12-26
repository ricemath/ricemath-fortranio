function b = parse_logical_field(text, w)
%PARSE_LOGICAL_FIELD Read an Lw field as a logical value.
%
%   b = ricemath.fortranio.parse_logical_field('.false.', 7)
%
%Inputs
%   text: text (character row or cell array of them; no unit)
%   w: field width in characters
%
%Outputs
%   b: logical, same size as text.
%
%Errors
%   ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.
b = ricemath.fortranio.internal.each('parse_logical_field', 'logical', text, 'text', w);
end
