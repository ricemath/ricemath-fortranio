function [equal, report] = compare_text(a, b, options)
%COMPARE_TEXT Compare two texts by their numbers.
%
%   eq = ricemath.fortranio.compare_text('x = 1.0', 'x = 1.0000001', struct('rel_tol', 1e-3))
%
%Inputs
%   a: character row
%   b: character row
%   options: struct with the fields abs_tol, rel_tol, printed_digits, nan_equal and exact_blanks (all optional); no argument means exact numbers
%
%Outputs
%   [equal, report]: equal is true when the texts agree; report is a character row that lists the differences.
%
%Errors
%   ricemath:fortranio:invalid_input when an argument is not of the stated class or size; the message has the argument name.
if nargin < 3, options = []; end
[equal, report] = ricemath_fortranio_mex('compare_text', a, b, ricemath.fortranio.internal.options(options));
end
