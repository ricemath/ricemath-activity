//! Liquid-phase activity coefficient models for `f32` and `f64`.
//!
//! Release 0.1 holds the Wilson, NRTL, UNIQUAC, original UNIFAC and modified UNIFAC
//! (Dortmund) models, the regular solution model (Scatchard-Hildebrand, alone and with the
//! Flory-Huggins term), the two-parameter Margules and van Laar models of a binary mixture,
//! and the bubble and dew pressure by the modified Raoult law. Each model gives the natural
//! logarithms of the activity coefficients and the excess Gibbs energy `gE / (R t)`. Every
//! function is generic over the sealed trait [`Float`] and returns a value or an [`Error`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`wilson`] is written, with the shared parameter types [`Interaction`]
//! and [`Groups`]. Each other function module holds the description of the functions that a
//! row writes; functions are called by their module path, for example
//! `ricemath_activity::nrtl::nrtl_ln_gamma`.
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
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod groups;
mod interaction;

pub mod binary;
pub mod nrtl;
pub mod regular;
pub mod unifac;
pub mod unifac_dortmund;
pub mod uniquac;
pub mod vle;
pub mod wilson;

pub use error::Error;
pub use float::Float;
pub use groups::Groups;
pub use interaction::Interaction;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use wilson::{WILSON_WORK, wilson_gibbs_excess, wilson_ln_gamma};

/// The molar gas constant `R` in J/(mol K): the product of the exact SI values of the
/// Avogadro and Boltzmann constants.
pub const GAS_CONSTANT: f64 = 8.314_462_618_153_24;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
