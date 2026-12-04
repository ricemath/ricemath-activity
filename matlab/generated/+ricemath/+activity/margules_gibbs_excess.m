function out = margules_gibbs_excess(a12, a21, x1)
% MARGULES_GIBBS_EXCESS Margules excess Gibbs energy gE/(R t) (no unit).
%   out = ricemath.activity.margules_gibbs_excess(a12, a21, x1)
%
% Inputs (real arrays; a scalar is broadcast, the other shapes must agree):
%   a12: dimensionless interaction parameter
%   a21: dimensionless interaction parameter
%   x1: mole fraction of component 1, dimensionless
% Outputs (same shape as the inputs):
%   out: result, dimensionless
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% the message is the detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_activity_call('margules_gibbs_excess', a12, a21, x1);
end
