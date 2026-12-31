//! Analytic Wilson mole-amount derivatives. Derived from src/wilson.rs by the chain rule.
//! Source: Wilson model differentiation (`read: none`, `locator: missing`).
//! ```text
//! For normalized y=x/s, D_ik=s d ln gamma_i/dN_k; s dy_j/dN_k=delta_jk-y_j.
//! Thus dS_i=Lambda_ik-S_i and
//! D_ik=-dS_i/S_i-sum_j[delta_jk Lambda_ji/S_j-y_j Lambda_ji Lambda_jk/S_j^2].
//! ```
//! Products, quotients and index-ordered sums use f64. No fitted constant is introduced.

use crate::derivatives_t::wilson_sums;
use crate::error::{composition, length, positive, value};
use crate::{Error, Float, Interaction};

/// Writes the dimensionless row-major matrix `s*d(ln gamma_i)/dN_j` at `N=x`.
/// Tells you how each activity logarithm of the Wilson model changes when you add a little of one
/// component. The result is a matrix, row by row.
///
/// # Usage
/// p holds ln Lambda; t is finite and positive in K. x has `n=p.count()` finite
/// nonnegative mole amounts with a finite positive sum; zeros are allowed.
/// work needs at least n f64 entries; out exactly n*n entries. Divide by sum(x)
/// to obtain unscaled mole-amount derivatives. Computation uses f64 and rounds once.
///
/// # Errors
/// `Error::InvalidInput` for invalid t, invalid x (length, entries or sum), short
/// work or wrong out length. `Error::NoValue` for a nonfinite calculation or a result
/// outside T's range. out is unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_activity::{Interaction, derivatives_n::wilson_ln_gamma_dn};
/// let p = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
/// let mut out = [1.0];
/// wilson_ln_gamma_dn(&p, 300.0, &[1.0], &mut [0.0], &mut out).unwrap();
/// assert_eq!(out, [0.0]);
/// ```
///
/// # See also
/// [`crate::nrtl::nrtl_ln_gamma_dn`] has the same scaling and matrix layout.
///
/// # How it fits
///
/// Call it with the same inputs as [`wilson_ln_gamma`](crate::wilson_ln_gamma). The other models
/// have `nrtl_ln_gamma_dn`, `uniquac_ln_gamma_dn` and `unifac_ln_gamma_dn`. Background: the
/// [activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient) and its
/// [derivative](https://en.wikipedia.org/wiki/Derivative).
///
/// # References
///
/// Method: `docs/methods/derivatives_n.md#wilson_ln_gamma_dn`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.
pub fn wilson_ln_gamma_dn<T: Float>(
    p: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let n = p.count();
    let t = positive("t", t)?;
    let s = composition("x", x, n)?;
    length("work", work.len(), n, false)?;
    length("out", out.len(), n * n, true)?;
    wilson_sums(p, t, x, s, work);
    let lambda = |i, j| libm::exp(p.eval(i, j, t, libm::log(t)));
    for (index, slot) in out.iter_mut().enumerate() {
        let (i, k) = (index / n, index % n);
        let si = work.get(i).copied().unwrap_or(0.0);
        let sk = work.get(k).copied().unwrap_or(0.0);
        let mut acc = -(lambda(i, k) - si) / si - lambda(k, i) / sk;
        for (j, &xj) in x.iter().enumerate() {
            let sj = work.get(j).copied().unwrap_or(0.0);
            acc += ((xj.to_f64() / s) * lambda(j, i) / sj) * (lambda(j, k) / sj);
        }
        *slot = value(acc)?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/derivatives_n.rs"]
mod forms;
pub use forms::*;
