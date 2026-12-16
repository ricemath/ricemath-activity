//! Electrolyte activity coefficient models: Debye-Hueckel limiting law (DHLL), extended
//! Debye-Hueckel (EDH), Davies and Pitzer (one salt).
//!
//! All parameters are caller inputs: the module holds no table of published parameters.
//! `ln` is the natural logarithm; molality is in mol per kg of solvent; the ionic strength
//! is `I = (1/2) sum(m_i z_i^2)` in mol/kg. The mean activity coefficient is on the
//! molality scale. The three Debye-Hueckel forms differ strongly above `I` of about
//! 0.01 mol/kg, so each has its own function. They take the slope `a` on the natural
//! logarithm basis (a base-10 slope times `ln 10`).
//!
//! Citations: no source text was read for these forms (`read: none`, `locator: missing`).

use libm::{exp, expm1, log1p, sqrt};

use crate::error::{Error, finite, non_negative, positive, value};
use crate::float::Float;

/// The Pitzer constant `b`, in `(kg/mol)^(1/2)`.
///
/// Units: `(kg/mol)^(1/2)`. Valid range: not applicable. Source: K. S. Pitzer (1973),
/// *Thermodynamics of electrolytes. I* (`read: none`, `locator: missing`).
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_activity::electrolyte::PITZER_B, 1.2);
/// ```
pub const PITZER_B: f64 = 1.2;

/// The parameters of one salt `M_(nu_m) X_(nu_x)` for the Pitzer equations.
///
/// Units: `a_phi` and `alpha` in `(kg/mol)^(1/2)` (`a_phi` is the Debye-Hueckel slope of
/// the osmotic coefficient at the temperature of the caller), `beta0` and `beta1` in
/// kg/mol, `c_phi` in `(kg/mol)^2`; charges `z_m`, `z_x` (magnitudes) and counts `nu_m`,
/// `nu_x` have no unit. Valid range: `a_phi > 0`, `alpha > 0`, `beta0`, `beta1`, `c_phi`
/// finite, each charge and count at least 1, `nu_m z_m = nu_x z_x`. The form has no
/// `beta2` term, so it does not cover the usual treatment of 2-2 salts.
/// Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
///
/// # Examples
///
/// ```
/// use ricemath_activity::electrolyte::PitzerSalt;
/// // invented parameters of a 1-1 salt
/// let salt = PitzerSalt {
///     a_phi: 0.39_f64, beta0: 0.1, beta1: 0.2, c_phi: 0.0, alpha: 2.0,
///     z_m: 1, z_x: 1, nu_m: 1, nu_x: 1,
/// };
/// assert_eq!(salt.z_m, 1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PitzerSalt<T: Float> {
    /// Debye-Hueckel slope of the osmotic coefficient.
    pub a_phi: T,
    /// Second virial parameter, constant part.
    pub beta0: T,
    /// Second virial parameter, ionic-strength part.
    pub beta1: T,
    /// Third virial parameter.
    pub c_phi: T,
    /// Decay constant of the `beta1` term (2.0 is the usual choice).
    pub alpha: T,
    /// Charge magnitude of the cation.
    pub z_m: u32,
    /// Charge magnitude of the anion.
    pub z_x: u32,
    /// Number of cations in the formula.
    pub nu_m: u32,
    /// Number of anions in the formula.
    pub nu_x: u32,
}

fn count(name: &'static str, v: u32) -> Result<f64, Error> {
    if v == 0 {
        Err(Error::InvalidInput {
            name,
            reason: "must be at least 1",
        })
    } else {
        Ok(f64::from(v))
    }
}

/// Checks the inputs of a Debye-Hueckel form; returns `(a, z_plus z_minus, I)`.
fn debye<T: Float>(a: T, z_plus: u32, z_minus: u32, i: T) -> Result<(f64, f64, f64), Error> {
    let a = positive("a", a)?;
    let zz = count("z_plus", z_plus)? * count("z_minus", z_minus)?;
    Ok((a, zz, non_negative("ionic_strength", i)?))
}

/// `ln gamma` of an electrolyte by the Debye-Hueckel limiting law: `-a z+ z- sqrt(I)`.
///
/// # Usage
///
/// Use only for very dilute solutions (about `I < 0.001` mol/kg). `a > 0` is the slope on
/// the natural logarithm basis in `(kg/mol)^(1/2)`; `z_plus` and `z_minus` are charge
/// magnitudes of at least 1; `ionic_strength >= 0` in mol/kg. The result has no unit.
/// Source: P. Debye and E. Hueckel (1923) (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside these rules.
/// [`Error::NoValue`] if the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_activity::electrolyte::dhll_ln_gamma;
/// assert_eq!(dhll_ln_gamma(1.0_f64, 1, 1, 0.25).unwrap(), -0.5);
/// ```
///
/// # See also
///
/// [`edh_ln_gamma`], [`davies_ln_gamma`] and [`pitzer_ln_gamma`].
pub fn dhll_ln_gamma<T: Float>(
    a: T,
    z_plus: u32,
    z_minus: u32,
    ionic_strength: T,
) -> Result<T, Error> {
    let (a, zz, i) = debye(a, z_plus, z_minus, ionic_strength)?;
    value(-a * zz * sqrt(i))
}

/// `ln gamma` by the extended Debye-Hueckel equation:
/// `-a z+ z- sqrt(I) / (1 + ba sqrt(I))`.
///
/// # Usage
///
/// Use for dilute solutions (about `I < 0.1` mol/kg). `ba >= 0` is the product of the
/// Debye-Hueckel `B` and the ion size, in `(kg/mol)^(1/2)`; `ba = 0` gives the limiting
/// law. The other inputs are those of [`dhll_ln_gamma`]. The result has no unit.
/// Source: textbook form of the Debye-Hueckel theory (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside these rules.
/// [`Error::NoValue`] if the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_activity::electrolyte::edh_ln_gamma;
/// assert_eq!(edh_ln_gamma(1.0_f64, 2.0, 1, 1, 0.25).unwrap(), -0.25);
/// ```
///
/// # See also
///
/// [`dhll_ln_gamma`] and [`davies_ln_gamma`].
pub fn edh_ln_gamma<T: Float>(
    a: T,
    ba: T,
    z_plus: u32,
    z_minus: u32,
    ionic_strength: T,
) -> Result<T, Error> {
    let a = positive("a", a)?;
    let ba = non_negative("ba", ba)?;
    let (a, zz, i) = debye(a, z_plus, z_minus, ionic_strength.to_f64())?;
    let root = sqrt(i);
    value(-a * zz * (root / (1.0 + ba * root)))
}

/// `ln gamma` by the Davies equation: `-a z+ z- (sqrt(I) / (1 + sqrt(I)) - 0.3 I)`.
///
/// # Usage
///
/// Use without ion-specific parameters up to about `I = 0.5` mol/kg. The inputs are those
/// of [`dhll_ln_gamma`]; `I` is taken relative to 1 mol/kg. The constant is 0.3 (some
/// texts use 0.2). The result has no unit.
/// Source: C. W. Davies, *Ion Association* (1962) (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside these rules.
/// [`Error::NoValue`] if the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_activity::electrolyte::davies_ln_gamma;
/// assert_eq!(davies_ln_gamma(1.0_f64, 1, 1, 0.0).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`dhll_ln_gamma`] and [`edh_ln_gamma`].
pub fn davies_ln_gamma<T: Float>(
    a: T,
    z_plus: u32,
    z_minus: u32,
    ionic_strength: T,
) -> Result<T, Error> {
    let (a, zz, i) = debye(a, z_plus, z_minus, ionic_strength)?;
    let root = sqrt(i);
    value(-a * zz * (root / (1.0 + root) - 0.3 * i))
}

/// The checked terms of the Pitzer equations.
struct Terms {
    a_phi: f64,
    beta0: f64,
    beta1: f64,
    c_phi: f64,
    /// `alpha sqrt(I)`.
    x: f64,
    /// `sqrt(I)`.
    root: f64,
    zz: f64,
    /// `2 nu_m nu_x / nu`.
    second: f64,
    /// `2 (nu_m nu_x)^(3/2) / nu`.
    third: f64,
    m: f64,
}

fn terms<T: Float>(salt: &PitzerSalt<T>, molality: T) -> Result<Terms, Error> {
    let a_phi = positive("a_phi", salt.a_phi)?;
    let beta0 = finite("beta0", salt.beta0)?;
    let beta1 = finite("beta1", salt.beta1)?;
    let c_phi = finite("c_phi", salt.c_phi)?;
    let alpha = positive("alpha", salt.alpha)?;
    let z_m = count("z_m", salt.z_m)?;
    let z_x = count("z_x", salt.z_x)?;
    let nu_m = count("nu_m", salt.nu_m)?;
    let nu_x = count("nu_x", salt.nu_x)?;
    if u64::from(salt.nu_m) * u64::from(salt.z_m) != u64::from(salt.nu_x) * u64::from(salt.z_x) {
        return Err(Error::InvalidInput {
            name: "nu_x",
            reason: "the salt must be neutral: nu_m z_m = nu_x z_x",
        });
    }
    let m = non_negative("molality", molality)?;
    let root = sqrt(0.5 * m * (nu_m * z_m * z_m + nu_x * z_x * z_x));
    let nu = nu_m + nu_x;
    let pairs = nu_m * nu_x;
    Ok(Terms {
        a_phi,
        beta0,
        beta1,
        c_phi,
        x: alpha * root,
        root,
        zz: z_m * z_x,
        second: 2.0 * pairs / nu,
        third: 2.0 * pairs * sqrt(pairs) / nu,
        m,
    })
}

/// `ln` of the mean molal activity coefficient of one salt by the Pitzer equation.
///
/// # Usage
///
/// Use for one salt in one solvent, with fitted parameters (typically up to a few mol/kg;
/// the range is that of the parameters). `salt` follows the rules of [`PitzerSalt`];
/// `molality >= 0` is the molality of the salt in mol/kg. The result has no unit.
/// Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside these rules.
/// [`Error::NoValue`] if the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_activity::electrolyte::{PitzerSalt, pitzer_ln_gamma};
/// let salt = PitzerSalt {
///     a_phi: 0.39_f64, beta0: 0.1, beta1: 0.2, c_phi: 0.0, alpha: 2.0,
///     z_m: 1, z_x: 1, nu_m: 1, nu_x: 1,
/// };
/// assert_eq!(pitzer_ln_gamma(&salt, 0.0).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`pitzer_osmotic_coefficient`] and [`davies_ln_gamma`].
pub fn pitzer_ln_gamma<T: Float>(salt: &PitzerSalt<T>, molality: T) -> Result<T, Error> {
    let t = terms(salt, molality)?;
    if t.m == 0.0 {
        return value(0.0);
    }
    let x = t.x;
    let f = -t.a_phi
        * (t.root / (1.0 + PITZER_B * t.root) + (2.0 / PITZER_B) * log1p(PITZER_B * t.root));
    // h = (1 - (1 + x - x^2 / 2) exp(-x)) / x^2, written to limit cancellation at small x
    let h = (-expm1(-x) - (x - 0.5 * x * x) * exp(-x)) / (x * x);
    let b = 2.0 * t.beta0 + 2.0 * t.beta1 * h;
    let c = 1.5 * t.c_phi;
    value(t.zz * f + t.m * t.second * b + t.m * t.m * t.third * c)
}

/// The osmotic coefficient of the solution of one salt by the Pitzer equation.
///
/// # Usage
///
/// The inputs are those of [`pitzer_ln_gamma`]. The result has no unit and is 1 at zero
/// molality. Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside these rules.
/// [`Error::NoValue`] if the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_activity::electrolyte::{PitzerSalt, pitzer_osmotic_coefficient};
/// let salt = PitzerSalt {
///     a_phi: 0.39_f64, beta0: 0.1, beta1: 0.2, c_phi: 0.0, alpha: 2.0,
///     z_m: 1, z_x: 1, nu_m: 1, nu_x: 1,
/// };
/// assert_eq!(pitzer_osmotic_coefficient(&salt, 0.0).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// [`pitzer_ln_gamma`] gives the mean activity coefficient.
pub fn pitzer_osmotic_coefficient<T: Float>(
    salt: &PitzerSalt<T>,
    molality: T,
) -> Result<T, Error> {
    let t = terms(salt, molality)?;
    if t.m == 0.0 {
        return value(1.0);
    }
    let f = -t.a_phi * (t.root / (1.0 + PITZER_B * t.root));
    let b = t.beta0 + t.beta1 * exp(-t.x);
    value(1.0 + t.zz * f + t.m * t.second * b + t.m * t.m * t.third * t.c_phi)
}
