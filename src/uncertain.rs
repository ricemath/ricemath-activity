//! Numbers with an uncertainty for the `_u` and `_propagate` forms of the functions.
//!
//! The plain calls do not change. A `_u` function takes one [`Measured`] number (value and
//! standard deviation) for each real input, in the order of the plain function, and returns the
//! value of the plain call with its standard deviation. The standard deviation comes from the
//! exact first derivatives: `var = sum_ij g_i g_j u_i u_j r_ij`, with `r` the identity unless a
//! correlation matrix is given to a `_propagate` function.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// A measured number: a value and its standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_activity::uncertain::Measured;
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// assert_eq!((x.value(), x.std_dev()), (0.5, 0.01));
/// assert!(Measured::new(0.5_f64, -1.0).is_err());
/// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. The standard deviation must not be negative, infinite or NaN.
    ///
    /// # Usage
    ///
    /// Give one `Measured` for each real input of a `_u` function, in the order of the plain
    /// function. A standard deviation of 0 is an exact input.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] for a bad standard deviation. The value is not checked
    /// here: the function that receives it checks the range, as the plain call does.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, 0.1).is_ok());
    /// assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`] for a number without uncertainty.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measurednew`. Complete.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        let s = std_dev.to_f64();
        if s.is_finite() && s >= 0.0 {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number: the standard deviation is 0.
    ///
    /// # Usage
    ///
    /// Use for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`] for a number with a standard deviation.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredexact`. Complete.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::from_f64(0.0),
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Reads the nominal value that was given to the constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).value(), 3.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`] reads the standard deviation.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-accessors`. Complete.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Reads the standard deviation that was given to the constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::uncertain::Measured;
    /// assert_eq!(Measured::new(3.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`] reads the value.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-accessors`. Complete.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
}

/// A warning that names the input that causes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of the warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value, with the bits of the plain result.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
    /// A warning, when the point is near a limit.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason, naming the input.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more than one output.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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
