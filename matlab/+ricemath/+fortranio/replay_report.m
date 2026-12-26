function [equal, report] = replay_report(cases, abs_tol, rel_tol)
%REPLAY_REPORT Replay recorded calls against their recorded outputs.
%
%   [eq, rep] = ricemath.fortranio.replay_report(fileread('cases.txt'))
%
%Inputs
%   cases: recorded cases as text or a uint8 array
%   abs_tol: absolute tolerance (optional, default 0)
%   rel_tol: relative tolerance (optional, default 0)
%
%Outputs
%   [equal, report]: equal is true when all outputs agree within the tolerances; report is a character row.
%
%Errors
%   ricemath:fortranio:invalid_input when an argument is not of the stated class or size; the message has the argument name.
if nargin < 2, abs_tol = 0; end
if nargin < 3, rel_tol = 0; end
[equal, report] = ricemath_fortranio_mex('replay_report', cases, abs_tol, rel_tol);
end
