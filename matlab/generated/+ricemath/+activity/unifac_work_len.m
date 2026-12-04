function out = unifac_work_len(n, g)
% UNIFAC_WORK_LEN Scratch length of the UNIFAC models.
%   out = ricemath.activity.unifac_work_len(n, g)
%
% Inputs (real arrays; a scalar is broadcast, the other shapes must agree):
%   n: number of components, a nonnegative whole number
%   g: number of groups, a nonnegative whole number
% Outputs (same shape as the inputs):
%   out: scratch entries, double
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% the message is the detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_activity_call('unifac_work_len', n, g);
end
