function [out, fractions] = bubble_pressure(psat, x, ln_gamma)
% BUBBLE_PRESSURE Bubble pressure and vapor fractions, in the caller pressure unit.
%   [out, fractions] = ricemath.activity.bubble_pressure(psat, x, ln_gamma)
%
% Inputs (model structs match the C header; slices are real vectors):
%   psat: real vector of saturation pressures in the caller unit
%   x: real vector of component mole amounts
%   ln_gamma: function handle returning one real logarithm per component
% Outputs (buffers are column vectors):
%   out: pressure in the caller unit
%   fractions: phase mole fractions
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% the message is the detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
    [out, fractions] = ricemath_activity_call('bubble_pressure', psat, x, ln_gamma);
end
