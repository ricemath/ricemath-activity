//! Analytic temperature derivatives at fixed composition and excess enthalpy.
//!
//! Derived by the product and quotient rules from the model module docs; no source
//! text read (`read: none`, `locator: missing`). Structural r and q are fixed.
//! ```text
//! With a dot denoting d/dT, E_dot = -b/T^2 + e/T + f and exp(E)_dot=exp(E) E_dot.
//! Wilson: S_i=sum_j x_j Lambda_ij, S_dot_i=sum_j x_j Lambda_ij E_dot_ij;
//! ln_gamma_dot_i=-S_dot_i/S_i-sum_j (x_j Lambda_ji/S_j)(E_dot_ji-S_dot_j/S_j).
//! NRTL: G_dot_ij=-G_ij(alpha_dot_ij tau_ij+alpha_ij tau_dot_ij).
//! S_dot_j=sum_k x_k G_dot_kj, C_dot_j=sum_k x_k(tau_dot_kj G_kj+tau_kj G_dot_kj).
//! With r_j=C_j/S_j, r_dot_j=(C_dot_j-r_j S_dot_j)/S_j and w_ij=x_j G_ij/S_j,
//! ln_gamma_dot_i=r_dot_i+sum_j[w_dot_ij(tau_ij-r_j)+w_ij(tau_dot_ij-r_dot_j)].
//! UNIQUAC: theta is fixed, U_i=sum_j theta_j tau_ji;
//! ln_gamma_dot_i=-q_i[U_dot_i/U_i+sum_j(theta_j tau_ij/U_j)(E_dot_ij-U_dot_j/U_j)].
//! Finally hE=-R T^2 d(gE/(RT))/dT=-R T^2 sum_i x_i ln_gamma_dot_i, J/mol.
//! ```
//! All x here are normalized; sums run in index order. Calculations and scratch are f64,
//! with one final rounding per result. Existing model functions are not called or changed.

use crate::error::{composition, finite, length, non_negative, positive, value};
use crate::{Error, Float, GAS_CONSTANT, Interaction};

fn stored(work: &[f64], i: usize) -> f64 {
    work.get(i).copied().unwrap_or(0.0)
}
fn entry<T: Float>(v: &[T], i: usize) -> f64 {
    v.get(i).map_or(0.0, |v| v.to_f64())
}

pub(crate) fn wilson_sums<T: Float>(
    p: &Interaction<'_, T>,
    t: f64,
    x: &[T],
    s: f64,
    work: &mut [f64],
) {
    for (i, w) in work.iter_mut().enumerate().take(x.len()) {
        let mut acc = 0.0;
        for (j, &xj) in x.iter().enumerate() {
            acc += (xj.to_f64() / s) * libm::exp(p.eval(i, j, t, libm::log(t)));
        }
        *w = acc;
    }
}
fn wilson_dot<T: Float>(
    p: &Interaction<'_, T>,
    t: f64,
    x: &[T],
    s: f64,
    work: &[f64],
    i: usize,
) -> f64 {
    let n = x.len();
    let mut acc = -stored(work, n + i) / stored(work, i);
    for (j, &xj) in x.iter().enumerate() {
        let weight = (xj.to_f64() / s) * libm::exp(p.eval(j, i, t, libm::log(t))) / stored(work, j);
        acc -= weight * (p.eval_dt(j, i, t) - stored(work, n + j) / stored(work, j));
    }
    acc
}
fn wilson_setup<T: Float>(
    p: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out_len: Option<usize>,
) -> Result<(f64, f64), Error> {
    let t = positive("t", t)?;
    let s = composition("x", x, p.count())?;
    length("work", work.len(), 2 * x.len(), false)?;
    if let Some(len) = out_len {
        length("out", len, x.len(), true)?;
    }
    wilson_sums(p, t, x, s, work);
    for (i, w) in work.iter_mut().skip(x.len()).take(x.len()).enumerate() {
        let mut acc = 0.0;
        for (j, &xj) in x.iter().enumerate() {
            acc +=
                (xj.to_f64() / s) * libm::exp(p.eval(i, j, t, libm::log(t))) * p.eval_dt(i, j, t);
        }
        *w = acc;
    }
    Ok((t, s))
}
fn enthalpy<T: Float>(t: f64, x: &[T], s: f64, dot: impl Fn(usize) -> f64) -> Result<T, Error> {
    let mut acc = 0.0;
    for (i, &xi) in x.iter().enumerate() {
        let derivative = dot(i);
        value::<f64>(derivative)?;
        acc += (xi.to_f64() / s) * derivative;
    }
    value(((-GAS_CONSTANT * t) * t) * acc)
}

struct Nrtl<'a, 'b, T> {
    p: &'a Interaction<'b, T>,
    alpha: &'a [T],
    alpha_dt: &'a [T],
    t: f64,
    x: &'a [T],
    s: f64,
}
impl<T: Float> Nrtl<'_, '_, T> {
    fn pair(&self, i: usize, j: usize) -> (f64, f64, f64, f64) {
        let e = self.p.eval(i, j, self.t, libm::log(self.t));
        let de = self.p.eval_dt(i, j, self.t);
        let k = i * self.x.len() + j;
        let a = entry(self.alpha, k);
        let da = entry(self.alpha_dt, k);
        let g = libm::exp(-a * e);
        (e, de, g, -g * (da * e + a * de))
    }
    fn sums(&self, work: &mut [f64]) {
        let n = self.x.len();
        for (j, col) in work.chunks_exact_mut(4).take(n).enumerate() {
            let (mut den, mut num, mut dd, mut dc) = (0.0, 0.0, 0.0, 0.0);
            for (k, &xk) in self.x.iter().enumerate() {
                let (e, de, g, dg) = self.pair(k, j);
                let xn = xk.to_f64() / self.s;
                den += xn * g;
                num += (xn * e) * g;
                dd += xn * dg;
                dc += xn * (de * g + e * dg);
            }
            for (v, a) in col.iter_mut().zip([den, num, dd, dc]) {
                *v = a;
            }
        }
    }
    fn ratio(work: &[f64], j: usize) -> (f64, f64) {
        let den = stored(work, 4 * j);
        let r = stored(work, 4 * j + 1) / den;
        (
            r,
            (stored(work, 4 * j + 3) - r * stored(work, 4 * j + 2)) / den,
        )
    }
    fn dot(&self, work: &[f64], i: usize) -> f64 {
        let mut acc = Self::ratio(work, i).1;
        for (j, &xj) in self.x.iter().enumerate() {
            let (e, de, g, dg) = self.pair(i, j);
            let den = stored(work, 4 * j);
            let w = (xj.to_f64() / self.s) * g / den;
            let dw = ((xj.to_f64() / self.s) * dg - w * stored(work, 4 * j + 2)) / den;
            let (r, dr) = Self::ratio(work, j);
            acc += dw * (e - r) + w * (de - dr);
        }
        acc
    }
}
fn nrtl_setup<'a, 'b, T: Float>(
    p: &'a Interaction<'b, T>,
    alpha: &'a [T],
    alpha_dt: &'a [T],
    t: T,
    x: &'a [T],
    work: &mut [f64],
    out_len: Option<usize>,
) -> Result<Nrtl<'a, 'b, T>, Error> {
    let n = p.count();
    length("alpha", alpha.len(), n * n, true)?;
    for &v in alpha {
        non_negative("alpha", v)?;
    }
    length("alpha_dt", alpha_dt.len(), n * n, true)?;
    for &v in alpha_dt {
        finite("alpha_dt", v)?;
    }
    let t = positive("t", t)?;
    let s = composition("x", x, n)?;
    length("work", work.len(), 4 * n, false)?;
    if let Some(len) = out_len {
        length("out", len, x.len(), true)?;
    }
    let state = Nrtl {
        p,
        alpha,
        alpha_dt,
        t,
        x,
        s,
    };
    state.sums(work);
    Ok(state)
}
struct Uniquac<'a, 'b, T> {
    p: &'a Interaction<'b, T>,
    q: &'a [T],
    t: f64,
    x: &'a [T],
    s: f64,
    qbar: f64,
}
impl<T: Float> Uniquac<'_, '_, T> {
    fn theta(&self, j: usize) -> f64 {
        (entry(self.x, j) / self.s) * entry(self.q, j) / self.qbar
    }
    fn sums(&self, work: &mut [f64]) {
        for (i, col) in work.chunks_exact_mut(2).take(self.x.len()).enumerate() {
            let (mut den, mut dd) = (0.0, 0.0);
            for (j, _) in self.x.iter().enumerate() {
                let w = self.theta(j) * libm::exp(self.p.eval(j, i, self.t, libm::log(self.t)));
                den += w;
                dd += w * self.p.eval_dt(j, i, self.t);
            }
            for (v, a) in col.iter_mut().zip([den, dd]) {
                *v = a;
            }
        }
    }
    fn dot(&self, work: &[f64], i: usize) -> f64 {
        let mut acc = stored(work, 2 * i + 1) / stored(work, 2 * i);
        for (j, _) in self.x.iter().enumerate() {
            let w = self.theta(j) * libm::exp(self.p.eval(i, j, self.t, libm::log(self.t)))
                / stored(work, 2 * j);
            acc +=
                w * (self.p.eval_dt(i, j, self.t) - stored(work, 2 * j + 1) / stored(work, 2 * j));
        }
        -entry(self.q, i) * acc
    }
}
fn uniquac_setup<'a, 'b, T: Float>(
    r: &[T],
    q: &'a [T],
    p: &'a Interaction<'b, T>,
    t: T,
    x: &'a [T],
    work: &mut [f64],
    out_len: Option<usize>,
) -> Result<Uniquac<'a, 'b, T>, Error> {
    let n = p.count();
    for (name, values) in [("r", r), ("q", q)] {
        length(name, values.len(), n, true)?;
        for &v in values {
            positive(name, v)?;
        }
    }
    let t = positive("t", t)?;
    let s = composition("x", x, n)?;
    length("work", work.len(), 2 * n, false)?;
    if let Some(len) = out_len {
        length("out", len, x.len(), true)?;
    }
    let mut qbar = 0.0;
    for (&xi, &qi) in x.iter().zip(q) {
        qbar += (xi.to_f64() / s) * qi.to_f64();
    }
    let state = Uniquac {
        p,
        q,
        t,
        x,
        s,
        qbar,
    };
    state.sums(work);
    Ok(state)
}

/// Temperature derivatives of activity logarithms in 1/K for WILSON, at fixed mole amounts.
/// Tells you how fast each activity logarithm of the Wilson model changes when the liquid gets one
/// kelvin warmer. Use it for heat effects or to move to another temperature.
///
/// # Usage
/// p holds ln Lambda through the checked Interaction temperature form.
/// t is finite and positive in K. x has `n=p.count()` finite nonnegative mole
/// amounts with a finite positive sum; zero amounts are allowed. work needs
/// at least 2*n f64 entries. out has exactly n entries.
/// All calculations use f64 before rounding to T.
///
/// # Errors
/// `Error::InvalidInput` for a parameter slice violating the above length or range,
/// invalid t or x, short work or a wrong out length.
/// `Error::NoValue` for a nonfinite calculation or a result outside T's range.
/// out is unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_activity::{Interaction, derivatives_t::wilson_ln_gamma_dt};
/// let p = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
/// let mut out = [1.0];
/// wilson_ln_gamma_dt(&p, 300.0, &[1.0], &mut [0.0; 2], &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
/// [`wilson_excess_enthalpy`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// Call it with the same inputs as [`wilson_ln_gamma`](crate::wilson_ln_gamma).
/// [`wilson_excess_enthalpy`] turns the derivatives into a heat of mixing. Background: the
/// [Gibbs-Helmholtz equation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation).
///
/// # References
///
/// Method: `docs/methods/derivatives_t.md#wilson_ln_gamma_dt`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn wilson_ln_gamma_dt<T: Float>(
    p: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let (t, s) = wilson_setup(p, t, x, work, Some(out.len()))?;
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = value(wilson_dot(p, t, x, s, work, i))?;
    }
    Ok(())
}

/// Molar excess enthalpy in J/mol for WILSON, at fixed mole amounts.
/// Tells you the heat that mixing takes up or gives out with the Wilson model, in J/mol. Use it for
/// energy balances of a mixer or a still.
///
/// # Usage
/// p holds ln Lambda through the checked Interaction temperature form.
/// t is finite and positive in K. x has `n=p.count()` finite nonnegative mole
/// amounts with a finite positive sum; zero amounts are allowed. work needs
/// at least 2*n f64 entries. The result is molar, independent of the amount scale.
/// All calculations use f64 before rounding to T.
///
/// # Errors
/// `Error::InvalidInput` for a parameter slice violating the above length or range,
/// invalid t or x, short work.
/// `Error::NoValue` for a nonfinite calculation or a result outside T's range.
/// Every component derivative must be finite, including zero-amount components.
///
/// # Examples
/// ```
/// use ricemath_activity::{Interaction, derivatives_t::wilson_excess_enthalpy};
/// let p = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
/// let h = wilson_excess_enthalpy(&p, 300.0, &[1.0], &mut [0.0; 2]).unwrap();
/// assert_eq!(h, 0.0);
/// ```
///
/// # See also
/// [`wilson_ln_gamma_dt`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// It uses the result of [`wilson_ln_gamma_dt`]. The energy at one temperature is
/// [`wilson_gibbs_excess`](crate::wilson_gibbs_excess). Background: the [Gibbs-Helmholtz
/// equation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation).
///
/// # References
///
/// Method: `docs/methods/derivatives_t.md#wilson_excess_enthalpy`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn wilson_excess_enthalpy<T: Float>(
    p: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
) -> Result<T, Error> {
    let (t, s) = wilson_setup(p, t, x, work, None)?;
    enthalpy(t, x, s, |i| wilson_dot(p, t, x, s, work, i))
}

/// Temperature derivatives of activity logarithms in 1/K for NRTL, at fixed mole amounts.
/// Tells you how fast each activity logarithm of the NRTL model changes when the liquid gets one
/// kelvin warmer. Use it for heat effects or to move to another temperature.
///
/// # Usage
/// p holds tau; alpha has n*n finite nonnegative entries at t.
/// `alpha_dt` has n*n finite entries in 1/K, supplied by the caller at t.
/// t is finite and positive in K. x has `n=p.count()` finite nonnegative mole
/// amounts with a finite positive sum; zero amounts are allowed. work needs
/// at least 4*n f64 entries. out has exactly n entries.
/// All calculations use f64 before rounding to T.
///
/// # Errors
/// `Error::InvalidInput` for a parameter slice violating the above length or range,
/// invalid t or x, short work or a wrong out length.
/// `Error::NoValue` for a nonfinite calculation or a result outside T's range.
/// out is unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_activity::{Interaction, derivatives_t::nrtl_ln_gamma_dt};
/// let p = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
/// let mut out = [1.0];
/// nrtl_ln_gamma_dt(&p, &[0.0], &[0.0], 300.0, &[1.0], &mut [0.0; 4], &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
/// [`nrtl_excess_enthalpy`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// Call it with the same inputs as [`nrtl_ln_gamma`](crate::nrtl_ln_gamma), plus `alpha_dt`.
/// [`nrtl_excess_enthalpy`] turns the derivatives into a heat of mixing. Background: the
/// [Gibbs-Helmholtz equation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation).
///
/// # References
///
/// Method: `docs/methods/derivatives_t.md#nrtl_ln_gamma_dt`. Renon and Prausnitz (1968), Local compositions in thermodynamic excess functions for liquid mixtures, DOI 10.1002/aic.690140124: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn nrtl_ln_gamma_dt<T: Float>(
    p: &Interaction<'_, T>,
    alpha: &[T],
    alpha_dt: &[T],
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let state = nrtl_setup(p, alpha, alpha_dt, t, x, work, Some(out.len()))?;
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = value(state.dot(work, i))?;
    }
    Ok(())
}

/// Molar excess enthalpy in J/mol for NRTL, at fixed mole amounts.
/// Tells you the heat that mixing takes up or gives out with the NRTL model, in J/mol. Use it for
/// energy balances of a mixer or a still.
///
/// # Usage
/// p holds tau; alpha has n*n finite nonnegative entries at t.
/// `alpha_dt` has n*n finite entries in 1/K, supplied by the caller at t.
/// t is finite and positive in K. x has `n=p.count()` finite nonnegative mole
/// amounts with a finite positive sum; zero amounts are allowed. work needs
/// at least 4*n f64 entries. The result is molar, independent of the amount scale.
/// All calculations use f64 before rounding to T.
///
/// # Errors
/// `Error::InvalidInput` for a parameter slice violating the above length or range,
/// invalid t or x, short work.
/// `Error::NoValue` for a nonfinite calculation or a result outside T's range.
/// Every component derivative must be finite, including zero-amount components.
///
/// # Examples
/// ```
/// use ricemath_activity::{Interaction, derivatives_t::nrtl_excess_enthalpy};
/// let p = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
/// let h = nrtl_excess_enthalpy(&p, &[0.0], &[0.0], 300.0, &[1.0], &mut [0.0; 4]).unwrap();
/// assert_eq!(h, 0.0);
/// ```
///
/// # See also
/// [`nrtl_ln_gamma_dt`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// It uses the result of [`nrtl_ln_gamma_dt`]. The energy at one temperature is
/// [`nrtl_gibbs_excess`](crate::nrtl_gibbs_excess). Background: the [Gibbs-Helmholtz
/// equation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation).
///
/// # References
///
/// Method: `docs/methods/derivatives_t.md#nrtl_excess_enthalpy`. Renon and Prausnitz (1968), Local compositions in thermodynamic excess functions for liquid mixtures, DOI 10.1002/aic.690140124: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn nrtl_excess_enthalpy<T: Float>(
    p: &Interaction<'_, T>,
    alpha: &[T],
    alpha_dt: &[T],
    t: T,
    x: &[T],
    work: &mut [f64],
) -> Result<T, Error> {
    let state = nrtl_setup(p, alpha, alpha_dt, t, x, work, None)?;
    enthalpy(state.t, x, state.s, |i| state.dot(work, i))
}

/// Temperature derivatives of activity logarithms in 1/K for UNIQUAC, at fixed mole amounts.
/// Tells you how fast each activity logarithm of the UNIQUAC model changes when the liquid gets one
/// kelvin warmer. Use it for heat effects or to move to another temperature.
///
/// # Usage
/// r and q have n finite positive dimensionless entries, held fixed.
/// p holds ln tau through the checked Interaction temperature form.
/// t is finite and positive in K. x has `n=p.count()` finite nonnegative mole
/// amounts with a finite positive sum; zero amounts are allowed. work needs
/// at least 2*n f64 entries. out has exactly n entries.
/// All calculations use f64 before rounding to T.
///
/// # Errors
/// `Error::InvalidInput` for a parameter slice violating the above length or range,
/// invalid t or x, short work or a wrong out length.
/// `Error::NoValue` for a nonfinite calculation or a result outside T's range.
/// out is unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_activity::{Interaction, derivatives_t::uniquac_ln_gamma_dt};
/// let p = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
/// let mut out = [1.0];
/// uniquac_ln_gamma_dt(&[1.0], &[1.0], &p, 300.0, &[1.0], &mut [0.0; 2], &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
/// [`uniquac_excess_enthalpy`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// Call it with the same inputs as [`uniquac_ln_gamma`](crate::uniquac_ln_gamma).
/// [`uniquac_excess_enthalpy`] turns the derivatives into a heat of mixing. Background: the
/// [Gibbs-Helmholtz equation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation).
///
/// # References
///
/// Method: `docs/methods/derivatives_t.md#uniquac_ln_gamma_dt`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn uniquac_ln_gamma_dt<T: Float>(
    r: &[T],
    q: &[T],
    p: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let state = uniquac_setup(r, q, p, t, x, work, Some(out.len()))?;
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = value(state.dot(work, i))?;
    }
    Ok(())
}

/// Molar excess enthalpy in J/mol for UNIQUAC, at fixed mole amounts.
/// Tells you the heat that mixing takes up or gives out with the UNIQUAC model, in J/mol. Use it
/// for energy balances of a mixer or a still.
///
/// # Usage
/// r and q have n finite positive dimensionless entries, held fixed.
/// p holds ln tau through the checked Interaction temperature form.
/// t is finite and positive in K. x has `n=p.count()` finite nonnegative mole
/// amounts with a finite positive sum; zero amounts are allowed. work needs
/// at least 2*n f64 entries. The result is molar, independent of the amount scale.
/// All calculations use f64 before rounding to T.
///
/// # Errors
/// `Error::InvalidInput` for a parameter slice violating the above length or range,
/// invalid t or x, short work.
/// `Error::NoValue` for a nonfinite calculation or a result outside T's range.
/// Every component derivative must be finite, including zero-amount components.
///
/// # Examples
/// ```
/// use ricemath_activity::{Interaction, derivatives_t::uniquac_excess_enthalpy};
/// let p = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
/// let h = uniquac_excess_enthalpy(&[1.0], &[1.0], &p, 300.0, &[1.0], &mut [0.0; 2]).unwrap();
/// assert_eq!(h, 0.0);
/// ```
///
/// # See also
/// [`uniquac_ln_gamma_dt`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// It uses the result of [`uniquac_ln_gamma_dt`]. The energy at one temperature is
/// [`uniquac_gibbs_excess`](crate::uniquac_gibbs_excess). Background: the [Gibbs-Helmholtz
/// equation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation).
///
/// # References
///
/// Method: `docs/methods/derivatives_t.md#uniquac_excess_enthalpy`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn uniquac_excess_enthalpy<T: Float>(
    r: &[T],
    q: &[T],
    p: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
) -> Result<T, Error> {
    let state = uniquac_setup(r, q, p, t, x, work, None)?;
    enthalpy(state.t, x, state.s, |i| state.dot(work, i))
}

#[rustfmt::skip]
#[path = "generated/derivatives_t.rs"]
mod forms;
pub use forms::*;
