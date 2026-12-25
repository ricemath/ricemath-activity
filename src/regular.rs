//! The regular solution model (Scatchard-Hildebrand), alone and with the Flory-Huggins
//! combinatorial term: activity coefficients and the excess Gibbs energy.
//!
//! The specification is in `spec/regular.yaml`. Design points G2, G4 and G7 of `PLAN.md`.
//!
//! `v` holds the liquid molar volumes in m^3/mol, `delta` the solubility parameters in
//! Pa^(1/2), `t` the temperature in K and `x` the mole amounts. The `ln_gamma` functions
//! write `ln gamma_i` into `out`. The `gibbs_excess` functions give `gE / (R t)` (no unit),
//! with `R` = [`crate::GAS_CONSTANT`] in J/(mol K). No work slice is needed.
//!
//! With the mole fractions `xn_j = x_j / s` (`s = sum(x)`), every sum starts at 0 and adds
//! the terms in index order, each computed in the order shown, in `f64`:
//!
//! ```text
//! vbar = sum_j xn_j v_j;   vd = sum_j (xn_j v_j) delta_j;   dbar = vd / vbar    (j = 0, 1, ...)
//! rt = GAS_CONSTANT * t;   dd_i = delta_i - dbar
//! regular:        ln gamma_i = (v_i (dd_i dd_i)) / rt
//!                 gE / (R t) = (sum_i (xn_i v_i)(dd_i dd_i)) / rt
//! Flory-Huggins:  ln gamma_i = (v_i (dd_i dd_i)) / rt + ((ln(v_i / vbar) + 1) - v_i / vbar)
//!                 gE / (R t) = (sum_i (xn_i v_i)(dd_i dd_i)) / rt + sum_i xn_i ln(v_i / vbar)
//! ```
//!
//! Derivatives (`spec/regular_dn.yaml`) are row-major `D_ij = s d(ln gamma_i)/d(N_j)` at `N=x`.
//! Differentiate above: `D_ij = (((-2 v_i) v_j) (dd_i dd_j)) / (rt vbar)`;
//! Flory-Huggins adds `((v_i-vbar)(v_j-vbar))/(vbar vbar)`. Means keep the sum order above.
//!
//! The tolerance factors of the fixtures were measured for this order with a float mirror
//! (`tools/oracle/formulas.py`).

use crate::error::{Error, composition, length, non_negative, positive, value};
use crate::float::Float;

/// Checks `v`, `delta`, `t` and `x` in that order and returns `(t, s)` as `f64`.
fn read_inputs<T: Float>(v: &[T], delta: &[T], t: T, x: &[T]) -> Result<(f64, f64), Error> {
    length("v", v.len(), 1, false)?;
    for &volume in v {
        positive("v", volume)?;
    }
    length("delta", delta.len(), v.len(), true)?;
    for &solubility in delta {
        non_negative("delta", solubility)?;
    }
    let t = positive("t", t)?;
    let s = composition("x", x, v.len())?;
    Ok((t, s))
}

/// `vbar`, `dbar = vd / vbar` and `R t`, in the operation order of the module doc.
fn means<T: Float>(v: &[T], delta: &[T], t: f64, x: &[T], s: f64) -> (f64, f64, f64) {
    let mut vbar = 0.0;
    let mut vd = 0.0;
    for ((&volume, &solubility), &amount) in v.iter().zip(delta).zip(x) {
        let xn = amount.to_f64() / s;
        let vol = volume.to_f64();
        vbar += xn * vol;
        vd += (xn * vol) * solubility.to_f64();
    }
    let dbar = vd / vbar;
    let rt = crate::GAS_CONSTANT * t;
    (vbar, dbar, rt)
}

/// Residual `ln gamma_i`, plus the Flory-Huggins term when `flory` is set.
fn write_ln_gamma<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
    out: &mut [T],
    flory: bool,
) -> Result<(), Error> {
    let (t, s) = read_inputs(v, delta, t, x)?;
    length("out", out.len(), v.len(), true)?;
    let (vbar, dbar, rt) = means(v, delta, t, x, s);
    for ((&volume, &solubility), slot) in v.iter().zip(delta).zip(out) {
        let vol = volume.to_f64();
        let dd = solubility.to_f64() - dbar;
        let mut lg = (vol * (dd * dd)) / rt;
        if flory {
            let ratio = vol / vbar;
            lg += (libm::log(ratio) + 1.0) - ratio;
        }
        *slot = value(lg)?;
    }
    Ok(())
}

/// `gE / (R t)`, plus `sum xn_i ln(v_i / vbar)` when `flory` is set.
fn gibbs_excess<T: Float>(v: &[T], delta: &[T], t: T, x: &[T], flory: bool) -> Result<T, Error> {
    let (t, s) = read_inputs(v, delta, t, x)?;
    let (vbar, dbar, rt) = means(v, delta, t, x, s);
    let mut acc = 0.0;
    for ((&volume, &solubility), &amount) in v.iter().zip(delta).zip(x) {
        let xn = amount.to_f64() / s;
        let vol = volume.to_f64();
        let dd = solubility.to_f64() - dbar;
        acc += (xn * vol) * (dd * dd);
    }
    let mut g = acc / rt;
    if flory {
        let mut extra = 0.0;
        for (&volume, &amount) in v.iter().zip(x) {
            extra += (amount.to_f64() / s) * libm::log(volume.to_f64() / vbar);
        }
        g += extra;
    }
    value(g)
}

/// The natural logarithms of the activity coefficients of the regular solution model.
/// Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution
/// model. You need it when you know the volumes and the solubility parameters.
///
/// # Usage
///
/// Use for activity logarithms; use the Flory-Huggins variant to include size entropy.
/// `v` is nonempty, finite and positive in m^3/mol; `delta` has the same length,
/// is finite and nonnegative in Pa^(1/2). Use finite `t > 0` in K, not Celsius.
/// `x` has the same length: finite, nonnegative mole amounts with a finite positive
/// sum, normalized internally. `out` has exactly `v.len()` entries. No scratch space is needed.
/// Equal `delta` makes the energetic term zero; zero mole amounts are allowed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or nonpositive/nonfinite `v`, mismatched or
/// negative/nonfinite `delta`, nonpositive/nonfinite `t`, or `x` with the wrong length,
/// negative/nonfinite amounts or a nonpositive/nonfinite sum.
/// Also returned when `out` has the wrong length.
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
/// `out` is unspecified on error.
///
/// # Examples
///
/// ```
/// use ricemath_activity::regular_ln_gamma;
/// // Equal solubility parameters give the ideal limit.
/// let mut out = [0.0; 2];
/// regular_ln_gamma(&[1.0e-4_f64; 2], &[20_000.0; 2], 300.0, &[0.4, 0.6], &mut out).unwrap();
/// assert_eq!(out, [0.0, 0.0]);
/// ```
///
/// # See also
///
/// [`regular_gibbs_excess`] returns the mixture excess energy.
/// [`regular_flory_huggins_ln_gamma`] adds the size entropy term.
///
/// # How it fits
///
/// Use it when you know the molar volumes and solubility parameters and have no fitted table. Add
/// the size term with [`regular_flory_huggins_ln_gamma`]. For the energy use
/// [`regular_gibbs_excess`]. Method: [regular
/// solution](https://en.wikipedia.org/wiki/Regular_solution) theory.
///
/// # References
///
/// Method: `docs/methods/regular.md#regular_ln_gamma`. Not complete: source not read; the equations were written from memory.
pub fn regular_ln_gamma<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    write_ln_gamma(v, delta, t, x, out, false)
}

/// The excess Gibbs energy of the regular solution model, as `gE / (R t)` (no unit).
/// Tells you the extra energy of a whole mixture compared with an ideal one, with the regular
/// solution model. You need it for an energy check.
///
/// # Usage
///
/// Use for dimensionless excess Gibbs energy; use the Flory-Huggins variant to include size entropy.
/// `v` is nonempty, finite and positive in m^3/mol; `delta` has the same length,
/// is finite and nonnegative in Pa^(1/2). Use finite `t > 0` in K, not Celsius.
/// `x` has the same length: finite, nonnegative mole amounts with a finite positive
/// sum, normalized internally. No scratch space is needed.
/// Equal `delta` makes the energetic term zero; zero mole amounts are allowed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or nonpositive/nonfinite `v`, mismatched or
/// negative/nonfinite `delta`, nonpositive/nonfinite `t`, or `x` with the wrong length,
/// negative/nonfinite amounts or a nonpositive/nonfinite sum.
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
///
/// # Examples
///
/// ```
/// use ricemath_activity::regular_gibbs_excess;
/// // Equal solubility parameters give the ideal limit.
/// let g = regular_gibbs_excess(&[1.0e-4_f64; 2], &[20_000.0; 2], 300.0, &[0.4, 0.6]).unwrap();
/// assert_eq!(g, 0.0);
/// ```
///
/// # See also
///
/// [`regular_ln_gamma`] returns individual activity logarithms.
/// [`regular_flory_huggins_gibbs_excess`] adds the size entropy term.
///
/// # How it fits
///
/// Use the same inputs as [`regular_ln_gamma`]. Use [`regular_flory_huggins_gibbs_excess`] to add
/// the size term. Method: [regular solution](https://en.wikipedia.org/wiki/Regular_solution)
/// theory.
///
/// # References
///
/// Method: `docs/methods/regular.md#regular_gibbs_excess`. Not complete: source not read; the equations were written from memory.
pub fn regular_gibbs_excess<T: Float>(v: &[T], delta: &[T], t: T, x: &[T]) -> Result<T, Error> {
    gibbs_excess(v, delta, t, x, false)
}

/// [`regular_ln_gamma`] plus the Flory-Huggins combinatorial term.
/// Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution
/// model with the Flory-Huggins size term. You need it when you know the volumes and the solubility
/// parameters.
///
/// # Usage
///
/// Use for activity logarithms including size entropy; use the regular model for the energetic term alone.
/// `v` is nonempty, finite and positive in m^3/mol; `delta` has the same length,
/// is finite and nonnegative in Pa^(1/2). Use finite `t > 0` in K, not Celsius.
/// `x` has the same length: finite, nonnegative mole amounts with a finite positive
/// sum, normalized internally. `out` has exactly `v.len()` entries. No scratch space is needed.
/// Equal `delta` makes the energetic term zero; size entropy can remain.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or nonpositive/nonfinite `v`, mismatched or
/// negative/nonfinite `delta`, nonpositive/nonfinite `t`, or `x` with the wrong length,
/// negative/nonfinite amounts or a nonpositive/nonfinite sum.
/// Also returned when `out` has the wrong length.
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
/// `out` is unspecified on error.
///
/// # Examples
///
/// ```
/// use ricemath_activity::regular_flory_huggins_ln_gamma;
/// // Equal solubility parameters and volumes give the ideal limit.
/// let mut out = [0.0; 2];
/// regular_flory_huggins_ln_gamma(&[1.0e-4_f64; 2], &[20_000.0; 2], 300.0, &[0.4, 0.6], &mut out).unwrap();
/// assert_eq!(out, [0.0, 0.0]);
/// ```
///
/// # See also
///
/// [`regular_flory_huggins_gibbs_excess`] returns the mixture excess energy.
/// [`regular_ln_gamma`] omits the size entropy term.
///
/// # How it fits
///
/// Use it instead of [`regular_ln_gamma`] when the molecules differ much in size, for example a
/// solvent and a polymer. For the energy use [`regular_flory_huggins_gibbs_excess`]. Method:
/// [regular solution](https://en.wikipedia.org/wiki/Regular_solution) theory with the
/// [Flory-Huggins](https://en.wikipedia.org/wiki/Flory%E2%80%93Huggins_solution_theory) term.
///
/// # References
///
/// Method: `docs/methods/regular.md#regular_flory_huggins_ln_gamma`. Flory (1942), Thermodynamics of High Polymer Solutions, The Journal of Chemical Physics, DOI 10.1063/1.1723621: formula, read none, locator missing. Huggins (1942), Some Properties of Solutions of Long-chain Compounds., The Journal of Physical Chemistry, DOI 10.1021/j150415a018: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.
pub fn regular_flory_huggins_ln_gamma<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    write_ln_gamma(v, delta, t, x, out, true)
}

/// [`regular_gibbs_excess`] plus the Flory-Huggins combinatorial term, as `gE / (R t)`.
/// Tells you the extra energy of a whole mixture compared with an ideal one, with the regular
/// solution model with the Flory-Huggins size term. You need it for an energy check.
///
/// # Usage
///
/// Use for dimensionless excess Gibbs energy including size entropy; use the regular model for the energetic term alone.
/// `v` is nonempty, finite and positive in m^3/mol; `delta` has the same length,
/// is finite and nonnegative in Pa^(1/2). Use finite `t > 0` in K, not Celsius.
/// `x` has the same length: finite, nonnegative mole amounts with a finite positive
/// sum, normalized internally. No scratch space is needed.
/// Equal `delta` makes the energetic term zero; size entropy can remain.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or nonpositive/nonfinite `v`, mismatched or
/// negative/nonfinite `delta`, nonpositive/nonfinite `t`, or `x` with the wrong length,
/// negative/nonfinite amounts or a nonpositive/nonfinite sum.
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
///
/// # Examples
///
/// ```
/// use ricemath_activity::regular_flory_huggins_gibbs_excess;
/// // Equal solubility parameters and volumes give the ideal limit.
/// let g = regular_flory_huggins_gibbs_excess(&[1.0e-4_f64; 2], &[20_000.0; 2], 300.0, &[0.4, 0.6]).unwrap();
/// assert_eq!(g, 0.0);
/// ```
///
/// # See also
///
/// [`regular_flory_huggins_ln_gamma`] returns individual activity logarithms.
/// [`regular_gibbs_excess`] omits the size entropy term.
///
/// # How it fits
///
/// Use the same inputs as [`regular_flory_huggins_ln_gamma`]. Method: [regular
/// solution](https://en.wikipedia.org/wiki/Regular_solution) theory with the
/// [Flory-Huggins](https://en.wikipedia.org/wiki/Flory%E2%80%93Huggins_solution_theory) term.
///
/// # References
///
/// Method: `docs/methods/regular.md#regular_flory_huggins_gibbs_excess`. Flory (1942), Thermodynamics of High Polymer Solutions, The Journal of Chemical Physics, DOI 10.1063/1.1723621: formula, read none, locator missing. Huggins (1942), Some Properties of Solutions of Long-chain Compounds., The Journal of Physical Chemistry, DOI 10.1021/j150415a018: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.
pub fn regular_flory_huggins_gibbs_excess<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
) -> Result<T, Error> {
    gibbs_excess(v, delta, t, x, true)
}

/// Scaled mole-amount derivatives of the regular solution activity logarithms.
/// Tells you how each regular solution activity logarithm changes when you add a little of one
/// component. The result is a matrix, row by row.
///
/// # Usage
/// Inputs and units follow [`regular_ln_gamma`]. `out` has exactly `v.len() * v.len()`
/// entries: `out[i * n + j] = sum(x) * d(ln gamma_i)/d(N_j)` at `N = x`.
/// # Errors
/// [`Error::InvalidInput`] checks `v`, `delta`, `t`, `x`, then `out`, as in [`regular_ln_gamma`].
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
/// `out` is unspecified on error.
/// # Examples
/// ```
/// use ricemath_activity::regular::regular_ln_gamma_dn;
/// regular_ln_gamma_dn(&[1e-4_f64; 2], &[20_000.0; 2], 300.0, &[3.0, 7.0], &mut [0.0; 4]).unwrap();
/// ```
/// # See also
/// [`regular_flory_huggins_ln_gamma_dn`] includes size entropy derivatives.
///
/// # How it fits
///
/// Call it with the same inputs as [`regular_ln_gamma`]. For the model with the size term use
/// [`regular_flory_huggins_ln_gamma_dn`]. Background: the [activity
/// coefficient](https://en.wikipedia.org/wiki/Activity_coefficient) and its
/// [derivative](https://en.wikipedia.org/wiki/Derivative).
///
/// # References
///
/// Method: `docs/methods/regular.md#regular_ln_gamma_dn`. Not complete: source not read; the equations were written from memory.
pub fn regular_ln_gamma_dn<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    write_ln_gamma_dn(v, delta, t, x, out, false)
}
/// Scaled mole-amount derivatives including the Flory-Huggins combinatorial term.
/// Tells you how each activity logarithm of the regular solution model with the Flory-Huggins term
/// changes when you add a little of one component. The result is a matrix, row by row.
///
/// # Usage
/// Inputs, units, zero amounts and the `n*n` output follow [`regular_ln_gamma_dn`].
/// # Errors
/// [`Error::InvalidInput`] checks `v`, `delta`, `t`, `x`, then `out`, as in [`regular_ln_gamma_dn`].
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
/// `out` is unspecified on error.
/// # Examples
/// ```
/// use ricemath_activity::regular::regular_flory_huggins_ln_gamma_dn;
/// regular_flory_huggins_ln_gamma_dn(&[1e-4_f64; 2], &[20_000.0; 2], 300.0, &[3.0, 7.0], &mut [0.0; 4]).unwrap();
/// ```
/// # See also
/// [`regular_ln_gamma_dn`] gives energetic derivatives alone.
///
/// # How it fits
///
/// Call it with the same inputs as [`regular_flory_huggins_ln_gamma`]. Without the size term use
/// [`regular_ln_gamma_dn`]. Background: the [activity
/// coefficient](https://en.wikipedia.org/wiki/Activity_coefficient) and its
/// [derivative](https://en.wikipedia.org/wiki/Derivative).
///
/// # References
///
/// Method: `docs/methods/regular.md#regular_flory_huggins_ln_gamma_dn`. Flory (1942), Thermodynamics of High Polymer Solutions, The Journal of Chemical Physics, DOI 10.1063/1.1723621: formula, read none, locator missing. Huggins (1942), Some Properties of Solutions of Long-chain Compounds., The Journal of Physical Chemistry, DOI 10.1021/j150415a018: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.
pub fn regular_flory_huggins_ln_gamma_dn<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    write_ln_gamma_dn(v, delta, t, x, out, true)
}
/// Differentiate the module formulas, using the same means as the activity logarithms.
fn write_ln_gamma_dn<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
    out: &mut [T],
    flory: bool,
) -> Result<(), Error> {
    let (t, s) = read_inputs(v, delta, t, x)?;
    let n = v.len();
    length("out", out.len(), n.saturating_mul(n), true)?;
    let (vbar, dbar, rt) = means(v, delta, t, x, s);
    let denom = value::<f64>(rt * vbar)?;
    for ((&vi, &di), row) in v.iter().zip(delta).zip(out.chunks_exact_mut(n)) {
        let vi = vi.to_f64();
        let ddi = di.to_f64() - dbar;
        for ((&vj, &dj), slot) in v.iter().zip(delta).zip(row) {
            let vj = vj.to_f64();
            let ddj = dj.to_f64() - dbar;
            let mut result = (((-2.0 * vi) * vj) * (ddi * ddj)) / denom;
            if flory {
                result += ((vi - vbar) * (vj - vbar)) / (vbar * vbar);
            }
            *slot = value(result)?;
        }
    }
    Ok(())
}
