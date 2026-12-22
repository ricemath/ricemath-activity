function varargout = wilson_ln_gamma_dn(lambda, t, x)
% WILSON_LN_GAMMA_DN Composition derivative matrix (dimensionless), t in K.
%   out = ricemath.activity.wilson_ln_gamma_dn(lambda, t, x)
%
% Inputs (model structs match the C header; slices are real vectors):
%   lambda: interaction struct: n and real vectors a, b, e, f (empty tables are allowed)
%   t: real number
%   x: real number
% Outputs (buffers are column vectors):
%   out: row-major composition derivative matrix, dimensionless
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('wilson_ln_gamma_dn', lambda, t, x);
end
