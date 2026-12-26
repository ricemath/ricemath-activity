//! Numbers with an uncertainty for the `_u` and `_propagate` forms of the functions.
//!
//! The plain calls do not change. A `_u` function takes one [`Measured`] number (value and
//! standard deviation) for each real input, in the order of the plain function, and returns the
//! value of the plain call with its standard deviation. The standard deviation comes from the
//! exact first derivatives: `var = sum_ij g_i g_j u_i u_j r_ij`, with `r` the identity unless a
//! correlation matrix is given to a `_propagate` function.
//!
//! The types [`Measured`], [`Uncertain`], [`Warning`], [`WarningKind`], [`Unavailable`] and
//! [`Field`] are shared by the ricemath libraries: they come from `ricemath-core`
//! (`ricemath_core::measured`), so a measured value of another ricemath library goes into a `_u`
//! function with no conversion. `Measured::new` gives the shared error, which converts with `?`
//! into [`UncertainError`].

use core::fmt;

use crate::error::Error;

pub use num_core::Fraction;
/// The shared measured-value types of the ricemath libraries (crate `ricemath-core`).
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// The error of the uncertain calls.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation that is negative, infinite or NaN. `input` is empty when unknown.
    BadStdDev {
        /// The name of the input.
        input: &'static str,
    },
    /// A correlation matrix that is not symmetric, has a diagonal other than 1, or is not
    /// positive semidefinite.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        match e {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => Self::Unavailable(u),
            // The shared error is non-exhaustive; a variant added later is a bad input.
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output with its standard deviation.
    pub output: Uncertain<T>,
    /// The partial derivative with respect to each input, also of an exact input.
    pub gradient: [T; N],
}
