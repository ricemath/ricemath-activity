//! The UNIQUAC model (universal quasi-chemical): activity coefficients and the excess Gibbs
//! energy, with the coordination number `z = 10`.
//!
//! The specification is in `spec/uniquac.yaml`. Design points G2, G4, G5 and G7 of
//! `PLAN.md`.
//!
//! `r` and `q` are the volume and area parameters. With `tau_ij = exp(E_ij(t))` (the table
//! of [`Interaction`] holds `ln tau_ij`), `ln_t = ln t` and the mole fractions
//! `xn_i = x_i / sum(x)`:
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
//! `x_i = 0` gets its value at infinite dilution with no division by 0. The factor `5` is
//! `z / 2`. Every sum starts at 0 and adds the terms in index order; each term is computed
//! in the order shown, in `f64`. `tau_ij` is recomputed where it is used. The tolerance
//! factors of the fixtures were measured for this order with a float mirror
//! (`tools/oracle/formulas.py`). An `exp` above the largest `f64` gives a value that is not
//! finite, and the function returns [`Error::NoValue`].

use crate::error::{Error, composition, length, positive, value};
use crate::float::Float;
use crate::interaction::Interaction;

/// `f64` entries of the work slice per component: one `T_i` (`n` in all).
///
/// [`uniquac_ln_gamma`] stores `T_i = sum_j theta_j tau_ji` (no unit) at index `i`. The
/// slice must hold at least [`UNIQUAC_WORK`] `* n` entries. [`uniquac_gibbs_excess`] takes
/// no work slice.
///
/// # Errors
///
/// This constant does not fail. [`uniquac_ln_gamma`] returns [`Error::InvalidInput`] when
/// `work` is shorter than [`UNIQUAC_WORK`] `* n`.
///
/// # Examples
///
/// ```
/// use ricemath_activity::uniquac::UNIQUAC_WORK;
/// // two components need UNIQUAC_WORK * 2 entries
/// assert_eq!(UNIQUAC_WORK * 2, 2);
/// ```
pub const UNIQUAC_WORK: usize = 1;

/// Temperature, composition sum, `rbar`, `qbar` and `L` of one call (all `f64`).
struct Terms {
    t: f64,
    ln_t: f64,
    s: f64,
    r_bar: f64,
    q_bar: f64,
    sum_ell: f64,
}

/// The `f64` value at `index`, or 0 when the index is past the slice.
fn entry<T: Float>(values: &[T], index: usize) -> f64 {
    values.get(index).map_or(0.0, |v| v.to_f64())
}

/// The work entry at `index`, or 0 when the index is past the slice.
fn stored(work: &[f64], index: usize) -> f64 {
    work.get(index).copied().unwrap_or(0.0)
}

/// Checks one parameter slice: length `n`, then each entry finite and greater than 0.
fn check_positive<T: Float>(name: &'static str, values: &[T], n: usize) -> Result<(), Error> {
    length(name, values.len(), n, true)?;
    for &item in values {
        positive(name, item)?;
    }
    Ok(())
}

/// The shared checks, in module-doc order: `r`, `q`, `t`, `x`. Returns `(t, s)`.
fn checked<T: Float>(r: &[T], q: &[T], n: usize, t: T, x: &[T]) -> Result<(f64, f64), Error> {
    check_positive("r", r, n)?;
    check_positive("q", q, n)?;
    let t = positive("t", t)?;
    let s = composition("x", x, n)?;
    Ok((t, s))
}

/// `l_i = 5 (r_i - q_i) - (r_i - 1)`, with `5 = z / 2`.
const fn parameter_l(volume_i: f64, area_i: f64) -> f64 {
    5.0 * (volume_i - area_i) - (volume_i - 1.0)
}

/// `ln phi + (5 q) ln(th / phi)`, the size part of the combinatorial term.
fn size_term(phi: f64, th: f64, area_i: f64) -> f64 {
    libm::log(phi) + (5.0 * area_i) * libm::log(th / phi)
}

/// Mole fraction `x_index / s`.
fn fraction<T: Float>(x: &[T], s: f64, index: usize) -> f64 {
    entry(x, index) / s
}

/// `rbar` and `qbar`: both sums start at 0 and add `j = 0, 1, ...` in one pass.
fn bars<T: Float>(r: &[T], q: &[T], x: &[T], s: f64) -> (f64, f64) {
    let mut r_bar = 0.0;
    let mut q_bar = 0.0;
    for (j, &xj) in x.iter().enumerate() {
        let xn = xj.to_f64() / s;
        r_bar += xn * entry(r, j);
        q_bar += xn * entry(q, j);
    }
    (r_bar, q_bar)
}

/// `L = sum_j xn_j l_j`.
fn sum_l<T: Float>(r: &[T], q: &[T], x: &[T], s: f64) -> f64 {
    let mut acc = 0.0;
    for (j, &xj) in x.iter().enumerate() {
        let xn = xj.to_f64() / s;
        acc += xn * parameter_l(entry(r, j), entry(q, j));
    }
    acc
}

/// The scalars used by both functions. `L` does not depend on `tau`.
fn terms_of<T: Float>(r: &[T], q: &[T], t: f64, x: &[T], s: f64) -> Terms {
    let (r_bar, q_bar) = bars(r, q, x, s);
    Terms {
        t,
        ln_t: libm::log(t),
        s,
        r_bar,
        q_bar,
        sum_ell: sum_l(r, q, x, s),
    }
}

/// `theta_j = (xn_j q_j) / qbar`.
fn theta<T: Float>(q: &[T], x: &[T], terms: &Terms, j: usize) -> f64 {
    (fraction(x, terms.s, j) * entry(q, j)) / terms.q_bar
}

/// `tau_ij = exp(E_ij(t))`.
fn tau_of<T: Float>(tau: &Interaction<'_, T>, i: usize, j: usize, terms: &Terms) -> f64 {
    libm::exp(tau.eval(i, j, terms.t, terms.ln_t))
}

/// `phi_i = r_i / rbar` and `th_i = q_i / qbar`.
fn ratios<T: Float>(r: &[T], q: &[T], terms: &Terms, i: usize) -> (f64, f64) {
    (entry(r, i) / terms.r_bar, entry(q, i) / terms.q_bar)
}

/// `T_i = sum_j theta_j tau_ji`.
fn segment<T: Float>(tau: &Interaction<'_, T>, q: &[T], x: &[T], terms: &Terms, i: usize) -> f64 {
    let mut acc = 0.0;
    for (j, _) in x.iter().enumerate() {
        acc += theta(q, x, terms, j) * tau_of(tau, j, i, terms);
    }
    acc
}

/// Writes `T_i` into `work[i]`.
fn store_segments<T: Float>(
    tau: &Interaction<'_, T>,
    q: &[T],
    x: &[T],
    terms: &Terms,
    work: &mut [f64],
) {
    for (i, slot) in work.iter_mut().enumerate().take(x.len()) {
        *slot = segment(tau, q, x, terms, i);
    }
}

/// `res_i = q_i ((1 - ln T_i) - sum_j (theta_j tau_ij) / T_j)`.
fn residual<T: Float>(
    tau: &Interaction<'_, T>,
    q: &[T],
    x: &[T],
    work: &[f64],
    terms: &Terms,
    i: usize,
) -> f64 {
    let mut acc = 0.0;
    for (j, _) in x.iter().enumerate() {
        acc += (theta(q, x, terms, j) * tau_of(tau, i, j, terms)) / stored(work, j);
    }
    entry(q, i) * ((1.0 - libm::log(stored(work, i))) - acc)
}

/// `ln gamma_i = comb_i + res_i` from `T_j` already stored in `work`.
fn ln_gamma_at<T: Float>(
    r: &[T],
    q: &[T],
    tau: &Interaction<'_, T>,
    x: &[T],
    work: &[f64],
    terms: &Terms,
    i: usize,
) -> f64 {
    let (phi, th) = ratios(r, q, terms, i);
    let area_i = entry(q, i);
    let ell = parameter_l(entry(r, i), area_i);
    let comb = (size_term(phi, th, area_i) + ell) - phi * terms.sum_ell;
    comb + residual(tau, q, x, work, terms, i)
}

/// The natural logarithms of the activity coefficients of the UNIQUAC model (no unit).
/// Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in
/// size and shape. You need it when you have UNIQUAC numbers.
///
/// # Usage
///
/// Use molecular volume and area parameters for activity logarithms;
/// use UNIFAC instead when parameters are supplied per subgroup. `r` and `q`
/// each have `n = tau.count()` finite positive dimensionless entries. `tau` holds
/// dimensionless `ln tau`, not `tau`. Use finite `t > 0` in K, not Celsius.
/// `x` has `n` finite nonnegative mole amounts with a finite positive sum,
/// normalized internally. Zero amounts are allowed, including infinite dilution.
/// `work` needs at least [`UNIQUAC_WORK`]` * n` f64 entries; `out` has length `n`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `r` or `q` with the wrong length or nonpositive/nonfinite
/// entries, nonpositive/nonfinite `t`, or `x` with the wrong length, negative/nonfinite
/// entries or a nonpositive/nonfinite sum. Also for short `work` or wrong `out` length.
/// [`Error::NoValue`] for a nonfinite result (including exponential overflow) or one
/// outside the output type's range. `out` is unspecified on error.
///
/// # Examples
///
/// ```
/// use ricemath_activity::{uniquac_ln_gamma, Interaction};
/// let a = [0.0_f64, -0.3, 0.2, 0.0];
/// let b = [0.0, -150.0, -420.0, 0.0];
/// let r = [2.1, 0.92];
/// let q = [1.97, 1.4];
/// let tau = Interaction::new(2, &a, &b, &[], &[]).unwrap();
/// let (mut work, mut out) = ([0.0; 2], [0.0; 2]); // work length UNIQUAC_WORK * n
/// uniquac_ln_gamma(
///     &r,
///     &q,
///     &tau,
///     350.0,
///     &[0.0, 1.0],
///     &mut work,
///     &mut out,
/// )
/// .unwrap();
/// assert_eq!(out[1], 0.0); // the pure component
/// ```
///
/// # See also
///
/// [`uniquac_gibbs_excess`] returns the mixture excess energy.
/// [`crate::unifac_ln_gamma`] uses subgroup parameters.
///
/// # How it fits
///
/// Make `tau` with [`Interaction::new`](crate::Interaction::new). Use [`uniquac_gibbs_excess`] for
/// the whole mixture. Group-based [`unifac_ln_gamma`](crate::unifac_ln_gamma) uses the same
/// two-part idea. Method: [UNIQUAC](https://en.wikipedia.org/wiki/UNIQUAC).
pub fn uniquac_ln_gamma<T: Float>(
    r: &[T],
    q: &[T],
    tau: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let n = tau.count();
    let (t, s) = checked(r, q, n, t, x)?;
    length("work", work.len(), UNIQUAC_WORK * n, false)?;
    length("out", out.len(), n, true)?;
    let terms = terms_of(r, q, t, x, s);
    store_segments(tau, q, x, &terms, work);
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = value(ln_gamma_at(r, q, tau, x, work, &terms, i))?;
    }
    Ok(())
}

/// `f64` scratch entries per component for [`uniquac_ln_gamma_dn`]: one `T_i` (`n` in all).
///
/// The slice must hold at least [`UNIQUAC_DN_WORK`] `* n` entries.
///
/// # Errors
///
/// This constant does not fail. [`uniquac_ln_gamma_dn`] returns [`Error::InvalidInput`]
/// when `work` is shorter than [`UNIQUAC_DN_WORK`] `* n`.
///
/// # Examples
///
/// ```
/// use ricemath_activity::uniquac::UNIQUAC_DN_WORK;
/// assert_eq!(UNIQUAC_DN_WORK * 2, 2);
/// ```
pub const UNIQUAC_DN_WORK: usize = 1;

/// `s d(theta_j)/dN_k = (delta_jk q_j - theta_j q_k) / qbar`.
fn d_theta<T: Float>(q: &[T], x: &[T], terms: &Terms, j: usize, k: usize) -> f64 {
    let first = if j == k { entry(q, j) } else { 0.0 };
    (first - theta(q, x, terms, j) * entry(q, k)) / terms.q_bar
}

/// `s d(T_i)/dN_k = sum_j d(theta_j)/dN_k tau_ji`.
fn d_segment<T: Float>(
    tau: &Interaction<'_, T>,
    q: &[T],
    x: &[T],
    terms: &Terms,
    i: usize,
    k: usize,
) -> f64 {
    let mut acc = 0.0;
    for (j, _) in x.iter().enumerate() {
        acc += d_theta(q, x, terms, j, k) * tau_of(tau, j, i, terms);
    }
    acc
}

/// `s d(ln gamma_i)/dN_k`: the chain rule on `comb_i + res_i`.
fn d_ln_gamma_at<T: Float>(
    r: &[T],
    q: &[T],
    tau: &Interaction<'_, T>,
    x: &[T],
    work: &[f64],
    terms: &Terms,
    (i, k): (usize, usize),
) -> f64 {
    let (phi, th) = ratios(r, q, terms, i);
    let area_i = entry(q, i);
    let d_phi = -phi * ((entry(r, k) - terms.r_bar) / terms.r_bar);
    let d_th = -th * ((entry(q, k) - terms.q_bar) / terms.q_bar);
    let d_big_l = parameter_l(entry(r, k), entry(q, k)) - terms.sum_ell;
    let d_comb = ((d_phi / phi + (5.0 * area_i) * (d_th / th - d_phi / phi))
        - d_phi * terms.sum_ell)
        - phi * d_big_l;
    let mut acc = d_segment(tau, q, x, terms, i, k) / stored(work, i);
    for (j, _) in x.iter().enumerate() {
        let big_t = stored(work, j);
        let tau_ij = tau_of(tau, i, j, terms);
        let first = (d_theta(q, x, terms, j, k) * tau_ij) / big_t;
        let second = ((theta(q, x, terms, j) * tau_ij) * d_segment(tau, q, x, terms, j, k))
            / (big_t * big_t);
        acc += first - second;
    }
    d_comb - area_i * acc
}

/// The matrix `s d(ln gamma_i)/d(N_j)` of the UNIQUAC model at `N = x`, row-major.
/// Tells you how each UNIQUAC activity logarithm changes when you add a little of one component.
/// The result is a matrix, row by row.
///
/// # Usage
///
/// Use this for the composition derivatives of [`uniquac_ln_gamma`], for example in a
/// stability test. The inputs are those of [`uniquac_ln_gamma`]; `t` is fixed and
/// `s = sum(x)`. `work` needs at least [`UNIQUAC_DN_WORK`]` * n` f64 entries and `out`
/// has exactly `n * n` entries: `out[i * n + j]` is `s d(ln gamma_i)/d(N_j)`. The chain
/// rule is applied to the module-doc formula with `tau` fixed and
/// `s d(xn_m)/dN_k = delta_mk - xn_m`, so
/// `s d(theta_j)/dN_k = (delta_jk q_j - theta_j q_k) / qbar`; no step divides by `x_i`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the same `r`, `q`, `t` and `x` faults as
/// [`uniquac_ln_gamma`], then for short `work` (name `work`), then for `out` whose
/// length is not `n * n` (name `out`). [`Error::NoValue`] for a nonfinite result or one
/// outside the output type's range. `out` is unspecified on error.
///
/// # Examples
///
/// ```
/// use ricemath_activity::{uniquac::uniquac_ln_gamma_dn, Interaction};
/// let tau = Interaction::new(2, &[0.0_f64; 4], &[], &[], &[]).unwrap();
/// let (mut work, mut out) = ([0.0; 2], [1.0; 4]);
/// uniquac_ln_gamma_dn(&[1.0; 2], &[1.0; 2], &tau, 300.0, &[0.4, 0.6], &mut work, &mut out)
///     .unwrap();
/// assert_eq!(out, [0.0; 4]); // r = q = 1 and no interaction: ideal
/// ```
///
/// # See also
///
/// [`uniquac_ln_gamma`] returns the activity logarithms themselves.
/// [`uniquac_gibbs_excess`] returns the excess energy.
///
/// # How it fits
///
/// Call it with the same inputs as [`uniquac_ln_gamma`]. The Wilson model has
/// [`wilson_ln_gamma_dn`](crate::derivatives_n::wilson_ln_gamma_dn). Background: the [activity
/// coefficient](https://en.wikipedia.org/wiki/Activity_coefficient) and its
/// [derivative](https://en.wikipedia.org/wiki/Derivative).
pub fn uniquac_ln_gamma_dn<T: Float>(
    r: &[T],
    q: &[T],
    tau: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let n = tau.count();
    let (t, s) = checked(r, q, n, t, x)?;
    length("work", work.len(), UNIQUAC_DN_WORK * n, false)?;
    length("out", out.len(), n * n, true)?;
    let terms = terms_of(r, q, t, x, s);
    store_segments(tau, q, x, &terms, work);
    for (index, slot) in out.iter_mut().enumerate() {
        let pair = (index / n, index % n);
        *slot = value(d_ln_gamma_at(r, q, tau, x, work, &terms, pair))?;
    }
    Ok(())
}

/// The excess Gibbs energy of the UNIQUAC model, as `gE / (R t)` (no unit).
/// Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need
/// it for an energy check.
///
/// # Usage
///
/// Use molecular volume and area parameters for dimensionless excess energy;
/// use UNIFAC instead when parameters are supplied per subgroup. `r` and `q`
/// each have `n = tau.count()` finite positive dimensionless entries. `tau` holds
/// dimensionless `ln tau`, not `tau`. Use finite `t > 0` in K, not Celsius.
/// `x` has `n` finite nonnegative mole amounts with a finite positive sum,
/// normalized internally. Zero amounts are allowed, including infinite dilution.
/// No scratch space is needed; the result is `gE/(R t)`, not J/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `r` or `q` with the wrong length or nonpositive/nonfinite
/// entries, nonpositive/nonfinite `t`, or `x` with the wrong length, negative/nonfinite
/// entries or a nonpositive/nonfinite sum.
/// [`Error::NoValue`] for a nonfinite result (including exponential overflow) or one
/// outside the output type's range.
///
/// # Examples
///
/// ```
/// use ricemath_activity::{uniquac_gibbs_excess, Interaction};
/// let a = [0.0_f64, -0.3, 0.2, 0.0];
/// let b = [0.0, -150.0, -420.0, 0.0];
/// let r = [2.1, 0.92];
/// let q = [1.97, 1.4];
/// let tau = Interaction::new(2, &a, &b, &[], &[]).unwrap();
/// let g = uniquac_gibbs_excess(&r, &q, &tau, 350.0, &[0.0, 1.0])
///     .unwrap();
/// assert_eq!(g, 0.0); // pure-component excess energy
/// ```
///
/// # See also
///
/// [`uniquac_ln_gamma`] returns individual activity logarithms.
/// [`crate::unifac_ln_gamma`] uses subgroup parameters.
///
/// # How it fits
///
/// Use the same inputs as [`uniquac_ln_gamma`], but no work slice. Use
/// [`uniquac_excess_enthalpy`](crate::derivatives_t::uniquac_excess_enthalpy) for the heat of
/// mixing. Method: [UNIQUAC](https://en.wikipedia.org/wiki/UNIQUAC).
pub fn uniquac_gibbs_excess<T: Float>(
    r: &[T],
    q: &[T],
    tau: &Interaction<'_, T>,
    t: T,
    x: &[T],
) -> Result<T, Error> {
    let (t, s) = checked(r, q, tau.count(), t, x)?;
    let terms = terms_of(r, q, t, x, s);
    let mut size_sum = 0.0;
    let mut residual_sum = 0.0;
    for (i, &xi) in x.iter().enumerate() {
        let xn = xi.to_f64() / s;
        let (phi, th) = ratios(r, q, &terms, i);
        let area_i = entry(q, i);
        let big_t = segment(tau, q, x, &terms, i);
        size_sum += xn * size_term(phi, th, area_i);
        residual_sum += (area_i * xn) * libm::log(big_t);
    }
    value(size_sum - residual_sum)
}

#[rustfmt::skip]
#[path = "generated/uniquac.rs"]
mod forms;
pub use forms::*;
