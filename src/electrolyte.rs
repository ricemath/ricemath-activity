//! Electrolyte models (Debye-Hueckel, Davies, one-salt Pitzer). Parameters are caller inputs.
//! `ln` is natural, molality is mol/kg of solvent, `I = (1/2) sum(m_i z_i^2)`.

use libm::{exp, expm1, log1p, sqrt};

use crate::error::{Error, finite, non_negative, positive, value};
use crate::float::Float;

/// The Pitzer constant `b`, in `(kg/mol)^(1/2)`.
const PITZER_B: f64 = 1.2;

/// The Pitzer parameters of one salt `M_(nu_m) X_(nu_x)`.
///
/// Units: `a_phi`, `alpha` in `(kg/mol)^(1/2)`, `beta0`, `beta1` in kg/mol, `c_phi` in
/// `(kg/mol)^2`; charge magnitudes and ion counts have none. Valid range: `a_phi > 0`,
/// `alpha > 0`, others finite, charges and counts at least 1, `nu_m z_m = nu_x z_x`. No `beta2`.
/// Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
/// # Examples
/// ```
/// let salt = ricemath_activity::electrolyte::PitzerSalt { a_phi: 0.39_f64, beta0: 0.1,
///     beta1: 0.2, c_phi: 0.0, alpha: 2.0, z_m: 1, z_x: 1, nu_m: 1, nu_x: 1 }; // invented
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

/// Checks the inputs of a Debye-Hueckel form; returns `(a, z_plus z_minus, I)`.
fn debye<T: Float>(a: T, z_plus: u32, z_minus: u32, i: T) -> Result<(f64, f64, f64), Error> {
    let a = positive("a", a)?;
    let zz = positive("z_plus", f64::from(z_plus))? * positive("z_minus", f64::from(z_minus))?;
    Ok((a, zz, non_negative("ionic_strength", i)?))
}

/// `ln gamma` by the Debye-Hueckel limiting law: `-a z+ z- sqrt(I)`.
/// Tells you the mean activity logarithm of a salt in a very dilute water solution, with the
/// Debye-Hueckel limiting law.
///
/// # Usage
/// For very dilute solutions (about `I < 0.001` mol/kg). Valid range: `a > 0` in
/// `(kg/mol)^(1/2)`, charge magnitudes at least 1, `I >= 0` in mol/kg. No unit.
/// Source: P. Debye and E. Hueckel (1923) (`read: none`, `locator: missing`).
/// # Errors
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
/// # Examples
/// ```
/// use ricemath_activity::electrolyte::dhll_ln_gamma;
/// assert_eq!(dhll_ln_gamma(1.0_f64, 1, 1, 0.25).unwrap(), -0.5);
/// ```
/// # See also
/// [`edh_ln_gamma`], [`davies_ln_gamma`] and [`pitzer_ln_gamma`].
///
/// # How it fits
///
/// It is the simplest of the electrolyte functions. For stronger solutions use [`edh_ln_gamma`],
/// [`davies_ln_gamma`] or [`pitzer_ln_gamma`]. The idea is the [Debye-Hueckel
/// theory](https://en.wikipedia.org/wiki/Debye%E2%80%93H%C3%BCckel_theory).
///
/// # References
///
/// Method: `docs/methods/electrolyte.md#dhll_ln_gamma`. Not complete: no source named in the specs and none read.
pub fn dhll_ln_gamma<T: Float>(a: T, z_plus: u32, z_minus: u32, i: T) -> Result<T, Error> {
    let (a, zz, i) = debye(a, z_plus, z_minus, i)?;
    value(-a * zz * sqrt(i))
}

/// `ln gamma` by extended Debye-Hueckel: `-a z+ z- sqrt(I) / (1 + ba sqrt(I))`.
/// Tells you the mean activity logarithm of a salt in a dilute water solution, with the extended
/// Debye-Hueckel equation.
///
/// # Usage
/// For dilute solutions (about `I < 0.1` mol/kg). `ba >= 0`, in `(kg/mol)^(1/2)`, is the
/// Debye-Hueckel `B` times the ion size. Other inputs: see [`dhll_ln_gamma`]. No unit.
/// Source: textbook form of the Debye-Hueckel theory (`read: none`, `locator: missing`).
/// # Errors
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
/// # Examples
/// ```
/// use ricemath_activity::electrolyte::edh_ln_gamma;
/// assert_eq!(edh_ln_gamma(1.0_f64, 2.0, 1, 1, 0.25).unwrap(), -0.25);
/// ```
/// # See also
/// [`dhll_ln_gamma`] and [`davies_ln_gamma`].
///
/// # How it fits
///
/// It adds an ion-size term to [`dhll_ln_gamma`]. For stronger solutions use [`davies_ln_gamma`] or
/// [`pitzer_ln_gamma`]. The idea is the [Debye-Hueckel
/// theory](https://en.wikipedia.org/wiki/Debye%E2%80%93H%C3%BCckel_theory).
///
/// # References
///
/// Method: `docs/methods/electrolyte.md#edh_ln_gamma`. Not complete: no source named in the specs and none read.
pub fn edh_ln_gamma<T: Float>(a: T, ba: T, z_plus: u32, z_minus: u32, i: T) -> Result<T, Error> {
    let (a, zz, i) = debye(a, z_plus, z_minus, i)?;
    let ba = non_negative("ba", ba)?;
    let root = sqrt(i);
    value(-a * zz * (root / (1.0 + ba * root)))
}

/// `ln gamma` by the Davies equation: `-a z+ z- (sqrt(I) / (1 + sqrt(I)) - 0.3 I)`.
/// Tells you the mean activity logarithm of a salt in water with the Davies equation, for solutions
/// of medium strength.
///
/// # Usage
/// Without ion-specific parameters, up to about `I = 0.5` mol/kg (`I` relative to
/// 1 mol/kg). Some texts use 0.2 for 0.3. Inputs: see [`dhll_ln_gamma`]. No unit.
/// Source: C. W. Davies, *Ion Association* (1962) (`read: none`, `locator: missing`).
/// # Errors
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
/// # Examples
/// ```
/// use ricemath_activity::electrolyte::davies_ln_gamma;
/// assert_eq!(davies_ln_gamma(1.0_f64, 1, 1, 0.0).unwrap(), 0.0);
/// ```
/// # See also
/// [`dhll_ln_gamma`] and [`edh_ln_gamma`].
///
/// # How it fits
///
/// It needs no ion-specific parameter. For very dilute solutions use [`dhll_ln_gamma`]; for fitted
/// salts use [`pitzer_ln_gamma`]. The model is the [Davies
/// equation](https://en.wikipedia.org/wiki/Davies_equation).
///
/// # References
///
/// Method: `docs/methods/electrolyte.md#davies_ln_gamma`. Not complete: no source named in the specs and none read.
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
    let z_m = positive("z_m", f64::from(salt.z_m))?;
    let z_x = positive("z_x", f64::from(salt.z_x))?;
    let nu_m = positive("nu_m", f64::from(salt.nu_m))?;
    let nu_x = positive("nu_x", f64::from(salt.nu_x))?;
    if u64::from(salt.nu_m) * u64::from(salt.z_m) != u64::from(salt.nu_x) * u64::from(salt.z_x) {
        let (name, reason) = ("nu_x", "the salt must be neutral: nu_m z_m = nu_x z_x");
        return Err(Error::InvalidInput { name, reason });
    }
    let m = non_negative("molality", molality)?;
    if m == 0.0 {
        return Ok((0.0, 1.0));
    }
    let root = sqrt(0.5 * m * (nu_m * z_m * z_m + nu_x * z_x * z_x));
    let (zz, pairs, nu) = (z_m * z_x, nu_m * nu_x, nu_m + nu_x);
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
/// Tells you the mean activity logarithm of one salt in water with the Pitzer equation, when you
/// have fitted parameters.
///
/// # Usage
/// For one salt in one solvent with fitted parameters, in the range of their fit (`b` is
/// 1.2). Valid range: see [`PitzerSalt`]; `molality >= 0` in mol/kg. No unit.
/// Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
/// # Errors
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
/// # Examples
/// ```
/// use ricemath_activity::electrolyte::{PitzerSalt, pitzer_ln_gamma};
/// let salt = PitzerSalt { a_phi: 0.39_f64, beta0: 0.1, beta1: 0.2, c_phi: 0.0,
///     alpha: 2.0, z_m: 1, z_x: 1, nu_m: 1, nu_x: 1 };
/// assert_eq!(pitzer_ln_gamma(&salt, 0.0).unwrap(), 0.0);
/// ```
/// # See also
/// [`pitzer_osmotic_coefficient`] and [`davies_ln_gamma`].
///
/// # How it fits
///
/// Use [`pitzer_osmotic_coefficient`] for the osmotic coefficient of the same salt.
/// [`davies_ln_gamma`] needs no fitted parameters. The model is the [Pitzer
/// equations](https://en.wikipedia.org/wiki/Pitzer_equations).
///
/// # References
///
/// Method: `docs/methods/electrolyte.md#pitzer_ln_gamma`. Not complete: no source named in the specs and none read.
pub fn pitzer_ln_gamma<T: Float>(salt: &PitzerSalt<T>, molality: T) -> Result<T, Error> {
    value(pitzer(salt, molality)?.0)
}

/// The osmotic coefficient of the solution of one salt by the Pitzer equation.
/// Tells you the osmotic coefficient of one salt solution with the Pitzer equation. It is 1 at zero
/// molality.
///
/// # Usage
/// Inputs and range: see [`pitzer_ln_gamma`]. No unit; 1 at zero molality.
/// Source: K. S. Pitzer (1973) (`read: none`, `locator: missing`).
/// # Errors
/// [`Error::InvalidInput`] outside the range; [`Error::NoValue`] if the result is not finite.
/// # Examples
/// ```
/// use ricemath_activity::electrolyte::{PitzerSalt, pitzer_osmotic_coefficient};
/// let salt = PitzerSalt { a_phi: 0.39_f64, beta0: 0.1, beta1: 0.2, c_phi: 0.0,
///     alpha: 2.0, z_m: 1, z_x: 1, nu_m: 1, nu_x: 1 };
/// assert_eq!(pitzer_osmotic_coefficient(&salt, 0.0).unwrap(), 1.0);
/// ```
/// # See also
/// [`pitzer_ln_gamma`] gives the mean activity coefficient.
///
/// # How it fits
///
/// It uses the same salt data as [`pitzer_ln_gamma`]. The model is the [Pitzer
/// equations](https://en.wikipedia.org/wiki/Pitzer_equations).
///
/// # References
///
/// Method: `docs/methods/electrolyte.md#pitzer_osmotic_coefficient`. Not complete: no source named in the specs and none read.
pub fn pitzer_osmotic_coefficient<T: Float>(salt: &PitzerSalt<T>, molality: T) -> Result<T, Error> {
    value(pitzer(salt, molality)?.1)
}

#[rustfmt::skip]
#[path = "generated/electrolyte.rs"]
mod forms;
pub use forms::*;
