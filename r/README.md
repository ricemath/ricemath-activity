# ricemathactivity for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This package tells you how far the liquids in a mixture are from ideal behaviour. It also tells you the pressure at which a mixture boils or condenses. You give the numbers of your liquids, and you get numbers back.

The [source folder](https://github.com/ricemath/ricemath-activity/tree/main/r) is in the repository.

## Install

You need R, a C compiler and Rust. Get the repository, then run these two commands in its top folder:

```sh
cargo build --release -p ricemath-activity-capi
R CMD INSTALL r
```

The first command builds the C library. The second command puts it into the R package. If the C library is in other folders, name them in `RICEMATH_ACTIVITY_INCLUDE` and `RICEMATH_ACTIVITY_LIB_DIR` before the second command.

## Example

```r
library(ricemathactivity)

# A matrix is read row after row.
lambda <- interaction_table(
  n = 2,
  a = matrix(c(0, -0.3, 0.2, 0), 2, byrow = TRUE),
  b = matrix(c(0, -150, -420, 0), 2, byrow = TRUE)
)
x <- c(0.4, 0.6)

cat(sprintf("%.15g", wilson_ln_gamma(lambda, 350, x)), sep = " ", fill = TRUE)
cat(sprintf("%.15g", wilson_gibbs_excess(lambda, 350, x)), sep = " ", fill = TRUE)
cat(sprintf("%.15g", margules_ln_gamma(1.2, 0.8, 0.3)), sep = " ", fill = TRUE)
```

Output:

```text
0.496196803656591 0.208491312550862
0.323573508993153
0.4704 0.1224
```

## Uncertain numbers

Plain calls do not change. A function of the Margules, Van Laar, Debye-Hueckel, Davies and Pitzer
groups also takes an object of the S3 class `uncertain` for each real input. The package needs only
the class name and the accessors `nominal()` and `std_dev()`:

```r
plain <- margules_ln_gamma(1.3, 0.7, 0.35)
measured <- margules_ln_gamma(measured(1.3, 0.01), 0.7, 0.35)
```

The result is made with the operators of the class. A nominal value within 2 standard deviations of a
limit gives the result with a warning of the class `ricemath_activity_near_limit` that names the input.
A field that is unavailable is `NA`, and the result has the attribute `unavailable`.

## How to read an error

A rejected input stops the call with an R error. R itself does not stop. The error has these parts:

- `conditionMessage(e)`: the message, for example one that starts with `invalid input t:`.
- `e$kind_name`: `invalid_input`, `no_value` or `not_converged`.
- `e$field`: the name of the input that is wrong, when there is one.
- `e$status`: the number of the C library.

```r
result <- tryCatch(
  wilson_ln_gamma(lambda, 0, x),
  ricemath_activity_error = function(e) e$field
)
```

Here `result` is `"t"`. An input of the wrong type, such as text, gives an ordinary R error that names the input.

## Common rules

- `t` is a temperature in K.
- `x` and `y` are mole amounts. The library scales them so that they add to 1.
- A logarithm of an activity coefficient has no unit. Zero means ideal behaviour.
- A function whose name ends in `_f32`, such as `margules_ln_gamma_f32`, takes the same inputs and computes in single precision.

## Parameters

`interaction_table(n, a, b, e, f)` makes a table of interaction numbers between `n` components. `a` and `e` have no unit, `b` is in K and `f` is in 1/K. Each is an `n` by `n` matrix, or a vector row after row, with zeros on the diagonal. `e` and `f` can be left out.

`unifac_groups(n, m, r, q, main, nu)` describes `n` molecules as sets of groups. `m` is the number of main groups. `r` (size) and `q` (surface) have one number for each subgroup and no unit. `main` is the main group of each subgroup, counted from 0. `nu` says how many times each subgroup is in each component, one component per row.

`library_version()` gives the version of the C library as text.

## Functions

### wilson_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

`wilson_ln_gamma(lambda, t, x)`. Inputs: a table from `interaction_table`, `t` in K, mole amounts `x`. Result: one logarithm for each component, no unit.

### wilson_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

`wilson_gibbs_excess(lambda, t, x)`. Inputs as above. Result: the excess Gibbs energy divided by `R t`, no unit.

### nrtl_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

`nrtl_ln_gamma(tau, alpha, t, x)`. Inputs: a table `tau`, the `n` by `n` numbers `alpha` (no unit), `t` in K, `x`. Result: one logarithm for each component, no unit.

### nrtl_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

`nrtl_gibbs_excess(tau, alpha, t, x)`. Result: the excess Gibbs energy divided by `R t`, no unit.

### uniquac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

`uniquac_ln_gamma(r, q, tau, t, x)`. Inputs: size numbers `r` and surface numbers `q` (no unit), a table `tau`, `t` in K, `x`. Result: one logarithm for each component, no unit.

### uniquac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

`uniquac_gibbs_excess(r, q, tau, t, x)`. Result: the excess Gibbs energy divided by `R t`, no unit.

### unifac_work_len

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

`unifac_work_len(n, g)`. Inputs: the number of components and of subgroups. Result: a whole number. In R you do not need it: the package makes the work space itself.

### unifac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

`unifac_ln_gamma(groups, psi, t, x)`. Inputs: groups from `unifac_groups`, a table `psi` for the main groups, `t` in K, `x`. Result: one logarithm for each component, no unit.

### unifac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

`unifac_gibbs_excess(groups, psi, t, x)`. Result: the excess Gibbs energy divided by `R t`, no unit.

### unifac_dortmund_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

`unifac_dortmund_ln_gamma(groups, psi, t, x)`. Inputs as for `unifac_ln_gamma`. Result: one logarithm for each component, no unit.

### unifac_dortmund_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

`unifac_dortmund_gibbs_excess(groups, psi, t, x)`. Result: the excess Gibbs energy divided by `R t`, no unit.

### regular_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

`regular_ln_gamma(v, delta, t, x)`. Inputs: molar volumes `v` in m^3/mol, solubility parameters `delta` in Pa^(1/2), `t` in K, `x`. Result: one logarithm for each component, no unit.

### regular_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

`regular_gibbs_excess(v, delta, t, x)`. Result: the excess Gibbs energy divided by `R t`, no unit.

### regular_flory_huggins_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

`regular_flory_huggins_ln_gamma(v, delta, t, x)`. Inputs as for `regular_ln_gamma`. Result: one logarithm for each component, no unit.

### regular_flory_huggins_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

`regular_flory_huggins_gibbs_excess(v, delta, t, x)`. Result: the excess Gibbs energy divided by `R t`, no unit.

### margules_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

`margules_ln_gamma(a12, a21, x1)`. Inputs: two fitted numbers and the mole fraction of component 1, all without unit. Result: two logarithms, no unit.

### margules_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

`margules_gibbs_excess(a12, a21, x1)`. Result: the excess Gibbs energy divided by `R t`, no unit.

### van_laar_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

`van_laar_ln_gamma(a12, a21, x1)`. Inputs as for Margules; `a12` and `a21` are both 0, both above 0 or both below 0. Result: two logarithms, no unit.

### van_laar_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

`van_laar_gibbs_excess(a12, a21, x1)`. Result: the excess Gibbs energy divided by `R t`, no unit.

### bubble_pressure

**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

`bubble_pressure(psat, x, ln_gamma)`. Inputs: vapour pressures `psat` of the pure liquids, liquid mole amounts `x`, and your function that takes mole fractions and returns one logarithm for each component. Result: a list with `pressure`, in the unit of `psat`, and the vapour fractions `y`.

### dew_pressure

**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

`dew_pressure(psat, y, ln_gamma)`. Inputs: `psat`, vapour mole amounts `y` and your function. Result: a list with `pressure`, in the unit of `psat`, and the liquid fractions `x`.

## Slopes and stability

- `margules_ln_gamma_dx`, `van_laar_ln_gamma_dx` `(a12, a21, x1)`: how fast a logarithm changes with `x1`, no unit.
- `margules_stability`, `van_laar_stability` `(a12, a21, x1)`: a number without unit that tests whether the liquid stays as one phase.
- `nrtl_ln_gamma_dn`, `uniquac_ln_gamma_dn`, `regular_ln_gamma_dn`, `regular_flory_huggins_ln_gamma_dn`: the same inputs as the `ln_gamma` function of the model. Result: an `n` by `n` matrix of changes with the mole amounts, no unit.

## Salt solutions

- `dhll_ln_gamma(a, z_plus, z_minus, ionic_strength)`: the Debye-Hueckel limiting law.
- `edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength)`: the extended Debye-Hueckel law.
- `davies_ln_gamma(a, z_plus, z_minus, ionic_strength)`: the Davies equation.
- `pitzer_ln_gamma` and `pitzer_osmotic_coefficient` `(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)`: the Pitzer equations for one salt.

`ionic_strength` and `molality` are in mol/kg. `z_plus`, `z_minus`, `z_m` and `z_x` are charge numbers without sign. `nu_m` and `nu_x` count the ions in one formula of the salt. The results are a logarithm of an activity coefficient, or an osmotic coefficient, both without unit.

## Release notes

### 0.1.1

First R package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
