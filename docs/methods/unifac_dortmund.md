# Methods: unifac_dortmund.rs

The modified UNIFAC (Dortmund) model. The residual part is the one of `unifac` (`crate::unifac::residual`), with temperature-dependent interactions `psi_mn = exp(-(a + b t + c t^2)/t)` that the caller maps to the tables of `Interaction`. The source paper was not read; the sections are not complete (see docs/missing-citations.txt). Same input checks and errors as unifac.md.

## unifac_dortmund_ln_gamma

After the residual call: `r_i = sum_k nu_ik R_k`, `q_i = sum_k nu_ik Q_k`, `r34_i = r_i^0.75`, `V_i = r_i/sum_j xn_j r_j`, `F_i = q_i/sum_j xn_j q_j`, `W_i = r34_i/sum_j xn_j r34_j`, `ln gamma_i^C = ((1 - W_i) + ln W_i) - (5 q_i)((1 - V_i/F_i) + ln(V_i/F_i))`, `ln gamma_i = ln gamma_i^C + ln gamma_i^R`. The exponent 0.75 is fixed in the code. No iteration.

## unifac_dortmund_gibbs_excess

`gE/(R t) = sum_i xn_i ln gamma_i` with the values of unifac_dortmund_ln_gamma, summed in index order.
