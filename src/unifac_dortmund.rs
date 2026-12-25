//! The modified UNIFAC model (Dortmund): the combinatorial part with `r_i^(3/4)` and the
//! residual part of the original UNIFAC with temperature-dependent group interactions.
//!
//! The specification is in `spec/unifac_dortmund.yaml` and the tests are in
//! `tests/unifac_dortmund.rs`. This model depends on the original UNIFAC model: it calls
//! `crate::unifac::residual` and `crate::unifac::unifac_work_len`.
//!
//! Signatures (the spec file holds the citations and validation routes):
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

use crate::error::{Error, composition, length, positive, value};
use crate::unifac::{residual, unifac_work_len};
use crate::{Float, Groups, Interaction};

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
    length(
        "work",
        work.len(),
        unifac_work_len(groups.components(), groups.subgroups()),
        false,
    )?;
    Ok((t, s))
}

fn sizes<T: Float>(groups: &Groups<'_, T>, row: &[T]) -> (f64, f64) {
    let (mut r, mut q) = (0.0, 0.0);
    for ((&nu, &rk), &qk) in row.iter().zip(groups.r()).zip(groups.q()) {
        r += nu.to_f64() * rk.to_f64();
        q += nu.to_f64() * qk.to_f64();
    }
    (r, q)
}

fn size_sums<T: Float>(groups: &Groups<'_, T>, x: &[T], s: f64) -> (f64, f64, f64) {
    let (mut rs, mut qs, mut ws) = (0.0, 0.0, 0.0);
    for (&xj, row) in x.iter().zip(groups.nu().chunks(groups.subgroups())) {
        let (r, q) = sizes(groups, row);
        let r34 = libm::pow(r, 0.75);
        rs += (xj.to_f64() / s) * r;
        qs += (xj.to_f64() / s) * q;
        ws += (xj.to_f64() / s) * r34;
    }
    (rs, qs, ws)
}

fn combinatorial<T: Float>(groups: &Groups<'_, T>, row: &[T], sums: (f64, f64, f64)) -> f64 {
    let (r, q) = sizes(groups, row);
    let (rs, qs, ws) = sums;
    let v = r / rs;
    let f = q / qs;
    let w = libm::pow(r, 0.75) / ws;
    ((1.0 - w) + libm::log(w)) - (5.0 * q) * ((1.0 - v / f) + libm::log(v / f))
}

/// Writes dimensionless Dortmund `ln gamma_i = ln gamma_i^C + ln gamma_i^R`.
/// Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC
/// model. You need it when you know the groups of each molecule.
///
/// # Usage
///
/// Use Dortmund caller group parameters for activity logarithms.
/// Use original UNIFAC with its own parameters for a different combinatorial model.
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
/// use ricemath_activity::{unifac_dortmund_ln_gamma, Groups, Interaction};
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let (mut work, mut out) = ([0.0; 4], [1.0]);
/// unifac_dortmund_ln_gamma(&groups, &psi, 300.0, &[1.0], &mut work, &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
///
/// [`unifac_dortmund_gibbs_excess`] returns the mixture excess energy.
/// [`unifac_ln_gamma`](crate::unifac_ln_gamma) uses the other combinatorial model.
/// [`crate::unifac_work_len`] sizes the scratch slice.
///
/// # How it fits
///
/// Use it like [`unifac_ln_gamma`](crate::unifac_ln_gamma), with the same groups, table and work
/// slice size ([`unifac_work_len`]). Use [`unifac_dortmund_gibbs_excess`] for the whole mixture.
/// Method: [UNIFAC](https://en.wikipedia.org/wiki/UNIFAC), a [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # References
///
/// Method: `docs/methods/unifac_dortmund.md#unifac_dortmund_ln_gamma`. Weidlich and Gmehling (1987), A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity, Industrial & Engineering Chemistry Research, DOI 10.1021/ie00067a018: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.
pub fn unifac_dortmund_ln_gamma<T: Float>(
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
    let sums = size_sums(groups, x, s);
    for ((o, row), &res) in out
        .iter_mut()
        .zip(groups.nu().chunks(groups.subgroups()))
        .zip(work.iter().skip(3 * groups.subgroups()))
    {
        *o = value(combinatorial(groups, row, sums) + res)?;
    }
    Ok(())
}

/// Returns dimensionless Dortmund `gE/(R t) = sum_i (x_i/sum(x)) ln gamma_i`.
/// Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund
/// UNIFAC model. You need it for an energy check.
///
/// # Usage
///
/// Use Dortmund caller group parameters for dimensionless excess energy.
/// Use original UNIFAC with its own parameters for a different combinatorial model.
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
/// use ricemath_activity::{unifac_dortmund_gibbs_excess, Groups, Interaction};
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let g = unifac_dortmund_gibbs_excess(&groups, &psi, 300.0, &[1.0], &mut [0.0; 4]).unwrap();
/// assert_eq!(g, 0.0);
/// ```
///
/// # See also
///
/// [`unifac_dortmund_ln_gamma`] returns individual activity logarithms.
/// [`unifac_gibbs_excess`](crate::unifac_gibbs_excess) uses the other combinatorial model.
/// [`crate::unifac_work_len`] sizes the scratch slice.
///
/// # How it fits
///
/// Use the same inputs as [`unifac_dortmund_ln_gamma`]. The original model has
/// [`unifac_gibbs_excess`](crate::unifac_gibbs_excess). Method:
/// [UNIFAC](https://en.wikipedia.org/wiki/UNIFAC), a [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # References
///
/// Method: `docs/methods/unifac_dortmund.md#unifac_dortmund_gibbs_excess`. Weidlich and Gmehling (1987), A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity, Industrial & Engineering Chemistry Research, DOI 10.1021/ie00067a018: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.
pub fn unifac_dortmund_gibbs_excess<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
) -> Result<T, Error> {
    let (t, s) = checked(groups, psi, t, x, work)?;
    residual(groups, psi, t, x, s, work);
    let sums = size_sums(groups, x, s);
    let mut acc = 0.0;
    for ((&xi, row), &res) in x
        .iter()
        .zip(groups.nu().chunks(groups.subgroups()))
        .zip(work.iter().skip(3 * groups.subgroups()))
    {
        acc += (xi.to_f64() / s) * (combinatorial(groups, row, sums) + res);
    }
    value(acc)
}
