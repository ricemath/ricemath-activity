//! Two-parameter models of a binary liquid mixture: Margules (two-parameter form) and van
//! Laar. Activity coefficients and the excess Gibbs energy.
//!
//! Status: implemented. Row `BINARY-MARGULES-VAN-LAAR`; tests: `tests/binary.rs`;
//! spec: `spec/binary.yaml`.
//!
//! Public signatures (the spec file holds the citations and the validation routes):
//!
//! ```text
//! pub fn margules_ln_gamma<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error>
//! pub fn margules_gibbs_excess<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error>
//! pub fn van_laar_ln_gamma<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error>
//! pub fn van_laar_gibbs_excess<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error>
//! pub fn margules_ln_gamma_dx<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error>
//! pub fn van_laar_ln_gamma_dx<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error>
//! pub fn margules_stability<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error>
//! pub fn van_laar_stability<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error>
//! ```
//!
//! `a12 = ln gamma_1` at infinite dilution of component 1 and `a21 = ln gamma_2` at infinite
//! dilution of component 2 (no unit); `x1` is the mole fraction of component 1 and
//! `x2 = 1 - x1`. The `ln_gamma` functions give `[ln gamma_1, ln gamma_2]`; the `gibbs_excess`
//! functions give `gE / (R t)`.
//!
//! Input rules, checked first in this order: `a12` and `a21` with `crate::error::finite`; only
//! van Laar: `a12` and `a21` both 0, or both not 0 with the same sign, else
//! `Error::InvalidInput` with the name `"a21"`; `x1`: finite and `0 <= x1 <= 1` (name `"x1"`).
//! Each result goes through `crate::error::value`.
//!
//! Method, in `f64`, with `x2 = 1 - x1`:
//!
//! ```text
//! Margules:  ln gamma_1 = (x2 x2) (a12 + (2 (a21 - a12)) x1)
//!            ln gamma_2 = (x1 x1) (a21 + (2 (a12 - a21)) x2)
//!            gE / (R t) = (x1 x2) (a21 x1 + a12 x2)
//! van Laar:  when a12 = a21 = 0 every result is 0; else d = a12 x1 + a21 x2,
//!            u = (a21 x2) / d, w = (a12 x1) / d
//!            ln gamma_1 = a12 (u u);   ln gamma_2 = a21 (w w)
//!            gE / (R t) = ((a12 a21) (x1 x2)) / d
//! ```
//!
//! Composition derivatives (row `ACTIVITY-BINARY-DX-AND-STABILITY`, tests `tests/binary_dx.rs`,
//! spec `spec/binary_dx.yaml`) follow `x2 = 1 - x1`, with the same input checks:
//! ```text
//! Margules: p = 2 (a21 - a12), q = 2 (a12 - a21)
//!           d1 = (-2 x2) (a12 + p x1) + (x2 x2) p
//!           d2 = (2 x1) (a21 + q x2) - (x1 x1) q
//! van Laar: both parameters zero gives d1 = d2 = 0; otherwise use d, u, w above,
//!           dd = a12 - a21; du = (-a21 - u dd) / d; dw = (a12 - w dd) / d
//!           d1 = (2 a12) (u du); d2 = (2 a21) (w dw)
//! Stability: D = 1 + x1 d1; D < 0 is inside the spinodal.
//! ```
//! Derivatives and stability are computed in f64 in this order; convert only final outputs.
//!
//! Compute each term in the order shown: the tolerance factors of the fixtures were measured
//! for this order with a float mirror (`tools/oracle/formulas.py`). Follow `src/wilson.rs` for
//! the checks and the docs.

use crate::error::{Error, finite, value};
use crate::float::Float;

fn inputs<T: Float>(a12: T, a21: T, x1: T, van_laar: bool) -> Result<(f64, f64, f64), Error> {
    let a12 = finite("a12", a12)?;
    let a21 = finite("a21", a21)?;
    if van_laar
        && !((a12 == 0.0 && a21 == 0.0) || (a12 > 0.0 && a21 > 0.0) || (a12 < 0.0 && a21 < 0.0))
    {
        return Err(Error::InvalidInput {
            name: "a21",
            reason: "parameters must both be zero or nonzero with the same sign",
        });
    }
    let x1 = finite("x1", x1)?;
    if !(0.0..=1.0).contains(&x1) {
        return Err(Error::InvalidInput {
            name: "x1",
            reason: "must be between 0 and 1 inclusive",
        });
    }
    Ok((a12, a21, x1))
}

/// The dimensionless Margules activity logarithms `[ln gamma_1, ln gamma_2]`.
///
/// # Usage
///
/// Use for component activity logarithms in a binary mixture;
/// use [`margules_gibbs_excess`] for mixture energy.
/// `a12` and `a21` are finite, dimensionless infinite-dilution logarithms.
/// `x1` is a finite mole fraction in `[0, 1]`, not an unnormalized mole amount.
/// Margules accepts either sign for each parameter independently.
/// Pure endpoints are valid. No temperature or work slice is needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `a12` or `a21`, or `x1` that is
/// nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] if the computed result is nonfinite, including after rounding to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_activity::margules_ln_gamma;
/// let result = margules_ln_gamma(1.0_f64, 1.0, 0.5).unwrap();
/// assert_eq!(result, [0.25, 0.25]);
/// ```
///
/// # See also
///
/// [`margules_gibbs_excess`] gives mixture energy;
/// [`van_laar_ln_gamma`] uses the van Laar model.
pub fn margules_ln_gamma<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error> {
    let (a12, a21, x1) = inputs(a12, a21, x1, false)?;
    let x2 = 1.0 - x1;
    Ok([
        value((x2 * x2) * (a12 + (2.0 * (a21 - a12)) * x1))?,
        value((x1 * x1) * (a21 + (2.0 * (a12 - a21)) * x2))?,
    ])
}

/// The dimensionless Margules excess Gibbs energy `gE / (R t)`.
///
/// # Usage
///
/// Use for dimensionless mixture excess Gibbs energy in a binary mixture;
/// use [`margules_ln_gamma`] for individual activity logarithms.
/// `a12` and `a21` are finite, dimensionless infinite-dilution logarithms.
/// `x1` is a finite mole fraction in `[0, 1]`, not an unnormalized mole amount.
/// Margules accepts either sign for each parameter independently.
/// Pure endpoints are valid. No temperature or work slice is needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `a12` or `a21`, or `x1` that is
/// nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] if the computed result is nonfinite, including after rounding to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_activity::margules_gibbs_excess;
/// let result = margules_gibbs_excess(1.0_f64, 1.0, 0.5).unwrap();
/// assert_eq!(result, 0.25);
/// ```
///
/// # See also
///
/// [`margules_ln_gamma`] gives component activity logarithms;
/// [`van_laar_gibbs_excess`] uses the van Laar model.
pub fn margules_gibbs_excess<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error> {
    let (a12, a21, x1) = inputs(a12, a21, x1, false)?;
    let x2 = 1.0 - x1;
    value((x1 * x2) * (a21 * x1 + a12 * x2))
}

/// The dimensionless van Laar activity logarithms `[ln gamma_1, ln gamma_2]`.
///
/// # Usage
///
/// Use for component activity logarithms in a binary mixture;
/// use [`van_laar_gibbs_excess`] for mixture energy.
/// `a12` and `a21` are finite, dimensionless infinite-dilution logarithms.
/// `x1` is a finite mole fraction in `[0, 1]`, not an unnormalized mole amount.
/// For van Laar, both parameters must be zero or nonzero with the same sign.
/// Pure endpoints are valid. No temperature or work slice is needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `a12` or `a21`, or `x1` that is
/// nonfinite or outside `[0, 1]`. The parameter sign rule also gives
/// [`Error::InvalidInput`] named `a21`.
/// [`Error::NoValue`] if the computed result is nonfinite, including after rounding to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_activity::van_laar_ln_gamma;
/// let result = van_laar_ln_gamma(1.0_f64, 1.0, 0.5).unwrap();
/// assert_eq!(result, [0.25, 0.25]);
/// ```
///
/// # See also
///
/// [`van_laar_gibbs_excess`] gives mixture energy;
/// [`margules_ln_gamma`] uses the Margules model.
pub fn van_laar_ln_gamma<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error> {
    let (a12, a21, x1) = inputs(a12, a21, x1, true)?;
    if a12 == 0.0 && a21 == 0.0 {
        return Ok([value(0.0)?, value(0.0)?]);
    }
    let x2 = 1.0 - x1;
    let d = a12 * x1 + a21 * x2;
    let u = (a21 * x2) / d;
    let w = (a12 * x1) / d;
    Ok([value(a12 * (u * u))?, value(a21 * (w * w))?])
}

/// The dimensionless van Laar excess Gibbs energy `gE / (R t)`.
///
/// # Usage
///
/// Use for dimensionless mixture excess Gibbs energy in a binary mixture;
/// use [`van_laar_ln_gamma`] for individual activity logarithms.
/// `a12` and `a21` are finite, dimensionless infinite-dilution logarithms.
/// `x1` is a finite mole fraction in `[0, 1]`, not an unnormalized mole amount.
/// For van Laar, both parameters must be zero or nonzero with the same sign.
/// Pure endpoints are valid. No temperature or work slice is needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `a12` or `a21`, or `x1` that is
/// nonfinite or outside `[0, 1]`. The parameter sign rule also gives
/// [`Error::InvalidInput`] named `a21`.
/// [`Error::NoValue`] if the computed result is nonfinite, including after rounding to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_activity::van_laar_gibbs_excess;
/// let result = van_laar_gibbs_excess(1.0_f64, 1.0, 0.5).unwrap();
/// assert_eq!(result, 0.25);
/// ```
///
/// # See also
///
/// [`van_laar_ln_gamma`] gives component activity logarithms;
/// [`margules_gibbs_excess`] uses the Margules model.
pub fn van_laar_gibbs_excess<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error> {
    let (a12, a21, x1) = inputs(a12, a21, x1, true)?;
    if a12 == 0.0 && a21 == 0.0 {
        return value(0.0);
    }
    let x2 = 1.0 - x1;
    let d = a12 * x1 + a21 * x2;
    value(((a12 * a21) * (x1 * x2)) / d)
}

/// The Margules derivatives `[d ln gamma_1/dx1, d ln gamma_2/dx1]`.
///
/// # Usage
///
/// Differentiate along `x2 = 1 - x1`. Parameters are finite dimensionless
/// infinite-dilution logarithms; `x1` is finite in `[0, 1]`, including endpoints.
/// Each parameter may have either sign independently.
///
/// # Errors
///
/// [`Error::InvalidInput`] for parameters or composition outside the module input rules.
/// [`Error::NoValue`] for nonfinite results, including after conversion to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_activity::binary::margules_ln_gamma_dx;
/// assert_eq!(margules_ln_gamma_dx(1.0_f64, 1.0, 0.5).unwrap(), [-1.0, 1.0]);
/// ```
///
/// # See also
///
/// [`margules_ln_gamma`] and [`margules_stability`].
pub fn margules_ln_gamma_dx<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error> {
    let (a12, a21, x1) = inputs(a12, a21, x1, false)?;
    let x2 = 1.0 - x1;
    let p = 2.0 * (a21 - a12);
    let q = 2.0 * (a12 - a21);
    Ok([
        value((-2.0 * x2) * (a12 + p * x1) + (x2 * x2) * p)?,
        value((2.0 * x1) * (a21 + q * x2) - (x1 * x1) * q)?,
    ])
}

/// The Margules stability function `D = 1 + x1 d ln gamma_1/dx1`.
///
/// # Usage
///
/// Use the same parameters and mole fraction as [`margules_ln_gamma_dx`].
/// `D < 0` indicates a composition inside the spinodal. Pure `x1 = 0` gives 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] for parameters or composition outside the module input rules.
/// [`Error::NoValue`] for nonfinite derivatives or stability, including `f32` overflow.
///
/// # Examples
///
/// ```
/// use ricemath_activity::binary::margules_stability;
/// assert_eq!(margules_stability(1.0_f64, 1.0, 0.5).unwrap(), 0.5);
/// ```
///
/// # See also
///
/// [`margules_ln_gamma_dx`] and [`margules_ln_gamma`].
pub fn margules_stability<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error> {
    let derivative = margules_ln_gamma_dx(a12.to_f64(), a21.to_f64(), x1.to_f64())?;
    value(1.0 + x1.to_f64() * derivative[0])
}

/// The van Laar derivatives `[d ln gamma_1/dx1, d ln gamma_2/dx1]`.
///
/// # Usage
///
/// Differentiate along `x2 = 1 - x1`. Parameters are finite dimensionless
/// infinite-dilution logarithms; `x1` is finite in `[0, 1]`, including endpoints.
/// Parameters must both be zero or nonzero with the same sign.
///
/// # Errors
///
/// [`Error::InvalidInput`] for parameters or composition outside the module input rules.
/// [`Error::NoValue`] for nonfinite results, including after conversion to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_activity::binary::van_laar_ln_gamma_dx;
/// assert_eq!(van_laar_ln_gamma_dx(1.0_f64, 1.0, 0.5).unwrap(), [-1.0, 1.0]);
/// ```
///
/// # See also
///
/// [`van_laar_ln_gamma`] and [`van_laar_stability`].
pub fn van_laar_ln_gamma_dx<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error> {
    let (a12, a21, x1) = inputs(a12, a21, x1, true)?;
    if a12 == 0.0 && a21 == 0.0 {
        return Ok([value(0.0)?, value(0.0)?]);
    }
    let x2 = 1.0 - x1;
    let d = a12 * x1 + a21 * x2;
    let dd = a12 - a21;
    let u = (a21 * x2) / d;
    let w = (a12 * x1) / d;
    let du = (-a21 - u * dd) / d;
    let dw = (a12 - w * dd) / d;
    Ok([
        value((2.0 * a12) * (u * du))?,
        value((2.0 * a21) * (w * dw))?,
    ])
}

/// The van Laar stability function `D = 1 + x1 d ln gamma_1/dx1`.
///
/// # Usage
///
/// Use the same parameters and mole fraction as [`van_laar_ln_gamma_dx`].
/// `D < 0` indicates a composition inside the spinodal. Pure `x1 = 0` gives 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] for parameters or composition outside the module input rules.
/// [`Error::NoValue`] for nonfinite derivatives or stability, including `f32` overflow.
///
/// # Examples
///
/// ```
/// use ricemath_activity::binary::van_laar_stability;
/// assert_eq!(van_laar_stability(1.0_f64, 1.0, 0.5).unwrap(), 0.5);
/// ```
///
/// # See also
///
/// [`van_laar_ln_gamma_dx`] and [`van_laar_ln_gamma`].
pub fn van_laar_stability<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error> {
    let derivative = van_laar_ln_gamma_dx(a12.to_f64(), a21.to_f64(), x1.to_f64())?;
    value(1.0 + x1.to_f64() * derivative[0])
}
