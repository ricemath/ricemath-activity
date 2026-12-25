# Methods: electrolyte.rs

Mean activity of one salt in water. `I` is the ionic strength in mol/kg, `a` the Debye-Hueckel slope in (kg/mol)^(1/2), `z+` and `z-` the charge magnitudes. All parameters are caller input. Steps run in `f64`; every result must be finite (else `Error::NoValue`). The source of these models is not read; none of them is complete (see docs/missing-citations.txt).

## dhll_ln_gamma

Debye-Hueckel limiting law: `ln gamma = -a z+ z- sqrt(I)`. Checks: `a > 0`, `z+ >= 1`, `z- >= 1`, `I >= 0` and finite. No iteration, no branch.

## edh_ln_gamma

Extended Debye-Hueckel form: `ln gamma = -a z+ z- sqrt(I) / (1 + ba sqrt(I))`, with `ba >= 0` in (kg/mol)^(1/2). Same checks as dhll_ln_gamma, plus `ba`.

## davies_ln_gamma

Davies form: `ln gamma = -a z+ z- (sqrt(I)/(1 + sqrt(I)) - 0.3 I)`. The constant 0.3 is fixed in the code. Same checks as dhll_ln_gamma.

## pitzer_ln_gamma

One-salt Pitzer form for `M(nu_m) X(nu_x)` at molality `m`, with `zz = z_m z_x`, `I = (1/2) m (nu_m z_m^2 + nu_x z_x^2)`, `root = sqrt(I)`, the fixed constant `b = 1.2`, `x = alpha root`, `dh = root/(1 + b root)`, `f = -a_phi (dh + (2/b) ln(1 + b root))`, `h = (1 - (1 + x - x^2/2) exp(-x))/x^2` (written with `expm1` to limit cancellation), `second = m (2 nu_m nu_x / nu)`, `third = m^2 (2 nu_m nu_x sqrt(nu_m nu_x) / nu)`, `nu = nu_m + nu_x`:
`ln gamma = zz f + second (2 beta0 + 2 beta1 h) + third (1.5 c_phi)`. Checks: `a_phi > 0`, `alpha > 0`, `beta0`, `beta1`, `c_phi` finite, charges and counts at least 1, the salt neutral (`nu_m z_m = nu_x z_x`), `m >= 0`. Branch: `m = 0` gives 0 (ln gamma) at once. No `beta2` term.

## pitzer_osmotic_coefficient

Same inputs and checks as pitzer_ln_gamma. `phi = 1 + zz (-a_phi dh) + second (beta0 + beta1 exp(-x)) + third c_phi`. Branch: `m = 0` gives 1.
