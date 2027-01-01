# ricemath-activity for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

## In plain words

This library tells you how far the liquids in a mixture are from ideal behaviour. It also tells you the pressure at which a mixture boils or condenses. You give the numbers of your liquids, and you get numbers back. The Fortran module `ricemath_activity` calls the C library through `iso_c_binding`.

The [source folder](https://github.com/ricemath/ricemath-activity/tree/main/fortran) is in the repository.

## Install

You need a Fortran compiler (gfortran), [fpm](https://fpm.fortran-lang.org) and Rust. Get the repository. Build the C library in its top folder:

```sh
cargo build --release -p ricemath-activity-capi
```

Then add the package to the `fpm.toml` of your project. Put the path of your copy of the repository:

```toml
[dependencies]
ricemath_activity = { path = "../ricemath-activity/fortran" }
```

Tell fpm and your computer where the C library is. These lines are for Linux:

```sh
LIB="$PWD/../ricemath-activity/target/release"
LD_LIBRARY_PATH="$LIB" fpm run --link-flag "-L$LIB"
```

## Example

```fortran
program example
    use, intrinsic :: iso_c_binding
    use ricemath_activity
    implicit none
    real(c_double), target :: a(4), b(4)
    real(c_double) :: x(2), work(2), ln_gamma(2), ge
    type(rm_activity_interaction) :: lambda
    type(rm_activity_error_detail) :: detail
    integer(c_int32_t) :: code

    ! Tables are read row after row.
    a = [0.0_c_double, -0.3_c_double, 0.2_c_double, 0.0_c_double]
    b = [0.0_c_double, -150.0_c_double, -420.0_c_double, 0.0_c_double]
    lambda = interaction_table(2, a, b)
    x = [0.4_c_double, 0.6_c_double]

    code = wilson_ln_gamma(lambda, 350.0_c_double, x, 2_c_size_t, work, 2_c_size_t, &
        ln_gamma, 2_c_size_t, detail)
    if (code /= RM_ACTIVITY_OK) error stop detail_text(detail%reason)
    print "(2f12.8)", ln_gamma

    code = wilson_gibbs_excess(lambda, 350.0_c_double, x, 2_c_size_t, ge, detail)
    print "(f12.8)", ge

    ! A rejected input: the program goes on.
    code = wilson_gibbs_excess(lambda, 0.0_c_double, x, 2_c_size_t, ge, detail)
    print "(a, 1x, a)", error_kind_name(error_kind(code)), detail_text(detail%field)
end program example
```

Output:

```text
  0.49619680  0.20849131
  0.32357351
invalid_input t
```

## How to read an error

Each function gives back a number, `code`. The program does not stop.

- `code == RM_ACTIVITY_OK` (0): the call worked.
- `error_kind(code)`: `RM_ACTIVITY_INVALID_INPUT`, `RM_ACTIVITY_NO_VALUE`, `RM_ACTIVITY_NOT_CONVERGED`, `RM_ACTIVITY_NULL_POINTER`, `RM_ACTIVITY_PANIC` or `RM_ACTIVITY_UNKNOWN_ERROR`.
- `error_kind_name(error_kind(code))`: the same as text, such as `invalid_input`.

The last argument, `detail`, is a `type(rm_activity_error_detail)`. You can leave it out. `detail_text(detail%field)` is the name of the wrong input, when there is one. `detail_text(detail%reason)` says why. Do not use the output of a call that failed.

## Common rules

- Real numbers are `real(c_double)`. Lengths are `integer(c_size_t)`. An argument whose name ends in `_len` is the length of the array before it.
- A function whose name ends in `_f32` takes `real(c_float)` numbers and computes in single precision. The `work` array stays `real(c_double)`, except in `dew_pressure_f32`.
- `t` is a temperature in K. `x` and `y` are mole amounts. The library scales them so that they add to 1.
- A logarithm of an activity coefficient has no unit. Zero means ideal behaviour.
- A table is read row after row. For a two-dimensional Fortran array `m`, give `reshape(transpose(m), [n * n])`.

## Models

These functions make the model arguments. The model keeps the address of your arrays, not a copy. Declare the arrays with `target` and keep them as long as you use the model. Each function has an `_f32` form.

- `interaction_table(n, a, b, e, f)`: interaction numbers between `n` components. `a` and `e` have no unit, `b` is in K and `f` is in 1/K. Each table has `n * n` numbers with zeros on the diagonal. You can leave out any of them.
- `nrtl_model(tau, alpha)`: the model for NRTL.
- `uniquac_model(tau, r, q)`: the model for UNIQUAC.
- `regular_model(v, delta)`: molar volumes in m^3/mol and solubility parameters in Pa^(1/2).
- `unifac_groups(n, m, r, q, main, nu)`: `n` molecules as sets of groups. `m` is the number of main groups. `r` and `q` have one number for each subgroup. `main` is an `integer(c_size_t)` array with the main group of each subgroup, counted from 0. `nu` says how many times each subgroup is in each component, one component after the other.
- `unifac_model(groups, psi)`: the model for UNIFAC, from groups and a table for the main groups.

`library_version()` gives the version of the C library as text.

For `bubble_pressure` and `dew_pressure` you write a function with the interface `rm_activity_callback`, with `bind(c)`. You give it as `c_funloc(your_function)`. It returns 0, or NaN when it fails.

## Functions

### wilson_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

`code = wilson_gibbs_excess(lambda, t, x, x_len, out, detail)`

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

### wilson_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

`code = wilson_ln_gamma(lambda, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of `c_double` numbers. It needs at least `RM_ACTIVITY_WILSON_WORK * n` entries. `RM_ACTIVITY_WILSON_WORK` is 1.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

### nrtl_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

`code = nrtl_gibbs_excess(model, t, x, x_len, out, detail)`

**Inputs:**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

### nrtl_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

`code = nrtl_ln_gamma(model, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of `c_double` numbers. It needs at least `RM_ACTIVITY_NRTL_WORK * n` entries. `RM_ACTIVITY_NRTL_WORK` is 2.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

### uniquac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

`code = uniquac_gibbs_excess(model, t, x, x_len, out, detail)`

**Inputs:**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

### uniquac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

`code = uniquac_ln_gamma(model, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of `c_double` numbers. It needs at least `RM_ACTIVITY_UNIQUAC_WORK * n` entries. `RM_ACTIVITY_UNIQUAC_WORK` is 1.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

### unifac_work_len

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

`code = unifac_work_len(n, g, out, detail)`

**Inputs:**

- `n`: the number of components.
- `g`: the number of subgroups.

**Result:** The length `3 * g + n`, a whole number of `c_double` entries.

### unifac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

`code = unifac_ln_gamma(model, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:**

- `groups`: the groups of the mixture, from `unifac_groups`.
- `psi`: the interaction table over the main groups. Its size must equal the number `m` of main groups. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of `c_double` numbers. It needs at least `unifac_work_len(n, g)` entries.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

### unifac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

`code = unifac_gibbs_excess(model, t, x, x_len, work, work_len, out, detail)`

**Inputs:**

- `groups`: the groups of the mixture, from `unifac_groups`.
- `psi`: the interaction table over the main groups. Its size must equal the number `m` of main groups. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of `c_double` numbers. It needs at least `unifac_work_len(n, g)` entries.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

### unifac_dortmund_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

`code = unifac_dortmund_gibbs_excess(model, t, x, x_len, work, work_len, out, detail)`

**Inputs:**

- `groups`: the groups of the mixture, from `unifac_groups`.
- `psi`: the interaction table over the main groups. Its size must equal the number `m` of main groups. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of `c_double` numbers. It needs at least `unifac_work_len(n, g)` entries.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

### unifac_dortmund_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

`code = unifac_dortmund_ln_gamma(model, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:**

- `groups`: the groups of the mixture, from `unifac_groups`.
- `psi`: the interaction table over the main groups. Its size must equal the number `m` of main groups. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of `c_double` numbers. It needs at least `unifac_work_len(n, g)` entries.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

### regular_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

`code = regular_ln_gamma(model, t, x, x_len, out, out_len, detail)`

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

### regular_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

`code = regular_gibbs_excess(model, t, x, x_len, out, detail)`

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

### regular_flory_huggins_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

`code = regular_flory_huggins_gibbs_excess(model, t, x, x_len, out, detail)`

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

### regular_flory_huggins_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

`code = regular_flory_huggins_ln_gamma(model, t, x, x_len, out, out_len, detail)`

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

### margules_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

`code = margules_gibbs_excess(a12, a21, x1, out, detail)`

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

### margules_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

`code = margules_ln_gamma(a12, a21, x1, out, detail)`

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

### van_laar_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

`code = van_laar_gibbs_excess(a12, a21, x1, out, detail)`

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

### van_laar_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

`code = van_laar_ln_gamma(a12, a21, x1, out, detail)`

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

### bubble_pressure

**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

`code = bubble_pressure(psat, psat_len, x, x_len, ln_gamma, y, y_len, out, detail)`

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `x`: the amount of each component in the liquid. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `y`: the place for the vapour fractions. It must have exactly one entry for each component.

**Result:** The bubble pressure, in the unit of `psat`. It also writes the vapour fractions into `y`.

### dew_pressure

**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

`code = dew_pressure(psat, psat_len, y, y_len, ln_gamma, work, work_len, x, x_len, out, detail)`

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `y`: the amount of each component in the vapour. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `work`: spare memory of the number type. It must be at least as long as `psat`.
- `x`: the place for the liquid fractions. It must have exactly one entry for each component.

**Result:** The dew pressure, in the unit of `psat`. It also writes the liquid fractions into `x`.

### wilson_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

`code = wilson_ln_gamma_dt(lambda, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### wilson_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

`code = wilson_excess_enthalpy(lambda, t, x, x_len, work, work_len, out, detail)`

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### wilson_ln_gamma_dn

**In plain words:** Compute the composition derivative matrix.

`code = wilson_ln_gamma_dn(lambda, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** An n by n dimensionless row-major matrix, sum(x) times d ln(gamma_i)/dN_j.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### nrtl_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

`code = nrtl_ln_gamma_dt(model, t, x, x_len, alpha_dt, alpha_dt_len, work, work_len, out, out_len, detail)`

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### nrtl_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

`code = nrtl_excess_enthalpy(model, t, x, x_len, alpha_dt, alpha_dt_len, work, work_len, out, detail)`

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### uniquac_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

`code = uniquac_ln_gamma_dt(model, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### uniquac_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

`code = uniquac_excess_enthalpy(model, t, x, x_len, work, work_len, out, detail)`

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

Example of one call of each group, with the table, `x` and `work` of the example above (`nrtl` and `uniquac` are their model types):

```fortran
code = wilson_ln_gamma_dt(lambda, 350.0_c_double, x, 2_c_size_t, work, 2_c_size_t, &
    ln_gamma, 2_c_size_t, detail)
code = wilson_excess_enthalpy(lambda, 350.0_c_double, x, 2_c_size_t, work, 2_c_size_t, ge, detail)
```

### unifac_dt_work_len

**In plain words:** Tells you how long the work array must be for UNIFAC temperature derivatives, including Dortmund.

`code = unifac_dt_work_len(g, out, detail)`

**Inputs:** `g`, the number of subgroups, as `integer(c_size_t)`.

**Result:** Writes `7 * g` into the `integer(c_size_t)` output. The length counts `real(c_double)` entries. The length saturates at the largest C size when the product overflows.

**It fails when:** The C output pointer is null. The Fortran binding requires a writable output variable.

### unifac_dn_work_len

**In plain words:** Tells you how long the work array must be for UNIFAC composition derivatives, including Dortmund.

`code = unifac_dn_work_len(g, out, detail)`

**Inputs:** `g`, the number of subgroups, as `integer(c_size_t)`.

**Result:** Writes `6 * g` into the `integer(c_size_t)` output. The length counts `real(c_double)` entries. The length saturates at the largest C size when the product overflows.

**It fails when:** The C output pointer is null. The Fortran binding requires a writable output variable.

### unifac_ln_gamma_dt

**In plain words:** Gives the change in each activity logarithm with temperature, with original UNIFAC.

`code = unifac_ln_gamma_dt(model, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:** `model` from `unifac_model`, positive temperature `t` in K, and nonnegative mole amounts `x` with a positive finite sum. The interaction table uses `a + b/t + e ln(t) + f t`. Use `unifac_dt_work_len` to size the `real(c_double)` work array for the number of subgroups.

**Result:** One temperature derivative per component in 1/K, at fixed mole amounts. `out_len` must equal the number of components.

**It fails when:** The model, temperature, mole amounts or buffer lengths are invalid, or the result is not finite. A failed call preserves `out`. The optional `detail` argument gives the error field and reason.

### unifac_excess_enthalpy

**In plain words:** Gives the molar excess enthalpy, with original UNIFAC.

`code = unifac_excess_enthalpy(model, t, x, x_len, work, work_len, out, detail)`

**Inputs:** `model` from `unifac_model`, positive temperature `t` in K, and nonnegative mole amounts `x` with a positive finite sum. The interaction table uses `a + b/t + e ln(t) + f t`. Use `unifac_dt_work_len` to size the `real(c_double)` work array for the number of subgroups.

**Result:** Molar excess enthalpy in J/mol, written to the scalar `out`.

**It fails when:** The model, temperature, mole amounts or buffer lengths are invalid, or the result is not finite. A failed call preserves `out`. The optional `detail` argument gives the error field and reason.

### unifac_ln_gamma_dn

**In plain words:** Gives the change in each activity logarithm with composition, with original UNIFAC.

`code = unifac_ln_gamma_dn(model, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:** `model` from `unifac_model`, positive temperature `t` in K, and nonnegative mole amounts `x` with a positive finite sum. The interaction table uses `a + b/t + e ln(t) + f t`. Use `unifac_dn_work_len` to size the `real(c_double)` work array for the number of subgroups.

**Result:** An `n * n` dimensionless matrix, row by row: `sum(x)` times the derivative of each activity logarithm with respect to each mole amount. `out_len` must equal `n * n`.

**It fails when:** The model, temperature, mole amounts or buffer lengths are invalid, or the result is not finite. A failed call preserves `out`. The optional `detail` argument gives the error field and reason.

### unifac_dortmund_ln_gamma_dt

**In plain words:** Gives the change in each activity logarithm with temperature, with Dortmund UNIFAC.

`code = unifac_dortmund_ln_gamma_dt(model, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:** `model` from `unifac_model`, positive temperature `t` in K, and nonnegative mole amounts `x` with a positive finite sum. The interaction table uses `a + b/t + e ln(t) + f t`. Use `unifac_dt_work_len` to size the `real(c_double)` work array for the number of subgroups.

**Result:** One temperature derivative per component in 1/K, at fixed mole amounts. `out_len` must equal the number of components.

**It fails when:** The model, temperature, mole amounts or buffer lengths are invalid, or the result is not finite. A failed call preserves `out`. The optional `detail` argument gives the error field and reason.

### unifac_dortmund_excess_enthalpy

**In plain words:** Gives the molar excess enthalpy, with Dortmund UNIFAC.

`code = unifac_dortmund_excess_enthalpy(model, t, x, x_len, work, work_len, out, detail)`

**Inputs:** `model` from `unifac_model`, positive temperature `t` in K, and nonnegative mole amounts `x` with a positive finite sum. The interaction table uses `a + b/t + e ln(t) + f t`. Use `unifac_dt_work_len` to size the `real(c_double)` work array for the number of subgroups.

**Result:** Molar excess enthalpy in J/mol, written to the scalar `out`.

**It fails when:** The model, temperature, mole amounts or buffer lengths are invalid, or the result is not finite. A failed call preserves `out`. The optional `detail` argument gives the error field and reason.

### unifac_dortmund_ln_gamma_dn

**In plain words:** Gives the change in each activity logarithm with composition, with Dortmund UNIFAC.

`code = unifac_dortmund_ln_gamma_dn(model, t, x, x_len, work, work_len, out, out_len, detail)`

**Inputs:** `model` from `unifac_model`, positive temperature `t` in K, and nonnegative mole amounts `x` with a positive finite sum. The interaction table uses `a + b/t + e ln(t) + f t`. Use `unifac_dn_work_len` to size the `real(c_double)` work array for the number of subgroups.

**Result:** An `n * n` dimensionless matrix, row by row: `sum(x)` times the derivative of each activity logarithm with respect to each mole amount. `out_len` must equal `n * n`.

**It fails when:** The model, temperature, mole amounts or buffer lengths are invalid, or the result is not finite. A failed call preserves `out`. The optional `detail` argument gives the error field and reason.

## Slopes and stability

- `code = margules_ln_gamma_dx(a12, a21, x1, out, detail)` and `code = van_laar_ln_gamma_dx(a12, a21, x1, out, detail)`: how fast each of the two logarithms changes with `x1`, no unit.
- `code = margules_stability(a12, a21, x1, out, detail)` and `code = van_laar_stability(a12, a21, x1, out, detail)`: a number without unit that tests whether the liquid stays as one phase.
- `nrtl_ln_gamma_dn`, `uniquac_ln_gamma_dn`, `regular_ln_gamma_dn`, `regular_flory_huggins_ln_gamma_dn`: the inputs of the `ln_gamma` function of the model. Result: `n * n` changes with the mole amounts, row after row, no unit.

## Salt solutions

- `code = dhll_ln_gamma(a, z_plus, z_minus, ionic_strength, out, detail)`: the Debye-Hueckel limiting law.
- `code = edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength, out, detail)`: the extended Debye-Hueckel law.
- `code = davies_ln_gamma(a, z_plus, z_minus, ionic_strength, out, detail)`: the Davies equation.
- `code = pitzer_ln_gamma(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality, out, detail)`: the Pitzer mean ionic logarithm of one salt.
- `code = pitzer_osmotic_coefficient(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality, out, detail)`: the Pitzer osmotic coefficient of one salt.

`ionic_strength` and `molality` are in mol/kg. `z_plus`, `z_minus`, `z_m` and `z_x` are charge numbers without sign. `nu_m` and `nu_x` count the ions in one formula of the salt. The results have no unit.

## Release notes

### 0.1.1

First Fortran module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
