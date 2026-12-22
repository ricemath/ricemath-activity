function varargout = nrtl_excess_enthalpy(model, t, x, alpha_dt)
% NRTL_EXCESS_ENTHALPY Molar excess enthalpy (J/mol), t in K.
%   out = ricemath.activity.nrtl_excess_enthalpy(model, t, x, alpha_dt)
%
% Inputs (model structs match the C header; slices are real vectors):
%   model: scalar struct with nested fields matching the C header (tables in row-major order)
%   t: real number
%   x: real number
%   alpha_dt: n*n finite alpha derivatives in 1/K, row-major
% Outputs (buffers are column vectors):
%   out: molar excess enthalpy, J/mol
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('nrtl_excess_enthalpy', model, t, x, alpha_dt);
end
