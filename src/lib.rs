//! Liquid-phase activity coefficient models for `f32` and `f64`.
//!
//! Release 0.1 holds the Wilson, NRTL, UNIQUAC, original UNIFAC and modified UNIFAC
//! (Dortmund) models, the regular solution model (Scatchard-Hildebrand, alone and with the
//! Flory-Huggins term), the two-parameter Margules and van Laar models of a binary mixture,
//! and the bubble and dew pressure by the modified Raoult law. Each model gives the natural
//! logarithms of the activity coefficients and the excess Gibbs energy `gE / (R t)`. Every
//! function is generic over the sealed trait [`Float`] and returns a value or an [`Error`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Every model function of release 0.1 is re-exported at the crate root (for example
//! `ricemath_activity::nrtl_ln_gamma`) and is also reachable by its module path. The
//! derivative functions (for example `nrtl::nrtl_ln_gamma_dn`) are reachable only by their
//! module path. The shared parameter types are [`Interaction`] and [`Groups`]. C, WebAssembly,
//! Go, Python, MATLAB, Perl and Excel bindings exist in the repository as separate, unpublished
//! packages; this crate is the Rust core. Not included: parameter tables, ideal-vapor
//! corrections beyond the modified Raoult law, and liquid-liquid equilibrium.
//!
//! Citations: the model specs in `spec/` cite their sources with `read: none` and
//! `locator: missing`; no equation, page or table number is claimed. Shared items
//! ([`Float`], [`Error`], [`Interaction`], [`Groups`], work-size constants) have no source
//! text and cite none. Precision: published-coefficient formulas compute in `f64` and round
//! once to the caller type; shared types and constants are not applicable to rounding.
//!
//! All parameters are caller inputs: the crate holds no table of published model or group
//! parameters. Temperatures are in K; compositions are mole amounts (a function uses
//! `x_i / sum(x)`). The functions compute in `f64` also for `f32` arguments and round the
//! result.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a function
//! that needs scratch space takes a caller `work` slice. All transcendental math goes through
//! `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_activity::{Interaction, wilson_gibbs_excess, wilson_ln_gamma};
//! // ln Lambda_ij = a_ij + b_ij / t
//! let a = [0.0_f64, -0.3, 0.2, 0.0];
//! let b = [0.0, -150.0, -420.0, 0.0];
//! let lambda = Interaction::new(2, &a, &b, &[], &[]).unwrap();
//! let x = [0.4, 0.6];
//! let (mut work, mut ln_gamma) = ([0.0; 2], [0.0; 2]);
//! wilson_ln_gamma(&lambda, 350.0, &x, &mut work, &mut ln_gamma).unwrap();
//! let g = wilson_gibbs_excess(&lambda, 350.0, &x).unwrap();
//! assert!((x[0] * ln_gamma[0] + x[1] * ln_gamma[1] - g).abs() < 1e-15);
//! ```
//!
//! Every function is at the crate root:
//!
//! ```
//! use ricemath_activity::{
//!     Groups, Interaction, bubble_pressure, dew_pressure, margules_ln_gamma, nrtl_ln_gamma,
//!     regular_flory_huggins_ln_gamma, regular_ln_gamma, unifac_dortmund_ln_gamma,
//!     unifac_ln_gamma, uniquac_ln_gamma, van_laar_ln_gamma, wilson_ln_gamma,
//! };
//! let x = [0.4_f64, 0.6];
//! assert_eq!(margules_ln_gamma(0.0, 0.0, x[0]).unwrap(), [0.0, 0.0]);
//! assert_eq!(van_laar_ln_gamma(0.0, 0.0, x[0]).unwrap(), [0.0, 0.0]);
//! let _ = (
//!     wilson_ln_gamma::<f64> as usize,
//!     nrtl_ln_gamma::<f64> as usize,
//!     uniquac_ln_gamma::<f64> as usize,
//!     unifac_ln_gamma::<f64> as usize,
//!     unifac_dortmund_ln_gamma::<f64> as usize,
//!     regular_ln_gamma::<f64> as usize,
//!     regular_flory_huggins_ln_gamma::<f64> as usize,
//! );
//! type Gamma = fn(&[f64], &mut [f64]) -> Result<(), ricemath_activity::Error>;
//! let _ = (bubble_pressure::<f64, Gamma> as usize, dew_pressure::<f64, Gamma> as usize);
//! let _: Option<(Interaction<'_, f64>, Groups<'_, f64>)> = None;
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod groups;
mod interaction;
mod number;
#[cfg(feature = "simd")]
#[cfg_attr(
    target_arch = "aarch64",
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod binary;
pub mod derivatives_n;
pub mod derivatives_t;
pub mod electrolyte;
pub mod nrtl;
pub mod regular;
pub mod uncertain;
pub mod uncertain_binary;
mod uncertain_core;
pub mod uncertain_electrolyte;
pub mod unifac;
pub mod unifac_derivatives;
pub mod unifac_dortmund;
pub mod uniquac;
pub mod vle;
pub mod wilson;

pub use error::Error;
pub use float::Float;
pub use groups::Groups;
pub use interaction::Interaction;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the functions and the work constants.
pub use batch::*;
pub use binary::{
    margules_gibbs_excess, margules_gibbs_excess_ratio, margules_ln_gamma, margules_ln_gamma_ratio,
    van_laar_gibbs_excess, van_laar_gibbs_excess_ratio, van_laar_ln_gamma, van_laar_ln_gamma_ratio,
};
pub use nrtl::{NRTL_WORK, nrtl_gibbs_excess, nrtl_gibbs_excess_ratio, nrtl_ln_gamma};
pub use regular::{
    regular_flory_huggins_gibbs_excess, regular_flory_huggins_gibbs_excess_ratio,
    regular_flory_huggins_ln_gamma, regular_gibbs_excess, regular_gibbs_excess_ratio,
    regular_ln_gamma,
};
pub use unifac::{unifac_gibbs_excess, unifac_ln_gamma, unifac_work_len};
pub use unifac_dortmund::{unifac_dortmund_gibbs_excess, unifac_dortmund_ln_gamma};
pub use uniquac::{
    UNIQUAC_WORK, uniquac_gibbs_excess, uniquac_gibbs_excess_ratio, uniquac_ln_gamma,
};
pub use vle::{DEW_STEPS, bubble_pressure, dew_pressure};
pub use wilson::{WILSON_WORK, wilson_gibbs_excess, wilson_gibbs_excess_ratio, wilson_ln_gamma};

/// The molar gas constant `R` in J/(mol K): the product of the exact SI values of the
/// Avogadro and Boltzmann constants.
///
/// Domain: a finite positive physical constant; errors: not applicable.
/// Precision: stored as f64; no caller input or rounding policy applies.
/// Source: SI product stated above; read: none; locator: missing.
///
/// # Examples
/// ```
/// assert!(ricemath_activity::GAS_CONSTANT.is_finite());
/// assert!(ricemath_activity::GAS_CONSTANT > 0.0);
/// ```
pub const GAS_CONSTANT: f64 = 8.314_462_618_153_24;

/// The crate version, from `Cargo.toml`.
/// Units, numeric domain, errors and numeric precision: not applicable (a string).
/// Source: Cargo package metadata; read: direct; locator: `Cargo.toml [package]`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_activity::VERSION, env!("CARGO_PKG_VERSION"));
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
