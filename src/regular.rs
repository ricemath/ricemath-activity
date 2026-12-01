//! The regular solution model (Scatchard-Hildebrand), alone and with the Flory-Huggins
//! combinatorial term: activity coefficients and the excess Gibbs energy.
//!
//! Status: planned. Row `REGULAR-SOLUTION` writes this module and its test file
//! `tests/regular.rs`, and sets `status: implemented` in `spec/regular.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn regular_ln_gamma<T: Float>(v: &[T], delta: &[T], t: T, x: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn regular_gibbs_excess<T: Float>(v: &[T], delta: &[T], t: T, x: &[T]) -> Result<T, Error>
//! pub fn regular_flory_huggins_ln_gamma<T: Float>(v: &[T], delta: &[T], t: T, x: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn regular_flory_huggins_gibbs_excess<T: Float>(v: &[T], delta: &[T], t: T, x: &[T]) -> Result<T, Error>
//! ```
//!
//! `v` holds the liquid molar volumes in m^3/mol, `delta` the solubility parameters in
//! Pa^(1/2), `t` the temperature in K, `x` the mole amounts. The `ln_gamma` functions write
//! `ln gamma_i` into `out`; the `gibbs_excess` functions give `gE / (R t)`, with
//! `R = crate::GAS_CONSTANT` (J/(mol K)). No work slice is needed.
//!
//! Input rules, checked first in this order (`n = v.len()`): `v`: at least 1 entry, each with
//! `crate::error::positive` (name `"v"`); `delta`: length `n`, each with
//! `crate::error::non_negative` (name `"delta"`); `t` with `crate::error::positive`; `x` with
//! `crate::error::composition` (it returns the sum `s`); `out` exactly `n`
//! (`crate::error::length`). Each result goes through `crate::error::value`.
//!
//! Method, in `f64`, with `xn_j = x_j / s`:
//!
//! ```text
//! vbar = sum_j xn_j v_j;   vd = sum_j (xn_j v_j) delta_j;   dbar = vd / vbar    (j = 0, 1, ...)
//! rt = GAS_CONSTANT * t;   dd_i = delta_i - dbar
//! regular:        ln gamma_i = (v_i (dd_i dd_i)) / rt
//!                 gE / (R t) = (sum_i (xn_i v_i)(dd_i dd_i)) / rt
//! Flory-Huggins:  ln gamma_i = (v_i (dd_i dd_i)) / rt + ((ln(v_i / vbar) + 1) - v_i / vbar)
//!                 gE / (R t) = (sum_i (xn_i v_i)(dd_i dd_i)) / rt + sum_i xn_i ln(v_i / vbar)
//! ```
//!
//! Every sum starts at 0 and adds the terms in index order, each computed in the order shown:
//! the tolerance factors of the fixtures were measured for this order with a float mirror
//! (`tools/oracle/formulas.py`). Follow `src/wilson.rs` for the checks and the docs.
