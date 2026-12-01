//! The Wilson model: activity coefficients and the excess Gibbs energy of a liquid mixture.
//!
//! Status: implemented (seed). Spec: `spec/wilson.yaml`. Design points G2, G4 and G5 of
//! `PLAN.md`. The model of every other function module: the checks, the operation order
//! and the docs.
//!
//! With `Lambda_ij = exp(E_ij(t))` (the table of [`Interaction`], `Lambda_ii = 1`) and the
//! mole fractions `xn_i = x_i / sum(x)`:
//!
//! ```text
//! S_i = sum_j xn_j Lambda_ij                                   (j = 0, 1, ...)
//! ln gamma_i = (1 - ln S_i) - sum_k (xn_k Lambda_ki) / S_k      (k = 0, 1, ...)
//! gE / (R t) = -(sum_i xn_i ln S_i)
//! ```
//!
//! Every sum starts at 0 and adds the terms in index order; each term is computed in the
//! order shown, in `f64`. The tolerance factors of the fixtures were measured for this order
//! with a float mirror (`tools/oracle/formulas.py`). An `exp` above the largest `f64` gives a
//! value that is not finite, and the function returns [`Error::NoValue`].

use crate::error::{Error, composition, length, positive, value};
use crate::float::Float;
use crate::interaction::Interaction;

/// The `f64` entries of the work slice that [`wilson_ln_gamma`] needs per component.
pub const WILSON_WORK: usize = 1;

/// Writes `S_i` of the module doc into `work[0..n]`.
fn sums<T: Float>(lambda: &Interaction<'_, T>, t: f64, x: &[T], s: f64, work: &mut [f64]) {
    let ln_t = libm::log(t);
    for (i, w) in work.iter_mut().enumerate().take(x.len()) {
        let mut acc = 0.0;
        for (j, &xj) in x.iter().enumerate() {
            acc += (xj.to_f64() / s) * libm::exp(lambda.eval(i, j, t, ln_t));
        }
        *w = acc;
    }
}

/// The natural logarithms of the activity coefficients of the Wilson model.
///
/// `lambda` holds `ln Lambda_ij = E_ij(t)`; `t` is the temperature in K; `x` holds the mole
/// amounts (any scale; the function uses `x_i / sum(x)`); `work` is scratch space of at
/// least [`WILSON_WORK`]` * n` entries; `out` (length `n`) receives `ln gamma_i`. A component
/// with `x_i = 0` gets its value at infinite dilution.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `t` (not finite or not greater than 0), `x` (length
/// not `n`, an entry not finite or less than 0, or a sum that is not finite and greater than
/// 0), `work` (too short), `out` (length not `n`). [`Error::NoValue`] when a result is not
/// finite (for example when `exp(E_ij)` overflows); `out` is then not specified.
///
/// # Examples
///
/// ```
/// use ricemath_activity::Interaction;
/// use ricemath_activity::wilson::wilson_ln_gamma;
/// let a = [0.0_f64, -0.3, 0.2, 0.0];
/// let b = [0.0, -150.0, -420.0, 0.0];
/// let lambda = Interaction::new(2, &a, &b, &[], &[]).unwrap();
/// let (mut work, mut out) = ([0.0; 2], [0.0; 2]);
/// wilson_ln_gamma(&lambda, 350.0, &[0.0, 1.0], &mut work, &mut out).unwrap();
/// assert!((out[0] - 1.360_692).abs() < 1e-6); // ln gamma at infinite dilution
/// assert_eq!(out[1], 0.0); // the pure component
/// ```
pub fn wilson_ln_gamma<T: Float>(
    lambda: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let n = lambda.count();
    let t = positive("t", t)?;
    let s = composition("x", x, n)?;
    length("work", work.len(), WILSON_WORK * n, false)?;
    length("out", out.len(), n, true)?;
    sums(lambda, t, x, s, work);
    let ln_t = libm::log(t);
    for (i, (o, &si)) in out.iter_mut().zip(work.iter()).enumerate() {
        let mut acc = 0.0;
        for (k, (&xk, &sk)) in x.iter().zip(work.iter()).enumerate() {
            acc += ((xk.to_f64() / s) * libm::exp(lambda.eval(k, i, t, ln_t))) / sk;
        }
        *o = value((1.0 - libm::log(si)) - acc)?;
    }
    Ok(())
}

/// The excess Gibbs energy of the Wilson model, as `gE / (R t)` (no unit).
///
/// The arguments are those of [`wilson_ln_gamma`]; no work slice is needed. The result
/// equals `sum_i x_i ln gamma_i` (mole fractions).
///
/// # Errors
///
/// [`Error::InvalidInput`] for `t`, then `x`, as [`wilson_ln_gamma`]; [`Error::NoValue`] when
/// the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_activity::Interaction;
/// use ricemath_activity::wilson::wilson_gibbs_excess;
/// let a = [0.0_f64, -0.3, 0.2, 0.0];
/// let b = [0.0, -150.0, -420.0, 0.0];
/// let lambda = Interaction::new(2, &a, &b, &[], &[]).unwrap();
/// let g = wilson_gibbs_excess(&lambda, 350.0, &[0.5, 0.5]).unwrap();
/// assert!(g > 0.0 && g < 0.5);
/// ```
pub fn wilson_gibbs_excess<T: Float>(
    lambda: &Interaction<'_, T>,
    t: T,
    x: &[T],
) -> Result<T, Error> {
    let n = lambda.count();
    let t = positive("t", t)?;
    let s = composition("x", x, n)?;
    let ln_t = libm::log(t);
    let mut acc = 0.0;
    for (i, &xi) in x.iter().enumerate() {
        let mut si = 0.0;
        for (j, &xj) in x.iter().enumerate() {
            si += (xj.to_f64() / s) * libm::exp(lambda.eval(i, j, t, ln_t));
        }
        acc += (xi.to_f64() / s) * libm::log(si);
    }
    value(-acc)
}
