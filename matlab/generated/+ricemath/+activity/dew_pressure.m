function [out, fractions] = dew_pressure(psat, y, ln_gamma)
% DEW_PRESSURE Dew pressure and liquid fractions, in the caller pressure unit.
%   [out, fractions] = ricemath.activity.dew_pressure(psat, y, ln_gamma)
%
% Inputs (model structs follow the C header; slices are real vectors):
%   psat: real number
%   y: real number
%   ln_gamma: real number
% Outputs (buffers are column vectors):
%   first: value for component 1, dimensionless
%   second: value for component 2, dimensionless
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% the message is the detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
    [out, fractions] = ricemath_activity_call('dew_pressure', psat, y, ln_gamma);
end
