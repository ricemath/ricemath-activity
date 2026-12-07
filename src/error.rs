//! The error type of every function, and the shared input and result checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.
//! A check works on the `f64` value of the argument (exact for `f32`).

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// Units: not applicable. Source: none (`read: none`, `locator: missing`). Precision: not
/// applicable. A variant field `name` is an argument name, `reason` fixed text, `steps` a count.
///
/// # Examples
///
/// ```
/// use ricemath_activity::{Error, margules_ln_gamma};
/// assert!(matches!(margules_ln_gamma(0.0, 0.0, f64::NAN), Err(Error::InvalidInput { name: "x1", .. })));
/// assert_eq!(Error::NotConverged { steps: 3 }.to_string(), "not converged after 3 steps");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: a wrong slice length, a NaN or infinite value, or a value
    /// outside the rule of the argument (for example a temperature that is not greater
    /// than 0, or a mole amount less than 0).
    InvalidInput {
        /// The name of the argument, as in the signature (`"t"`, `"x"`, `"work"`), or of the
        /// field of a parameter type (`"a"`, `"nu"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but a result or an intermediate value of the method is not
    /// a finite value of the type (for example `exp(E)` above the largest `f64`).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An iteration did not meet its stop rule within its step limit.
    NotConverged {
        /// The number of steps done.
        steps: u32,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NotConverged { steps } => write!(f, "not converged after {steps} steps"),
        }
    }
}

impl core::error::Error for Error {}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite and returns its `f64` value, else [`Error::InvalidInput`].
pub(crate) fn finite<T: Float>(name: &'static str, v: T) -> Result<f64, Error> {
    let v = v.to_f64();
    if v.is_finite() {
        Ok(v)
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and greater than 0 and returns its `f64` value.
pub(crate) fn positive<T: Float>(name: &'static str, v: T) -> Result<f64, Error> {
    let v = v.to_f64();
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite and at least 0 and returns its `f64` value.
pub(crate) fn non_negative<T: Float>(name: &'static str, v: T) -> Result<f64, Error> {
    let v = v.to_f64();
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Checks a slice length: equal to `need` (`exact`), or at least `need`.
pub(crate) fn length(
    name: &'static str,
    len: usize,
    need: usize,
    exact: bool,
) -> Result<(), Error> {
    if (exact && len != need) || len < need {
        Err(invalid(
            name,
            if exact {
                "has the wrong length"
            } else {
                "is too short"
            },
        ))
    } else {
        Ok(())
    }
}

/// Checks a composition `x` of `n` components (design point G4) and returns its sum `s`:
/// `x` has length `n`, each entry is finite and at least 0, and the sum is finite and
/// greater than 0. A function then uses the mole fraction `x_i / s`.
pub(crate) fn composition<T: Float>(name: &'static str, x: &[T], n: usize) -> Result<f64, Error> {
    length(name, x.len(), n, true)?;
    let mut s = 0.0;
    for &v in x {
        s += non_negative(name, v)?;
    }
    if s.is_finite() && s > 0.0 {
        Ok(s)
    } else {
        Err(invalid(name, "the sum must be finite and greater than 0"))
    }
}

/// Returns `v` rounded to the type when the rounded value is finite, else
/// [`Error::NoValue`].
pub(crate) fn value<T: Float>(v: f64) -> Result<T, Error> {
    let r = T::from_f64(v);
    if r.to_f64().is_finite() {
        Ok(r)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, composition, finite, length, non_negative, positive, value};

    #[test]
    fn scalar_checks() {
        assert_eq!(finite("a", -2.5_f64), Ok(-2.5));
        assert!(finite("a", f64::NAN).is_err());
        assert_eq!(positive("t", 300.0_f32), Ok(300.0));
        assert!(matches!(
            positive("t", 0.0_f64),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(positive("t", f64::INFINITY).is_err());
        assert_eq!(non_negative("x", 0.0_f64), Ok(0.0));
        assert!(non_negative("x", -1e-300_f64).is_err());
        assert!(non_negative("x", f64::NAN).is_err());
    }

    #[test]
    fn length_and_composition() {
        assert!(length("out", 2, 2, true).is_ok());
        assert!(length("out", 3, 2, true).is_err());
        assert!(length("work", 3, 2, false).is_ok());
        assert!(matches!(
            length("work", 1, 2, false),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        assert_eq!(composition("x", &[1.0_f64, 3.0], 2), Ok(4.0));
        assert!(composition("x", &[1.0_f64], 2).is_err());
        assert!(composition("x", &[0.0_f64, 0.0], 2).is_err());
        assert!(composition("x", &[f64::MAX, f64::MAX], 2).is_err());
        assert!(matches!(
            composition("y", &[-1.0_f32, 2.0], 2),
            Err(Error::InvalidInput { name: "y", .. })
        ));
    }

    #[test]
    fn values() {
        assert_eq!(value::<f64>(0.5), Ok(0.5));
        assert!(matches!(value::<f32>(1e300), Err(Error::NoValue { .. })));
        assert!(value::<f64>(f64::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input x: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NotConverged { steps: 200 }.to_string(),
            "not converged after 200 steps"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
