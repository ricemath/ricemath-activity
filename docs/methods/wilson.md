# Methods: wilson.rs

The Wilson model. `Lambda_ij = exp(E_ij(t))` from the interaction table (the table holds `ln Lambda_ij`), `xn_i = x_i / sum(x)`. All sums start at 0 and add in index order, in `f64`. The source paper of the model equations was not read; these sections are not complete (see docs/missing-citations.txt).

Input checks, in this order: `t` finite and above 0 (K); `x` finite, each at least 0, sum above 0, length `n = lambda.count()`; for `wilson_ln_gamma`, `work` at least `WILSON_WORK * n` (1), then `out` exactly `n`. A result that is not finite gives `Error::NoValue` (for example `exp` overflow).

## wilson_ln_gamma

`S_i = sum_j xn_j Lambda_ij` (stored in `work[i]`), then `ln gamma_i = (1 - ln S_i) - sum_k (xn_k Lambda_ki)/S_k`. No iteration and no branch. A component with `x_i = 0` gets its infinite-dilution value. The source paper was not read.

## wilson_gibbs_excess

`gE/(R t) = -(sum_i xn_i ln S_i)` with `S_i` as in wilson_ln_gamma, computed inside the loop (no `work`). Same checks for `t` and `x`. The source paper was not read.
