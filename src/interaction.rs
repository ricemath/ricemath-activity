//! Interaction parameters as functions of temperature: the shared parameter type of the
//! Wilson, NRTL, UNIQUAC and UNIFAC modules.
//!
//! Design point G5 (`PLAN.md`). One square table `E(t)` of size `n x n`:
//!
//! ```text
//! E_ij(t) = ((a_ij + b_ij / t) + e_ij ln t) + f_ij t      (each table empty: all 0)
//! ```
//!
//! Each model uses `E` in its own way (the module doc of the model says it): Wilson
//! `ln Lambda_ij = E_ij`, NRTL `tau_ij = E_ij`, UNIQUAC `ln tau_ij = E_ij`, UNIFAC
//! `ln psi_mn = E_mn` over the main groups. The diagonal of each table is 0, so
//! `E_ii = 0`.
//!
//! The common forms map to `E` like this. Wilson with molar volumes,
//! `Lambda_ij = (V_j / V_i) exp(-lambda_ij / t)` (`lambda_ij` in K): `a_ij = ln(V_j / V_i)`,
//! `b_ij = -lambda_ij`. Original UNIFAC, `psi_mn = exp(-a_mn / t)`: `b_mn = -a_mn`.
//! Dortmund UNIFAC, `psi_mn = exp(-(a_mn + b_mn t + c_mn t^2) / t)`: `a = -b_mn`,
//! `b = -a_mn`, `f = -c_mn`.

use crate::error::{Error, finite, length};
use crate::float::Float;

/// A checked `n x n` table of interaction parameters `E(t)` (row-major slices).
#[derive(Clone, Copy, Debug)]
pub struct Interaction<'a, T> {
    n: usize,
    a: &'a [T],
    b: &'a [T],
    e: &'a [T],
    f: &'a [T],
}

fn table<T: Float>(name: &'static str, m: &[T], n: usize) -> Result<(), Error> {
    if m.is_empty() {
        return Ok(());
    }
    length(name, m.len(), n * n, true)?;
    for (idx, &v) in m.iter().enumerate() {
        let v = finite(name, v)?;
        if idx % (n + 1) == 0 && v != 0.0 {
            return Err(Error::InvalidInput {
                name,
                reason: "the diagonal must be 0",
            });
        }
    }
    Ok(())
}

fn entry<T: Float>(m: &[T], idx: usize) -> f64 {
    m.get(idx).map_or(0.0, |v| v.to_f64())
}

impl<'a, T: Float> Interaction<'a, T> {
    /// Checks and makes a table of `n` rows and columns.
    ///
    /// Each of `a`, `b`, `e` and `f` is empty (all 0) or holds `n * n` finite values in
    /// row-major order with 0 on the diagonal. `b` is in K, `f` in 1/K.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with the name `n` when `n` is 0, else with the name of the
    /// first table (`a`, `b`, `e`, `f`) that has the wrong length, a NaN or infinite value,
    /// or a diagonal entry that is not 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Interaction;
    /// let a = [0.0_f64, -0.3, 0.2, 0.0];
    /// let b = [0.0, -150.0, -420.0, 0.0];
    /// let lambda = Interaction::new(2, &a, &b, &[], &[]).unwrap();
    /// assert_eq!(lambda.count(), 2);
    /// assert!(Interaction::new(2, &[0.1_f64, 0.0, 0.0, 0.0], &[], &[], &[]).is_err());
    /// ```
    pub fn new(n: usize, a: &'a [T], b: &'a [T], e: &'a [T], f: &'a [T]) -> Result<Self, Error> {
        if n == 0 {
            return Err(Error::InvalidInput {
                name: "n",
                reason: "needs at least one row",
            });
        }
        table("a", a, n)?;
        table("b", b, n)?;
        table("e", e, n)?;
        table("f", f, n)?;
        Ok(Self { n, a, b, e, f })
    }

    /// The number of rows (and columns) of the table.
    #[must_use]
    pub fn count(&self) -> usize {
        self.n
    }

    /// `E_ij(t)` in `f64`, in the operation order of the module doc. `ln_t` is `ln t`. An
    /// index outside the table counts as 0.
    pub(crate) fn eval(&self, i: usize, j: usize, t: f64, ln_t: f64) -> f64 {
        let idx = i * self.n + j;
        ((entry(self.a, idx) + entry(self.b, idx) / t) + entry(self.e, idx) * ln_t)
            + entry(self.f, idx) * t
    }
}

#[cfg(test)]
mod tests {
    use super::Interaction;
    use crate::Error;

    #[test]
    fn checks() {
        let z = [0.0_f64; 4];
        assert!(Interaction::new(2, &z, &z, &z, &z).is_ok());
        assert!(Interaction::<f64>::new(1, &[], &[], &[], &[]).is_ok());
        assert!(matches!(
            Interaction::<f64>::new(0, &[], &[], &[], &[]),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            Interaction::new(2, &[0.0_f64; 3], &[], &[], &[]),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            Interaction::new(2, &[], &[0.0_f64, 1.0, 1.0, -1.0], &[], &[]),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert!(matches!(
            Interaction::new(2, &[], &[], &[0.0_f64, f64::NAN, 0.0, 0.0], &[]),
            Err(Error::InvalidInput { name: "e", .. })
        ));
        assert!(matches!(
            Interaction::new(2, &[], &[], &[], &[0.0_f64, f64::INFINITY, 0.0, 0.0]),
            Err(Error::InvalidInput { name: "f", .. })
        ));
    }

    #[test]
    fn eval_order() {
        let a = [0.0_f64, 0.5, 0.0, 0.0];
        let b = [0.0_f64, 300.0, 0.0, 0.0];
        let e = [0.0_f64, 0.25, 0.0, 0.0];
        let f = [0.0_f64, 0.001, 0.0, 0.0];
        let m = Interaction::new(2, &a, &b, &e, &f).unwrap();
        let (t, ln_t) = (300.0_f64, libm::log(300.0));
        let want = ((0.5 + 300.0 / t) + 0.25 * ln_t) + 0.001 * t;
        assert_eq!(m.eval(0, 1, t, ln_t).to_bits(), want.to_bits());
        assert_eq!(m.eval(1, 0, t, ln_t).to_bits(), 0.0_f64.to_bits());
        assert_eq!(m.eval(5, 5, t, ln_t).to_bits(), 0.0_f64.to_bits());
        let only_b = Interaction::new(2, &[], &b, &[], &[]).unwrap();
        assert_eq!(only_b.eval(0, 1, t, ln_t).to_bits(), 1.0_f64.to_bits());
    }
}
