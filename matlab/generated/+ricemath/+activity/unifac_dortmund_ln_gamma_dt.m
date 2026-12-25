function varargout = unifac_dortmund_ln_gamma_dt(model, t, x)
% UNIFAC_DORTMUND_LN_GAMMA_DT Dortmund UNIFAC temperature derivatives (1/K), t in K.
%   out = ricemath.activity.unifac_dortmund_ln_gamma_dt(model, t, x)
%
% Inputs (model structs match the C header; slices are real vectors):
%   model: scalar struct with nested fields matching the C header (tables in row-major order)
%   t: real number
%   x: real number
% Outputs (buffers are column vectors):
%   out: temperature derivatives, 1/K
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('unifac_dortmund_ln_gamma_dt', model, t, x);
end
