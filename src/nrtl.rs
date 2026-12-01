//! The NRTL model (non-random two-liquid): activity coefficients and the excess Gibbs energy.
//!
//! Status: implemented. Spec: `spec/nrtl.yaml`. Design points G2, G4, G5 and G7 of `PLAN.md`.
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
pub const NRTL_WORK: usize = 2;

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
///
/// `tau` holds `tau_ij = E_ij(t)`; `alpha` holds the row-major `n x n` non-randomness
/// factors `alpha_ij` (no unit, each at least 0); `t` is the temperature in K; `x` holds
/// the mole amounts (any scale; the function uses `x_i / sum(x)`). `work` is scratch
/// space of at least [`NRTL_WORK`] `* n` entries (`S_j` in `work[j]`, `C_j` in
/// `work[n + j]`); `out` (length `n`) receives `ln gamma_i`. A component with `x_i = 0`
/// gets its value at infinite dilution.
///
/// ```text
/// ln gamma_i = C_i / S_i + sum_j ((xn_j G_ij) / S_j) (tau_ij - C_j / S_j)
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `alpha` (length not `n * n`, or an entry not
/// finite or less than 0), `t` (not finite or not greater than 0), `x` (length not `n`,
/// an entry not finite or less than 0, or a sum that is not finite and greater than 0),
/// `work` (shorter than [`NRTL_WORK`] `* n`), `out` (length not `n`). [`Error::NoValue`]
/// when a result is not finite (for example when `exp` overflows); `out` is then not
/// specified.
///
/// # Examples
///
/// ```
/// use ricemath_activity::Interaction;
/// let a = [0.0_f64, -0.3, 0.2, 0.0];
/// let b = [0.0, -150.0, -420.0, 0.0];
/// let alpha = [0.0, 0.3, 0.3, 0.0];
/// let tau = Interaction::new(2, &a, &b, &[], &[]).unwrap();
/// let (mut work, mut out) = ([0.0; 4], [0.0; 2]); // work length NRTL_WORK * n
/// ricemath_activity::nrtl::nrtl_ln_gamma(&tau, &alpha, 350.0, &[0.0, 1.0], &mut work, &mut out)
///     .unwrap();
/// assert!((out[0] + 1.906_560).abs() < 1e-6); // ln gamma at infinite dilution
/// assert_eq!(out[1], 0.0); // the pure component
/// ```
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
///
/// The arguments are those of [`nrtl_ln_gamma`] except the work slice: `tau` and `alpha`
/// are the same tables, `t` is in K and `x` holds mole amounts. The result equals
/// `sum_i xn_i ln gamma_i`. No work slice is needed; each `S_i` and `C_i` is computed in
/// the same order as [`nrtl_ln_gamma`].
///
/// ```text
/// gE / (R t) = sum_i (xn_i C_i) / S_i
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] for `alpha`, then `t`, then `x`, as [`nrtl_ln_gamma`];
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_activity::Interaction;
/// let a = [0.0_f64, -0.3, 0.2, 0.0];
/// let b = [0.0, -150.0, -420.0, 0.0];
/// let alpha = [0.0, 0.3, 0.3, 0.0];
/// let tau = Interaction::new(2, &a, &b, &[], &[]).unwrap();
/// let g = ricemath_activity::nrtl::nrtl_gibbs_excess(&tau, &alpha, 350.0, &[0.5, 0.5]).unwrap();
/// assert!((g + 0.489_191).abs() < 1e-6);
/// ```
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
