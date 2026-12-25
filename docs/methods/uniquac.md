# Methods: uniquac.rs

The UNIQUAC model with coordination number `z = 10` (so `z/2 = 5`). `tau_ij = exp(E_ij(t))` from the interaction table (the table holds `ln tau_ij`), `ln_t = ln t`, `xn_i = x_i / sum(x)`. All sums start at 0 and add in index order, in `f64`. The source paper of the model equations was not read; these sections are not complete (see docs/missing-citations.txt).

Input checks, in this order: `r` and `q` have `n = tau.count()` entries, each finite and above 0 (no unit); `t` finite and above 0 (K); `x` finite, each at least 0, sum above 0. For `uniquac_ln_gamma` and `uniquac_ln_gamma_dn`, `work` at least `UNIQUAC_WORK * n` (1) or `UNIQUAC_DN_WORK * n`, then `out` exactly `n` or `n * n`. A result that is not finite gives `Error::NoValue` (for example `exp` overflow).

## uniquac_ln_gamma

`rbar = sum_j xn_j r_j`, `qbar = sum_j xn_j q_j`, `theta_j = (xn_j q_j)/qbar`. The code stores `T_i = sum_j theta_j tau_ji` in `work[i]`. With `l_i = 5 (r_i - q_i) - (r_i - 1)` and `L = sum_j xn_j l_j`, `phi_i = r_i/rbar`, `th_i = q_i/qbar`:

`comb_i = ((ln phi_i + (5 q_i) ln(th_i/phi_i)) + l_i) - phi_i L`, `res_i = q_i ((1 - ln T_i) - sum_j (theta_j tau_ij)/T_j)`, `ln gamma_i = comb_i + res_i`.

`phi_i` and `th_i` are ratios to `x_i`, so a component with `x_i = 0` gets its infinite-dilution value with no division by 0. No iteration and no branch. The source paper was not read.

## uniquac_gibbs_excess

`gE/(R t) = sum_i xn_i (ln phi_i + (5 q_i) ln(th_i/phi_i)) - sum_i (q_i xn_i) ln T_i`, with `T_i` as in uniquac_ln_gamma but computed inside the loop (no `work`). Same checks, no `out`. The source paper was not read.

## uniquac_ln_gamma_dn

Composition derivative `D_ik = s d(ln gamma_i)/d(N_k)` at `N = x` (row-major, `n * n` numbers), by the chain rule on the equations of uniquac_ln_gamma with `tau` fixed and `s dxn_m/dN_k = delta_mk - xn_m`. The code computes `d phi_i = -phi_i (r_k - rbar)/rbar`, `d th_i = -th_i (q_k - qbar)/qbar`, `d L = l_k - L`, `d comb_i = ((d phi_i/phi_i + 5 q_i (d th_i/th_i - d phi_i/phi_i)) - d phi_i L) - phi_i d L`, and the residual part from `d T_j` and `d theta_j = (delta_jk q_j - theta_j q_k)/qbar`; then `D_ik = d comb_i - q_i (d T_i/T_i + sum_j (d theta_j tau_ij/T_j - theta_j tau_ij d T_j/T_j^2))`. The starting equations are those of the UNIQUAC model, whose source was not read.
