function [digits, e] = digits_exp(x, n)
%DIGITS_EXP n significant digits of a number and its decimal exponent.
%
%   [digits, e] = ricemath.fortranio.digits_exp(12345, 3)
%
%Inputs
%   x: real number or array of them (no unit)
%   n: count of significant digits
%
%Outputs
%   [digits, e]: digits as for digits_fixed; e is the decimal exponent (double, same size as x).
%
%Errors
%   ricemath:fortranio:invalid_input when n is negative or not a whole number.
[digits, e] = ricemath.fortranio.internal.each2('digits_exp', x, 'x', n);
end
