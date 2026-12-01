//! Vapor-liquid equilibrium by the modified Raoult law (ideal vapor, liquid activity
//! coefficients from any model of this crate): bubble pressure and dew pressure.
//!
//! Status: planned. Row `VLE-BUBBLE-DEW-MODIFIED-RAOULT` writes this module and its test file
//! `tests/vle.rs`, and sets `status: implemented` in `spec/vle.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub const DEW_STEPS: u32 = 200;
//! pub fn bubble_pressure<T: Float, F: FnMut(&[T], &mut [T]) -> Result<(), Error>>(psat: &[T], x: &[T], ln_gamma: F, y: &mut [T]) -> Result<T, Error>
//! pub fn dew_pressure<T: Float, F: FnMut(&[T], &mut [T]) -> Result<(), Error>>(psat: &[T], y: &[T], ln_gamma: F, work: &mut [T], x: &mut [T]) -> Result<T, Error>
//! ```
//!
//! `psat` holds the saturation pressures of the pure components at the temperature of the
//! model (Pa, or any one pressure unit; the result is in the same unit). `ln_gamma(x, out)`
//! writes `ln gamma_i` of the liquid composition `x` into `out` (for example a closure that
//! calls `crate::wilson::wilson_ln_gamma` at a fixed temperature); its error is passed on.
//! `bubble_pressure` gives `p` from the liquid amounts `x` and writes the vapor fractions into
//! `y`; `dew_pressure` gives `p` from the vapor amounts `y` and writes the liquid fractions
//! into `x`.
//!
//! Input rules, checked first in this order (`n = psat.len()`): `psat`: at least 1 entry, each
//! with `crate::error::positive` (name `"psat"`); bubble: `x` with
//! `crate::error::composition` (name `"x"`), `y` exactly `n` (name `"y"`); dew: `y` with
//! `crate::error::composition` (name `"y"`), `work` at least `n` (name `"work"`), `x` exactly
//! `n` (name `"x"`). The pressure goes through `crate::error::value`.
//!
//! Method of `bubble_pressure`, in `f64` (`s = sum x`):
//!
//! ```text
//! ln_gamma(x, y)                                    (y holds ln gamma_i for a moment)
//! p = sum_i ((x_i / s) exp(y_i)) psat_i             (i = 0, 1, ...; exp = libm::exp)
//! y_i = (((x_i / s) exp(y_i)) psat_i) / p           (rounded to T; after p)
//! ```
//!
//! Method of `dew_pressure`, in `f64` (`s = sum y`, `yn_i = y_i / s`, `eps = T::EPSILON`;
//! `x_i` and `work_i` are stored in `T`):
//!
//! ```text
//! p = 1 / (sum_i yn_i / psat_i);   x_i = (yn_i p) / psat_i
//! repeat at most DEW_STEPS times:
//!     ln_gamma(x, work)                             (work holds ln gamma_i)
//!     p_new = 1 / (sum_i yn_i / (exp(work_i) psat_i))
//!     x_new_i = (yn_i p_new) / (exp(work_i) psat_i);   dx = max_i |x_new_i - x_i|
//!     x = x_new
//!     if |p_new - p| <= 16 eps p_new and dx <= 16 eps: return p_new
//!     p = p_new
//! Error::NotConverged { steps: DEW_STEPS }
//! ```
//!
//! The stop rule tests `x` as well as `p`: near the solution `p` changes with the square of
//! the error of `x`. Every sum starts at 0 and adds the terms in index order, each computed in
//! the order shown: the tolerance factors of the fixtures were measured for this order with a
//! float mirror (`tools/oracle/formulas.py`), also for `f32` (the stored `x` and `ln gamma` are
//! then `f32` values). Follow `src/wilson.rs` for the checks and the docs.
