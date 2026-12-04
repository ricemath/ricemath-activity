function varargout = regular_flory_huggins_ln_gamma(model, t, x)
% REGULAR_FLORY_HUGGINS_LN_GAMMA Regular solution with Flory-Huggins activity logarithms (no unit), t in K.
%   out = ricemath.activity.regular_flory_huggins_ln_gamma(model, t, x)
%
% Inputs (model structs match the C header; slices are real vectors):
%   model: scalar struct with nested fields matching the C header (tables in row-major order)
%   t: real number
%   x: real number
% Outputs (buffers are column vectors):
%   out: scratch entries, double
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('regular_flory_huggins_ln_gamma', model, t, x);
end
