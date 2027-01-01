//! The NRTL model (non-random two-liquid): activity coefficients and the excess Gibbs energy.
//!
//! The specification is in `spec/nrtl.yaml`. Design points G2, G4, G5 and G7 of `PLAN.md`.
//!
//! With `tau_ij = E_ij(t)` (the table of [`Interaction`]), `G_ij = exp(-(alpha_ij * tau_ij))`
//! and the mole fractions `xn_i = x_i / sum(x)`:
//!
//! ```text
//! S_j = sum_k xn_k G_kj;   C_j = sum_k (xn_k tau_kj) G_kj            (k = 0, 1, ...)
//! ln gamma_i = C_i / S_i + sum_j ((xn_j G_ij) / S_j) (tau_ij - C_j / S_j)
//! gE / (R t) = sum_i (xn_i C_i) / S_i
//! ```
//!
//! Every sum starts at 0 (the sum of `ln gamma_i` starts at `C_i / S_i`) and adds the terms in
//! index order; each term is computed in the order shown, in `f64`. `tau` and `G` are
//! recomputed where they are used. [`nrtl_ln_gamma`] stores `S_j` in `work[j]` and `C_j` in
//! `work[n + j]`. The tolerance factors of the fixtures were measured for this order with a
//! float mirror (`tools/oracle/formulas.py`). An `exp` above the largest `f64` gives a value
//! that is not finite, and the function returns [`Error::NoValue`].

use crate::error::{Error, composition, length, non_negative, positive, value};
use crate::float::Float;
use crate::interaction::Interaction;

/// `f64` entries of the work slice per component: `S_j` then `C_j` (`2 * n` in all).
///
/// [`nrtl_ln_gamma`] stores `S_j` at index `j` and `C_j` at index `n + j`. `S` and `C` have
/// no unit. The slice must hold at least [`NRTL_WORK`] `* n` entries.
/// Domain: an exact positive entry count; errors: not applicable.
/// Precision: exact integer, independent of the result precision.
/// Source: implementation scratch layout; read: direct; locator: src/nrtl.rs.
///
/// # Examples
/// ```
/// use ricemath_activity::{Interaction, NRTL_WORK, nrtl_ln_gamma};
/// let p = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
/// let mut work = [0.0; NRTL_WORK];
/// let mut out = [0.0];
/// nrtl_ln_gamma(&p, &[0.0], 300.0, &[1.0], &mut work, &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
pub const NRTL_WORK: usize = 2;

/// Scratch entries per component for [`nrtl_ln_gamma_dn`]: `S_j`, then `C_j`.
pub const NRTL_DN_WORK: usize = 2;

/// Row-major matrix `s * d(ln gamma_i)/dN_k` at `N = x`, fixed temperature.
/// Tells you how each NRTL activity logarithm changes when you add a little of one component. The
/// result is a matrix, row by row.
///
/// # Usage
/// Same inputs as [`nrtl_ln_gamma`]; `out` holds exactly `n*n` entries and
/// `work` at least `NRTL_DN_WORK*n`. Zero mole amounts are allowed.
/// Chain rule: `s d xn_j/dN_k = delta_jk-xn_j`, `ds_j = G_kj-S_j`,
/// `dc_j = tau_kj G_kj-C_j`, `dr_j = (dc_j-(C_j/S_j)ds_j)/S_j`.
/// Each entry starts at `dr_i`, then adds `dw_j(tau_ij-C_j/S_j)-w_j dr_j`
/// in index order, where `w_j = (xn_j G_ij)/S_j` and
/// `dw_j = ((delta_jk-xn_j)G_ij-w_j ds_j)/S_j`. Arithmetic is in `f64`.
///
/// # Errors
/// [`Error::InvalidInput`] checks `alpha`, `t`, `x` as in [`nrtl_ln_gamma`],
/// then `work` (too short), then `out` (length not `n*n`). [`Error::NoValue`]
/// means a nonfinite intermediate or result, including rounding to `f32`.
/// On this error, `out` is unspecified.
///
/// # Examples
/// ```
/// use ricemath_activity::{Interaction, nrtl::nrtl_ln_gamma_dn};
/// let tau = Interaction::new(1, &[0.0_f64], &[], &[], &[]).unwrap();
/// let mut out = [1.0];
/// nrtl_ln_gamma_dn(&tau, &[0.0], 300.0, &[1.0], &mut [0.0; 2], &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
/// [`nrtl_ln_gamma`] gives activities; [`nrtl_gibbs_excess`] gives excess energy.
///
/// # How it fits
///
/// Call it with the same inputs as [`nrtl_ln_gamma`]. The Wilson model has
/// [`wilson_ln_gamma_dn`](crate::derivatives_n::wilson_ln_gamma_dn). Background: the [activity
/// coefficient](https://en.wikipedia.org/wiki/Activity_coefficient) and its
/// [derivative](https://en.wikipedia.org/wiki/Derivative).
///
/// # References
///
/// Method: `docs/methods/nrtl.md#nrtl_ln_gamma_dn`. Renon and Prausnitz (1968), Local compositions in thermodynamic excess functions for liquid mixtures, DOI 10.1002/aic.690140124: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn nrtl_ln_gamma_dn<T: Float>(
    tau: &Interaction<'_, T>,
    alpha: &[T],
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let n = tau.count();
    let (t, s) = checked(tau, alpha, t, x)?;
    length("work", work.len(), NRTL_DN_WORK * n, false)?;
    length("out", out.len(), n * n, true)?;
    let ln_t = libm::log(t);
    store_sums(tau, alpha, t, ln_t, x, s, work);
    for (index, slot) in out.iter_mut().enumerate() {
        let (i, k) = (index / n, index % n);
        let derivative = |j| {
            let (e, g) = tau_g(tau, alpha, k, j, t, ln_t);
            let den = stored(work, j);
            let num = stored(work, n + j);
            let ds = g - den;
            (ds, ((e * g - num) - (num / den) * ds) / den)
        };
        let mut acc = derivative(i).1;
        for (j, &xj) in x.iter().enumerate() {
            let xn = xj.to_f64() / s;
            let (e, g) = tau_g(tau, alpha, i, j, t, ln_t);
            let den = stored(work, j);
            let weight = (xn * g) / den;
            let (ds, dr) = derivative(j);
            let delta = f64::from(j == k);
            let dw = ((delta - xn) * g - weight * ds) / den;
            acc += dw * (e - stored(work, n + j) / den) - weight * dr;
        }
        *slot = value(acc)?;
    }
    Ok(())
}

/// Checks `alpha` (length `n * n`, then each entry finite and at least 0).
fn check_alpha<T: Float>(alpha: &[T], n: usize) -> Result<(), Error> {
    length("alpha", alpha.len(), n * n, true)?;
    for &v in alpha {
        non_negative("alpha", v)?;
    }
    Ok(())
}

/// The shared checks, in module-doc order: `alpha`, then `t`, then `x`. Returns `(t, s)`.
fn checked<T: Float>(
    tau: &Interaction<'_, T>,
    alpha: &[T],
    t: T,
    x: &[T],
) -> Result<(f64, f64), Error> {
    let n = tau.count();
    check_alpha(alpha, n)?;
    let t = positive("t", t)?;
    let s = composition("x", x, n)?;
    Ok((t, s))
}

/// `tau_ij` and `G_ij = exp(-(alpha_ij * tau_ij))`, recomputed at each use.
fn tau_g<T: Float>(
    tau: &Interaction<'_, T>,
    alpha: &[T],
    i: usize,
    j: usize,
    t: f64,
    ln_t: f64,
) -> (f64, f64) {
    let n = tau.count();
    let e = tau.eval(i, j, t, ln_t);
    let a = alpha.get(i * n + j).map_or(0.0, |v| v.to_f64());
    (e, libm::exp(-(a * e)))
}

/// One column `(S_j, C_j)`: both sums start at 0 and add `k = 0, 1, ...`.
fn column<T: Float>(
    tau: &Interaction<'_, T>,
    alpha: &[T],
    t: f64,
    ln_t: f64,
    x: &[T],
    s: f64,
    j: usize,
) -> (f64, f64) {
    let mut weight_sum = 0.0;
    let mut tau_sum = 0.0;
    for (k, &xk) in x.iter().enumerate() {
        let xn = xk.to_f64() / s;
        let (e, g) = tau_g(tau, alpha, k, j, t, ln_t);
        weight_sum += xn * g;
        tau_sum += (xn * e) * g;
    }
    (weight_sum, tau_sum)
}

/// Writes `S_j` into `work[j]` and `C_j` into `work[n + j]`.
fn store_sums<T: Float>(
    tau: &Interaction<'_, T>,
    alpha: &[T],
    t: f64,
    ln_t: f64,
    x: &[T],
    s: f64,
    work: &mut [f64],
) {
    let n = x.len();
    for (j, _) in x.iter().enumerate() {
        let (weight_sum, tau_sum) = column(tau, alpha, t, ln_t, x, s, j);
        if let Some(slot) = work.get_mut(j) {
            *slot = weight_sum;
        }
        if let Some(slot) = work.get_mut(n + j) {
            *slot = tau_sum;
        }
    }
}

/// The entry `work[index]`, or 0 when the index is past the slice.
fn stored(work: &[f64], index: usize) -> f64 {
    work.get(index).copied().unwrap_or(0.0)
}

/// The natural logarithms of the activity coefficients of the NRTL model (no unit).
/// Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You
/// need it when you have NRTL numbers for your liquids.
///
/// # Usage
///
/// Use for NRTL component activity logarithms; [`nrtl_gibbs_excess`] gives mixture energy.
/// `n = tau.count()`; `tau` holds dimensionless interactions, and `alpha` has `n * n`
/// finite, nonnegative, dimensionless entries in row-major order. `t` is finite and positive in K.
/// `x` has `n` finite, nonnegative mole amounts with a finite, positive sum; it is normalized.
/// `work` needs at least `NRTL_WORK * n` f64 entries; `out` needs exactly `n` entries.
/// Zero mole amounts give infinite-dilution limits; zero `alpha` does not imply an ideal mixture.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in order: `alpha` (not `n * n` finite,
/// nonnegative entries), `t` (nonfinite or not positive), `x` (not `n` finite,
/// nonnegative amounts, or a sum that is nonfinite or not positive), `work`
/// (shorter than `NRTL_WORK * n`), then `out` (length not `n`).
/// [`Error::NoValue`] if the result is nonfinite, including exponential overflow
/// or overflow when rounding to `f32`. On this error, `out` is unspecified.
///
/// # Examples
///
/// ```
/// use ricemath_activity::{Interaction, nrtl_ln_gamma, NRTL_WORK};
/// fn main() -> Result<(), ricemath_activity::Error> {
///     let a = [0.0_f64, 1.0, 1.0, 0.0];
///     let tau = Interaction::new(2, &a, &[], &[], &[])?;
///     let (mut work, mut out) = ([0.0; NRTL_WORK * 2], [0.0; 2]);
///     nrtl_ln_gamma(&tau, &[0.0; 4], 300.0, &[0.5, 0.5], &mut work, &mut out)?;
///     assert_eq!(out, [0.5, 0.5]);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`nrtl_gibbs_excess`] returns mixture energy without scratch space;
/// [`crate::wilson_ln_gamma`] uses the Wilson model;
/// [`Interaction::new`] checks the temperature coefficients.
///
/// # How it fits
///
/// Make `tau` with [`Interaction::new`](crate::Interaction::new). Use [`nrtl_gibbs_excess`] for the
/// whole mixture. Compare [`wilson_ln_gamma`](crate::wilson_ln_gamma) (no `alpha`) and
/// [`uniquac_ln_gamma`](crate::uniquac_ln_gamma) (size and shape of molecules). Method: the [NRTL
/// model](https://en.wikipedia.org/wiki/Non-random_two-liquid_model).
///
/// # References
///
/// Method: `docs/methods/nrtl.md#nrtl_ln_gamma`. Renon and Prausnitz (1968), Local compositions in thermodynamic excess functions for liquid mixtures, DOI 10.1002/aic.690140124: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.
pub fn nrtl_ln_gamma<T: Float>(
    tau: &Interaction<'_, T>,
    alpha: &[T],
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let n = tau.count();
    let (t, s) = checked(tau, alpha, t, x)?;
    length("work", work.len(), NRTL_WORK * n, false)?;
    length("out", out.len(), n, true)?;
    let ln_t = libm::log(t);
    store_sums(tau, alpha, t, ln_t, x, s, work);
    for (i, slot) in out.iter_mut().enumerate() {
        let mut acc = stored(work, n + i) / stored(work, i);
        for (j, &xj) in x.iter().enumerate() {
            let xn = xj.to_f64() / s;
            let (e, g) = tau_g(tau, alpha, i, j, t, ln_t);
            let den = stored(work, j);
            acc += ((xn * g) / den) * (e - stored(work, n + j) / den);
        }
        *slot = value(acc)?;
    }
    Ok(())
}

/// The excess Gibbs energy of the NRTL model, as `gE / (R t)` (no unit).
/// Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model.
/// You need it for an energy check.
///
/// # Usage
///
/// Use for NRTL mixture excess Gibbs energy; [`nrtl_ln_gamma`] gives component logarithms.
/// `n = tau.count()`; `tau` holds dimensionless interactions, and `alpha` has `n * n`
/// finite, nonnegative, dimensionless entries in row-major order. `t` is finite and positive in K.
/// `x` has `n` finite, nonnegative mole amounts with a finite, positive sum; it is normalized.
/// No work slice is needed; the result is dimensionless `gE / (R t)`, not J/mol.
/// Zero mole amounts give infinite-dilution limits; zero `alpha` does not imply an ideal mixture.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in order: `alpha` (not `n * n` finite,
/// nonnegative entries), `t` (nonfinite or not positive), `x` (not `n` finite,
/// nonnegative amounts, or a sum that is nonfinite or not positive).
/// [`Error::NoValue`] if the result is nonfinite, including exponential overflow
/// or overflow when rounding to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_activity::{Interaction, nrtl_gibbs_excess};
/// fn main() -> Result<(), ricemath_activity::Error> {
///     let a = [0.0_f64, 1.0, 1.0, 0.0];
///     let tau = Interaction::new(2, &a, &[], &[], &[])?;
///     let g = nrtl_gibbs_excess(&tau, &[0.0; 4], 300.0, &[0.5, 0.5])?;
///     assert_eq!(g, 0.5);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`nrtl_ln_gamma`] returns individual activity logarithms;
/// [`crate::wilson_gibbs_excess`] uses the Wilson model;
/// [`Interaction::new`] checks the temperature coefficients.
///
/// # How it fits
///
/// Use the same inputs as [`nrtl_ln_gamma`], but no work slice. Use
/// [`nrtl_excess_enthalpy`](crate::derivatives_t::nrtl_excess_enthalpy) for the heat of mixing.
/// Method: the [NRTL model](https://en.wikipedia.org/wiki/Non-random_two-liquid_model).
///
/// # References
///
/// Method: `docs/methods/nrtl.md#nrtl_gibbs_excess`. Renon and Prausnitz (1968), Local compositions in thermodynamic excess functions for liquid mixtures, DOI 10.1002/aic.690140124: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.
pub fn nrtl_gibbs_excess<T: Float>(
    tau: &Interaction<'_, T>,
    alpha: &[T],
    t: T,
    x: &[T],
) -> Result<T, Error> {
    let (t, s) = checked(tau, alpha, t, x)?;
    let ln_t = libm::log(t);
    let mut acc = 0.0;
    for (i, &xi) in x.iter().enumerate() {
        let (weight_sum, tau_sum) = column(tau, alpha, t, ln_t, x, s, i);
        let xn = xi.to_f64() / s;
        acc += (xn * tau_sum) / weight_sum;
    }
    value(acc)
}

#[rustfmt::skip]
#[path = "generated/nrtl.rs"]
mod forms;
pub use forms::*;
