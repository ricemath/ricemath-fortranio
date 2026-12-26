function s = digits_fixed(x, d)
%DIGITS_FIXED Exact digits of a number with d places after the point.
%
%   s = ricemath.fortranio.digits_fixed(0.25, 1)
%
%Inputs
%   x: real number or array of them (no unit)
%   d: places after the point (count)
%
%Outputs
%   s: character row for a scalar x, otherwise a cell array of the size of x.
%
%Errors
%   ricemath:fortranio:invalid_input when d is negative or not a whole number.
s = ricemath.fortranio.internal.each('digits_fixed', 'cell', x, 'x', d);
end
