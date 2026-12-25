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
    /// Describes the molecules of a mixture as sets of groups. You need it before you call a UNIFAC
    /// function.
    ///
    /// # Usage
    ///
    /// Use to supply caller-owned UNIFAC parameters; [`Interaction::new`](crate::Interaction::new)
    /// supplies the separate main-group interaction table. `n`, `m`, and `g = r.len()`
    /// must be positive. Dimensionless `r` and `q` have `g` finite, positive entries.
    /// `main` has `g` indices below `m`; dimensionless `nu` has `n * g` finite,
    /// nonnegative whole counts in component-major order, with a positive sum per row.
    /// Do not use fractional counts or confuse subgroup indices with main-group indices.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`], in argument order: zero `n` or `m`; empty `r` or
    /// nonfinite or nonpositive entries in `r`; wrong-length `q` or nonfinite or
    /// nonpositive entries in `q`; wrong-length `main` or indices at least `m`;
    /// wrong-length `nu`, nonfinite, negative or fractional counts, or a component
    /// with no group.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Groups;
    /// let groups = Groups::new(2, 1, &[0.9_f64, 0.67], &[0.85, 0.54],
    ///     &[0, 0], &[2.0, 4.0, 1.0, 1.0]).unwrap();
    /// assert_eq!((groups.components(), groups.subgroups(), groups.main_groups()), (2, 2, 1));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::nu`] returns the counts; [`crate::unifac_ln_gamma`] uses original UNIFAC;
    /// [`crate::unifac_dortmund_ln_gamma`] uses the Dortmund model.
    ///
    /// # How it fits
    ///
    /// Call it once for a mixture. Then pass the result to
    /// [`unifac_ln_gamma`](crate::unifac_ln_gamma),
    /// [`unifac_gibbs_excess`](crate::unifac_gibbs_excess),
    /// [`unifac_dortmund_ln_gamma`](crate::unifac_dortmund_ln_gamma) or
    /// [`unifac_dortmund_gibbs_excess`](crate::unifac_dortmund_gibbs_excess), together with an
    /// interaction table from [`Interaction::new`](crate::Interaction::new). Background: the
    /// [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method).
    ///
    /// # References
    ///
    /// Method: `docs/methods/groups.md#groupsnew`. Complete.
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
    /// Tells you how many components the mixture has. You need it to size the composition array.
    ///
    /// # Usage
    ///
    /// Use to size component compositions and outputs; [`Self::subgroups`] sizes subgroup data.
    /// The returned positive count is dimensionless. Do not use it for the interaction table size.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Groups;
    /// let groups = Groups::new(2, 1, &[0.9_f64, 0.67], &[0.85, 0.54],
    ///     &[0, 0], &[2.0, 4.0, 1.0, 1.0]).unwrap();
    /// assert_eq!(groups.components(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::main_groups`] sizes the main-group interaction table.
    ///
    /// # How it fits
    ///
    /// Use it with [`unifac_work_len`](crate::unifac_work_len), which needs `n` and the number from
    /// [`Groups::subgroups`](crate::Groups::subgroups). Background: the [group-contribution
    /// method](https://en.wikipedia.org/wiki/Group-contribution_method).
    ///
    /// # References
    ///
    /// Method: `docs/methods/groups.md#groups-accessors`. Complete.
    #[must_use]
    pub fn components(&self) -> usize {
        self.n
    }

    /// The number of subgroups `g`.
    /// Tells you how many subgroups the groups have. You need it to size the work slice.
    ///
    /// # Usage
    ///
    /// Use to size subgroup arrays; [`Self::components`] counts mixture components instead.
    /// The returned positive count is dimensionless and equals `r.len()`.
    /// Do not confuse it with the number of main groups.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Groups;
    /// let groups = Groups::new(2, 1, &[0.9_f64, 0.67], &[0.85, 0.54],
    ///     &[0, 0], &[2.0, 4.0, 1.0, 1.0]).unwrap();
    /// assert_eq!(groups.subgroups(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::main_groups`] counts main groups; [`Self::r`] returns subgroup volumes.
    ///
    /// # How it fits
    ///
    /// Pass it to [`unifac_work_len`](crate::unifac_work_len) to get the length of the work slice.
    /// Use [`Groups::components`](crate::Groups::components) for the other size. Background: the
    /// [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method).
    ///
    /// # References
    ///
    /// Method: `docs/methods/groups.md#groups-accessors`. Complete.
    #[must_use]
    pub fn subgroups(&self) -> usize {
        self.r.len()
    }

    /// The number of main groups `m`.
    /// Tells you how many main groups there are. The interaction table of UNIFAC needs this size.
    ///
    /// # Usage
    ///
    /// Use to size the square main-group interaction table; [`Self::subgroups`] counts subgroups.
    /// The returned positive count is dimensionless. Main-group indices are below this count;
    /// unused main groups can still be included.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Groups;
    /// let groups = Groups::new(2, 1, &[0.9_f64, 0.67], &[0.85, 0.54],
    ///     &[0, 0], &[2.0, 4.0, 1.0, 1.0]).unwrap();
    /// assert_eq!(groups.main_groups(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::main`] maps subgroups to main groups; [`crate::Interaction::new`] builds their table.
    ///
    /// # How it fits
    ///
    /// Use it to size the `psi` table that you build with
    /// [`Interaction::new`](crate::Interaction::new) for
    /// [`unifac_ln_gamma`](crate::unifac_ln_gamma). Background: the [group-contribution
    /// method](https://en.wikipedia.org/wiki/Group-contribution_method).
    ///
    /// # References
    ///
    /// Method: `docs/methods/groups.md#groups-accessors`. Complete.
    #[must_use]
    pub fn main_groups(&self) -> usize {
        self.m
    }

    /// `R_k` of each subgroup.
    /// Gives you back the size numbers of the subgroups that you passed in.
    ///
    /// # Usage
    ///
    /// Use to borrow dimensionless subgroup volume parameters; [`Self::q`] gives areas instead.
    /// The slice has `subgroups()` finite, positive entries in subgroup order.
    /// These are UNIFAC parameters, not molar volumes in m^3/mol.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Groups;
    /// let groups = Groups::new(2, 1, &[0.9_f64, 0.67], &[0.85, 0.54],
    ///     &[0, 0], &[2.0, 4.0, 1.0, 1.0]).unwrap();
    /// assert_eq!(groups.r(), &[0.9, 0.67]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::q`] returns area parameters; [`Self::subgroups`] gives the slice length.
    ///
    /// # How it fits
    ///
    /// You gave these numbers to [`Groups::new`](crate::Groups::new). Read the surface numbers with
    /// [`Groups::q`](crate::Groups::q). Background: the [group-contribution
    /// method](https://en.wikipedia.org/wiki/Group-contribution_method).
    ///
    /// # References
    ///
    /// Method: `docs/methods/groups.md#groups-accessors`. Complete.
    #[must_use]
    pub fn r(&self) -> &'a [T] {
        self.r
    }

    /// `Q_k` of each subgroup.
    /// Gives you back the surface numbers of the subgroups that you passed in.
    ///
    /// # Usage
    ///
    /// Use to borrow dimensionless subgroup area parameters; [`Self::r`] gives volumes instead.
    /// The slice has `subgroups()` finite, positive entries in subgroup order.
    /// Do not supply dimensional surface areas.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Groups;
    /// let groups = Groups::new(2, 1, &[0.9_f64, 0.67], &[0.85, 0.54],
    ///     &[0, 0], &[2.0, 4.0, 1.0, 1.0]).unwrap();
    /// assert_eq!(groups.q(), &[0.85, 0.54]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::r`] returns volume parameters; [`Self::subgroups`] gives the slice length.
    ///
    /// # How it fits
    ///
    /// You gave these numbers to [`Groups::new`](crate::Groups::new). Read the volume numbers with
    /// [`Groups::r`](crate::Groups::r). Background: the [group-contribution
    /// method](https://en.wikipedia.org/wiki/Group-contribution_method).
    ///
    /// # References
    ///
    /// Method: `docs/methods/groups.md#groups-accessors`. Complete.
    #[must_use]
    pub fn q(&self) -> &'a [T] {
        self.q
    }

    /// The main group of each subgroup.
    /// Gives you back the main group of each subgroup.
    ///
    /// # Usage
    ///
    /// Use to borrow the subgroup-to-main-group mapping; [`Self::main_groups`] gives its index bound.
    /// The slice has `subgroups()` dimensionless indices, each below `main_groups()`.
    /// Several subgroups may share one main group; do not assume a one-to-one mapping.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Groups;
    /// let groups = Groups::new(2, 1, &[0.9_f64, 0.67], &[0.85, 0.54],
    ///     &[0, 0], &[2.0, 4.0, 1.0, 1.0]).unwrap();
    /// assert_eq!(groups.main(), &[0, 0]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::subgroups`] counts mapping entries; [`Self::nu`] gives component counts.
    ///
    /// # How it fits
    ///
    /// Use it with [`Groups::main_groups`](crate::Groups::main_groups). You gave these indexes to
    /// [`Groups::new`](crate::Groups::new). Background: the [group-contribution
    /// method](https://en.wikipedia.org/wiki/Group-contribution_method).
    ///
    /// # References
    ///
    /// Method: `docs/methods/groups.md#groups-accessors`. Complete.
    #[must_use]
    pub fn main(&self) -> &'a [usize] {
        self.main
    }

    /// The row-major `n x g` counts `nu_ik`.
    /// Gives you back how many times each subgroup is in each component.
    ///
    /// # Usage
    ///
    /// Use to borrow subgroup counts for each component; [`Self::main`] gives main-group indices.
    /// The dimensionless slice has `components() * subgroups()` finite, nonnegative whole counts.
    /// Each component row has a positive sum. Index it as `i * subgroups() + k`,
    /// not by main-group index.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_activity::Groups;
    /// let groups = Groups::new(2, 1, &[0.9_f64, 0.67], &[0.85, 0.54],
    ///     &[0, 0], &[2.0, 4.0, 1.0, 1.0]).unwrap();
    /// assert_eq!(groups.nu(), &[2.0, 4.0, 1.0, 1.0]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::components`] counts rows; [`Self::subgroups`] gives the row width.
    ///
    /// # How it fits
    ///
    /// You gave these counts to [`Groups::new`](crate::Groups::new).
    /// [`unifac_ln_gamma`](crate::unifac_ln_gamma) uses them to turn group effects into molecule
    /// effects. Background: the [group-contribution
    /// method](https://en.wikipedia.org/wiki/Group-contribution_method).
    ///
    /// # References
    ///
    /// Method: `docs/methods/groups.md#groups-accessors`. Complete.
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
