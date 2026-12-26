function s = expand_tabs(text)
%EXPAND_TABS Replace each tab by blanks up to the next multiple of 8 columns.
%
%   s = ricemath.fortranio.expand_tabs(sprintf('a\tb'))
%
%Inputs
%   text: text (character row or cell array of them; no unit)
%
%Outputs
%   s: character row, or cell array of the size of text.
%
%Errors
%   ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.
s = ricemath.fortranio.internal.each('expand_tabs', 'cell', text, 'text');
end
