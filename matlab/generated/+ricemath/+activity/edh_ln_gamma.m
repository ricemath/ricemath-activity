function varargout = edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength)
% EDH_LN_GAMMA Extended Debye-Hueckel ln gamma (no unit).
%   out = ricemath.activity.edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength)
%
% Inputs (real arrays; a scalar is broadcast, the other shapes must agree):
%   a: Debye-Hueckel slope in (kg/mol)^(1/2)
%   ba: Debye-Hueckel B times ion size in (kg/mol)^(1/2)
%   z_plus: cation charge number, a positive whole number
%   z_minus: anion charge magnitude, a positive whole number
%   ionic_strength: ionic strength in mol/kg
% Outputs (same shape as the inputs):
%   out: result, dimensionless
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('edh_ln_gamma', a, ba, z_plus, z_minus, ionic_strength);
end
