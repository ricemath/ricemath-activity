function out = wilson_gibbs_excess(lambda, t, x)
% WILSON_GIBBS_EXCESS Wilson excess Gibbs energy gE/(R t) (no unit), t in K.
%   out = ricemath.activity.wilson_gibbs_excess(lambda, t, x)
%
% Inputs (model structs match the C header; slices are real vectors):
%   lambda: interaction struct: n and real vectors a, b, e, f (empty tables are allowed)
%   t: real number
%   x: real vector of component mole amounts
% Outputs (buffers are column vectors):
%   out: result, dimensionless
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% the message is the detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_activity_call('wilson_gibbs_excess', lambda, t, x);
end
