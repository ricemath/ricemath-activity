//! Temperature and composition derivatives of UNIFAC and Dortmund UNIFAC.
//!
//! Derived by the product and quotient rules from the module docs of `unifac` and
//! `unifac_dortmund`; no source text read (`read: none`, `locator: missing`).
//! ```text
//! The combinatorial part has no temperature dependence. With Theta_k, D_k from the group
//! step and E_dot = dE/dT of the checked Interaction temperature form:
//!   D_dot_k = sum_m Theta_m psi_mk E_dot_mk
//!   ln Gamma_dot_k = Q_k(-D_dot_k/D_k - sum_m Theta_m psi_km (E_dot_km - D_dot_m/D_m)/D_m)
//!   ln gamma_dot_i = sum_k nu_ik (ln Gamma_dot_k - ln Gamma_dot_k^(i))
//! hE = -R T^2 sum_i xn_i ln gamma_dot_i, J/mol.
//! Composition (s d xn_m/dN_j = delta_mj - xn_m, t fixed): dN_k = nu_jk - Nbar_k,
//!   dTheta_k = (Q_k dN_k - Theta_k sum_l Q_l dN_l)/den, dD_k = sum_m dTheta_m psi_mk,
//!   dlnGamma_k = Q_k(-dD_k/D_k - sum_m (dTheta_m psi_km/D_m - Theta_m psi_km dD_m/D_m^2)),
//!   residual: sum_k nu_ik dlnGamma_k (the pure-component step is constant).
//! Combinatorial: dR=r_j-Rs, dQ=q_j-Qs, dV=-V dR/Rs, U=V/F, dU=U(dQ/Qs-dR/Rs);
//!   original: (1/V-1)dV-5q_i(1/U-1)dU;
//!   Dortmund: W=r_i^0.75/Ws, dW=-W(r_j^0.75-Ws)/Ws, (1/W-1)dW-5q_i(1/U-1)dU.
//! ```
//! Calculations and scratch are f64 with one final rounding per result. Sums run in index
//! order. The model functions are not called or changed.

use crate::error::{Error, composition, length, positive, value};
use crate::{Float, GAS_CONSTANT, Groups, Interaction};

/// Scratch length `7 * g` in `f64` entries for the UNIFAC temperature derivatives.
/// Tells you how long the work slice must be for the UNIFAC temperature derivatives. You need it
/// before you call them.
///
/// # Usage
/// Use the number of subgroups `g` from [`Groups`] to size `work` for the functions
/// [`unifac_ln_gamma_dt`], [`unifac_excess_enthalpy`] and their Dortmund forms.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_activity::unifac_derivatives::unifac_dt_work_len(3), 21);
/// ```
///
/// # See also
/// [`unifac_dn_work_len`] sizes the composition derivative scratch.
///
/// # How it fits
///
/// Use the result to size `work` for [`unifac_ln_gamma_dt`] and [`unifac_excess_enthalpy`].
/// [`unifac_dn_work_len`] sizes the other derivative functions. Background: the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # References
///
/// Method: `docs/methods/unifac_derivatives.md#unifac_dt_work_len`. Complete.
#[must_use]
pub const fn unifac_dt_work_len(g: usize) -> usize {
    7 * g
}

/// Scratch length `6 * g` in `f64` entries for the UNIFAC composition derivatives.
/// Tells you how long the work slice must be for the UNIFAC composition derivatives. You need it
/// before you call them.
///
/// # Usage
/// Use the number of subgroups `g` from [`Groups`] to size `work` for
/// [`unifac_ln_gamma_dn`] and [`unifac_dortmund_ln_gamma_dn`].
///
/// # Examples
/// ```
/// assert_eq!(ricemath_activity::unifac_derivatives::unifac_dn_work_len(3), 18);
/// ```
///
/// # See also
/// [`unifac_dt_work_len`] sizes the temperature derivative scratch.
///
/// # How it fits
///
/// Use the result to size `work` for [`unifac_ln_gamma_dn`]. [`unifac_dt_work_len`] sizes the
/// temperature derivative functions. Background: the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # References
///
/// Method: `docs/methods/unifac_derivatives.md#unifac_dn_work_len`. Complete.
#[must_use]
pub const fn unifac_dn_work_len(g: usize) -> usize {
    6 * g
}

fn num<T: Float>(v: &T) -> f64 {
    v.to_f64()
}
fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(0.0)
}

fn checked<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    need: usize,
    work: &[f64],
) -> Result<(f64, f64), Error> {
    length("psi", psi.count(), groups.main_groups(), true)?;
    let t = positive("t", t)?;
    let s = composition("x", x, groups.components())?;
    length("work", work.len(), need, false)?;
    Ok((t, s))
}

/// Theta, D and `D_dot` of a group step for the amounts.
fn step<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    amounts: impl Fn(usize) -> f64,
    parts: (&mut [f64], &mut [f64], &mut [f64]),
) {
    let (theta, d, dd) = parts;
    let ln_t = libm::log(t);
    let mut den = 0.0;
    for (k, q) in groups.q().iter().enumerate() {
        den += num(q) * amounts(k);
    }
    for (k, (v, q)) in theta.iter_mut().zip(groups.q()).enumerate() {
        *v = (num(q) * amounts(k)) / den;
    }
    for ((dk, ddk), &mk) in d.iter_mut().zip(dd.iter_mut()).zip(groups.main()) {
        let (mut a, mut b) = (0.0, 0.0);
        for (&th, &mm) in theta.iter().zip(groups.main()) {
            let p = th * libm::exp(psi.eval(mm, mk, t, ln_t));
            a += p;
            b += p * psi.eval_dt(mm, mk, t);
        }
        *dk = a;
        *ddk = b;
    }
}

fn gamma_dot<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    parts: (&[f64], &[f64], &[f64]),
    k: usize,
) -> f64 {
    let (theta, d, dd) = parts;
    let mk = groups.main().get(k).copied().unwrap_or(0);
    let ln_t = libm::log(t);
    let mut acc = 0.0;
    for (((&th, &dm), &ddm), &mm) in theta.iter().zip(d).zip(dd).zip(groups.main()) {
        let p = th * libm::exp(psi.eval(mk, mm, t, ln_t));
        acc += (p * (psi.eval_dt(mk, mm, t) - ddm / dm)) / dm;
    }
    groups.q().get(k).map_or(0.0, num) * ((-at(dd, k) / at(d, k)) - acc)
}

fn dt_setup<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &[f64],
    out_len: Option<usize>,
) -> Result<(f64, f64), Error> {
    let need = unifac_dt_work_len(groups.subgroups());
    let (t, s) = checked(groups, psi, t, x, need, work)?;
    if let Some(len) = out_len {
        length("out", len, groups.components(), true)?;
    }
    Ok((t, s))
}

/// Fills `work[0..3g]` with the mixture step and `work[6g..7g]` with its group derivatives.
fn mixture_dot<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    x: &[T],
    s: f64,
    work: &mut [f64],
) {
    let g = groups.subgroups();
    let (mix, rest) = work.split_at_mut(3 * g);
    let (_, tail) = rest.split_at_mut(3 * g);
    let (theta, rest) = mix.split_at_mut(g);
    let (d, dd) = rest.split_at_mut(g);
    step(
        groups,
        psi,
        t,
        |k| {
            let mut acc = 0.0;
            for (xj, row) in x.iter().zip(groups.nu().chunks(g)) {
                acc += (num(xj) / s) * row.get(k).map_or(0.0, num);
            }
            acc
        },
        (theta, d, dd),
    );
    for (k, v) in tail.iter_mut().enumerate().take(g) {
        *v = gamma_dot(groups, psi, t, (theta, d, dd), k);
    }
}

fn component_dot<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    row: &[T],
    work: &mut [f64],
) -> f64 {
    let g = groups.subgroups();
    let (_, rest) = work.split_at_mut(3 * g);
    let (pure, tail) = rest.split_at_mut(3 * g);
    let (theta, rest) = pure.split_at_mut(g);
    let (d, dd) = rest.split_at_mut(g);
    step(
        groups,
        psi,
        t,
        |k| row.get(k).map_or(0.0, num),
        (theta, d, dd),
    );
    let mut acc = 0.0;
    for (k, nu) in row.iter().enumerate() {
        acc += num(nu) * (at(tail, k) - gamma_dot(groups, psi, t, (theta, d, dd), k));
    }
    acc
}

fn dt_value<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    x: &[T],
    s: f64,
    work: &mut [f64],
    i: usize,
) -> f64 {
    if i == 0 {
        mixture_dot(groups, psi, t, x, s, work);
    }
    let row = groups.nu().chunks(groups.subgroups()).nth(i).unwrap_or(&[]);
    component_dot(groups, psi, t, row, work)
}

/// Writes `d ln gamma_i / dT` in 1/K for original UNIFAC at fixed mole amounts.
/// Tells you how fast each original UNIFAC activity logarithm changes when the temperature rises by
/// one kelvin.
///
/// # Usage
/// The inputs are those of [`crate::unifac_ln_gamma`]; `psi` holds `ln psi` through the
/// checked Interaction temperature form, so `E_dot` is its derivative in 1/K. `work` needs at
/// least [`unifac_dt_work_len`]`(g)` f64 entries. `out` has exactly `n` entries.
/// The combinatorial part does not depend on `t`. Zero amounts are allowed.
/// All calculations use f64 before rounding to T.
///
/// # Errors
/// [`Error::InvalidInput`] for `psi` with the wrong main-group count, invalid `t` or `x`,
/// short `work` or a wrong `out` length, in this order.
/// [`Error::NoValue`] for a nonfinite calculation or a result outside T's range.
/// `out` is unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_activity::{Groups, Interaction, unifac_derivatives::unifac_ln_gamma_dt};
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let mut out = [1.0];
/// unifac_ln_gamma_dt(&groups, &psi, 300.0, &[1.0], &mut [0.0; 7], &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
/// [`unifac_excess_enthalpy`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// Call it with the inputs of [`unifac_ln_gamma`](crate::unifac_ln_gamma), with `work` sized by
/// [`unifac_dt_work_len`]. [`unifac_excess_enthalpy`] turns the derivatives into a heat of mixing.
/// Background: the [Gibbs-Helmholtz
/// equation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation).
///
/// # References
///
/// Method: `docs/methods/unifac_derivatives.md#unifac_ln_gamma_dt`. Fredenslund and others (1975), Group-contribution estimation of activity coefficients in nonideal liquid mixtures, AIChE Journal, DOI 10.1002/aic.690210607: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn unifac_ln_gamma_dt<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let (t, s) = dt_setup(groups, psi, t, x, work, Some(out.len()))?;
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = value(dt_value(groups, psi, t, x, s, work, i))?;
    }
    Ok(())
}

/// Molar excess enthalpy in J/mol for original UNIFAC, at fixed mole amounts.
/// Tells you the heat that mixing takes up or gives out with the original UNIFAC model, in J/mol.
///
/// # Usage
/// The inputs are those of [`unifac_ln_gamma_dt`]; `work` needs at least
/// [`unifac_dt_work_len`]`(g)` f64 entries. The result is molar, independent of the amount
/// scale. All calculations use f64 before rounding to T.
///
/// # Errors
/// [`Error::InvalidInput`] for the faults of [`unifac_ln_gamma_dt`] except `out`.
/// [`Error::NoValue`] for a nonfinite calculation or a result outside T's range.
/// Every component derivative must be finite, including zero-amount components.
///
/// # Examples
/// ```
/// use ricemath_activity::{Groups, Interaction, unifac_derivatives::unifac_excess_enthalpy};
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let h = unifac_excess_enthalpy(&groups, &psi, 300.0, &[1.0], &mut [0.0; 7]).unwrap();
/// assert_eq!(h, 0.0);
/// ```
///
/// # See also
/// [`unifac_ln_gamma_dt`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// It uses the result of [`unifac_ln_gamma_dt`] through the Gibbs-Helmholtz relation `hE = -R T^2
/// sum_i x_i d ln gamma_i / dT`. Read the [excess
/// enthalpy](https://en.wikipedia.org/wiki/Excess_molar_quantity) as the heat of mixing, in J/mol.
///
/// # References
///
/// Method: `docs/methods/unifac_derivatives.md#unifac_excess_enthalpy`. Fredenslund and others (1975), Group-contribution estimation of activity coefficients in nonideal liquid mixtures, AIChE Journal, DOI 10.1002/aic.690210607: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn unifac_excess_enthalpy<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
) -> Result<T, Error> {
    let (t, s) = dt_setup(groups, psi, t, x, work, None)?;
    let mut acc = 0.0;
    for (i, xi) in x.iter().enumerate() {
        let derivative = dt_value(groups, psi, t, x, s, work, i);
        value::<f64>(derivative)?;
        acc += (num(xi) / s) * derivative;
    }
    value(((-GAS_CONSTANT * t) * t) * acc)
}

/// Writes `d ln gamma_i / dT` in 1/K for Dortmund UNIFAC at fixed mole amounts.
/// Tells you how fast each Dortmund UNIFAC activity logarithm changes when the temperature rises by
/// one kelvin.
///
/// # Usage
/// The inputs are those of [`crate::unifac_dortmund_ln_gamma`]. The residual part equals the
/// original model and the combinatorial part does not depend on `t`, so the result has the
/// rules of [`unifac_ln_gamma_dt`]. `work` needs at least [`unifac_dt_work_len`]`(g)` f64
/// entries. `out` has exactly `n` entries.
///
/// # Errors
/// [`Error::InvalidInput`] for `psi` with the wrong main-group count, invalid `t` or `x`,
/// short `work` or a wrong `out` length, in this order.
/// [`Error::NoValue`] for a nonfinite calculation or a result outside T's range.
/// `out` is unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_activity::{Groups, Interaction, unifac_derivatives::unifac_dortmund_ln_gamma_dt};
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let mut out = [1.0];
/// unifac_dortmund_ln_gamma_dt(&groups, &psi, 300.0, &[1.0], &mut [0.0; 7], &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
/// [`unifac_dortmund_excess_enthalpy`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// Call it with the inputs of [`unifac_dortmund_ln_gamma`](crate::unifac_dortmund_ln_gamma), with
/// `work` sized by [`unifac_dt_work_len`]. [`unifac_dortmund_excess_enthalpy`] turns the
/// derivatives into a heat of mixing. Background: the [Gibbs-Helmholtz
/// equation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation).
///
/// # References
///
/// Method: `docs/methods/unifac_derivatives.md#unifac_dortmund_ln_gamma_dt`. Weidlich and Gmehling (1987), A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity, Industrial & Engineering Chemistry Research, DOI 10.1021/ie00067a018: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn unifac_dortmund_ln_gamma_dt<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    unifac_ln_gamma_dt(groups, psi, t, x, work, out)
}

/// Molar excess enthalpy in J/mol for Dortmund UNIFAC, at fixed mole amounts.
/// Tells you the heat that mixing takes up or gives out with the Dortmund UNIFAC model, in J/mol.
///
/// # Usage
/// The inputs are those of [`unifac_dortmund_ln_gamma_dt`]; `work` needs at least
/// [`unifac_dt_work_len`]`(g)` f64 entries. The result is molar.
///
/// # Errors
/// [`Error::InvalidInput`] for the faults of [`unifac_dortmund_ln_gamma_dt`] except `out`.
/// [`Error::NoValue`] for a nonfinite calculation or a result outside T's range.
///
/// # Examples
/// ```
/// use ricemath_activity::{Groups, Interaction};
/// use ricemath_activity::unifac_derivatives::unifac_dortmund_excess_enthalpy;
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let h = unifac_dortmund_excess_enthalpy(&groups, &psi, 300.0, &[1.0], &mut [0.0; 7]).unwrap();
/// assert_eq!(h, 0.0);
/// ```
///
/// # See also
/// [`unifac_dortmund_ln_gamma_dt`] uses the same temperature model and scratch length.
///
/// # How it fits
///
/// It uses the result of [`unifac_dortmund_ln_gamma_dt`] through the Gibbs-Helmholtz relation `hE =
/// -R T^2 sum_i x_i d ln gamma_i / dT`. Read the [excess
/// enthalpy](https://en.wikipedia.org/wiki/Excess_molar_quantity) as the heat of mixing, in J/mol.
///
/// # References
///
/// Method: `docs/methods/unifac_derivatives.md#unifac_dortmund_excess_enthalpy`. Weidlich and Gmehling (1987), A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity, Industrial & Engineering Chemistry Research, DOI 10.1021/ie00067a018: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn unifac_dortmund_excess_enthalpy<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
) -> Result<T, Error> {
    unifac_excess_enthalpy(groups, psi, t, x, work)
}

struct Sizes {
    rs: f64,
    qs: f64,
    ws: f64,
}

fn size_pair<T: Float>(groups: &Groups<'_, T>, row: &[T]) -> (f64, f64) {
    let (mut r, mut q) = (0.0, 0.0);
    for ((nu, rk), qk) in row.iter().zip(groups.r()).zip(groups.q()) {
        r += num(nu) * num(rk);
        q += num(nu) * num(qk);
    }
    (r, q)
}

fn size_sums<T: Float>(groups: &Groups<'_, T>, x: &[T], s: f64) -> Sizes {
    let mut z = Sizes {
        rs: 0.0,
        qs: 0.0,
        ws: 0.0,
    };
    for (xj, row) in x.iter().zip(groups.nu().chunks(groups.subgroups())) {
        let (r, q) = size_pair(groups, row);
        z.rs += (num(xj) / s) * r;
        z.qs += (num(xj) / s) * q;
        z.ws += (num(xj) / s) * libm::pow(r, 0.75);
    }
    z
}

fn comb_dn<T: Float>(groups: &Groups<'_, T>, z: &Sizes, dortmund: bool, pair: (&[T], &[T])) -> f64 {
    let (r, q) = size_pair(groups, pair.0);
    let (rj, qj) = size_pair(groups, pair.1);
    let (dr, dq) = (rj - z.rs, qj - z.qs);
    let v = r / z.rs;
    let u = v / (q / z.qs);
    let du = u * (dq / z.qs - dr / z.rs);
    let second = (5.0 * q) * ((1.0 / u - 1.0) * du);
    let first = if dortmund {
        let w = libm::pow(r, 0.75) / z.ws;
        let dw = -w * ((libm::pow(rj, 0.75) - z.ws) / z.ws);
        (1.0 / w - 1.0) * dw
    } else {
        let dv = -v * (dr / z.rs);
        (1.0 / v - 1.0) * dv
    };
    first - second
}

/// Fills `work[3g..6g]` (dTheta, dD, dlnGamma) for the perturbation `j`.
fn dn_column<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    j: &[T],
    work: &mut [f64],
) {
    let g = groups.subgroups();
    let ln_t = libm::log(t);
    let (state, rest) = work.split_at_mut(3 * g);
    let (theta, rest2) = state.split_at_mut(g);
    let (d, nbar) = rest2.split_at_mut(g);
    let (dth, rest) = rest.split_at_mut(g);
    let (dd, dg) = rest.split_at_mut(g);
    let (mut den, mut sum_q) = (0.0, 0.0);
    for (k, q) in groups.q().iter().enumerate() {
        den += num(q) * at(nbar, k);
        sum_q += num(q) * (j.get(k).map_or(0.0, num) - at(nbar, k));
    }
    for (k, (v, q)) in dth.iter_mut().zip(groups.q()).enumerate() {
        let dn = j.get(k).map_or(0.0, num) - at(nbar, k);
        *v = (num(q) * dn - at(theta, k) * sum_q) / den;
    }
    for (dk, &mk) in dd.iter_mut().zip(groups.main()) {
        let mut acc = 0.0;
        for (&dm, &mm) in dth.iter().zip(groups.main()) {
            acc += dm * libm::exp(psi.eval(mm, mk, t, ln_t));
        }
        *dk = acc;
    }
    for (k, slot) in dg.iter_mut().enumerate() {
        let mk = groups.main().get(k).copied().unwrap_or(0);
        let mut acc = 0.0;
        for (((&dm, &th), (&dm_d, &d_m)), &mm) in dth
            .iter()
            .zip(theta.iter())
            .zip(dd.iter().zip(d.iter()))
            .zip(groups.main())
        {
            let p = libm::exp(psi.eval(mk, mm, t, ln_t));
            acc += (dm * p) / d_m - ((th * p) * dm_d) / (d_m * d_m);
        }
        *slot = groups.q().get(k).map_or(0.0, num) * ((-at(dd, k) / at(d, k)) - acc);
    }
}

fn dn_state<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: f64,
    x: &[T],
    s: f64,
    work: &mut [f64],
) {
    let g = groups.subgroups();
    let (state, _) = work.split_at_mut(3 * g);
    let (theta, rest) = state.split_at_mut(g);
    let (d, nbar) = rest.split_at_mut(g);
    let mut den = 0.0;
    for (k, (b, q)) in nbar.iter_mut().zip(groups.q()).enumerate() {
        let mut acc = 0.0;
        for (xj, row) in x.iter().zip(groups.nu().chunks(g)) {
            acc += (num(xj) / s) * row.get(k).map_or(0.0, num);
        }
        *b = acc;
        den += num(q) * acc;
    }
    for (th, (b, q)) in theta.iter_mut().zip(nbar.iter().zip(groups.q())) {
        *th = (num(q) * *b) / den;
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

fn dn_run<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
    dortmund: bool,
) -> Result<(), Error> {
    let g = groups.subgroups();
    let n = groups.components();
    let (t, s) = checked(groups, psi, t, x, unifac_dn_work_len(g), work)?;
    length("out", out.len(), n * n, true)?;
    let z = size_sums(groups, x, s);
    dn_state(groups, psi, t, x, s, work);
    for (j, jrow) in groups.nu().chunks(g).enumerate() {
        dn_column(groups, psi, t, jrow, work);
        for (i, irow) in groups.nu().chunks(g).enumerate() {
            let mut acc = comb_dn(groups, &z, dortmund, (irow, jrow));
            for (k, nu) in irow.iter().enumerate() {
                acc += num(nu) * at(work, 5 * g + k);
            }
            if let Some(slot) = out.get_mut(i * n + j) {
                *slot = value(acc)?;
            }
        }
    }
    Ok(())
}

/// The matrix `s d(ln gamma_i)/d(N_j)` of original UNIFAC at `N = x`, row-major.
/// Tells you how each original UNIFAC activity logarithm changes when you add a little of one
/// component. The result is a matrix, row by row.
///
/// # Usage
/// The inputs are those of [`crate::unifac_ln_gamma`]; `t` is fixed and `s = sum(x)`.
/// `work` needs at least [`unifac_dn_work_len`]`(g)` f64 entries and `out` has exactly
/// `n * n` entries: `out[i * n + j]` is `s d(ln gamma_i)/d(N_j)`. The chain rule is applied
/// to the module-doc formula with `psi` fixed. No step divides by `x_i`; zero amounts are
/// allowed. All calculations use f64 before rounding to T.
///
/// # Errors
/// [`Error::InvalidInput`] for `psi` with the wrong main-group count, invalid `t` or `x`,
/// short `work`, then `out` whose length is not `n * n`.
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
/// `out` is unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_activity::{Groups, Interaction, unifac_derivatives::unifac_ln_gamma_dn};
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let mut out = [1.0];
/// unifac_ln_gamma_dn(&groups, &psi, 300.0, &[1.0], &mut [0.0; 6], &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
/// [`unifac_dortmund_ln_gamma_dn`] uses the other combinatorial model.
/// [`unifac_ln_gamma_dt`] gives the temperature derivative.
///
/// # How it fits
///
/// Call it with the inputs of [`unifac_ln_gamma`](crate::unifac_ln_gamma), with `work` sized by
/// [`unifac_dn_work_len`]. The Dortmund model has [`unifac_dortmund_ln_gamma_dn`]. Background: the
/// [activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient) and its
/// [derivative](https://en.wikipedia.org/wiki/Derivative).
///
/// # References
///
/// Method: `docs/methods/unifac_derivatives.md#unifac_ln_gamma_dn`. Fredenslund and others (1975), Group-contribution estimation of activity coefficients in nonideal liquid mixtures, AIChE Journal, DOI 10.1002/aic.690210607: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn unifac_ln_gamma_dn<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    dn_run(groups, psi, t, x, work, out, false)
}

/// The matrix `s d(ln gamma_i)/d(N_j)` of Dortmund UNIFAC at `N = x`, row-major.
/// Tells you how each Dortmund UNIFAC activity logarithm changes when you add a little of one
/// component. The result is a matrix, row by row.
///
/// # Usage
/// The inputs are those of [`crate::unifac_dortmund_ln_gamma`]; `t` is fixed and
/// `s = sum(x)`. `work` needs at least [`unifac_dn_work_len`]`(g)` f64 entries and `out`
/// has exactly `n * n` entries: `out[i * n + j]` is `s d(ln gamma_i)/d(N_j)`. Zero amounts
/// are allowed. All calculations use f64 before rounding to T.
///
/// # Errors
/// [`Error::InvalidInput`] for `psi` with the wrong main-group count, invalid `t` or `x`,
/// short `work`, then `out` whose length is not `n * n`.
/// [`Error::NoValue`] for a nonfinite result or one outside the output type's range.
/// `out` is unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_activity::{Groups, Interaction};
/// use ricemath_activity::unifac_derivatives::unifac_dortmund_ln_gamma_dn;
/// let groups = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
/// let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
/// let mut out = [1.0];
/// unifac_dortmund_ln_gamma_dn(&groups, &psi, 300.0, &[1.0], &mut [0.0; 6], &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
/// [`unifac_ln_gamma_dn`] uses the other combinatorial model.
/// [`unifac_dortmund_ln_gamma_dt`] gives the temperature derivative.
///
/// # How it fits
///
/// Call it with the inputs of [`unifac_dortmund_ln_gamma`](crate::unifac_dortmund_ln_gamma), with
/// `work` sized by [`unifac_dn_work_len`]. The original model has [`unifac_ln_gamma_dn`].
/// Background: the [activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient) and
/// its [derivative](https://en.wikipedia.org/wiki/Derivative).
///
/// # References
///
/// Method: `docs/methods/unifac_derivatives.md#unifac_dortmund_ln_gamma_dn`. Weidlich and Gmehling (1987), A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity, Industrial & Engineering Chemistry Research, DOI 10.1021/ie00067a018: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn unifac_dortmund_ln_gamma_dn<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    dn_run(groups, psi, t, x, work, out, true)
}
