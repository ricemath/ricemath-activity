function varargout = wilson_excess_enthalpy(lambda, t, x)
% WILSON_EXCESS_ENTHALPY Molar excess enthalpy (J/mol), t in K.
%   out = ricemath.activity.wilson_excess_enthalpy(lambda, t, x)
%
% Inputs (model structs match the C header; slices are real vectors):
%   lambda: interaction struct: n and real vectors a, b, e, f (empty tables are allowed)
%   t: real number
%   x: real number
% Outputs (buffers are column vectors):
%   out: molar excess enthalpy, J/mol
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('wilson_excess_enthalpy', lambda, t, x);
end
