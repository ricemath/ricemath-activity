# Methods: derivatives_n.rs

## wilson_ln_gamma_dn

Mole-amount derivative of the Wilson `ln gamma_i`. `D_ik = s d ln gamma_i/dN_k` at `N = x`, with `y = x/s`, `S_i = sum_j y_j Lambda_ij`, `s dy_j/dN_k = delta_jk - y_j`, so `dS_i = Lambda_ik - S_i` and `D_ik = -dS_i/S_i - sum_j [delta_jk Lambda_ji/S_j - y_j Lambda_ji Lambda_jk/S_j^2]`. Derived by the chain rule from the Wilson equations; those equations come from a source that was not read, so the section is not complete. Sums in index order, `f64`; errors as the Wilson model.
