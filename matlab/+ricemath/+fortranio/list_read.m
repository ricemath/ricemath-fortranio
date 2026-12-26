function [values, defaulted] = list_read(text, kinds, decimal_comma)
%LIST_READ Read values from list-directed text.
%
%   v = ricemath.fortranio.list_read('1, 2.5, abc', {'int8', 'real8', 'text:3'})
%
%Inputs
%   text: character row
%   kinds: cell array with one entry per value: 'int4', 'int8', 'real4', 'real8', 'complex4', 'complex8', 'logical' or 'text:W'
%   decimal_comma: true: the decimal mark is a comma (optional, default false)
%
%Outputs
%   [values, defaulted]: values as for format_read; defaulted is true where a null item left the value zero.
%
%Errors
%   ricemath:fortranio:invalid_input for text that is not a list of values of the given kinds.
if nargin < 3, decimal_comma = false; end
[values, defaulted] = ricemath.fortranio.internal.read_values('list_read', text, decimal_comma, kinds);
end
