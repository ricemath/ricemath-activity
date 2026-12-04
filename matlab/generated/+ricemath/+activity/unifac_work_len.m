function varargout = unifac_work_len(n, g)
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
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('unifac_work_len', n, g);
end
