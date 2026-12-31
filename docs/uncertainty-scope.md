# Uncertain numbers: scope, limits and seams

This page lists which public functions can take a number with an uncertainty, and where the
result changes its rule. It changes no code. The plain calls stay as they are: the test
`tests/plain_api_unchanged.rs` pins their signatures and result bits.

Rule of scope. A function is in scope when it takes real numbers (`f64` or `f32`) and returns a
number or a small record of numbers. A function is not in scope when it is exact or works on
integers, takes arrays or callbacks, is a batch or SIMD function, or is a helper.

## Table of public functions

| Function | Scope | Reason, or input limits |
|---|---|---|
| `margules_ln_gamma` | in scope | `a12`, `a21` finite; `x1` in `[0, 1]`. Returns 2 numbers. |
| `margules_gibbs_excess` | in scope | Same limits. Returns 1 number. |
| `margules_ln_gamma_dx` | in scope | Same limits. Returns 2 numbers. |
| `margules_stability` | in scope | Same limits. Returns 1 number. |
| `van_laar_ln_gamma` | in scope | `a12`, `a21` finite and both zero or both of the same sign; `x1` in `[0, 1]`. Returns 2 numbers. |
| `van_laar_gibbs_excess` | in scope | Same limits. Returns 1 number. |
| `van_laar_ln_gamma_dx` | in scope | Same limits. Returns 2 numbers. |
| `van_laar_stability` | in scope | Same limits. Returns 1 number. |
| `dhll_ln_gamma` | in scope | `a > 0`, `I >= 0` real; charges are integers (exact, no uncertainty). |
| `edh_ln_gamma` | in scope | `a > 0`, `ba >= 0`, `I >= 0` real; charges are integers. |
| `davies_ln_gamma` | in scope | `a > 0`, `I >= 0` real; charges are integers. |
| `pitzer_ln_gamma` | in scope | `a_phi > 0`, `alpha > 0`, `beta0`, `beta1`, `c_phi` finite, `molality >= 0`; charges and counts are integers, and the salt must be neutral. |
| `pitzer_osmotic_coefficient` | in scope | Same limits. |
| `wilson_ln_gamma` | not in scope | Takes arrays (`x`, the interaction arrays, `work`, `out`). |
| `wilson_gibbs_excess` | not in scope | List input; use Monte Carlo of the caller: normalized composition and interaction lists couple the logarithmic mixture sums. |
| `nrtl_ln_gamma` | not in scope | Takes arrays (`alpha`, `x`, `work`, `out`). |
| `nrtl_gibbs_excess` | not in scope | List input; use Monte Carlo of the caller: normalized composition, alpha and interaction lists couple the activity terms. |
| `uniquac_ln_gamma` | not in scope | Takes arrays (`r`, `q`, `x`, `work`, `out`). |
| `uniquac_gibbs_excess` | not in scope | List input; use Monte Carlo of the caller: normalized composition, r, q and interaction lists couple the activity terms. |
| `regular_ln_gamma` | not in scope | Takes arrays (`v`, `delta`, `x`, `out`). |
| `regular_gibbs_excess` | not in scope | List input; use Monte Carlo of the caller: composition, volume and solubility lists share composition-dependent means. |
| `regular_flory_huggins_ln_gamma` | not in scope | Takes arrays. |
| `regular_flory_huggins_gibbs_excess` | not in scope | List input; use Monte Carlo of the caller: composition, volume and solubility lists share composition-dependent means. |
| `unifac_ln_gamma` | not in scope | Takes arrays and group tables. |
| `unifac_gibbs_excess` | not in scope | List input; use Monte Carlo of the caller: normalized composition, group tables and interaction lists couple the activity terms. |
| `unifac_dortmund_ln_gamma` | not in scope | Takes arrays and group tables. |
| `unifac_dortmund_gibbs_excess` | not in scope | List input; use Monte Carlo of the caller: normalized composition, group tables and interaction lists couple the activity terms. |
| `wilson_ln_gamma_dn` | not in scope | Takes arrays. |
| `nrtl_ln_gamma_dn` | not in scope | Takes arrays. |
| `uniquac_ln_gamma_dn` | not in scope | Takes arrays. |
| `regular_ln_gamma_dn` | not in scope | Takes arrays. |
| `regular_flory_huggins_ln_gamma_dn` | not in scope | Takes arrays. |
| `unifac_ln_gamma_dn` | not in scope | Takes arrays and group tables. |
| `unifac_dortmund_ln_gamma_dn` | not in scope | Takes arrays and group tables. |
| `wilson_ln_gamma_dt` | not in scope | Takes arrays. |
| `wilson_excess_enthalpy` | not in scope | List input; use Monte Carlo of the caller: normalized composition and interaction lists couple the temperature derivatives. |
| `nrtl_ln_gamma_dt` | not in scope | Takes arrays. |
| `nrtl_excess_enthalpy` | not in scope | List input; use Monte Carlo of the caller: normalized composition and interaction lists couple the temperature derivatives. |
| `uniquac_ln_gamma_dt` | not in scope | Takes arrays. |
| `uniquac_excess_enthalpy` | not in scope | List input; use Monte Carlo of the caller: normalized composition and interaction lists couple the temperature derivatives. |
| `unifac_ln_gamma_dt` | not in scope | Takes arrays and group tables. |
| `unifac_excess_enthalpy` | not in scope | List input; use Monte Carlo of the caller: normalized composition, group tables and interaction lists couple the temperature derivatives. |
| `unifac_dortmund_ln_gamma_dt` | not in scope | Takes arrays and group tables. |
| `unifac_dortmund_excess_enthalpy` | not in scope | List input; use Monte Carlo of the caller: normalized composition, group tables and interaction lists couple the temperature derivatives. |
| `bubble_pressure` | not in scope | Takes arrays and a callback. |
| `dew_pressure` | not in scope | Takes arrays and a callback. |
| `margules_ln_gamma_batch` | not in scope | Batch function (slices). |
| `margules_gibbs_excess_batch` | not in scope | Batch function (slices). |
| `van_laar_ln_gamma_batch` | not in scope | Batch function (slices). |
| `van_laar_gibbs_excess_batch` | not in scope | Batch function (slices). |
| `batch_kernel` | not in scope | Helper: returns the name of the SIMD kernel, a text. |
| `force_scalar_kernel` | not in scope | Helper: a switch for the kernel, takes a flag. |
| `unifac_work_len` | not in scope | Exact integer function (work length). |
| `unifac_dt_work_len` | not in scope | Exact integer function (work length). |
| `unifac_dn_work_len` | not in scope | Exact integer function (work length). |
| `new` | not in scope | Helper: constructor of `Groups` and of `Interaction`, takes arrays. |
| `components` | not in scope | Helper: integer accessor of `Groups`. |
| `subgroups` | not in scope | Helper: integer accessor of `Groups`. |
| `main_groups` | not in scope | Helper: integer accessor of `Groups`. |
| `r` | not in scope | Helper: array accessor of `Groups`. |
| `q` | not in scope | Helper: array accessor of `Groups`. |
| `main` | not in scope | Helper: array accessor of `Groups`. |
| `nu` | not in scope | Helper: array accessor of `Groups`. |
| `count` | not in scope | Helper: integer accessor of `Interaction`. |

## Seams of the functions in scope

A seam is a place where the formula, a table row, a clamp or a regime changes. The numbers below
are made by `python3 -I tools/oracle/scope_seams.py` (mpmath, 50 digits). The rule: the seam is a
corner when the step of the value is at most 1 % of the std_dev that the caller can expect, else
it is a jump. For a typical std_dev of 0.01 on a `ln gamma` or on `gE / (R t)` value, 1 % is
1e-4.

The code of `src/` has no table row and no clamp in these functions. The only branches are the
two below, and the domain checks (an input outside its limits gives `Error::InvalidInput`, which
is the edge of the domain, not a seam in it).

### van Laar functions at `a12 = a21 = 0`

Source: `src/binary.rs`, the early return for both parameters zero (4 functions: `van_laar_ln_gamma`,
`van_laar_gibbs_excess`, `van_laar_ln_gamma_dx`, `van_laar_stability`). Inside the domain the
parameters have the same sign, so the seam is the point where both are zero.

At `x1 = 0.5`, along the ray `(a12, a21) = s (1, 2)` with `s` of either sign (mpmath, 50 digits):

- `ln_gamma_1`: value 0 at the seam; slope 0.444444444444 on both sides; step 0 (4.4e-21 at `s = 1e-20`).
- `gibbs_excess`: value 0; slope 0.333333333333 on both sides; step 0.
- `ln_gamma_dx`: value 0; slope -1.18518518519 on both sides; step 0.
- `stability`: value 1; slope -0.592592592593 on both sides; step 0.

Along the ray `s (3, 1)`: `ln_gamma_1` slope 0.1875, `gibbs_excess` 0.375, `ln_gamma_dx` -1.125,
`stability` -0.5625, again equal on both sides and with step 0.

Result: corner, with step 0. The value is continuous. The slope depends on the direction of the
ray (the functions are of degree 1 in `(a12, a21)`), so the derivative with respect to the two
parameters together has no single value at the origin. A caller with uncertainty on `a12` and
`a21` near zero must not use a first-order slope there.

### Zero ionic strength or molality

Source: `src/electrolyte.rs`. `pitzer_ln_gamma` and `pitzer_osmotic_coefficient` return `(0, 1)`
for `molality = 0` before the main formula. The four `I`-dependent Debye-Hueckel forms
(`dhll_ln_gamma`, `edh_ln_gamma`, `davies_ln_gamma`) have `sqrt(I)` and no branch; `I = 0` is the
edge of the domain.

For the 1:1 salt with `a_phi = 0.39`, `beta0 = 0.0765`, `beta1 = 0.2664`, `c_phi = 0.00127`,
`alpha = 2` (mpmath, 50 digits):

- `pitzer_ln_gamma`: step -1.17e-20 at `m = 1e-40`, -1.17e-10 at `m = 1e-20`; slope on the right -1.17e+20 and -1.17e+10 (unbounded as `m` goes to 0, like `-1/sqrt(m)`); no left side.
- `pitzer_osmotic_coefficient`: step -3.9e-21 at `m = 1e-40`, -3.9e-11 at `m = 1e-20`; slope on the right -3.9e+19 and -3.9e+9; no left side.
- `dhll_ln_gamma` (`a = 1`, charges 1): step -1e-20 at `I = 1e-40`, -1e-10 at `I = 1e-20`; slope on the right -1e+20 and -1e+10; no left side. `edh_ln_gamma` and `davies_ln_gamma` have the same leading term.

Result: corner (the step is 0, the value is continuous, there is no jump). The right slope is
unbounded when the quantity goes to 0, because of the square root. A caller with an uncertainty
on the molality or on `I` that reaches 0 must use the value and not a first-order slope. Elsewhere
in the domain the slopes are finite.

### Functions with no seam

`margules_ln_gamma`, `margules_gibbs_excess`, `margules_ln_gamma_dx` and `margules_stability`
are polynomials in `x1` and the parameters: no seam, no clamp. The functions of the two
sections above have no other regime change; `x1 = 0` and `x1 = 1` are in the domain and are not
seams.
