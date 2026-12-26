# Methods: vle.rs

Vapor-liquid equilibrium by the modified Raoult law: ideal vapor, liquid activity coefficients from a caller closure `ln_gamma(x, out)` that writes `ln gamma_i` (a closure error is passed on). `psat` holds the saturation pressures of the pure components at the temperature of the model, in one pressure unit; the result has the same unit. All sums start at 0 and add in index order, in `f64`. No source text was read for the law; these sections are not complete (see docs/missing-citations.txt).

Input checks, in this order (`n = psat.len()`): `psat` has at least 1 entry, each finite and above 0; the composition is finite, each at least 0, sum `s` above 0, length `n`; then the output slices. The pressure goes through the finite check and gives `Error::NoValue` when it is not finite.

## bubble_pressure

With `s = sum x`: call `ln_gamma(x, y)` (`y` holds `ln gamma_i` for a moment), `p = sum_i ((x_i/s) exp(y_i)) psat_i`, then `y_i = (((x_i/s) exp(y_i)) psat_i)/p`, each rounded to `T` with the finite check. `y` must have length `n`. No iteration.

## dew_pressure

With `s = sum y`, `yn_i = y_i/s`, `eps = T::EPSILON`, `tol = 16 eps`: start with `p = 1/(sum_i yn_i/psat_i)` and `x_i = (yn_i p)/psat_i`. Then repeat at most `DEW_STEPS` (200) times: `ln_gamma(x, work)`; `p_new = 1/(sum_i yn_i/(exp(work_i) psat_i))`; `x_new_i = (yn_i p_new)/(exp(work_i) psat_i)`, stored in `x`; `dx = max_i |x_new_i - x_i|`. Stop and return `p_new` when `|p_new - p| <= tol p_new` and `dx <= tol`; otherwise `p = p_new`. After `DEW_STEPS` steps the result is `Error::NotConverged { steps: DEW_STEPS }`. `work` needs at least `n` entries and `x` exactly `n`.
