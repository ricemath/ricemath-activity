//! Uncertain forms (`_u` and `_propagate`) of the electrolyte functions.
//!
//! The derivatives are exact (forward mode on the formulas of [`crate::electrolyte`]). Charges
//! and counts are integers and stay plain. At `I = 0` or molality 0 the slope with respect to
//! that input is infinite (a square root): the output is unavailable when that input has
//! `std_dev > 0`, and a nominal point above 0 gives the normal result with `near_limit`.

use crate::electrolyte::{
    PitzerSalt, davies_ln_gamma, dhll_ln_gamma, edh_ln_gamma, pitzer_ln_gamma,
    pitzer_osmotic_coefficient,
};
use crate::float::Float;
use crate::uncertain::{Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning};
use crate::uncertain_core::{
    Dual, at, check_std_dev, check_std_devs, corr_to_f64, finish_propagate, finish_u, near, split,
    to_f64s,
};

/// A one-salt Pitzer parameter set where each real parameter is a [`Measured`] number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PitzerSaltU<T: Float> {
    /// Debye-Hueckel slope of the osmotic coefficient.
    pub a_phi: Measured<T>,
    /// Second virial parameter, constant part.
    pub beta0: Measured<T>,
    /// Second virial parameter, ionic-strength part.
    pub beta1: Measured<T>,
    /// Third virial parameter.
    pub c_phi: Measured<T>,
    /// Decay constant of the `beta1` term.
    pub alpha: Measured<T>,
    /// Charge magnitude of the cation.
    pub z_m: u32,
    /// Charge magnitude of the anion.
    pub z_x: u32,
    /// Number of cations in the formula.
    pub nu_m: u32,
    /// Number of anions in the formula.
    pub nu_x: u32,
}

impl<T: Float> PitzerSaltU<T> {
    /// A parameter set with an exact value for each parameter (standard deviation 0).
    ///
    /// # Usage
    ///
    /// Start from a plain [`PitzerSalt`]; replace a field by a `Measured` number to add an
    /// uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::electrolyte::PitzerSalt;
    /// use ricemath_activity::uncertain::Measured;
    /// use ricemath_activity::uncertain_electrolyte::{PitzerSaltU, pitzer_ln_gamma_u};
    /// let s = PitzerSalt { a_phi: 0.39_f64, beta0: 0.0765, beta1: 0.2664, c_phi: 0.00127,
    ///     alpha: 2.0, z_m: 1, z_x: 1, nu_m: 1, nu_x: 1 };
    /// let mut u = PitzerSaltU::new_u(&s);
    /// u.beta0 = Measured::new(0.0765, 0.005).unwrap();
    /// let r = pitzer_ln_gamma_u(&u, Measured::exact(0.5)).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`pitzer_ln_gamma_u`] and [`pitzer_osmotic_coefficient_u`] take this set.
    #[must_use]
    pub fn new_u(salt: &PitzerSalt<T>) -> Self {
        Self {
            a_phi: Measured::exact(salt.a_phi),
            beta0: Measured::exact(salt.beta0),
            beta1: Measured::exact(salt.beta1),
            c_phi: Measured::exact(salt.c_phi),
            alpha: Measured::exact(salt.alpha),
            z_m: salt.z_m,
            z_x: salt.z_x,
            nu_m: salt.nu_m,
            nu_x: salt.nu_x,
        }
    }
}

type D1<const N: usize> = Dual<N>;

const PITZER_B: f64 = 1.2;
const R2: [&str; 2] = [
    "no finite slope with respect to a",
    "no finite slope with respect to ionic_strength",
];
const R3: [&str; 3] = [
    "no finite slope with respect to a",
    "no finite slope with respect to ba",
    "no finite slope with respect to ionic_strength",
];
const R6: [&str; 6] = [
    "no finite slope with respect to a_phi",
    "no finite slope with respect to beta0",
    "no finite slope with respect to beta1",
    "no finite slope with respect to c_phi",
    "no finite slope with respect to alpha",
    "no finite slope with respect to molality",
];

fn un(u: Unavailable) -> UncertainError {
    UncertainError::Unavailable(u)
}

fn one_u<T: Float, const N: usize>(
    plain: T,
    g: &[f64; N],
    s: &[f64; N],
    w: Option<Warning>,
    reasons: &[&'static str; N],
) -> Result<Uncertain<T>, UncertainError> {
    finish_u(plain, g, s, None, w, reasons).map_err(un)
}

fn one_p<T: Float, const N: usize>(
    plain: T,
    g: &[f64; N],
    s: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    w: Option<Warning>,
    reasons: &[&'static str; N],
) -> Result<Propagated<T, N>, UncertainError> {
    finish_propagate(plain, g, s, r, w, reasons).map_err(un)
}

fn first(a: Option<Warning>, b: Option<Warning>) -> Option<Warning> {
    a.or(b)
}

// ---- Debye-Hueckel family ------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Dh {
    Dhll,
    Edh,
    Davies,
}

fn dh_dual<const N: usize>(k: Dh, zz: f64, a: D1<N>, ba: D1<N>, i: D1<N>) -> D1<N> {
    let one = D1::c(1.0);
    let z = D1::c(zz);
    let root = i.sqrt();
    match k {
        Dh::Dhll => -a * z * root,
        Dh::Edh => -a * z * (root / (one + ba * root)),
        Dh::Davies => -a * z * (root / (one + root) - D1::c(0.3) * i),
    }
}

fn tat<T: Float, const N: usize>(a: &[T; N], i: usize) -> T {
    a.get(i).copied().unwrap_or_else(|| T::from_f64(0.0))
}

fn sds<const N: usize>(s: &[impl Float; N]) -> [f64; N] {
    to_f64s(s)
}

type DhOut<T, const N: usize> = (T, [f64; N], Option<Warning>);

/// The plain value, the gradient and the warning of a Debye-Hueckel form; `v` is `[a, I]` or
/// `[a, ba, I]`.
fn dh_eval<T: Float, const N: usize>(
    k: Dh,
    v: &[T; N],
    z_plus: u32,
    z_minus: u32,
    s: &[f64; N],
) -> Result<DhOut<T, N>, UncertainError> {
    let last = N - 1;
    let (va, vba, vi) = (tat(v, 0), tat(v, 1), tat(v, last));
    let plain = match k {
        Dh::Dhll => dhll_ln_gamma(va, z_plus, z_minus, vi)?,
        Dh::Davies => davies_ln_gamma(va, z_plus, z_minus, vi)?,
        Dh::Edh => edh_ln_gamma(va, vba, z_plus, z_minus, vi)?,
    };
    let x = to_f64s(v);
    let zz = f64::from(z_plus) * f64::from(z_minus);
    let mut g = [0.0; N];
    if at(&x, last) == 0.0 {
        // The slope in the ionic strength is infinite; the other slopes are 0.
        if let Some(e) = g.get_mut(last) {
            *e = f64::NAN;
        }
    } else {
        let ba = if N == 3 { at(&x, 1) } else { 0.0 };
        let d = dh_dual(
            k,
            zz,
            D1::<N>::var(at(&x, 0), 0),
            if N == 3 {
                D1::<N>::var(ba, 1)
            } else {
                D1::c(ba)
            },
            D1::<N>::var(at(&x, last), last),
        );
        g = d.d;
    }
    let mut w = near("a", at(&x, 0), at(s, 0), Some(0.0), None, true);
    if N == 3 {
        w = first(w, near("ba", at(&x, 1), at(s, 1), Some(0.0), None, false));
    }
    w = first(
        w,
        near(
            "ionic_strength",
            at(&x, last),
            at(s, last),
            Some(0.0),
            None,
            false,
        ),
    );
    Ok((plain, g, w))
}

macro_rules! dh2 {
    ($u:ident, $p:ident, $k:expr, $doc:expr) => {
        #[doc = $doc]
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] for an input the plain call refuses;
        /// [`UncertainError::Unavailable`] when `ionic_strength` is 0 and has a standard
        /// deviation above 0.
        pub fn $u<T: Float>(
            a: Measured<T>,
            z_plus: u32,
            z_minus: u32,
            i: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let (v, s) = split(&[a, i]);
            let s = sds(&s);
            let (p, g, w) = dh_eval($k, &v, z_plus, z_minus, &s)?;
            one_u(p, &g, &s, w, &R2)
        }

        /// Lower-level form: arrays of value and standard deviation (`a`, `ionic_strength`), an
        /// optional correlation matrix, and the full gradient.
        ///
        /// # Errors
        ///
        /// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`],
        /// [`UncertainError::Unavailable`] or [`UncertainError::Plain`].
        pub fn $p<T: Float>(
            value: [T; 2],
            std_dev: [T; 2],
            z_plus: u32,
            z_minus: u32,
            correlation: Option<&[[T; 2]; 2]>,
        ) -> Result<Propagated<T, 2>, UncertainError> {
            let s = [
                check_std_dev("a", std_dev[0])?,
                check_std_dev("ionic_strength", std_dev[1])?,
            ];
            let r = corr_to_f64(correlation)?;
            let (p, g, w) = dh_eval($k, &value, z_plus, z_minus, &s)?;
            one_p(p, &g, &s, r.as_ref(), w, &R2)
        }
    };
}

dh2!(
    dhll_ln_gamma_u,
    dhll_ln_gamma_propagate,
    Dh::Dhll,
    "Uncertain form of [`dhll_ln_gamma`]; the real inputs are `a` and `ionic_strength`."
);
dh2!(
    davies_ln_gamma_u,
    davies_ln_gamma_propagate,
    Dh::Davies,
    "Uncertain form of [`davies_ln_gamma`]; the real inputs are `a` and `ionic_strength`."
);

/// Uncertain form of [`edh_ln_gamma`]; the real inputs are `a`, `ba` and `ionic_strength`.
///
/// # Usage
///
/// Give a `Measured` for `a`, `ba` and the ionic strength; the charges stay plain integers.
///
/// # Examples
///
/// ```
/// use ricemath_activity::uncertain::Measured;
/// use ricemath_activity::uncertain_electrolyte::edh_ln_gamma_u;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = edh_ln_gamma_u(m(1.17_f64, 0.01), m(1.5, 0.1), 1, 1, m(0.3, 0.02)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`edh_ln_gamma_propagate`] gives the gradient.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input the plain call refuses;
/// [`UncertainError::Unavailable`] when `ionic_strength` is 0 and has a standard deviation
/// above 0.
pub fn edh_ln_gamma_u<T: Float>(
    a: Measured<T>,
    ba: Measured<T>,
    z_plus: u32,
    z_minus: u32,
    i: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[a, ba, i]);
    let s = sds(&s);
    let (p, g, w) = dh_eval(Dh::Edh, &v, z_plus, z_minus, &s)?;
    one_u(p, &g, &s, w, &R3)
}

/// Lower-level form of [`edh_ln_gamma_u`]: arrays (`a`, `ba`, `ionic_strength`), an optional
/// correlation matrix, and the full gradient.
///
/// # Usage
///
/// Give arrays of value and standard deviation; `None` is the identity correlation.
///
/// # Examples
///
/// ```
/// use ricemath_activity::uncertain_electrolyte::edh_ln_gamma_propagate;
/// let p = edh_ln_gamma_propagate([1.17_f64, 1.5, 0.3], [0.01, 0.1, 0.02], 1, 1, None).unwrap();
/// assert!(p.gradient[2].is_finite());
/// ```
///
/// # See also
///
/// [`edh_ln_gamma_u`] is the form with `Measured` arguments.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`],
/// [`UncertainError::Unavailable`] or [`UncertainError::Plain`].
pub fn edh_ln_gamma_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    z_plus: u32,
    z_minus: u32,
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let s = [
        check_std_dev("a", std_dev[0])?,
        check_std_dev("ba", std_dev[1])?,
        check_std_dev("ionic_strength", std_dev[2])?,
    ];
    let r = corr_to_f64(correlation)?;
    let (p, g, w) = dh_eval(Dh::Edh, &value, z_plus, z_minus, &s)?;
    one_p(p, &g, &s, r.as_ref(), w, &R3)
}

// ---- Pitzer ---------------------------------------------------------------------------------

fn pitzer_dual(x: &[f64; 6], salt: (f64, f64, f64, f64)) -> [D1<6>; 2] {
    let (z_m, z_x, nu_m, nu_x) = salt;
    let v = |i: usize| D1::<6>::var(at(x, i), i);
    let (a_phi, beta0, beta1, c_phi, alpha, m) = (v(0), v(1), v(2), v(3), v(4), v(5));
    let c = D1::c;
    let root = (c(0.5) * m * c(nu_m * z_m * z_m + nu_x * z_x * z_x)).sqrt();
    let (zz, pairs, nu) = (z_m * z_x, nu_m * nu_x, nu_m + nu_x);
    let second = m * c(2.0 * pairs / nu);
    let third = m * m * c(2.0 * pairs * libm::sqrt(pairs) / nu);
    let xx = alpha * root;
    let dh = root / (c(1.0) + c(PITZER_B) * root);
    let f = -a_phi * (dh + c(2.0 / PITZER_B) * (c(PITZER_B) * root).log1p());
    let h = ((-(-xx).expm1()) - (xx - c(0.5) * xx * xx) * (-xx).exp()) / (xx * xx);
    let ln_gamma =
        c(zz) * f + second * (c(2.0) * beta0 + c(2.0) * beta1 * h) + third * (c(1.5) * c_phi);
    let phi =
        c(1.0) + c(zz) * (-a_phi * dh) + second * (beta0 + beta1 * (-xx).exp()) + third * c_phi;
    [ln_gamma, phi]
}

fn pitzer_eval<T: Float>(
    salt: &PitzerSaltU<T>,
    molality: T,
    which: usize,
    s: &[f64; 6],
) -> Result<(T, [f64; 6], Option<Warning>), UncertainError> {
    let plain_salt = PitzerSalt {
        a_phi: salt.a_phi.value(),
        beta0: salt.beta0.value(),
        beta1: salt.beta1.value(),
        c_phi: salt.c_phi.value(),
        alpha: salt.alpha.value(),
        z_m: salt.z_m,
        z_x: salt.z_x,
        nu_m: salt.nu_m,
        nu_x: salt.nu_x,
    };
    let plain = if which == 0 {
        pitzer_ln_gamma(&plain_salt, molality)?
    } else {
        pitzer_osmotic_coefficient(&plain_salt, molality)?
    };
    let x = [
        salt.a_phi.value().to_f64(),
        salt.beta0.value().to_f64(),
        salt.beta1.value().to_f64(),
        salt.c_phi.value().to_f64(),
        salt.alpha.value().to_f64(),
        molality.to_f64(),
    ];
    let g = if at(&x, 5) == 0.0 {
        // Both outputs are constant in the parameters at molality 0; the slope in molality is
        // infinite.
        [0.0, 0.0, 0.0, 0.0, 0.0, f64::NAN]
    } else {
        let st = (
            f64::from(salt.z_m),
            f64::from(salt.z_x),
            f64::from(salt.nu_m),
            f64::from(salt.nu_x),
        );
        pitzer_dual(&x, st)
            .get(which)
            .map_or([f64::NAN; 6], |d| d.d)
    };
    let mut w = None;
    w = first(w, near("a_phi", at(&x, 0), at(s, 0), Some(0.0), None, true));
    w = first(w, near("alpha", at(&x, 4), at(s, 4), Some(0.0), None, true));
    w = first(
        w,
        near("molality", at(&x, 5), at(s, 5), Some(0.0), None, false),
    );
    Ok((plain, g, w))
}

const NAMES6: [&str; 6] = ["a_phi", "beta0", "beta1", "c_phi", "alpha", "molality"];

fn salt_split<T: Float>(salt: &PitzerSaltU<T>, m: Measured<T>) -> [f64; 6] {
    let (_, s) = split(&[
        salt.a_phi, salt.beta0, salt.beta1, salt.c_phi, salt.alpha, m,
    ]);
    sds(&s)
}

macro_rules! pitzer_fns {
    ($u:ident, $p:ident, $which:expr, $doc:expr) => {
        #[doc = $doc]
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] for an input the plain call refuses;
        /// [`UncertainError::Unavailable`] when `molality` is 0 and has a standard deviation
        /// above 0.
        pub fn $u<T: Float>(
            salt: &PitzerSaltU<T>,
            molality: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let s = salt_split(salt, molality);
            let (p, g, w) = pitzer_eval(salt, molality.value(), $which, &s)?;
            one_u(p, &g, &s, w, &R6)
        }

        /// Lower-level form: the salt (its standard deviations are ignored), the molality, and
        /// arrays of value and standard deviation in the order `a_phi`, `beta0`, `beta1`,
        /// `c_phi`, `alpha`, `molality`; an optional correlation matrix; the full gradient.
        ///
        /// # Errors
        ///
        /// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`],
        /// [`UncertainError::Unavailable`] or [`UncertainError::Plain`].
        pub fn $p<T: Float>(
            value: [T; 6],
            std_dev: [T; 6],
            z_m: u32,
            z_x: u32,
            nu_m: u32,
            nu_x: u32,
            correlation: Option<&[[T; 6]; 6]>,
        ) -> Result<Propagated<T, 6>, UncertainError> {
            let s = check_std_devs(&NAMES6, &std_dev)?;
            let r = corr_to_f64(correlation)?;
            let salt = PitzerSaltU {
                a_phi: Measured::exact(value[0]),
                beta0: Measured::exact(value[1]),
                beta1: Measured::exact(value[2]),
                c_phi: Measured::exact(value[3]),
                alpha: Measured::exact(value[4]),
                z_m,
                z_x,
                nu_m,
                nu_x,
            };
            let (p, g, w) = pitzer_eval(&salt, value[5], $which, &s)?;
            one_p(p, &g, &s, r.as_ref(), w, &R6)
        }
    };
}

pitzer_fns!(
    pitzer_ln_gamma_u,
    pitzer_ln_gamma_propagate,
    0,
    "Uncertain form of [`pitzer_ln_gamma`]."
);
pitzer_fns!(
    pitzer_osmotic_coefficient_u,
    pitzer_osmotic_coefficient_propagate,
    1,
    "Uncertain form of [`pitzer_osmotic_coefficient`]."
);
