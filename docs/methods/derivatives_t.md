# Methods: derivatives_t.rs

Temperature derivatives at fixed composition (`x` normalised, `r` and `q` fixed) and the excess enthalpy. With a dot for `d/dT`: `E_dot = -b/T^2 + e/T + f`, `d exp(E)/dT = exp(E) E_dot`. `hE = -R T^2 sum_i x_i ln_gamma_dot_i` in J/mol. Sums in index order, `f64`, one final rounding. The model equations that these start from come from sources that were not read; no section is complete (see docs/missing-citations.txt).

## wilson_ln_gamma_dt

`S_i = sum_j x_j Lambda_ij`, `S_dot_i = sum_j x_j Lambda_ij E_dot_ij`, `ln_gamma_dot_i = -S_dot_i/S_i - sum_j (x_j Lambda_ji/S_j)(E_dot_ji - S_dot_j/S_j)`.

## wilson_excess_enthalpy

`hE = -R T^2 sum_i x_i ln_gamma_dot_i` with the values of wilson_ln_gamma_dt.

## nrtl_ln_gamma_dt

`G_dot_ij = -G_ij (alpha_dot_ij tau_ij + alpha_ij tau_dot_ij)`; `S_dot_j = sum_k x_k G_dot_kj`; `C_dot_j = sum_k x_k (tau_dot_kj G_kj + tau_kj G_dot_kj)`; with `r_j = C_j/S_j`, `r_dot_j = (C_dot_j - r_j S_dot_j)/S_j`, `w_ij = x_j G_ij/S_j`: `ln_gamma_dot_i = r_dot_i + sum_j [w_dot_ij (tau_ij - r_j) + w_ij (tau_dot_ij - r_dot_j)]`.

## nrtl_excess_enthalpy

`hE = -R T^2 sum_i x_i ln_gamma_dot_i` with the values of nrtl_ln_gamma_dt.

## uniquac_ln_gamma_dt

`theta` is fixed, `U_i = sum_j theta_j tau_ji`, `ln_gamma_dot_i = -q_i [U_dot_i/U_i + sum_j (theta_j tau_ij/U_j)(E_dot_ij - U_dot_j/U_j)]`.

## uniquac_excess_enthalpy

`hE = -R T^2 sum_i x_i ln_gamma_dot_i` with the values of uniquac_ln_gamma_dt.
