function varargout = unifac_dn_work_len(g)
% UNIFAC_DN_WORK_LEN Scratch length of the UNIFAC models.
%   out = ricemath.activity.unifac_dn_work_len(g)
%
% Inputs (real arrays; a scalar is broadcast, the other shapes must agree):
%   g: number of groups, a nonnegative whole number
% Outputs (same shape as the inputs):
%   out: scratch entries, double
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('unifac_dn_work_len', g);
end
