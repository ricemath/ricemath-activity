//! The original UNIFAC group-contribution model: activity coefficients and the excess Gibbs
//! energy from the groups of the components (caller parameters, `crate::Groups`).
//!
//! The specification is in `spec/unifac.yaml` and the tests are in `tests/unifac.rs`.
//!
//! Signatures (the spec file holds the citations and validation routes):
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

use crate::error::{Error, composition, length, positive, value};
use crate::{Float, Groups, Interaction};

/// Scratch length `3 * g + n` in `f64` entries for either original UNIFAC function.
/// Tells you how long the work slice must be for the original UNIFAC functions. You need it before
/// you call them.
///
/// # Usage
/// Use the number of components `n` and subgroups `g` from [`Groups`] to size
/// the caller-owned `work` slice before evaluating the original UNIFAC model.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_activity::unifac::unifac_work_len(2, 3), 11);
/// ```
///
/// # See also
/// [`unifac_ln_gamma`] and [`unifac_gibbs_excess`] use this scratch length.
///
/// # How it fits
///
/// Call it with [`Groups::components`](crate::Groups::components) and
/// [`Groups::subgroups`](crate::Groups::subgroups). Then pass a slice of that length to
/// [`unifac_ln_gamma`] or [`unifac_gibbs_excess`]. The Dortmund functions use the same length.
/// Background: the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # References
///
/// Method: `docs/methods/unifac.md#unifac_work_len`. Complete.
#[must_use]
pub const fn unifac_work_len(n: usize, g: usize) -> usize {
    g.saturating_mul(3).saturating_add(n)
}
fn checked<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &[f64],
) -> Result<(f64, f64), Error> {
    length("psi", psi.count(), groups.main_groups(), true)?;
    let t = positive("t", t)?;
    let s = composition("x", x, groups.components())?;
    let need = unifac_work_len(groups.components(), groups.subgroups());
    length("work", work.len(), need, false)?;
    Ok((t, s))
}
// Group step: retain only Theta and D, in subgroup index order.
fn group_sums<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    amounts: impl Fn(usize) -> f64,
    theta: &mut [f64],
    d: &mut [f64],
) {
    let mut den = 0.0;
    for (k, &q) in groups.q().iter().enumerate() {
        den += q.to_f64() * amounts(k);
    }
    for (k, (v, &q)) in theta.iter_mut().zip(groups.q()).enumerate() {
        *v = (q.to_f64() * amounts(k)) / den;
    }
    let ln_t = libm::log(t);
    for (dk, &mk) in d.iter_mut().zip(groups.main()) {
        let mut acc = 0.0;
        for (&th, &mm) in theta.iter().zip(groups.main()) {
            acc += th * libm::exp(psi.eval(mm, mk, t, ln_t));
        }
        *dk = acc;
    }
}
fn group_gamma<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    theta: &[f64],
    d: &[f64],
    k: usize,
) -> f64 {
    let mk = groups.main().get(k).copied().unwrap_or(0);
    let mut acc = 0.0;
    for ((&th, &dm), &mm) in theta.iter().zip(d).zip(groups.main()) {
        acc += (th * libm::exp(psi.eval(mk, mm, t, libm::log(t)))) / dm;
    }
    groups.q().get(k).map_or(0.0, |q| q.to_f64())
        * ((1.0 - libm::log(d.get(k).copied().unwrap_or(0.0))) - acc)
}
/// Writes the shared group residual into `work[3*g..3*g+n]`; inputs are checked by callers.
pub(crate) fn residual<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    x: &[T],
    s: f64,
    work: &mut [f64],
) {
    let g = groups.subgroups();
    let (theta, rest) = work.split_at_mut(g);
    let (d, rest) = rest.split_at_mut(g);
    let (mix, out) = rest.split_at_mut(g);
    group_sums(
        groups,
        psi,
        t,
        |k| {
            let mut acc = 0.0;
            for (&xj, row) in x.iter().zip(groups.nu().chunks(g)) {
                acc += (xj.to_f64() / s) * row.get(k).map_or(0.0, |v| v.to_f64());
            }
            acc
        },
        theta,
        d,
    );
    for (k, v) in mix.iter_mut().enumerate() {
        *v = group_gamma(groups, psi, t, theta, d, k);
    }
    for (row, o) in groups.nu().chunks(g).zip(out) {
        group_sums(
            groups,
            psi,
            t,
            |k| row.get(k).map_or(0.0, |v| v.to_f64()),
            theta,
            d,
        );
        let mut acc = 0.0;
        for (k, (&nu, &gamma)) in row.iter().zip(mix.iter()).enumerate() {
            acc += nu.to_f64() * (gamma - group_gamma(groups, psi, t, theta, d, k));
        }
        *o = acc;
    }
}
fn sizes<T: Float>(groups: &Groups<'_, T>, row: &[T]) -> (f64, f64) {
    let (mut r, mut q) = (0.0, 0.0);
    for ((&nu, &rk), &qk) in row.iter().zip(groups.r()).zip(groups.q()) {
        r += nu.to_f64() * rk.to_f64();
        q += nu.to_f64() * qk.to_f64();
    }
    (r, q)
}
fn size_sums<T: Float>(groups: &Groups<'_, T>, x: &[T], s: f64) -> (f64, f64) {
    let (mut rs, mut qs) = (0.0, 0.0);
    for (&xj, row) in x.iter().zip(groups.nu().chunks(groups.subgroups())) {
        let (r, q) = sizes(groups, row);
        rs += (xj.to_f64() / s) * r;
        qs += (xj.to_f64() / s) * q;
    }
    (rs, qs)
}
fn combinatorial<T: Float>(groups: &Groups<'_, T>, row: &[T], rs: f64, qs: f64) -> f64 {
    let (r, q) = sizes(groups, row);
    let v = r / rs;
    let f = q / qs;
    ((1.0 - v) + libm::log(v)) - (5.0 * q) * ((1.0 - v / f) + libm::log(v / f))
}

/// Writes dimensionless `ln gamma_i = ln gamma_i^C + ln gamma_i^R` of original UNIFAC.
/// Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC
/// model. You need it when you know the groups of each molecule.
///
/// # Usage
///
/// Use original UNIFAC caller group parameters for activity logarithms.
/// Use Dortmund with its own parameters for a different combinatorial model.
/// `groups` supplies dimensionless subgroup sizes and counts; no parameter table is
/// included. `psi` holds dimensionless `ln psi` over the same main groups, not `psi`.
/// Use finite `t > 0` in K; `x` has `n = groups.components()` finite nonnegative
/// mole amounts with a finite positive sum, normalized internally; zeros are allowed.
/// `work` needs at least [`crate::unifac_work_len`]`(n, groups.subgroups())` f64 entries.
/// `out` has exactly `n` entries and receives infinite-dilution values for zero amounts.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `psi` with the wrong main-group count, nonpositive or
/// nonfinite `t`, `x` with the wrong length, negative/nonfinite entries or a
/// nonpositive/nonfinite sum, or a short `work` slice. Also for a wrong `out` length.
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
/// `out` is unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_activity::{unifac_ln_gamma, Groups, Interaction};
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let (mut work, mut out) = ([0.0; 4], [1.0]);
/// unifac_ln_gamma(&groups, &psi, 300.0, &[1.0], &mut work, &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
///
/// [`unifac_gibbs_excess`] returns the mixture excess energy.
/// [`unifac_dortmund_ln_gamma`](crate::unifac_dortmund_ln_gamma) uses the other combinatorial model.
/// [`crate::unifac_work_len`] sizes the scratch slice.
///
/// # How it fits
///
/// Build `groups` with [`Groups::new`](crate::Groups::new) and `psi` with
/// [`Interaction::new`](crate::Interaction::new). Size `work` with [`unifac_work_len`]. Use
/// [`unifac_dortmund_ln_gamma`](crate::unifac_dortmund_ln_gamma) for the modified model and
/// [`unifac_gibbs_excess`] for the energy. Method: [UNIFAC](https://en.wikipedia.org/wiki/UNIFAC),
/// a [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # References
///
/// Method: `docs/methods/unifac.md#unifac_ln_gamma`. Fredenslund and others (1975), Group-contribution estimation of activity coefficients in nonideal liquid mixtures, DOI 10.1002/aic.690210607: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.
pub fn unifac_ln_gamma<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let (t, s) = checked(groups, psi, t, x, work)?;
    length("out", out.len(), groups.components(), true)?;
    residual(groups, psi, t, x, s, work);
    let (rs, qs) = size_sums(groups, x, s);
    for ((o, row), &res) in out
        .iter_mut()
        .zip(groups.nu().chunks(groups.subgroups()))
        .zip(work.iter().skip(3 * groups.subgroups()))
    {
        *o = value(combinatorial(groups, row, rs, qs) + res)?;
    }
    Ok(())
}

/// Returns dimensionless `gE/(R t) = sum_i (x_i/sum(x)) ln gamma_i` of original UNIFAC.
/// Tells you the extra energy of a whole mixture compared with an ideal one, with the original
/// UNIFAC model. You need it for an energy check.
///
/// # Usage
///
/// Use original UNIFAC caller group parameters for dimensionless excess energy.
/// Use Dortmund with its own parameters for a different combinatorial model.
/// `groups` supplies dimensionless subgroup sizes and counts; no parameter table is
/// included. `psi` holds dimensionless `ln psi` over the same main groups, not `psi`.
/// Use finite `t > 0` in K; `x` has `n = groups.components()` finite nonnegative
/// mole amounts with a finite positive sum, normalized internally; zeros are allowed.
/// `work` needs at least [`crate::unifac_work_len`]`(n, groups.subgroups())` f64 entries.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `psi` with the wrong main-group count, nonpositive or
/// nonfinite `t`, `x` with the wrong length, negative/nonfinite entries or a
/// nonpositive/nonfinite sum, or a short `work` slice.
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
///
/// # Examples
/// ```
/// use ricemath_activity::{unifac_gibbs_excess, Groups, Interaction};
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let g = unifac_gibbs_excess(&groups, &psi, 300.0, &[1.0], &mut [0.0; 4]).unwrap();
/// assert_eq!(g, 0.0);
/// ```
///
/// # See also
///
/// [`unifac_ln_gamma`] returns individual activity logarithms.
/// [`unifac_dortmund_gibbs_excess`](crate::unifac_dortmund_gibbs_excess) uses the other combinatorial model.
/// [`crate::unifac_work_len`] sizes the scratch slice.
///
/// # How it fits
///
/// Use the same inputs as [`unifac_ln_gamma`]. For the temperature effect use
/// [`unifac_excess_enthalpy`](crate::unifac_derivatives::unifac_excess_enthalpy). Method:
/// [UNIFAC](https://en.wikipedia.org/wiki/UNIFAC), a [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # References
///
/// Method: `docs/methods/unifac.md#unifac_gibbs_excess`. Fredenslund and others (1975), Group-contribution estimation of activity coefficients in nonideal liquid mixtures, DOI 10.1002/aic.690210607: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.
pub fn unifac_gibbs_excess<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
) -> Result<T, Error> {
    let (t, s) = checked(groups, psi, t, x, work)?;
    residual(groups, psi, t, x, s, work);
    let (rs, qs) = size_sums(groups, x, s);
    let mut acc = 0.0;
    for ((&xi, row), &res) in x
        .iter()
        .zip(groups.nu().chunks(groups.subgroups()))
        .zip(work.iter().skip(3 * groups.subgroups()))
    {
        acc += (xi.to_f64() / s) * (combinatorial(groups, row, rs, qs) + res);
    }
    value(acc)
}

#[rustfmt::skip]
#[path = "generated/unifac.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::sizes;
    use crate::Groups;

    #[test]
    fn subgroup_sizes_are_positive_and_additive() {
        // Given two subgroup volumes, when counted together, then sizes add exactly.
        let groups = Groups::new(1, 1, &[2.0, 4.0], &[1.0, 2.0], &[0, 0], &[3.0, 2.0]).unwrap();
        assert_eq!(sizes(&groups, groups.nu()), (14.0, 7.0));
    }
}
