//! The regular solution model (Scatchard-Hildebrand), alone and with the Flory-Huggins
//! combinatorial term: activity coefficients and the excess Gibbs energy.
//!
//! Status: implemented. Spec: `spec/regular.yaml`. Design points G2, G4 and G7 of `PLAN.md`.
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
///
/// `v` holds the liquid molar volumes in m^3/mol, `delta` the solubility parameters in
/// Pa^(1/2), `t` the temperature in K and `x` the mole amounts (any scale; the function uses
/// `x_i / sum(x)`). `out` (length `n = v.len()`) receives `ln gamma_i`. No work slice is
/// needed. With `dd_i = delta_i - dbar`, `dbar` the volume-fraction mean of `delta` and
/// `rt = R t`,
///
/// ```text
/// ln gamma_i = (v_i (dd_i dd_i)) / rt
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `v` (empty, or an entry that is not finite and
/// greater than 0), `delta` (length not `n`, or an entry that is not finite and at least 0),
/// `t` (not finite or not greater than 0), `x` (length not `n`, an entry not finite or less
/// than 0, or a sum that is not finite and greater than 0), `out` (length not `n`).
/// [`Error::NoValue`] when a result is not finite; `out` is then not specified.
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 2];
/// ricemath_activity::regular::regular_ln_gamma(
///     &[1.0e-4, 2.0e-4],
///     &[20_000.0, 15_000.0],
///     300.0,
///     &[0.4, 0.6],
///     &mut out,
/// )
/// .unwrap();
/// assert!((out[0] - 0.563_776_664_263).abs() < 1.0e-12);
/// assert!((out[1] - 0.125_283_703_170).abs() < 1.0e-12);
/// ```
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
///
/// The arguments are those of [`regular_ln_gamma`]. No work slice is needed. The result
/// equals `sum_i xn_i ln gamma_i`. With `dd_i = delta_i - dbar` and `rt = R t`,
///
/// ```text
/// gE / (R t) = (sum_i (xn_i v_i)(dd_i dd_i)) / rt
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] for `v`, then `delta`, then `t`, then `x`, as
/// [`regular_ln_gamma`] (this function has no `out`). [`Error::NoValue`] when the result is
/// not finite.
///
/// # Examples
///
/// ```
/// let g = ricemath_activity::regular::regular_gibbs_excess(
///     &[1.0e-4_f64, 2.0e-4],
///     &[20_000.0, 15_000.0],
///     300.0,
///     &[0.4, 0.6],
/// )
/// .unwrap();
/// assert!((g - 0.300_680_887_607).abs() < 1.0e-12);
/// ```
pub fn regular_gibbs_excess<T: Float>(v: &[T], delta: &[T], t: T, x: &[T]) -> Result<T, Error> {
    gibbs_excess(v, delta, t, x, false)
}

/// [`regular_ln_gamma`] plus the Flory-Huggins combinatorial term.
///
/// Units and the slice lengths are those of [`regular_ln_gamma`]. No work slice is needed.
/// With `dd_i = delta_i - dbar`, `vbar` the mole-fraction mean of `v` and `rt = R t`,
///
/// ```text
/// ln gamma_i = (v_i (dd_i dd_i)) / rt + ((ln(v_i / vbar) + 1) - v_i / vbar)
/// ```
///
/// # Errors
///
/// The same as [`regular_ln_gamma`], in the same order.
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 2];
/// ricemath_activity::regular::regular_flory_huggins_ln_gamma(
///     &[1.0e-4, 2.0e-4],
///     &[20_000.0, 15_000.0],
///     300.0,
///     &[0.4, 0.6],
///     &mut out,
/// )
/// .unwrap();
/// assert!((out[0] - 0.468_773_035_017).abs() < 1.0e-12);
/// assert!((out[1] - 0.098_427_254_484).abs() < 1.0e-12);
/// ```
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
///
/// Units are those of [`regular_gibbs_excess`]. No work slice is needed. With `dd_i` and
/// `vbar` as in [`regular_flory_huggins_ln_gamma`],
///
/// ```text
/// gE / (R t) = (sum_i (xn_i v_i)(dd_i dd_i)) / rt + sum_i xn_i ln(v_i / vbar)
/// ```
///
/// # Errors
///
/// The same as [`regular_gibbs_excess`], in the same order.
///
/// # Examples
///
/// ```
/// let g = ricemath_activity::regular::regular_flory_huggins_gibbs_excess(
///     &[1.0e-4_f64, 2.0e-4],
///     &[20_000.0, 15_000.0],
///     300.0,
///     &[0.4, 0.6],
/// )
/// .unwrap();
/// assert!((g - 0.246_565_566_697).abs() < 1.0e-12);
/// ```
pub fn regular_flory_huggins_gibbs_excess<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
) -> Result<T, Error> {
    gibbs_excess(v, delta, t, x, true)
}
