//! The original UNIFAC group-contribution model: activity coefficients and the excess Gibbs
//! energy from the groups of the components (caller parameters, `crate::Groups`).
//!
//! Status: planned. Row `UNIFAC-ORIGINAL` writes this module and its test file
//! `tests/unifac.rs`, and sets `status: implemented` in `spec/unifac.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub const fn unifac_work_len(n: usize, g: usize) -> usize        // 3 * g + n
//! pub fn unifac_ln_gamma<T: Float>(groups: &Groups<'_, T>, psi: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), Error>
//! pub fn unifac_gibbs_excess<T: Float>(groups: &Groups<'_, T>, psi: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64]) -> Result<T, Error>
//! pub(crate) fn residual<T: Float>(groups: &Groups<'_, T>, psi: &Interaction<'_, T>, t: f64, x: &[T], s: f64, work: &mut [f64])
//! ```
//!
//! `psi` holds `ln psi_mn = E_mn(t)` over the `m` main groups (`psi_mn = exp(-a_mn / t)`: put
//! `-a_mn` in its table `b`). `unifac_ln_gamma` writes `ln gamma_i` into `out`;
//! `unifac_gibbs_excess` gives `gE / (R t) = sum_i xn_i ln gamma_i` (the same computation,
//! then the sum in index order). `residual` is crate-internal: the module `unifac_dortmund`
//! calls it. It writes `ln gamma_i^R` into `work[3 g .. 3 g + n]` and uses `work[0 .. 3 g]` as
//! scratch.
//!
//! Input rules, checked first in this order (`n = groups.components()`,
//! `g = groups.subgroups()`): `psi`: `psi.count() == groups.main_groups()`, else
//! `Error::InvalidInput` with the name `"psi"`; `t` with `crate::error::positive`; `x` with
//! `crate::error::composition` (it returns the sum `s`); `work` at least `unifac_work_len(n, g)`
//! entries; only `unifac_ln_gamma`: `out` exactly `n`. Each result goes through
//! `crate::error::value`.
//!
//! Method, in `f64`, with `ln_t = libm::log(t)`, `xn_j = x_j / s`, `nu_ik` from
//! `groups.nu()[i * g + k]`, `R_k`, `Q_k` from `groups.r()`, `groups.q()`, and
//! `psi_mk = libm::exp(psi.eval(main_m, main_k, t, ln_t))` (`main` from `groups.main()`):
//!
//! ```text
//! r_i = sum_k nu_ik R_k;   q_i = sum_k nu_ik Q_k                         (k = 0, 1, ...)
//! group step for amounts N_k (writes ln Gamma_k):
//!   den = sum_k Q_k N_k;   Theta_k = (Q_k N_k) / den                   (work[0 .. g])
//!   D_k = sum_m Theta_m psi_mk                                          (work[g .. 2 g])
//!   ln Gamma_k = Q_k ((1 - ln D_k) - sum_m (Theta_m psi_km) / D_m)
//! residual: the group step with N_k = sum_j xn_j nu_jk, store ln Gamma_k in work[2 g .. 3 g];
//!   then for each component i: the group step with N_k = nu_ik (writes Theta and D again into
//!   work[0 .. 2 g]) and ln gamma_i^R = sum_k nu_ik (ln Gamma_k - ln Gamma_k^(i))
//! combinatorial: V_i = r_i / sum_j xn_j r_j;   F_i = q_i / sum_j xn_j q_j
//!   ln gamma_i^C = ((1 - V_i) + ln V_i) - (5 q_i) ((1 - V_i / F_i) + ln(V_i / F_i))
//! ln gamma_i = ln gamma_i^C + ln gamma_i^R
//! ```
//!
//! Compute `r_i`, `q_i`, the sums over `j` and the group values where they are used (no other
//! storage). Every sum starts at 0 and adds the terms in index order, each computed in the
//! order shown: the tolerance factors of the fixtures were measured for this order with a float
//! mirror (`tools/oracle/formulas.py`). Follow `src/wilson.rs` for the checks, the loops without
//! indexing (`iter`, `zip`, `get`, `chunks`) and the docs.
