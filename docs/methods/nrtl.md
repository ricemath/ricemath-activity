# Methods: nrtl.rs

The NRTL model. `tau_ij = E_ij(t)` from the interaction table, `G_ij = exp(-(alpha_ij tau_ij))`, `xn_i = x_i / sum(x)`. All sums start at 0 and add in index order, in `f64`. The source paper of the model equations was not read; these sections are not complete (see docs/missing-citations.txt).

Input checks, in this order: `alpha` has `n * n` entries, each finite and at least 0; `t` finite and above 0 (K); `x` finite, each at least 0, sum above 0; `work` at least `NRTL_WORK * n` (NRTL_WORK is 2); `out` exactly `n`. A result that is not finite gives `Error::NoValue` (for example `exp` overflow).

## nrtl_ln_gamma

`S_j = sum_k xn_k G_kj` (stored in `work[j]`), `C_j = sum_k (xn_k tau_kj) G_kj` (in `work[n + j]`), then `ln gamma_i = C_i/S_i + sum_j ((xn_j G_ij)/S_j)(tau_ij - C_j/S_j)`. No iteration and no branch.

## nrtl_gibbs_excess

`gE/(R t) = sum_i (xn_i C_i)/S_i` with `S` and `C` as in nrtl_ln_gamma. Same checks, no `out`.

## nrtl_ln_gamma_dn

Composition derivative `D_ij = s d(ln gamma_i)/d(N_j)` at `N = x` (row-major, `n * n` numbers), by the chain rule on the equations of nrtl_ln_gamma with `s dxn_k/dN_j = delta_kj - xn_k`. The starting equations are those of the NRTL model, whose source was not read.
