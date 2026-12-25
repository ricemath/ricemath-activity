# Methods: unifac.rs

The original UNIFAC group-contribution model, with caller parameters (`Groups`, `Interaction`). The source paper was not read; the model sections are not complete (see docs/missing-citations.txt). `psi_mn = exp(E_mn(t))` over the main groups. Input checks, in order: `psi.count() == groups.main_groups()`; `t` finite and above 0; `x` finite, at least 0, sum `s` above 0; `work` at least `unifac_work_len(n, g)`; for `unifac_ln_gamma`, `out` exactly `n`. A result that is not finite gives `Error::NoValue`. Steps run in `f64`, sums in index order.

## unifac_work_len

Definition: the number of `f64` entries of `work` that the functions need, `3 * g + n` with `g` subgroups and `n` components. A `const fn`, no error.

## unifac_ln_gamma

`r_i = sum_k nu_ik R_k`, `q_i = sum_k nu_ik Q_k`. Group step for amounts `N_k`: `den = sum_k Q_k N_k`, `Theta_k = Q_k N_k / den`, `D_k = sum_m Theta_m psi_mk`, `ln Gamma_k = Q_k ((1 - ln D_k) - sum_m (Theta_m psi_km)/D_m)`. Residual: the group step with `N_k = sum_j xn_j nu_jk`, then for each component `i` the group step with `N_k = nu_ik`, and `ln gamma_i^R = sum_k nu_ik (ln Gamma_k - ln Gamma_k^(i))`. Combinatorial: `V_i = r_i / sum_j xn_j r_j`, `F_i = q_i / sum_j xn_j q_j`, `ln gamma_i^C = ((1 - V_i) + ln V_i) - (5 q_i)((1 - V_i/F_i) + ln(V_i/F_i))`. Result `ln gamma_i = ln gamma_i^C + ln gamma_i^R`. No iteration.

## unifac_gibbs_excess

`gE/(R t) = sum_i xn_i ln gamma_i`, with `ln gamma_i` as in unifac_ln_gamma, summed in index order.
