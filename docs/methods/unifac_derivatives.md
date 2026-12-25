# Methods: unifac_derivatives.rs

Temperature and composition derivatives of UNIFAC and Dortmund UNIFAC, by the product and quotient rules on the equations of `unifac` and `unifac_dortmund`. The model equations come from sources that were not read, so the derivative sections are not complete (see docs/missing-citations.txt). `f64`, sums in index order, one final rounding. The model functions are not called.

## unifac_dt_work_len

Definition: the length of `work` that the temperature functions need, as a function of the number `g` of subgroups. A `const fn`, no error.

## unifac_dn_work_len

Definition: the length of `work` that the composition functions need, as a function of `g`. A `const fn`, no error.

## unifac_ln_gamma_dt

The combinatorial part has no temperature dependence. With `Theta_k`, `D_k` of the group step: `D_dot_k = sum_m Theta_m psi_mk E_dot_mk`, `ln Gamma_dot_k = Q_k (-D_dot_k/D_k - sum_m Theta_m psi_km (E_dot_km - D_dot_m/D_m)/D_m)`, `ln gamma_dot_i = sum_k nu_ik (ln Gamma_dot_k - ln Gamma_dot_k^(i))`.

## unifac_excess_enthalpy

`hE = -R T^2 sum_i xn_i ln gamma_dot_i` in J/mol, with the values of unifac_ln_gamma_dt.

## unifac_dortmund_ln_gamma_dt

The same temperature derivative of the residual part as unifac_ln_gamma_dt; the Dortmund combinatorial part has no temperature dependence.

## unifac_dortmund_excess_enthalpy

`hE = -R T^2 sum_i xn_i ln gamma_dot_i` in J/mol, with the values of unifac_dortmund_ln_gamma_dt.

## unifac_ln_gamma_dn

Composition derivative with `s d xn_m/dN_j = delta_mj - xn_m` at fixed `t`: `dN_k = nu_jk - Nbar_k`, `dTheta_k = (Q_k dN_k - Theta_k sum_l Q_l dN_l)/den`, `dD_k = sum_m dTheta_m psi_mk`, `dlnGamma_k = Q_k(-dD_k/D_k - sum_m (dTheta_m psi_km/D_m - Theta_m psi_km dD_m/D_m^2))`; the residual is `sum_k nu_ik dlnGamma_k` (the pure-component step is constant). Combinatorial: `dR = r_j - Rs`, `dQ = q_j - Qs`, `dV = -V dR/Rs`, `U = V/F`, `dU = U (dQ/Qs - dR/Rs)`, and `(1/V - 1) dV - 5 q_i (1/U - 1) dU`.

## unifac_dortmund_ln_gamma_dn

As unifac_ln_gamma_dn for the residual; the combinatorial part uses `W = r_i^0.75/Ws`, `dW = -W (r_j^0.75 - Ws)/Ws` and the term `(1/W - 1) dW - 5 q_i (1/U - 1) dU`.
