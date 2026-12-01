//! The groups of a UNIFAC mixture: the shared parameter type of the modules `unifac` and
//! `unifac_dortmund`.
//!
//! Design point G6 (`PLAN.md`). A mixture of `n` components is built from `g` subgroups.
//! Subgroup `k` has the volume parameter `R_k`, the area parameter `Q_k` and a main group
//! `main_k` (an index below `m`); the interaction parameters of the model are given per
//! main group (an [`Interaction`](crate::Interaction) of size `m`). `nu` is the row-major
//! `n x g` table of the number of subgroups `k` in component `i`. The crate holds no table
//! of published group parameters: the caller gives all of them (`PLAN.md`, scope cuts).

use crate::error::{Error, length, non_negative, positive};
use crate::float::Float;

/// A checked set of UNIFAC groups and their counts in the components of a mixture.
#[derive(Clone, Copy, Debug)]
pub struct Groups<'a, T> {
    n: usize,
    m: usize,
    r: &'a [T],
    q: &'a [T],
    main: &'a [usize],
    nu: &'a [T],
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

impl<'a, T: Float> Groups<'a, T> {
    /// Checks and makes the groups of a mixture of `n` components with `m` main groups.
    ///
    /// `r` and `q` hold `R_k` and `Q_k` of the `g = r.len()` subgroups (finite, greater
    /// than 0), `main` the main group of each subgroup (below `m`), and `nu` the `n * g`
    /// counts (finite, at least 0, whole numbers; each component has at least one group).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`], in this order: `n` or `m` when it is 0; `r` when it is empty
    /// or a value is not valid; `q` when its length differs from `r` or a value is not
    /// valid; `main` when its length differs from `r` or an index is not below `m`; `nu`
    /// when its length is not `n * g`, a count is not valid, or a component has no group.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Groups;
    /// let r = [0.9_f64, 0.67, 1.0];
    /// let q = [0.85, 0.54, 1.2];
    /// let main = [0, 0, 1];
    /// let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0];
    /// let groups = Groups::new(2, 2, &r, &q, &main, &nu).unwrap();
    /// assert_eq!((groups.components(), groups.subgroups(), groups.main_groups()), (2, 3, 2));
    /// assert!(Groups::new(2, 1, &r, &q, &main, &nu).is_err());
    /// ```
    pub fn new(
        n: usize,
        m: usize,
        r: &'a [T],
        q: &'a [T],
        main: &'a [usize],
        nu: &'a [T],
    ) -> Result<Self, Error> {
        if n == 0 {
            return Err(invalid("n", "needs at least one component"));
        }
        if m == 0 {
            return Err(invalid("m", "needs at least one main group"));
        }
        if r.is_empty() {
            return Err(invalid("r", "needs at least one subgroup"));
        }
        for &v in r {
            positive("r", v)?;
        }
        let g = r.len();
        length("q", q.len(), g, true)?;
        for &v in q {
            positive("q", v)?;
        }
        length("main", main.len(), g, true)?;
        if main.iter().any(|&k| k >= m) {
            return Err(invalid("main", "each main group index must be below m"));
        }
        length("nu", nu.len(), n * g, true)?;
        for row in nu.chunks(g) {
            let mut sum = 0.0;
            for &v in row {
                let v = non_negative("nu", v)?;
                if v - libm::trunc(v) > 0.0 {
                    return Err(invalid("nu", "each count must be a whole number"));
                }
                sum += v;
            }
            if sum <= 0.0 {
                return Err(invalid("nu", "each component needs at least one group"));
            }
        }
        Ok(Self {
            n,
            m,
            r,
            q,
            main,
            nu,
        })
    }

    /// The number of components `n`.
    #[must_use]
    pub fn components(&self) -> usize {
        self.n
    }

    /// The number of subgroups `g`.
    #[must_use]
    pub fn subgroups(&self) -> usize {
        self.r.len()
    }

    /// The number of main groups `m`.
    #[must_use]
    pub fn main_groups(&self) -> usize {
        self.m
    }

    /// `R_k` of each subgroup.
    #[must_use]
    pub fn r(&self) -> &'a [T] {
        self.r
    }

    /// `Q_k` of each subgroup.
    #[must_use]
    pub fn q(&self) -> &'a [T] {
        self.q
    }

    /// The main group of each subgroup.
    #[must_use]
    pub fn main(&self) -> &'a [usize] {
        self.main
    }

    /// The row-major `n x g` counts `nu_ik`.
    #[must_use]
    pub fn nu(&self) -> &'a [T] {
        self.nu
    }
}

#[cfg(test)]
mod tests {
    use super::Groups;
    use crate::Error;

    const R: [f64; 3] = [0.9, 0.67, 1.0];
    const Q: [f64; 3] = [0.85, 0.54, 1.2];
    const MAIN: [usize; 3] = [0, 0, 1];
    const NU: [f64; 6] = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0];

    fn name(e: Result<Groups<'_, f64>, Error>) -> &'static str {
        match e {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "ok",
        }
    }

    #[test]
    fn checks_in_order() {
        assert_eq!(name(Groups::new(2, 2, &R, &Q, &MAIN, &NU)), "ok");
        assert_eq!(name(Groups::new(0, 2, &R, &Q, &MAIN, &[])), "n");
        assert_eq!(name(Groups::new(2, 0, &R, &Q, &MAIN, &NU)), "m");
        assert_eq!(name(Groups::new(2, 2, &[], &Q, &MAIN, &NU)), "r");
        assert_eq!(
            name(Groups::new(2, 2, &[0.9, 0.0, 1.0], &Q, &MAIN, &NU)),
            "r"
        );
        assert_eq!(name(Groups::new(2, 2, &R, &Q[..2], &MAIN, &NU)), "q");
        assert_eq!(
            name(Groups::new(2, 2, &R, &[0.85, f64::NAN, 1.2], &MAIN, &NU)),
            "q"
        );
        assert_eq!(name(Groups::new(2, 2, &R, &Q, &[0, 0], &NU)), "main");
        assert_eq!(name(Groups::new(2, 2, &R, &Q, &[0, 0, 2], &NU)), "main");
        assert_eq!(name(Groups::new(2, 2, &R, &Q, &MAIN, &NU[..5])), "nu");
        let half = [2.0, 4.0, 0.0, 1.0, 1.5, 1.0];
        assert_eq!(name(Groups::new(2, 2, &R, &Q, &MAIN, &half)), "nu");
        let empty_row = [2.0, 4.0, 0.0, 0.0, 0.0, 0.0];
        assert_eq!(name(Groups::new(2, 2, &R, &Q, &MAIN, &empty_row)), "nu");
        let negative = [2.0, 4.0, 0.0, -1.0, 1.0, 1.0];
        assert_eq!(name(Groups::new(2, 2, &R, &Q, &MAIN, &negative)), "nu");
    }

    #[test]
    fn accessors() {
        let g = Groups::new(2, 2, &R, &Q, &MAIN, &NU).unwrap();
        assert_eq!(g.r().len(), 3);
        assert_eq!(g.q().len(), 3);
        assert_eq!(g.main(), &MAIN);
        assert_eq!(g.nu().len(), 6);
    }
}
