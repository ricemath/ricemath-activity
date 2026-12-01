//! The modified UNIFAC model (Dortmund): the combinatorial part with `r_i^(3/4)` and the
//! residual part of the original UNIFAC with temperature-dependent group interactions.
//!
//! Status: planned. Row `UNIFAC-DORTMUND` writes this module and its test file
//! `tests/unifac_dortmund.rs`, and sets `status: implemented` in `spec/unifac_dortmund.yaml`.
//! Nothing else is in this file yet. The row depends on row `UNIFAC-ORIGINAL`: it calls
//! `crate::unifac::residual` and `crate::unifac::unifac_work_len`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn unifac_dortmund_ln_gamma<T: Float>(groups: &Groups<'_, T>, psi: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), Error>
//! pub fn unifac_dortmund_gibbs_excess<T: Float>(groups: &Groups<'_, T>, psi: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64]) -> Result<T, Error>
//! ```
//!
//! `psi` holds `ln psi_mn = E_mn(t)` over the main groups. The Dortmund form
//! `psi_mn = exp(-(a_mn + b_mn t + c_mn t^2) / t)` maps to the tables of `crate::Interaction`
//! as `a = -b_mn`, `b = -a_mn`, `f = -c_mn`. The caller gives the Dortmund `R_k` and `Q_k` in
//! `crate::Groups`. `unifac_dortmund_gibbs_excess` gives `gE / (R t) = sum_i xn_i ln gamma_i`.
//!
//! Input rules: the same as `crate::unifac` (in this order `psi`, `t`, `x`, `work` with
//! `crate::unifac::unifac_work_len(n, g)` entries, then `out` for the `ln_gamma` function).
//!
//! Method, in `f64`: call `crate::unifac::residual(groups, psi, t, x, s, work)` first (it
//! writes `ln gamma_i^R` into `work[3 g .. 3 g + n]`), then add the combinatorial part:
//!
//! ```text
//! r_i = sum_k nu_ik R_k;   q_i = sum_k nu_ik Q_k;   r34_i = libm::pow(r_i, 0.75)
//! V_i = r_i / sum_j xn_j r_j;   F_i = q_i / sum_j xn_j q_j;   W_i = r34_i / sum_j xn_j r34_j
//! ln gamma_i^C = ((1 - W_i) + ln W_i) - (5 q_i) ((1 - V_i / F_i) + ln(V_i / F_i))
//! ln gamma_i = ln gamma_i^C + ln gamma_i^R
//! ```
//!
//! Every sum starts at 0 and adds the terms in index order, each computed in the order shown:
//! the tolerance factors of the fixtures were measured for this order with a float mirror
//! (`tools/oracle/formulas.py`). Follow `src/wilson.rs` for the checks and the docs.
