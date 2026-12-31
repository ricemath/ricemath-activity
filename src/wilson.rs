//! The Wilson model: activity coefficients and the excess Gibbs energy of a liquid mixture.
//!
//! The specification is in `spec/wilson.yaml`. Design points G2, G4 and G5 of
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
/// Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You
/// need it when you want one activity number for each component.
///
/// # Usage
///
/// Use Wilson interactions for activity logarithms;
/// use UNIQUAC when molecular size and area terms are needed. `lambda` holds
/// dimensionless `ln Lambda`, not `Lambda`, for `n = lambda.count() >= 1`.
/// Use finite `t > 0` in K, not Celsius. `x` has `n` finite nonnegative mole
/// amounts with a finite positive sum, normalized internally. Zero amounts are
/// allowed and receive infinite-dilution values.
/// `work` needs at least [`WILSON_WORK`]` * n` f64 entries; `out` has length `n`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonpositive/nonfinite `t`, or `x` with the wrong
/// length, negative/nonfinite amounts or a nonpositive/nonfinite sum.
/// Also returned for short `work` or a wrong `out` length.
/// [`Error::NoValue`] for a nonfinite result (including exponential overflow) or one
/// outside the output type's range. `out` is unspecified on error.
///
/// # Examples
///
/// ```
/// use ricemath_activity::Interaction;
/// use ricemath_activity::wilson_ln_gamma;
/// let a = [0.0_f64, -0.3, 0.2, 0.0];
/// let b = [0.0, -150.0, -420.0, 0.0];
/// let lambda = Interaction::new(2, &a, &b, &[], &[]).unwrap();
/// let (mut work, mut out) = ([0.0; 2], [0.0; 2]);
/// wilson_ln_gamma(&lambda, 350.0, &[0.0, 1.0], &mut work, &mut out).unwrap();
/// assert_eq!(out[1], 0.0); // the pure component
/// ```
///
/// # See also
///
/// [`wilson_gibbs_excess`] returns the mixture excess energy.
/// [`crate::uniquac_ln_gamma`] includes molecular size and area terms.
///
/// # How it fits
///
/// Make `lambda` with [`Interaction::new`](crate::Interaction::new). Use [`wilson_gibbs_excess`]
/// for the energy of the whole mixture, or [`uniquac_ln_gamma`](crate::uniquac_ln_gamma) when the
/// size of the molecules matters. Pass the result to [`bubble_pressure`](crate::bubble_pressure) or
/// [`dew_pressure`](crate::dew_pressure) through a closure. Background: [activity
/// coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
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
/// Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model.
/// You need it for an energy check.
///
/// # Usage
///
/// Use Wilson interactions for dimensionless excess energy;
/// use UNIQUAC when molecular size and area terms are needed. `lambda` holds
/// dimensionless `ln Lambda`, not `Lambda`, for `n = lambda.count() >= 1`.
/// Use finite `t > 0` in K, not Celsius. `x` has `n` finite nonnegative mole
/// amounts with a finite positive sum, normalized internally. Zero amounts are
/// allowed; the result is `gE/(R t)`, not J/mol.
/// No scratch space is needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonpositive/nonfinite `t`, or `x` with the wrong
/// length, negative/nonfinite amounts or a nonpositive/nonfinite sum.
/// [`Error::NoValue`] for a nonfinite result (including exponential overflow) or one
/// outside the output type's range.
///
/// # Examples
///
/// ```
/// use ricemath_activity::Interaction;
/// use ricemath_activity::wilson_gibbs_excess;
/// let a = [0.0_f64, -0.3, 0.2, 0.0];
/// let b = [0.0, -150.0, -420.0, 0.0];
/// let lambda = Interaction::new(2, &a, &b, &[], &[]).unwrap();
/// let g = wilson_gibbs_excess(&lambda, 350.0, &[0.0, 1.0]).unwrap();
/// assert_eq!(g, 0.0); // pure-component excess energy
/// ```
///
/// # See also
///
/// [`wilson_ln_gamma`] returns individual activity logarithms.
/// [`crate::uniquac_ln_gamma`] includes molecular size and area terms.
///
/// # How it fits
///
/// Use the same inputs as [`wilson_ln_gamma`], but no work slice. Use
/// [`wilson_excess_enthalpy`](crate::derivatives_t::wilson_excess_enthalpy) when you need the heat
/// of mixing. Background: [activity
/// coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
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

#[rustfmt::skip]
#[path = "generated/wilson.rs"]
mod forms;
pub use forms::*;
