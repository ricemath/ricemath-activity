# Methods: regular.rs

Regular solution (Scatchard-Hildebrand) and the Flory-Huggins combinatorial term. `v` liquid molar volumes in m^3/mol, `delta` solubility parameters in Pa^(1/2), `t` in K, `x` mole amounts. `xn_j = x_j / s`, `s = sum(x)`; sums start at 0 and add in index order, in `f64`. `R` is `GAS_CONSTANT` in J/(mol K). No iteration, no branch. The sources (Hildebrand and Scott; Flory 1942; Huggins 1942) were not read; none of these sections is complete (see docs/missing-citations.txt). Errors: `InvalidInput` naming the argument for a bad `v`, `delta`, `t` or `x`; `NoValue` for a result that is not finite.

Common steps: `vbar = sum_j xn_j v_j`, `vd = sum_j (xn_j v_j) delta_j`, `dbar = vd / vbar`, `rt = R t`, `dd_i = delta_i - dbar`.

## regular_ln_gamma

`ln gamma_i = (v_i (dd_i dd_i)) / rt`.

## regular_gibbs_excess

`gE/(R t) = (sum_i (xn_i v_i)(dd_i dd_i)) / rt`.

## regular_flory_huggins_ln_gamma

`ln gamma_i = (v_i (dd_i dd_i))/rt + ((ln(v_i/vbar) + 1) - v_i/vbar)`.

## regular_flory_huggins_gibbs_excess

`gE/(R t) = (sum_i (xn_i v_i)(dd_i dd_i))/rt + sum_i xn_i ln(v_i/vbar)`.

## regular_ln_gamma_dn

`D_ij = s d(ln gamma_i)/d(N_j) = (((-2 v_i) v_j)(dd_i dd_j))/(rt vbar)`, row-major, by differentiation of regular_ln_gamma at `N = x`.

## regular_flory_huggins_ln_gamma_dn

As regular_ln_gamma_dn plus the term `((v_i - vbar)(v_j - vbar))/(vbar vbar)`, from the differentiation of the Flory-Huggins part.
