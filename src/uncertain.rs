//! Numbers with an uncertainty for the `_u` and `_propagate` forms of the functions.
//!
//! The plain calls do not change. A `_u` function takes one [`Measured`] number (value and
//! standard deviation) for each real input, in the order of the plain function, and returns the
//! value of the plain call with its standard deviation. The standard deviation comes from the
//! exact first derivatives: `var = sum_ij g_i g_j u_i u_j r_ij`, with `r` the identity unless a
//! correlation matrix is given to a `_propagate` function.

use core::fmt;

use libm::sqrt;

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
            Self::BadStdDev { input } if input.is_empty() => {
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

// ---------------------------------------------------------------------------------------------
// Crate-internal machinery.

/// A value with the partial derivatives with respect to `N` inputs.
#[derive(Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub(crate) v: f64,
    pub(crate) d: [f64; N],
}

impl<const N: usize> Dual<N> {
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        d[i] = 1.0;
        Self { v, d }
    }
    pub(crate) fn c(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }
    fn map(self, v: f64, slope: f64) -> Self {
        let mut d = self.d;
        for x in &mut d {
            *x *= slope;
        }
        Self { v, d }
    }
    pub(crate) fn sqrt(self) -> Self {
        let r = sqrt(self.v);
        self.map(r, 0.5 / r)
    }
    pub(crate) fn exp(self) -> Self {
        let r = libm::exp(self.v);
        self.map(r, r)
    }
    pub(crate) fn expm1(self) -> Self {
        self.map(libm::expm1(self.v), libm::exp(self.v))
    }
    pub(crate) fn log1p(self) -> Self {
        self.map(libm::log1p(self.v), 1.0 / (1.0 + self.v))
    }
}

impl<const N: usize> core::ops::Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(o.d) {
            *x += y;
        }
        Self { v: self.v + o.v, d }
    }
}
impl<const N: usize> core::ops::Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(o.d) {
            *x -= y;
        }
        Self { v: self.v - o.v, d }
    }
}
impl<const N: usize> core::ops::Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::c(0.0) - self
    }
}
impl<const N: usize> core::ops::Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut d = [0.0; N];
        for (i, x) in d.iter_mut().enumerate() {
            *x = self.d[i] * o.v + self.v * o.d[i];
        }
        Self { v: self.v * o.v, d }
    }
}
impl<const N: usize> core::ops::Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        let mut d = [0.0; N];
        for (i, x) in d.iter_mut().enumerate() {
            *x = (self.d[i] - q * o.d[i]) / o.v;
        }
        Self { v: q, d }
    }
}

/// Checks the correlation matrix: symmetric, unit diagonal, positive semidefinite.
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    const TOL: f64 = 1e-12;
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        for j in 0..N {
            if !r[i][j].is_finite() {
                return bad("has an entry that is not finite");
            }
            if (r[i][j] - r[j][i]).abs() > TOL {
                return bad("is not symmetric");
            }
        }
        if (r[i][i] - 1.0).abs() > TOL {
            return bad("has a diagonal other than 1");
        }
    }
    // Cholesky with tolerance: a pivot below -TOL is not semidefinite; a pivot near 0 needs a
    // column that is near 0.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut dj = r[j][j];
        for k in 0..j {
            dj -= l[j][k] * l[j][k];
        }
        if dj < -TOL {
            return bad("is not positive semidefinite");
        }
        let piv = if dj > TOL { sqrt(dj) } else { 0.0 };
        l[j][j] = piv;
        for i in (j + 1)..N {
            let mut s = r[i][j];
            for k in 0..j {
                s -= l[i][k] * l[j][k];
            }
            if piv > 0.0 {
                l[i][j] = s / piv;
            } else if s.abs() > 1e-9 {
                return bad("is not positive semidefinite");
            }
        }
    }
    Ok(())
}

pub(crate) fn check_std_dev<T: Float>(name: &'static str, s: T) -> Result<f64, UncertainError> {
    let s = s.to_f64();
    if s.is_finite() && s >= 0.0 {
        Ok(s)
    } else {
        Err(UncertainError::BadStdDev { input: name })
    }
}

pub(crate) fn corr_to_f64<T: Float, const N: usize>(
    r: Option<&[[T; N]; N]>,
) -> Result<Option<[[f64; N]; N]>, UncertainError> {
    match r {
        None => Ok(None),
        Some(m) => {
            let mut o = [[0.0; N]; N];
            for i in 0..N {
                for j in 0..N {
                    o[i][j] = m[i][j].to_f64();
                }
            }
            check_correlation(&o)?;
            Ok(Some(o))
        }
    }
}

/// `var = sum g_i g_j u_i u_j r_ij`; an input with `u = 0` adds nothing.
fn std_dev_of<const N: usize>(g: &[f64; N], u: &[f64; N], r: Option<&[[f64; N]; N]>) -> f64 {
    let mut var = 0.0;
    for i in 0..N {
        if u[i] == 0.0 {
            continue;
        }
        for j in 0..N {
            if u[j] == 0.0 {
                continue;
            }
            let rij = match r {
                Some(m) => m[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += g[i] * g[j] * u[i] * u[j] * rij;
        }
    }
    sqrt(if var > 0.0 { var } else { 0.0 })
}

/// The `_u` rule: the derivative of an exact input is not used.
pub(crate) fn finish_u<T: Float, const N: usize>(
    plain: T,
    g: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
    reasons: &[&'static str; N],
) -> Field<T> {
    if u.iter().all(|&s| s == 0.0) {
        return Ok(Uncertain {
            value: plain,
            std_dev: T::from_f64(0.0),
            warning: None,
        });
    }
    for i in 0..N {
        if u[i] > 0.0 && !g[i].is_finite() {
            return Err(Unavailable { reason: reasons[i] });
        }
    }
    let s = T::from_f64(std_dev_of(g, u, r));
    if !s.to_f64().is_finite() {
        return Err(Unavailable {
            reason: "std_dev is not a finite value of the type",
        });
    }
    Ok(Uncertain {
        value: plain,
        std_dev: s,
        warning,
    })
}

/// The `_propagate` rule: the full gradient must exist.
pub(crate) fn finish_propagate<T: Float, const N: usize>(
    plain: T,
    g: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
    reasons: &[&'static str; N],
) -> Result<Propagated<T, N>, Unavailable> {
    let mut gradient = [T::from_f64(0.0); N];
    for i in 0..N {
        gradient[i] = T::from_f64(g[i]);
        if !g[i].is_finite() || !gradient[i].to_f64().is_finite() {
            return Err(Unavailable { reason: reasons[i] });
        }
    }
    let s = T::from_f64(std_dev_of(g, u, r));
    if !s.to_f64().is_finite() {
        return Err(Unavailable {
            reason: "std_dev is not a finite value of the type",
        });
    }
    Ok(Propagated {
        output: Uncertain {
            value: plain,
            std_dev: s,
            warning,
        },
        gradient,
    })
}

/// A near_limit warning when `v +/- 2 s` leaves `[lo, hi]` (`None` is no limit). With
/// `strict_lo` the lower limit itself is outside the range. An exact input never warns.
pub(crate) fn near(
    input: &'static str,
    v: f64,
    s: f64,
    lo: Option<f64>,
    hi: Option<f64>,
    strict_lo: bool,
) -> Option<Warning> {
    let below = lo.is_some_and(|l| {
        if strict_lo {
            v - 2.0 * s <= l
        } else {
            v - 2.0 * s < l
        }
    });
    let above = hi.is_some_and(|h| v + 2.0 * s > h);
    if (below || above) && s > 0.0 {
        Some(Warning {
            kind: WarningKind::NearLimit,
            input,
        })
    } else {
        None
    }
}

/// Splits measured numbers into values and standard deviations.
pub(crate) fn split<T: Float, const N: usize>(m: &[Measured<T>; N]) -> ([T; N], [T; N]) {
    let z = T::from_f64(0.0);
    let (mut v, mut s) = ([z; N], [z; N]);
    for i in 0..N {
        v[i] = m[i].value;
        s[i] = m[i].std_dev;
    }
    (v, s)
}
