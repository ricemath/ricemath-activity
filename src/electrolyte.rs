//! Electrolyte models: Debye-Hueckel limiting law, extended Debye-Hueckel, Davies and
//! Pitzer (one salt). Every parameter is a caller input. `ln` is natural, molality is in
//! mol per kg of solvent, `I = (1/2) sum(m_i z_i^2)`, and the slope `a` is on the natural
//! logarithm basis. No source text was read (`read: none`, `locator: missing`).

use libm::{exp, expm1, log1p, sqrt};

use crate::error::{Error, finite, non_negative, positive, value};
use crate::float::Float;

/// The Pitzer constant `b`, in `(kg/mol)^(1/2)`; no range applies.
/// Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_activity::electrolyte::PITZER_B, 1.2);
/// ```
pub const PITZER_B: f64 = 1.2;

/// The Pitzer parameters of one salt `M_(nu_m) X_(nu_x)`.
///
/// Units: `a_phi`, `alpha` in `(kg/mol)^(1/2)`, `beta0`, `beta1` in kg/mol, `c_phi` in
/// `(kg/mol)^2`; charge magnitudes and ion counts have none. Valid range: `a_phi > 0`,
/// `alpha > 0`, the others finite, each charge and count at least 1, `nu_m z_m = nu_x z_x`.
/// There is no `beta2` term (usual for 2-2 salts).
/// Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
///
/// # Examples
///
/// ```
/// use ricemath_activity::electrolyte::PitzerSalt;
/// let salt = PitzerSalt { a_phi: 0.39_f64, beta0: 0.1, beta1: 0.2, c_phi: 0.0,
///     alpha: 2.0, z_m: 1, z_x: 1, nu_m: 1, nu_x: 1 }; // invented values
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
    /// Decay constant of the `beta1` term (usually 2.0).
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
    let reason = "must be at least 1";
    if v == 0 {
        Err(Error::InvalidInput { name, reason })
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

/// `ln gamma` by the Debye-Hueckel limiting law: `-a z+ z- sqrt(I)`.
///
/// # Usage
///
/// For very dilute solutions (about `I < 0.001` mol/kg). Valid range: `a > 0` in
/// `(kg/mol)^(1/2)`, charge magnitudes at least 1, `I >= 0` in mol/kg. No unit.
/// Source: P. Debye and E. Hueckel (1923) (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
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
pub fn dhll_ln_gamma<T: Float>(a: T, z_plus: u32, z_minus: u32, i: T) -> Result<T, Error> {
    let (a, zz, i) = debye(a, z_plus, z_minus, i)?;
    value(-a * zz * sqrt(i))
}

/// `ln gamma` by extended Debye-Hueckel: `-a z+ z- sqrt(I) / (1 + ba sqrt(I))`.
///
/// # Usage
///
/// For dilute solutions (about `I < 0.1` mol/kg). `ba >= 0`, in `(kg/mol)^(1/2)`, is the
/// Debye-Hueckel `B` times the ion size. Other inputs: see [`dhll_ln_gamma`]. No unit.
/// Source: textbook form of the Debye-Hueckel theory (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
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
pub fn edh_ln_gamma<T: Float>(a: T, ba: T, z_plus: u32, z_minus: u32, i: T) -> Result<T, Error> {
    let (a, zz, i) = debye(a, z_plus, z_minus, i)?;
    let ba = non_negative("ba", ba)?;
    let root = sqrt(i);
    value(-a * zz * (root / (1.0 + ba * root)))
}

/// `ln gamma` by the Davies equation: `-a z+ z- (sqrt(I) / (1 + sqrt(I)) - 0.3 I)`.
///
/// # Usage
///
/// Without ion-specific parameters, up to about `I = 0.5` mol/kg (`I` relative to
/// 1 mol/kg). Some texts use 0.2 for 0.3. Inputs: see [`dhll_ln_gamma`]. No unit.
/// Source: C. W. Davies, *Ion Association* (1962) (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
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
pub fn davies_ln_gamma<T: Float>(a: T, z_plus: u32, z_minus: u32, i: T) -> Result<T, Error> {
    let (a, zz, i) = debye(a, z_plus, z_minus, i)?;
    let root = sqrt(i);
    value(-a * zz * (root / (1.0 + root) - 0.3 * i))
}

/// Checks the inputs; returns `(ln gamma, osmotic coefficient)`.
fn pitzer<T: Float>(salt: &PitzerSalt<T>, molality: T) -> Result<(f64, f64), Error> {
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
        let reason = "the salt must be neutral: nu_m z_m = nu_x z_x";
        return Err(Error::InvalidInput {
            name: "nu_x",
            reason,
        });
    }
    let m = non_negative("molality", molality)?;
    if m == 0.0 {
        return Ok((0.0, 1.0));
    }
    let root = sqrt(0.5 * m * (nu_m * z_m * z_m + nu_x * z_x * z_x));
    let (zz, pairs, nu) = (z_m * z_x, nu_m * nu_x, nu_m + nu_x);
    // factors of the second and third virial terms
    let second = m * (2.0 * pairs / nu);
    let third = m * m * (2.0 * pairs * sqrt(pairs) / nu);
    let x = alpha * root;
    let dh = root / (1.0 + PITZER_B * root);
    let f = -a_phi * (dh + (2.0 / PITZER_B) * log1p(PITZER_B * root));
    // h = (1 - (1 + x - x^2 / 2) exp(-x)) / x^2, written to limit cancellation at small x
    let h = (-expm1(-x) - (x - 0.5 * x * x) * exp(-x)) / (x * x);
    let ln_gamma = zz * f + second * (2.0 * beta0 + 2.0 * beta1 * h) + third * (1.5 * c_phi);
    let phi = 1.0 + zz * (-a_phi * dh) + second * (beta0 + beta1 * exp(-x)) + third * c_phi;
    Ok((ln_gamma, phi))
}

/// `ln` of the mean molal activity coefficient of one salt by the Pitzer equation.
///
/// # Usage
///
/// For one salt in one solvent with fitted parameters, in the range of their fit. Valid
/// range: see [`PitzerSalt`]; `molality >= 0` in mol/kg. No unit.
/// Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_activity::electrolyte::{PitzerSalt, pitzer_ln_gamma};
/// let salt = PitzerSalt { a_phi: 0.39_f64, beta0: 0.1, beta1: 0.2, c_phi: 0.0,
///     alpha: 2.0, z_m: 1, z_x: 1, nu_m: 1, nu_x: 1 };
/// assert_eq!(pitzer_ln_gamma(&salt, 0.0).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`pitzer_osmotic_coefficient`] and [`davies_ln_gamma`].
pub fn pitzer_ln_gamma<T: Float>(salt: &PitzerSalt<T>, molality: T) -> Result<T, Error> {
    value(pitzer(salt, molality)?.0)
}

/// The osmotic coefficient of the solution of one salt by the Pitzer equation.
///
/// # Usage
///
/// Inputs and range: see [`pitzer_ln_gamma`]. No unit; 1 at zero molality.
/// Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
///
/// # Errors
///
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_activity::electrolyte::{PitzerSalt, pitzer_osmotic_coefficient};
/// let salt = PitzerSalt { a_phi: 0.39_f64, beta0: 0.1, beta1: 0.2, c_phi: 0.0,
///     alpha: 2.0, z_m: 1, z_x: 1, nu_m: 1, nu_x: 1 };
/// assert_eq!(pitzer_osmotic_coefficient(&salt, 0.0).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// [`pitzer_ln_gamma`] gives the mean activity coefficient.
pub fn pitzer_osmotic_coefficient<T: Float>(salt: &PitzerSalt<T>, molality: T) -> Result<T, Error> {
    value(pitzer(salt, molality)?.1)
}
