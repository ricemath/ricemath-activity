function varargout = bubble_pressure(psat, x, ln_gamma)
% BUBBLE_PRESSURE Bubble pressure and vapor fractions, in the caller pressure unit.
%   [out, fractions] = ricemath.activity.bubble_pressure(psat, x, ln_gamma)
%
% Inputs (model structs match the C header; slices are real vectors):
%   psat: real number
%   x: real number
%   ln_gamma: function handle returning real logarithms
% Outputs (buffers are column vectors):
%   out: pressure in the caller unit
%   fractions: phase mole fractions
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('bubble_pressure', psat, x, ln_gamma);
end
