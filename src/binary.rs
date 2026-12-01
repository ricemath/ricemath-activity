//! Two-parameter models of a binary liquid mixture: Margules (two-parameter form) and van
//! Laar. Activity coefficients and the excess Gibbs energy.
//!
//! Status: planned. Row `BINARY-MARGULES-VAN-LAAR` writes this module and its test file
//! `tests/binary.rs`, and sets `status: implemented` in `spec/binary.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn margules_ln_gamma<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error>
//! pub fn margules_gibbs_excess<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error>
//! pub fn van_laar_ln_gamma<T: Float>(a12: T, a21: T, x1: T) -> Result<[T; 2], Error>
//! pub fn van_laar_gibbs_excess<T: Float>(a12: T, a21: T, x1: T) -> Result<T, Error>
//! ```
//!
//! `a12 = ln gamma_1` at infinite dilution of component 1 and `a21 = ln gamma_2` at infinite
//! dilution of component 2 (no unit); `x1` is the mole fraction of component 1 and
//! `x2 = 1 - x1`. The `ln_gamma` functions give `[ln gamma_1, ln gamma_2]`; the `gibbs_excess`
//! functions give `gE / (R t)`.
//!
//! Input rules, checked first in this order: `a12` and `a21` with `crate::error::finite`; only
//! van Laar: `a12` and `a21` both 0, or both not 0 with the same sign, else
//! `Error::InvalidInput` with the name `"a21"`; `x1`: finite and `0 <= x1 <= 1` (name `"x1"`).
//! Each result goes through `crate::error::value`.
//!
//! Method, in `f64`, with `x2 = 1 - x1`:
//!
//! ```text
//! Margules:  ln gamma_1 = (x2 x2) (a12 + (2 (a21 - a12)) x1)
//!            ln gamma_2 = (x1 x1) (a21 + (2 (a12 - a21)) x2)
//!            gE / (R t) = (x1 x2) (a21 x1 + a12 x2)
//! van Laar:  when a12 = a21 = 0 every result is 0; else d = a12 x1 + a21 x2,
//!            u = (a21 x2) / d, w = (a12 x1) / d
//!            ln gamma_1 = a12 (u u);   ln gamma_2 = a21 (w w)
//!            gE / (R t) = ((a12 a21) (x1 x2)) / d
//! ```
//!
//! Compute each term in the order shown: the tolerance factors of the fixtures were measured
//! for this order with a float mirror (`tools/oracle/formulas.py`). Follow `src/wilson.rs` for
//! the checks and the docs.
