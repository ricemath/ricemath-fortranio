function [equal, report] = compare_arrays_f32(a, b, options)
%COMPARE_ARRAYS_F32 Compare two single arrays of the same size.
%
%   eq = ricemath.fortranio.compare_arrays([1 2 3], [1 2 3.5])
%
%Inputs
%   a: single array
%   b: single array of the size of a
%   options: struct with the fields abs_tol, rel_tol, printed_digits, nan_equal and exact_blanks (all optional); no argument means exact numbers
%
%Outputs
%   [equal, report]: equal is true when all elements agree; report lists the differences.
%
%Errors
%   ricemath:fortranio:invalid_input when an argument is not of the stated class or size; the message has the argument name.
if nargin < 3, options = []; end
[equal, report] = ricemath_fortranio_mex('compare_arrays_f32', a, b, ricemath.fortranio.internal.options(options));
end
