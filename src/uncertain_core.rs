//! Crate-internal machinery of the uncertain forms: forward-mode derivatives, the checks of the
//! standard deviations and of the correlation matrix, and the rules that turn a gradient into a
//! standard deviation.

use libm::sqrt;

use crate::float::Float;
use crate::uncertain::{
    Field, Measured, Propagated, Uncertain, UncertainError, Unavailable, Warning, WarningKind,
};

/// A value with the partial derivatives with respect to `N` inputs.
#[derive(Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub(crate) v: f64,
    pub(crate) d: [f64; N],
}

impl<const N: usize> Dual<N> {
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        if let Some(x) = d.get_mut(i) {
            *x = 1.0;
        }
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
        for ((x, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *x = a * o.v + self.v * b;
        }
        Self { v: self.v * o.v, d }
    }
}
impl<const N: usize> core::ops::Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        let mut d = [0.0; N];
        for ((x, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *x = (a - q * b) / o.v;
        }
        Self { v: q, d }
    }
}

fn get2<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0)
}

fn set2<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(x) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *x = v;
    }
}

/// Checks the correlation matrix: symmetric, unit diagonal, positive semidefinite.
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    const TOL: f64 = 1e-12;
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        for j in 0..N {
            if !get2(r, i, j).is_finite() {
                return bad("has an entry that is not finite");
            }
            if (get2(r, i, j) - get2(r, j, i)).abs() > TOL {
                return bad("is not symmetric");
            }
        }
        if (get2(r, i, i) - 1.0).abs() > TOL {
            return bad("has a diagonal other than 1");
        }
    }
    // Cholesky with tolerance: a pivot below -TOL is not semidefinite; a pivot near 0 needs a
    // column that is near 0.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut dj = get2(r, j, j);
        for k in 0..j {
            dj -= get2(&l, j, k) * get2(&l, j, k);
        }
        if dj < -TOL {
            return bad("is not positive semidefinite");
        }
        let piv = if dj > TOL { sqrt(dj) } else { 0.0 };
        set2(&mut l, j, j, piv);
        for i in (j + 1)..N {
            let mut s = get2(r, i, j);
            for k in 0..j {
                s -= get2(&l, i, k) * get2(&l, j, k);
            }
            if piv > 0.0 {
                set2(&mut l, i, j, s / piv);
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

/// Checks the standard deviations of an array and gives them as `f64`.
pub(crate) fn check_std_devs<T: Float, const N: usize>(
    names: &[&'static str; N],
    s: &[T; N],
) -> Result<[f64; N], UncertainError> {
    let mut o = [0.0; N];
    for ((x, name), v) in o.iter_mut().zip(names).zip(s) {
        *x = check_std_dev(name, *v)?;
    }
    Ok(o)
}

pub(crate) fn corr_to_f64<T: Float, const N: usize>(
    r: Option<&[[T; N]; N]>,
) -> Result<Option<[[f64; N]; N]>, UncertainError> {
    match r {
        None => Ok(None),
        Some(m) => {
            let mut o = [[0.0; N]; N];
            for (i, row) in m.iter().enumerate() {
                for (j, x) in row.iter().enumerate() {
                    set2(&mut o, i, j, x.to_f64());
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
    for (i, (gi, ui)) in g.iter().zip(u).enumerate() {
        for (j, (gj, uj)) in g.iter().zip(u).enumerate() {
            if *ui == 0.0 || *uj == 0.0 {
                continue;
            }
            let rij = match r {
                Some(m) => get2(m, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            var += gi * gj * ui * uj * rij;
        }
    }
    sqrt(if var > 0.0 { var } else { 0.0 })
}

const STD_DEV_RANGE: &str = "std_dev is not a finite value of the type";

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
    for ((gi, ui), reason) in g.iter().zip(u).zip(reasons) {
        if *ui > 0.0 && !gi.is_finite() {
            return Err(Unavailable { reason });
        }
    }
    let s = T::from_f64(std_dev_of(g, u, r));
    if !s.to_f64().is_finite() {
        return Err(Unavailable {
            reason: STD_DEV_RANGE,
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
    for (((out, gi), reason), _) in gradient.iter_mut().zip(g).zip(reasons).zip(u) {
        *out = T::from_f64(*gi);
        if !gi.is_finite() || !out.to_f64().is_finite() {
            return Err(Unavailable { reason });
        }
    }
    let s = T::from_f64(std_dev_of(g, u, r));
    if !s.to_f64().is_finite() {
        return Err(Unavailable {
            reason: STD_DEV_RANGE,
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

/// A `near_limit` warning when `v +/- 2 s` leaves `[lo, hi]` (`None` is no limit). With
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
    for ((vi, si), mi) in v.iter_mut().zip(s.iter_mut()).zip(m) {
        *vi = mi.value();
        *si = mi.std_dev();
    }
    (v, s)
}

/// The `f64` values of an array.
pub(crate) fn to_f64s<T: Float, const N: usize>(v: &[T; N]) -> [f64; N] {
    let mut o = [0.0; N];
    for (x, y) in o.iter_mut().zip(v) {
        *x = y.to_f64();
    }
    o
}

/// The element of an array, 0 when `i` is out of range.
pub(crate) fn at<const N: usize>(a: &[f64; N], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}
