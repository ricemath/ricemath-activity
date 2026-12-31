//! Vapor-liquid equilibrium by the modified Raoult law (ideal vapor, liquid activity
//! coefficients from any model of this crate): bubble pressure and dew pressure.
//!
//! The specification is in `spec/vle.yaml` and the tests are in `tests/vle.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub const DEW_STEPS: u32 = 200;
//! pub fn bubble_pressure<T: Float, F: FnMut(&[T], &mut [T]) -> Result<(), Error>>(psat: &[T], x: &[T], ln_gamma: F, y: &mut [T]) -> Result<T, Error>
//! pub fn dew_pressure<T: Float, F: FnMut(&[T], &mut [T]) -> Result<(), Error>>(psat: &[T], y: &[T], ln_gamma: F, work: &mut [T], x: &mut [T]) -> Result<T, Error>
//! ```
//!
//! `psat` holds the saturation pressures of the pure components at the temperature of the
//! model (Pa, or any one pressure unit; the result is in the same unit). `ln_gamma(x, out)`
//! writes `ln gamma_i` of the liquid composition `x` into `out` (for example a closure that
//! calls `crate::wilson::wilson_ln_gamma` at a fixed temperature); its error is passed on.
//! `bubble_pressure` gives `p` from the liquid amounts `x` and writes the vapor fractions into
//! `y`; `dew_pressure` gives `p` from the vapor amounts `y` and writes the liquid fractions
//! into `x`.
//!
//! Input rules, checked first in this order (`n = psat.len()`): `psat`: at least 1 entry, each
//! with `crate::error::positive` (name `"psat"`); bubble: `x` with
//! `crate::error::composition` (name `"x"`), `y` exactly `n` (name `"y"`); dew: `y` with
//! `crate::error::composition` (name `"y"`), `work` at least `n` (name `"work"`), `x` exactly
//! `n` (name `"x"`). The pressure goes through `crate::error::value`.
//!
//! Method of `bubble_pressure`, in `f64` (`s = sum x`):
//!
//! ```text
//! ln_gamma(x, y)                                    (y holds ln gamma_i for a moment)
//! p = sum_i ((x_i / s) exp(y_i)) psat_i             (i = 0, 1, ...; exp = libm::exp)
//! y_i = (((x_i / s) exp(y_i)) psat_i) / p           (rounded to T; after p)
//! ```
//!
//! Method of `dew_pressure`, in `f64` (`s = sum y`, `yn_i = y_i / s`, `eps = T::EPSILON`;
//! `x_i` and `work_i` are stored in `T`):
//!
//! ```text
//! p = 1 / (sum_i yn_i / psat_i);   x_i = (yn_i p) / psat_i
//! repeat at most DEW_STEPS times:
//!     ln_gamma(x, work)                             (work holds ln gamma_i)
//!     p_new = 1 / (sum_i yn_i / (exp(work_i) psat_i))
//!     x_new_i = (yn_i p_new) / (exp(work_i) psat_i);   dx = max_i |x_new_i - x_i|
//!     x = x_new
//!     if |p_new - p| <= 16 eps p_new and dx <= 16 eps: return p_new
//!     p = p_new
//! Error::NotConverged { steps: DEW_STEPS }
//! ```
//!
//! The stop rule tests `x` as well as `p`: near the solution `p` changes with the square of
//! the error of `x`. Every sum starts at 0 and adds the terms in index order, each computed in
//! the order shown: the tolerance factors of the fixtures were measured for this order with a
//! float mirror (`tools/oracle/formulas.py`), also for `f32` (the stored `x` and `ln gamma` are
//! then `f32` values). Follow `src/wilson.rs` for the checks and the docs.

use crate::error::{Error, composition, length, positive, value};
use crate::float::Float;

/// Maximum successive-substitution steps for [`dew_pressure`].
pub const DEW_STEPS: u32 = 200;

/// Checks the saturation pressures before any composition or output checks.
fn pressures<T: Float>(psat: &[T]) -> Result<(), Error> {
    length("psat", psat.len(), 1, false)?;
    for &p in psat {
        positive("psat", p)?;
    }
    Ok(())
}

/// Bubble pressure `p = sum_i (x_i / sum(x)) gamma_i psat_i` and vapor fractions.
/// Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour
/// holds. You need it to design a still or to check a boiling point.
///
/// # Usage
///
/// Use a liquid composition to find bubble pressure and vapor fractions;
/// use [`dew_pressure`] when the vapor composition is known instead.
/// `psat` is nonempty, finite and positive, all in one pressure unit; the result
/// shares that unit. `x` has the same length: finite nonnegative mole amounts with
/// a finite positive sum, normalized internally. Zero amounts are allowed.
/// `ln_gamma` must write liquid activity logarithms, not gamma, at the same
/// temperature as `psat`. `y` has length `psat.len()`.
/// Use f64 if pressure exceeds the f32 range; f32 then returns [`Error::NoValue`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for `psat` (empty, nonfinite or nonpositive entries),
/// then `x` (wrong length, nonfinite or negative entries, or a nonpositive or
/// nonfinite sum), then `y` (wrong length). Closure errors are passed on.
/// [`Error::NoValue`] for a nonfinite pressure or fraction in the output type.
/// Callback limits: an `ln_gamma` of negative infinity is accepted (`exp(-inf)` adds zero to
/// the sum and that vapor fraction is 0); positive infinity or NaN gives [`Error::NoValue`].
/// Outputs are unspecified on error.
///
/// # Examples
///
/// ```
/// use ricemath_activity::bubble_pressure;
/// let mut y = [0.0_f64; 2];
/// let p = bubble_pressure(
///     &[20.0, 80.0], &[0.25, 0.75],
///     |_, lg| { lg.fill(0.0); Ok(()) }, &mut y).unwrap();
/// assert!((p - 65.0).abs() < 1e-12);
/// assert!((y[0] - 5.0 / 65.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`dew_pressure`] starts from the vapor composition.
/// [`crate::wilson_ln_gamma`] supplies liquid activity logarithms through a closure.
///
/// # How it fits
///
/// Get `ln_gamma` from [`wilson_ln_gamma`](crate::wilson_ln_gamma),
/// [`nrtl_ln_gamma`](crate::nrtl_ln_gamma), [`uniquac_ln_gamma`](crate::uniquac_ln_gamma) or
/// another model of this library, at a fixed temperature. The reverse problem is [`dew_pressure`].
/// The library holds no `psat` data, so you bring your own. Method: the modified [Raoult
/// law](https://en.wikipedia.org/wiki/Raoult%27s_law) for [vapour-liquid
/// equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
pub fn bubble_pressure<T: Float, F: FnMut(&[T], &mut [T]) -> Result<(), Error>>(
    psat: &[T],
    x: &[T],
    mut ln_gamma: F,
    y: &mut [T],
) -> Result<T, Error> {
    pressures(psat)?;
    let s = composition("x", x, psat.len())?;
    length("y", y.len(), psat.len(), true)?;
    ln_gamma(x, y)?;
    let mut p = 0.0;
    for ((&xi, &lg), &pi) in x.iter().zip(y.iter()).zip(psat) {
        p += ((xi.to_f64() / s) * libm::exp(lg.to_f64())) * pi.to_f64();
    }
    let result = value(p)?;
    for ((&xi, yi), &pi) in x.iter().zip(y.iter_mut()).zip(psat) {
        *yi = value((((xi.to_f64() / s) * libm::exp(yi.to_f64())) * pi.to_f64()) / p)?;
    }
    Ok(result)
}

/// Dew pressure from `1 / p = sum_i (y_i / sum(y)) / (gamma_i psat_i)`.
/// Tells you the pressure at which a vapour mixture starts to condense, and what the first drop
/// holds. You need it when you know the vapour and want the liquid.
///
/// # Usage
///
/// Use a vapor composition to find dew pressure and liquid fractions;
/// use [`bubble_pressure`] when the liquid composition is known instead.
/// `psat` is nonempty, finite and positive, all in one pressure unit; the result
/// shares that unit. `y` has the same length: finite nonnegative mole amounts with
/// a finite positive sum, normalized internally. Zero amounts are allowed.
/// `ln_gamma` must write liquid activity logarithms, not gamma, at the same
/// temperature as `psat`. `work` has at least `psat.len()` entries; `x` has exactly that length.
/// Use f64 if pressure exceeds the f32 range; f32 then returns [`Error::NoValue`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for `psat` (empty, nonfinite or nonpositive entries),
/// then `y` (wrong length, nonfinite or negative entries, or a nonpositive or
/// nonfinite sum), then `work` (too short), then `x` (wrong length).
/// Closure errors are passed on. [`Error::NoValue`] for nonfinite computed values
/// in their storage type; [`Error::NotConverged`] after [`DEW_STEPS`] iterations.
/// Callback limits: an `ln_gamma` of positive infinity is accepted (`exp(+inf)` removes that
/// component from the reciprocal sum and its liquid fraction is 0); negative infinity or NaN
/// gives [`Error::NoValue`].
/// Outputs are unspecified on error.
///
/// # Examples
///
/// ```
/// use ricemath_activity::dew_pressure;
/// let (mut work, mut x) = ([0.0_f64; 2], [0.0; 2]);
/// let p = dew_pressure(
///     &[20.0, 80.0], &[0.5, 0.5],
///     |_, lg| { lg.fill(0.0); Ok(()) }, &mut work, &mut x).unwrap();
/// assert!((p - 32.0).abs() < 1e-12);
/// assert!((x[0] - 0.8).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`bubble_pressure`] starts from the liquid composition.
/// [`crate::wilson_ln_gamma`] supplies liquid activity logarithms through a closure.
///
/// # How it fits
///
/// Pass the same `ln_gamma` closure as for [`bubble_pressure`], built from
/// [`wilson_ln_gamma`](crate::wilson_ln_gamma) or another model. Use [`bubble_pressure`] when you
/// know the liquid instead of the vapour. Method: the modified [Raoult
/// law](https://en.wikipedia.org/wiki/Raoult%27s_law) for [vapour-liquid
/// equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
pub fn dew_pressure<T: Float, F: FnMut(&[T], &mut [T]) -> Result<(), Error>>(
    psat: &[T],
    y: &[T],
    mut ln_gamma: F,
    work: &mut [T],
    x: &mut [T],
) -> Result<T, Error> {
    pressures(psat)?;
    let n = psat.len();
    let s = composition("y", y, n)?;
    length("work", work.len(), n, false)?;
    length("x", x.len(), n, true)?;
    let (work, _) = work.split_at_mut(n);
    let mut acc = 0.0;
    for (&yi, &pi) in y.iter().zip(psat) {
        acc += (yi.to_f64() / s) / pi.to_f64();
    }
    let mut p = value::<f64>(1.0 / acc)?;
    for ((xi, &yi), &pi) in x.iter_mut().zip(y).zip(psat) {
        *xi = value(((yi.to_f64() / s) * p) / pi.to_f64())?;
    }
    let tol = 16.0 * T::EPSILON.to_f64();
    for _ in 0..DEW_STEPS {
        ln_gamma(x, work)?;
        acc = 0.0;
        for ((&yi, &lg), &pi) in y.iter().zip(work.iter()).zip(psat) {
            acc += (yi.to_f64() / s) / (libm::exp(lg.to_f64()) * pi.to_f64());
        }
        let p_new = value::<f64>(1.0 / acc)?;
        let mut dx = 0.0_f64;
        for (((xi, &yi), &lg), &pi) in x.iter_mut().zip(y).zip(work.iter()).zip(psat) {
            let next = ((yi.to_f64() / s) * p_new) / (libm::exp(lg.to_f64()) * pi.to_f64());
            let stored = value(next)?;
            dx = dx.max(libm::fabs(next - xi.to_f64()));
            *xi = stored;
        }
        if libm::fabs(p_new - p) <= tol * p_new && dx <= tol {
            return value(p_new);
        }
        p = p_new;
    }
    Err(Error::NotConverged { steps: DEW_STEPS })
}

#[rustfmt::skip]
#[path = "generated/vle.rs"]
mod forms;
pub use forms::*;
