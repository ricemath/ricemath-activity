# ricemathactivity for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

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

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md).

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

## UNIFAC derivatives

Each derivative takes `(groups, psi, t, x)`, the same inputs as `unifac_ln_gamma`.
Use `unifac_groups` for the molecule groups and `interaction_table` for the main-group
interactions. Temperature `t` is finite and above zero, in K. Mole amounts `x` are
finite and nonnegative with a positive sum. R allocates the workspace for each call.

### unifac_ln_gamma_dt

**In plain words:** Tells you how each activity number changes with temperature in original UNIFAC.

`unifac_ln_gamma_dt(groups, psi, t, x)` returns one temperature derivative of
`ln gamma` per component, in 1/K.

### unifac_excess_enthalpy

**In plain words:** Tells you the excess molar enthalpy with original UNIFAC.

`unifac_excess_enthalpy(groups, psi, t, x)` returns one number in J/mol.

### unifac_ln_gamma_dn

**In plain words:** Tells you how each activity number changes with the mole amounts in original UNIFAC.

`unifac_ln_gamma_dn(groups, psi, t, x)` returns an `n` by `n` matrix of
`sum(x) * d ln gamma_i / d N_j`, without unit. Rows are the activity component
`i`; columns are the amount component `j` at fixed temperature and other amounts.

### unifac_dortmund_ln_gamma_dt

**In plain words:** Tells you how each activity number changes with temperature in Dortmund UNIFAC.

`unifac_dortmund_ln_gamma_dt(groups, psi, t, x)` returns one derivative per component, in 1/K.

### unifac_dortmund_excess_enthalpy

**In plain words:** Tells you the excess molar enthalpy with Dortmund UNIFAC.

`unifac_dortmund_excess_enthalpy(groups, psi, t, x)` returns one number in J/mol.

### unifac_dortmund_ln_gamma_dn

**In plain words:** Tells you how each activity number changes with the mole amounts in Dortmund UNIFAC.

`unifac_dortmund_ln_gamma_dn(groups, psi, t, x)` returns an `n` by `n` matrix with
the same scaled derivative and layout as `unifac_ln_gamma_dn`.

### unifac_dt_work_len

**In plain words:** Tells you the workspace length for either UNIFAC model's temperature derivatives and excess enthalpy.

`unifac_dt_work_len(g)` takes the number of subgroups and returns the number of
`f64` workspace entries. R allocates this workspace automatically.

### unifac_dn_work_len

**In plain words:** Tells you the workspace length for either UNIFAC model's composition derivatives.

`unifac_dn_work_len(g)` takes the number of subgroups and returns the number of
`f64` workspace entries. R allocates this workspace automatically.

Invalid model inputs stop with a `ricemath_activity_error`, retaining the C error
kind and input field. Workspace counts must be whole numbers from 0 to 1048576,
as for `unifac_work_len`; a wrong R type or count gives an ordinary R error.

## Slopes and stability

- `margules_ln_gamma_dx`, `van_laar_ln_gamma_dx` `(a12, a21, x1)`: how fast a logarithm changes with `x1`, no unit.
- `margules_stability`, `van_laar_stability` `(a12, a21, x1)`: a number without unit that tests whether the liquid stays as one phase.
- `nrtl_ln_gamma_dn`, `uniquac_ln_gamma_dn`, `regular_ln_gamma_dn`, `regular_flory_huggins_ln_gamma_dn`: the same inputs as the `ln_gamma` function of the model. Result: an `n` by `n` matrix of changes with the mole amounts, no unit.

## Temperature slopes and excess enthalpy

### wilson_ln_gamma_dt

**In plain words:** Tells you how the activity numbers change with temperature, with the Wilson model. You need it when the temperature moves.

`wilson_ln_gamma_dt(lambda, t, x)`. Inputs: a table from `interaction_table`, `t` in K (finite, above 0), mole amounts `x` (each at least 0, sum above 0). Result: one number for each component, the change of `ln gamma` per kelvin, in 1/K. Errors: a rejected input is an error of class `ricemath_activity_error`.

```r
lambda <- interaction_table(n = 2, a = matrix(c(0, 0.4, -0.2, 0), 2, byrow = TRUE), b = matrix(0, 2, 2))
cat(sprintf("%.6f", wilson_ln_gamma_dt(lambda, 330, c(0.3, 0.7))), fill = TRUE)
```

```text
-0.000000 -0.000000
```

### wilson_excess_enthalpy

**In plain words:** Calculates the excess enthalpy of the mixture, with the Wilson model.

`wilson_excess_enthalpy(lambda, t, x)`. Same inputs as above. Result: one number, in J/mol of mixture. Errors: as above.

```r
cat(sprintf("%.6f", wilson_excess_enthalpy(lambda, 330, c(0.3, 0.7))), fill = TRUE)
```

```text
-0.000000
```

### wilson_ln_gamma_dn

**In plain words:** Tells you how the activity numbers change when you add more of one component, with the Wilson model.

`wilson_ln_gamma_dn(lambda, t, x)`. Same inputs as above. Result: an `n` by `n` matrix, row by row; entry `i, k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`, no unit. Errors: as above.

```r
cat(sprintf("%.6f", wilson_ln_gamma_dn(lambda, 330, c(0.3, 0.7))), fill = TRUE)
```

```text
0.202969 -0.086987 -0.086987 0.037280
```

### nrtl_ln_gamma_dt

**In plain words:** Tells you how the activity numbers change with temperature, with the NRTL model.

`nrtl_ln_gamma_dt(tau, alpha, t, x, alpha_dt)`. Inputs: as for `nrtl_ln_gamma`, and `alpha_dt`, the change of each `alpha` with temperature, `n * n` numbers in 1/K. Result: one number for each component, in 1/K. Errors: a rejected input is an error of class `ricemath_activity_error`.

```r
tau <- interaction_table(n = 2, a = matrix(c(0, -0.3, 0.2, 0), 2, byrow = TRUE), b = matrix(c(0, -150, -420, 0), 2, byrow = TRUE))
alpha <- c(0, 0.3, 0.3, 0)
cat(sprintf("%.6f", nrtl_ln_gamma_dt(tau, alpha, 330, c(0.3, 0.7), alpha / 1024)), fill = TRUE)
```

```text
0.003249 0.000453
```

### nrtl_excess_enthalpy

**In plain words:** Calculates the excess enthalpy of the mixture, with the NRTL model.

`nrtl_excess_enthalpy(tau, alpha, t, x, alpha_dt)`. Same inputs as above. Result: one number, in J/mol of mixture. Errors: as above.

```r
cat(sprintf("%.6f", nrtl_excess_enthalpy(tau, alpha, 330, c(0.3, 0.7), alpha / 1024)), fill = TRUE)
```

```text
-1169.804224
```

### uniquac_ln_gamma_dt

**In plain words:** Tells you how the activity numbers change with temperature, with the UNIQUAC model.

`uniquac_ln_gamma_dt(r, q, tau, t, x)`. Inputs: as for `uniquac_ln_gamma`. Result: one number for each component, in 1/K. Errors: a rejected input is an error of class `ricemath_activity_error`.

```r
cat(sprintf("%.6f", uniquac_ln_gamma_dt(c(1.2, 0.9), c(1.1, 0.8), tau, 330, c(0.3, 0.7))), fill = TRUE)
```

```text
-0.001009 -0.000474
```

### uniquac_excess_enthalpy

**In plain words:** Calculates the excess enthalpy of the mixture, with the UNIQUAC model.

`uniquac_excess_enthalpy(r, q, tau, t, x)`. Same inputs as above. Result: one number, in J/mol of mixture. Errors: as above.

```r
cat(sprintf("%.6f", uniquac_excess_enthalpy(c(1.2, 0.9), c(1.1, 0.8), tau, 330, c(0.3, 0.7))), fill = TRUE)
```

```text
574.790956
```

Each of the seven also has a `_f32` form that computes in single precision.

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
