function [first, second] = van_laar_ln_gamma_dx(a12, a21, x1)
% VAN_LAAR_LN_GAMMA_DX Binary composition derivative or stability (dimensionless).
%   [first, second] = ricemath.activity.van_laar_ln_gamma_dx(a12, a21, x1)
%
% Inputs (real arrays; a scalar is broadcast, the other shapes must agree):
%   a12: dimensionless interaction parameter
%   a21: dimensionless interaction parameter
%   x1: mole fraction of component 1, dimensionless
% Outputs (same shape as the inputs):
%   first: value for component 1, dimensionless
%   second: value for component 2, dimensionless
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% the message is the detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
    [first, second] = ricemath_activity_call('van_laar_ln_gamma_dx', a12, a21, x1);
end
