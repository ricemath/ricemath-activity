//! The UNIQUAC model (universal quasi-chemical): activity coefficients and the excess Gibbs
//! energy, with the coordination number `z = 10`.
//!
//! Status: planned. Row `UNIQUAC` writes this module and its test file `tests/uniquac.rs`, and
//! sets `status: implemented` in `spec/uniquac.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub const UNIQUAC_WORK: usize = 1;
//! pub fn uniquac_ln_gamma<T: Float>(r: &[T], q: &[T], tau: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), Error>
//! pub fn uniquac_gibbs_excess<T: Float>(r: &[T], q: &[T], tau: &Interaction<'_, T>, t: T, x: &[T]) -> Result<T, Error>
//! ```
//!
//! `r` and `q` hold the volume and area parameters of the components, `tau` holds
//! `ln tau_ij = E_ij(t)` (`crate::Interaction`), `t` is the temperature in K, `x` the mole
//! amounts. `uniquac_ln_gamma` writes `ln gamma_i` into `out`; `uniquac_gibbs_excess` gives
//! `gE / (R t)`.
//!
//! Input rules, checked first in this order (`n = tau.count()`): `r`: length `n`, each entry
//! with `crate::error::positive` (name `"r"`); `q`: the same (name `"q"`); `t` with
//! `crate::error::positive`; `x` with `crate::error::composition` (it returns the sum `s`);
//! only `uniquac_ln_gamma`: `work` at least `UNIQUAC_WORK * n` entries, `out` exactly `n`
//! (`crate::error::length`). Each result goes through `crate::error::value`.
//!
//! Method, in `f64`, with `ln_t = libm::log(t)`, `tau_ij = libm::exp(tau.eval(i, j, t, ln_t))`
//! and `xn_k = x_k / s` (recompute `tau_ij` where it is used):
//!
//! ```text
//! rbar = sum_j xn_j r_j;   qbar = sum_j xn_j q_j                   (j = 0, 1, ...)
//! theta_j = (xn_j q_j) / qbar
//! T_i = sum_j theta_j tau_ji                                       (store T_i in work[i])
//! l_i = 5 (r_i - q_i) - (r_i - 1);   L = sum_j xn_j l_j
//! phi_i = r_i / rbar;   th_i = q_i / qbar
//! comb_i = ((ln phi_i + (5 q_i) ln(th_i / phi_i)) + l_i) - phi_i L
//! res_i = q_i ((1 - ln T_i) - sum_j (theta_j tau_ij) / T_j)
//! ln gamma_i = comb_i + res_i
//! gE / (R t) = sum_i xn_i (ln phi_i + (5 q_i) ln(th_i / phi_i)) - sum_i (q_i xn_i) ln T_i
//! ```
//!
//! `phi_i` and `th_i` are the ratios `Phi_i / x_i` and `theta_i / x_i`, so a component with
//! `x_i = 0` gets its value at infinite dilution with no division by 0. Every sum starts at 0
//! and adds the terms in index order, each computed in the order shown: the tolerance factors
//! of the fixtures were measured for this order with a float mirror
//! (`tools/oracle/formulas.py`). Follow `src/wilson.rs` for the checks, the loops without
//! indexing and the docs.
