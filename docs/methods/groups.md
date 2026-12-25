# Methods: groups.rs

## Groups::new

Builds the group table of a mixture of `n` components with `m` main groups and `g = r.len()` subgroups. It is a check followed by a copy of the slices (no allocation). Checks, in this order: `n >= 1`; `m >= 1`; `r` not empty and every `R_k` positive and finite; `q` has `g` entries, positive; `main` has `g` entries, each below `m`; `nu` has `n * g` entries, each a whole number at or above 0, and every row (component) sums to more than 0. Else `Error::InvalidInput` with the name of the argument. The values are caller input; the crate holds no parameter table.

## Groups accessors

`components`, `subgroups`, `main_groups`, `r`, `q`, `main` and `nu` return the stored count or the stored slice. No calculation and no error.
