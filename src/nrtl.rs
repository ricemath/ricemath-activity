//! The NRTL model (non-random two-liquid): activity coefficients and the excess Gibbs energy.
//!
//! Status: planned. Row `NRTL` writes this module and its test file `tests/nrtl.rs`, and sets
//! `status: implemented` in `spec/nrtl.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub const NRTL_WORK: usize = 2;
//! pub fn nrtl_ln_gamma<T: Float>(tau: &Interaction<'_, T>, alpha: &[T], t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), Error>
//! pub fn nrtl_gibbs_excess<T: Float>(tau: &Interaction<'_, T>, alpha: &[T], t: T, x: &[T]) -> Result<T, Error>
//! ```
//!
//! `tau` holds `tau_ij = E_ij(t)` (no unit; `crate::Interaction`), `alpha` the row-major
//! `n x n` non-randomness factors `alpha_ij`, `t` the temperature in K, `x` the mole amounts.
//! `nrtl_ln_gamma` writes `ln gamma_i` into `out`; `nrtl_gibbs_excess` gives `gE / (R t)`.
//!
//! Input rules, checked first in this order (`n = tau.count()`): `alpha`: length `n * n`, each
//! entry finite and at least 0 (`crate::error::length`, `crate::error::non_negative`; name
//! `"alpha"`); `t` with `crate::error::positive`; `x` with `crate::error::composition` (it
//! returns the sum `s`); only `nrtl_ln_gamma`: `work` at least `NRTL_WORK * n` entries
//! (`crate::error::length(.., false)`), `out` exactly `n` (`length(.., true)`). Each result goes
//! through `crate::error::value` (a value that is not finite gives `Error::NoValue`).
//!
//! Method, in `f64`, with `ln_t = libm::log(t)`, `tau_ij = tau.eval(i, j, t, ln_t)`,
//! `G_ij = libm::exp(-(alpha_ij * tau_ij))` and `xn_k = x_k / s` (recompute `tau` and `G` where
//! they are used; store only `S` and `C`):
//!
//! ```text
//! S_j = sum_k xn_k G_kj;   C_j = sum_k (xn_k tau_kj) G_kj            (k = 0, 1, ...)
//! ln gamma_i = C_i / S_i + sum_j ((xn_j G_ij) / S_j) (tau_ij - C_j / S_j)   (start: C_i / S_i)
//! gE / (R t) = sum_i (xn_i C_i) / S_i
//! ```
//!
//! Store `S_j` in `work[j]` and `C_j` in `work[n + j]`. Every sum starts at 0 (the sum of
//! `ln gamma_i` starts at `C_i / S_i`) and adds the terms in index order, each computed in the
//! order shown: the tolerance factors of the fixtures were measured for this order with a float
//! mirror (`tools/oracle/formulas.py`). Follow `src/wilson.rs` for the checks, the loops without
//! indexing (`iter`, `zip`, `get`) and the docs.
