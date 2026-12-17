function varargout = pitzer_osmotic_coefficient(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)
% PITZER_OSMOTIC_COEFFICIENT Pitzer osmotic coefficient of one salt (no unit).
%   out = ricemath.activity.pitzer_osmotic_coefficient(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)
%
% Inputs (real arrays; a scalar is broadcast, the other shapes must agree):
%   a_phi: Pitzer osmotic slope in (kg/mol)^(1/2)
%   beta0: Pitzer beta0 parameter
%   beta1: Pitzer beta1 parameter
%   c_phi: Pitzer C^phi parameter
%   alpha: Pitzer alpha parameter
%   z_m: cation charge number, a positive whole number
%   z_x: anion charge magnitude, a positive whole number
%   nu_m: cations per formula unit, a positive whole number
%   nu_x: anions per formula unit, a positive whole number
%   molality: salt molality in mol/kg
% Outputs (same shape as the inputs):
%   out: result, dimensionless
% A single input gives a single result (the _f32 export of the C library).
% Errors: ricemath:activity:<kind name> (invalid_input, no_value, not_converged, ...),
% An extra final output returns err instead of throwing for a C status.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_activity_call('pitzer_osmotic_coefficient', a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality);
end
