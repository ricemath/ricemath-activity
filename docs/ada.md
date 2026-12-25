# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

The Ada package `Ricemath_Activity` gives you activity coefficients and vapour-liquid pressures for liquid mixtures. You supply all model parameters. The library holds no table of published values. It uses no heap and no exceptions for errors: each call returns a status or a result record. It needs Ada 2022 and has no dependency.

## Install

The crate is not in the Alire index yet. Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-activity
```

With Alire, run this command in your own crate. It names the crate of `ada/alire.toml` and the path of the copy:

```sh
alr with ricemath_activity --use=<path of the copy>/ada
```

Without Alire, add `with "ricemath_activity";` to your project file and give the path of `ada/ricemath_activity.gpr`. Then build with `gprbuild`:

```sh
cd ricemath-activity/ada
gprbuild -P ricemath_activity.gpr
```

When the crate is in the Alire index, `alr with` will work without `--use`.

## Use

Every model is a generic package. Instantiate `Ricemath_Activity.Model_Support` with `Float` or `Long_Float`, then instantiate the model package with that support package. The binary models need only the type:

```ada
package Model is new Ricemath_Activity.Model_Support (Long_Float);
package Wilson is new Ricemath_Activity.Wilson (Long_Float, Model);
package Binary is new Ricemath_Activity.Binary (Long_Float);
package Electrolyte is new Ricemath_Activity.Electrolyte (Long_Float, Model);
```

Temperature `T` is in kelvin (K), finite and above 0. Amounts `X` are moles or another amount unit; the function turns them into fractions. Binary `X1` is a mole fraction from 0 to 1. `V` is in m3/mol and `Solub` in Pa^(1/2). Pressures use the unit of `Psat`. Activity logarithms, gE/(R t), stability and scaled derivatives have no unit.

## Errors

The function returns `Status` or a result record with `Ok` false. `Fault.Kind` is `Invalid_Input` (the first failed check, with its name and reason), `No_Value` (the result is not finite or does not fit in the type) or `Not_Converged` (dew pressure only). `Message (Fault)` gives the text.

| Kind | Text from `Message` |
|---|---|
| `Invalid_Input` | `invalid input {name}: {reason}` |
| `No_Value` | `no value: {reason}` |
| `Not_Converged` | `not converged after {steps} steps` |

## Functions

The UNIFAC functions for the log activity coefficient and the Gibbs excess energy are in this language, for both models. The `_f32` forms are the same functions: the Ada package is generic over `Real`. The temperature and mole-number derivatives of the log activity coefficient and the excess enthalpy (`unifac_ln_gamma_dt`, `unifac_ln_gamma_dn`, `unifac_excess_enthalpy` and the three Dortmund forms) are not in this language: the Ada package has no solver for the extra derivative work space that they need. Use the C library for them.

### Unifac_Ln_Gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

**Inputs:** `Groups` from `Unifac_Support.New_Groups`, `Psi` from `Interaction`, `T` in kelvin, `X` the mole fractions, `Work` at least `Unifac_Work_Len (n, g)` entries, and `Out_Values` with exactly `n` entries.

**Result:** The natural logarithm of each activity coefficient, written to `Out_Values`. It returns `Status`.

**It fails when:** an input is invalid (`Invalid_Input`, with the name of the input), or a value is not finite (`No_Value`).

**Ada call:** `Unifac.Unifac_Ln_Gamma (Groups, Psi, T, X, Work, Out_Values) return Status`, in an instance `package Unifac is new Ricemath_Activity.Unifac (Real, Support)`.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Status := Unifac.Unifac_Ln_Gamma (Groups, Psi, 330.0, X, Work, Out);`

### Unifac_Gibbs_Excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

**Inputs:** the same as [Unifac_Ln_Gamma](#unifac_ln_gamma), without `Out_Values`.

**Result:** `gE / (R t)`, the sum of `x_i ln gamma_i`, as a `Scalar_Result`.

**It fails when:** an input is invalid (`Invalid_Input`) or the result is not finite (`No_Value`).

**Ada call:** `Unifac.Unifac_Gibbs_Excess (Groups, Psi, T, X, Work) return Scalar_Result`.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Result := Unifac.Unifac_Gibbs_Excess (Groups, Psi, 330.0, X, Work);`

### Unifac_Dortmund_Ln_Gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

**Inputs:** the same as [Unifac_Ln_Gamma](#unifac_ln_gamma).

**Result:** The natural logarithm of each activity coefficient, written to `Out_Values`. It returns `Status`.

**It fails when:** an input is invalid (`Invalid_Input`) or a value is not finite (`No_Value`).

**Ada call:** `Unifac.Dortmund_Ln_Gamma (Groups, Psi, T, X, Work, Out_Values) return Status`.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Status := Unifac.Dortmund_Ln_Gamma (Groups, Psi, 330.0, X, Work, Out);`

### Unifac_Dortmund_Gibbs_Excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

**Inputs:** the same as [Dortmund_Ln_Gamma](#dortmund_ln_gamma), without `Out_Values`.

**Result:** `gE / (R t)` as a `Scalar_Result`.

**It fails when:** an input is invalid (`Invalid_Input`) or the result is not finite (`No_Value`).

**Ada call:** `Unifac.Dortmund_Gibbs_Excess (Groups, Psi, T, X, Work) return Scalar_Result`.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Result := Unifac.Dortmund_Gibbs_Excess (Groups, Psi, 330.0, X, Work);`

### Margules_Ln_Gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs (Rust names; the Ada names are in the call):**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Invalid_Input`). Or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Binary.Margules_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result` (package `Ricemath_Activity.Binary`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Binary.Margules_Ln_Gamma (A12 => 1.2, A21 => 0.8, X1 => 0.3);`

### Margules_Gibbs_Excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

**Inputs (Rust names; the Ada names are in the call):**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Invalid_Input`). Or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Binary.Margules_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result` (package `Ricemath_Activity.Binary`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Binary.Margules_Gibbs_Excess (1.2, 0.8, 0.3);`

### Van_Laar_Ln_Gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs (Rust names; the Ada names are in the call):**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Invalid_Input`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Binary.Van_Laar_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result` (package `Ricemath_Activity.Binary`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Binary.Van_Laar_Ln_Gamma (1.2, 0.8, 0.3);`

### Van_Laar_Gibbs_Excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

**Inputs (Rust names; the Ada names are in the call):**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Invalid_Input`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Binary.Van_Laar_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result` (package `Ricemath_Activity.Binary`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Binary.Van_Laar_Gibbs_Excess (1.2, 0.8, 0.3);`

### Wilson_Ln_Gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

**Inputs (Rust names; the Ada names are in the call):**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `WILSON_WORK * n` entries. `WILSON_WORK` is 1.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `t`, `x`, `work`, `out`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Wilson.Wilson_Ln_Gamma (Tau : Values.Interaction; T : Real; X : Real_Array; Work : in out Work_Array; Out_Values : in out Real_Array) return Status` (package `Ricemath_Activity.Wilson`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Wilson.Wilson_Ln_Gamma (Table.Value, 300.0, X, Work, Result);`

### Wilson_Gibbs_Excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

**Inputs (Rust names; the Ada names are in the call):**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `t`, `x`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Wilson.Wilson_Gibbs_Excess (Tau : Values.Interaction; T : Real; X : Real_Array) return Scalar_Result` (package `Ricemath_Activity.Wilson`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Wilson.Wilson_Gibbs_Excess (Table.Value, 300.0, X);`

### Nrtl_Ln_Gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

**Inputs (Rust names; the Ada names are in the call):**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `NRTL_WORK * n` entries. `NRTL_WORK` is 2.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Nrtl.Nrtl_Ln_Gamma (Tau : Values.Interaction; Alpha : Real_Array; T : Real; X : Real_Array; Work : in out Work_Array; Out_Values : in out Real_Array) return Status` (package `Ricemath_Activity.Nrtl`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Nrtl.Nrtl_Ln_Gamma (Table.Value, Alpha, 300.0, X, Work, Result);`

### Nrtl_Gibbs_Excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

**Inputs (Rust names; the Ada names are in the call):**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `alpha`, `t`, `x`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Nrtl.Nrtl_Gibbs_Excess (Tau : Values.Interaction; Alpha : Real_Array; T : Real; X : Real_Array) return Scalar_Result` (package `Ricemath_Activity.Nrtl`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Nrtl.Nrtl_Gibbs_Excess (Table.Value, Alpha, 300.0, X);`

### Uniquac_Ln_Gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

**Inputs (Rust names; the Ada names are in the call):**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `UNIQUAC_WORK * n` entries. `UNIQUAC_WORK` is 1.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Uniquac.Uniquac_Ln_Gamma (R, Q : Real_Array; Tau : Values.Interaction; T : Real; X : Real_Array; Work : in out Work_Array; Out_Values : in out Real_Array) return Status` (package `Ricemath_Activity.Uniquac`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Uniquac.Uniquac_Ln_Gamma (R, Q, Table.Value, 300.0, X, Work, Result);`

### Uniquac_Gibbs_Excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

**Inputs (Rust names; the Ada names are in the call):**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `r`, `q`, `t`, `x`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Uniquac.Uniquac_Gibbs_Excess (R, Q : Real_Array; Tau : Values.Interaction; T : Real; X : Real_Array) return Scalar_Result` (package `Ricemath_Activity.Uniquac`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Uniquac.Uniquac_Gibbs_Excess (R, Q, Table.Value, 300.0, X);`

### Regular_Ln_Gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

**Inputs (Rust names; the Ada names are in the call):**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Regular.Regular_Ln_Gamma (V, Solub : Real_Array; T : Real; X : Real_Array; Out_Data : in out Real_Array) return Status` (package `Ricemath_Activity.Regular`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Regular.Regular_Ln_Gamma (V, Solub, 300.0, X, Result);`

### Regular_Gibbs_Excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

**Inputs (Rust names; the Ada names are in the call):**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `v`, `delta`, `t`, `x`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Regular.Regular_Gibbs_Excess (V, Solub : Real_Array; T : Real; X : Real_Array) return Scalar_Result` (package `Ricemath_Activity.Regular`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Regular.Regular_Gibbs_Excess (V, Solub, 300.0, X);`

### Regular_Flory_Huggins_Ln_Gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

**Inputs (Rust names; the Ada names are in the call):**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Regular.Regular_Flory_Huggins_Ln_Gamma (V, Solub : Real_Array; T : Real; X : Real_Array; Out_Data : in out Real_Array) return Status` (package `Ricemath_Activity.Regular`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Regular.Regular_Flory_Huggins_Ln_Gamma (V, Solub, 300.0, X, Result);`

### Regular_Flory_Huggins_Gibbs_Excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

**Inputs (Rust names; the Ada names are in the call):**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Invalid_Input` names the input; the order is `v`, `delta`, `t`, `x`), or `No_Value` when the result is not finite or does not fit in the output type.

**Ada call:** `Regular.Regular_Flory_Huggins_Gibbs_Excess (V, Solub : Real_Array; T : Real; X : Real_Array) return Scalar_Result` (package `Ricemath_Activity.Regular`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Regular.Regular_Flory_Huggins_Gibbs_Excess (V, Solub, 300.0, X);`

### Bubble_Pressure

**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

**Inputs (Rust names; the Ada names are in the call):**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `x`: the amount of each component in the liquid. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `y`: the place for the vapour fractions. It must have exactly one entry for each component.

**Result:** The bubble pressure, in the unit of `psat`. It also writes the vapour fractions into `y`.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`Invalid_Input`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`No_Value`); this happens with `f32` when the pressure is too big.

**Ada call:** `Vle.Bubble_Pressure (Psat, X : Real_Array; Ln_Gamma : not null access function (X : Real_Array; Lg : in out Real_Array) return Status; Y : in out Real_Array) return Scalar_Result` (package `Ricemath_Activity.Vle`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Vle.Bubble_Pressure (Psat, X, Model_Callback'Access, Y);`

### Dew_Pressure

**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

**Inputs (Rust names; the Ada names are in the call):**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `y`: the amount of each component in the vapour. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `work`: spare memory of the number type. It must be at least as long as `psat`.
- `x`: the place for the liquid fractions. It must have exactly one entry for each component.

**Result:** The dew pressure, in the unit of `psat`. It also writes the liquid fractions into `x`.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`Invalid_Input`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`No_Value`). Or the search does not settle within `DEW_STEPS` (200) steps (`Not_Converged`).

**Ada call:** `Vle.Dew_Pressure (Psat, Y : Real_Array; Ln_Gamma : not null access function (X : Real_Array; Lg : in out Real_Array) return Status; Work, X : in out Real_Array) return Scalar_Result` (package `Ricemath_Activity.Vle`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Vle.Dew_Pressure (Psat, Y, Model_Callback'Access, Work, X);`

### Unifac_Work_Len

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

**Inputs (Rust names; the Ada names are in the call):**

- `n`: the number of components.
- `g`: the number of subgroups.

**Result:** The length `3 * g + n`, a whole number of f64 entries.

**It fails when:** It does not fail.

**Ada call:** `Unifac_Support.Unifac_Work_Len (N, G : Natural) return Natural` (package `Ricemath_Activity.Unifac_Support`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Unifac_Support.Unifac_Work_Len (2, 5)  --  gives 12;`

### Margules_Ln_Gamma_Dx

**In plain words:** Gives the slope of each ln gamma with respect to the mole fraction x1 for the Margules model. Both values have no unit.

**Ada call:** `Binary.Margules_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result` (package `Ricemath_Activity.Binary`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Binary.Margules_Ln_Gamma_Dx (1.2, 0.8, 0.3);`

### Margules_Stability

**In plain words:** Gives D = 1 + x1 d(ln gamma 1)/dx1 for the Margules model. D below 0 marks an unstable mixture. D has no unit.

**Ada call:** `Binary.Margules_Stability (A12, A21, X1 : Real) return Scalar_Result` (package `Ricemath_Activity.Binary`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Binary.Margules_Stability (1.2, 0.8, 0.3);`

### Van_Laar_Ln_Gamma_Dx

**In plain words:** Gives the slope of each ln gamma with respect to the mole fraction x1 for the van Laar model. Both values have no unit.

**Ada call:** `Binary.Van_Laar_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result` (package `Ricemath_Activity.Binary`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Binary.Van_Laar_Ln_Gamma_Dx (1.2, 0.8, 0.3);`

### Van_Laar_Stability

**In plain words:** Gives D = 1 + x1 d(ln gamma 1)/dx1 for the van Laar model. D below 0 marks an unstable mixture. D has no unit.

**Ada call:** `Binary.Van_Laar_Stability (A12, A21, X1 : Real) return Scalar_Result` (package `Ricemath_Activity.Binary`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Binary.Van_Laar_Stability (1.2, 0.8, 0.3);`

### Nrtl_Ln_Gamma_Dn

**In plain words:** Writes sum(x) times the derivative of each ln gamma with respect to each mole amount, at Out_Values (i*n + k). Out_Values has n*n entries. Work needs Nrtl_Dn_Work * n entries.

**Ada call:** `Nrtl.Nrtl_Ln_Gamma_Dn (Tau : Values.Interaction; Alpha : Real_Array; T : Real; X : Real_Array; Work : in out Work_Array; Out_Values : in out Real_Array) return Status` (package `Ricemath_Activity.Nrtl`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Nrtl.Nrtl_Ln_Gamma_Dn (Table.Value, Alpha, 300.0, X, Work, Result);`

### Regular_Ln_Gamma_Dn

**In plain words:** Writes sum(x) times the derivative of each ln gamma with respect to each mole amount, at Out_Data (i*n + k). Out_Data has n*n entries.

**Ada call:** `Regular.Regular_Ln_Gamma_Dn (V, Solub : Real_Array; T : Real; X : Real_Array; Out_Data : in out Real_Array) return Status` (package `Ricemath_Activity.Regular`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Regular.Regular_Ln_Gamma_Dn (V, Solub, 300.0, X, Result);`

### Regular_Flory_Huggins_Ln_Gamma_Dn

**In plain words:** Writes the same derivative table as Regular_Ln_Gamma_Dn for the Flory-Huggins form. Out_Data has n*n entries.

**Ada call:** `Regular.Regular_Flory_Huggins_Ln_Gamma_Dn (V, Solub : Real_Array; T : Real; X : Real_Array; Out_Data : in out Real_Array) return Status` (package `Ricemath_Activity.Regular`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Regular.Regular_Flory_Huggins_Ln_Gamma_Dn (V, Solub, 300.0, X, Result);`

### Uniquac_Ln_Gamma_Dn

**In plain words:** Writes sum(x) times the derivative of each ln gamma with respect to each mole amount, at Out_Values (i*n + k). Out_Values has n*n entries. Work needs Uniquac_Dn_Work * n entries.

**Ada call:** `Uniquac.Uniquac_Ln_Gamma_Dn (R, Q : Real_Array; Tau : Values.Interaction; T : Real; X : Real_Array; Work : in out Work_Array; Out_Values : in out Real_Array) return Status` (package `Ricemath_Activity.Uniquac`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Uniquac.Uniquac_Ln_Gamma_Dn (R, Q, Table.Value, 300.0, X, Work, Result);`

### New_Interaction

**In plain words:** Checks and keeps the interaction table. N is the number of components. Each of A, B, E and F is empty or has n*n entries (row-major, zero diagonal). The entry is E = ((a + b/t) + e ln t) + f t; a and e have no unit, b is in K and f is in 1/K. The views borrow your storage: do not change it.

**Ada call:** `Model_Support.New_Interaction (N : Natural; A, B, E, F : not null Values.Real_Array_View) return Interaction_Result` (package `Ricemath_Activity.Model_Support`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `New_Interaction (2, View ([0.0, 800.0, 0.0, 0.0]), Empty, Empty, Empty);`

### New_Groups

**In plain words:** Checks and keeps the group data for the UNIFAC residual: N components, M main groups, positive R and Q (no unit), zero-based main-group indices and a whole-number table Nu in row-major order.

**Ada call:** `Unifac_Support.New_Groups (N, M : Natural; R, Q : not null Values.Real_Array_View; Main : not null Values.Index_Array_View; Nu : not null Values.Real_Array_View) return Groups_Result` (package `Ricemath_Activity.Unifac_Support`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Unifac_Support.New_Groups (1, 1, R, Q, Main, Nu);`

### Residual

**In plain words:** Advanced use. Computes the residual part of the UNIFAC ln gamma that both UNIFAC kinds share. It does not check its inputs. T is in K, S is the sum of X, and Work needs 3*G + N entries.

**Ada call:** `Unifac_Support.Residual (Groups : Values.Groups; Psi : Values.Interaction; T : Long_Float; X : Real_Array; S : Long_Float; Work : in out Work_Array)` (package `Ricemath_Activity.Unifac_Support`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Unifac_Support.Residual (Groups, Psi, 300.0, X, 1.0, Work);`

### Message

**In plain words:** Gives the error text of a `Status`, for example `invalid input x: reason`, `no value: reason` or `not converged after 200 steps`. A second form takes a `Batch_Error`.

**Ada call:** `Ricemath_Activity.Message (Fault : Status) return String` (package `Ricemath_Activity.Ricemath_Activity`)

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Message (Fault);`

### Wilson_Ln_Gamma_Dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Ada call:** `Temperature.Wilson_Ln_Gamma_Dt (Tau : Values.Interaction; T : Real; X : Real_Array; Work : in out Work_Array; Out_Values : in out Real_Array) return Status` (package `Ricemath_Activity.Temperature`)

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Temperature.Wilson_Ln_Gamma_Dt (Table.Value, 300.0, X, Work, Result);`

### Wilson_Excess_Enthalpy

**In plain words:** Compute molar excess enthalpy.

**Ada call:** `Temperature.Wilson_Excess_Enthalpy (Tau : Values.Interaction; T : Real; X : Real_Array; Work : in out Work_Array) return Scalar_Result` (package `Ricemath_Activity.Temperature`)

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Temperature.Wilson_Excess_Enthalpy (Table.Value, 300.0, X, Work);`

### Wilson_Ln_Gamma_Dn

**In plain words:** Compute the composition derivative matrix.

**Ada call:** `Wilson.Wilson_Ln_Gamma_Dn (Tau : Values.Interaction; T : Real; X : Real_Array; Work : in out Work_Array; Out_Values : in out Real_Array) return Status` (package `Ricemath_Activity.Wilson`)

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** An n by n dimensionless row-major matrix, sum(x) times d ln(gamma_i)/dN_j.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Wilson.Wilson_Ln_Gamma_Dn (Table.Value, 300.0, X, Work, Result);`

### Nrtl_Ln_Gamma_Dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Ada call:** `Temperature.Nrtl_Ln_Gamma_Dt (Tau : Values.Interaction; Alpha, Alpha_Dt : Real_Array; T : Real; X : Real_Array; Work : in out Work_Array; Out_Values : in out Real_Array) return Status` (package `Ricemath_Activity.Temperature`)

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Temperature.Nrtl_Ln_Gamma_Dt (Table.Value, Alpha, Alpha_Dt, 300.0, X, Work, Result);`

### Nrtl_Excess_Enthalpy

**In plain words:** Compute molar excess enthalpy.

**Ada call:** `Temperature.Nrtl_Excess_Enthalpy (Tau : Values.Interaction; Alpha, Alpha_Dt : Real_Array; T : Real; X : Real_Array; Work : in out Work_Array) return Scalar_Result` (package `Ricemath_Activity.Temperature`)

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Temperature.Nrtl_Excess_Enthalpy (Table.Value, Alpha, Alpha_Dt, 300.0, X, Work);`

### Uniquac_Ln_Gamma_Dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Ada call:** `Temperature.Uniquac_Ln_Gamma_Dt (R, Q : Real_Array; Tau : Values.Interaction; T : Real; X : Real_Array; Work : in out Work_Array; Out_Values : in out Real_Array) return Status` (package `Ricemath_Activity.Temperature`)

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Temperature.Uniquac_Ln_Gamma_Dt (R, Q, Table.Value, 300.0, X, Work, Result);`

### Uniquac_Excess_Enthalpy

**In plain words:** Compute molar excess enthalpy.

**Ada call:** `Temperature.Uniquac_Excess_Enthalpy (R, Q : Real_Array; Tau : Values.Interaction; T : Real; X : Real_Array; Work : in out Work_Array) return Scalar_Result` (package `Ricemath_Activity.Temperature`)

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Units and errors:** units are in the text above and in [Use](#use); errors are in [Errors](#errors).

**Example:** `Temperature.Uniquac_Excess_Enthalpy (R, Q, Table.Value, 300.0, X, Work);`

## Electrolyte functions

All five functions support `Float` and `Long_Float`. Add `with Ricemath_Activity.Electrolyte;` and instantiate the package as shown in [Use](#use).

### Dhll_Ln_Gamma

**In plain words:** Tells you the mean ionic activity coefficient in a very dilute salt solution, with the Debye-Hueckel limiting law.

**Inputs:** `A` is finite and above 0, in (kg/mol)^(1/2). `Z_Plus` and `Z_Minus` are unsigned 32-bit charge magnitudes, each at least 1. `I` is finite and at least 0, in mol/kg of solvent. Use for very dilute solutions, about I < 0.001 mol/kg.

**Result:** The natural logarithm of the mean ionic activity coefficient, with no unit.

**It fails when:** an input is outside its range (`Invalid_Input`). The error names are `a`, `z_plus`, `z_minus` and `ionic_strength`, checked in that order. A result that is not finite or does not fit gives `No_Value`.

**Ada call:** `Electrolyte.Dhll_Ln_Gamma (A : Real; Z_Plus, Z_Minus : Electrolyte.Charge; I : Real) return Model.Scalar_Result` (package `Ricemath_Activity.Electrolyte`).

**Example:** `Electrolyte.Dhll_Ln_Gamma (1.0, 1, 1, 0.25).Value` gives `-0.5`. These outputs are checked for both types in `ada/tests/electrolyte_tests.adb`.

### Edh_Ln_Gamma

**In plain words:** Tells you the mean ionic activity coefficient in a dilute salt solution, with an ion-size correction.

**Inputs:** `A` is finite and above 0, in (kg/mol)^(1/2). `Z_Plus` and `Z_Minus` are unsigned 32-bit charge magnitudes, each at least 1. `I` is finite and at least 0, in mol/kg of solvent. `Ba` is finite and at least 0, in (kg/mol)^(1/2). Use for dilute solutions, about I < 0.1 mol/kg.

**Result:** The natural logarithm of the mean ionic activity coefficient, with no unit.

**It fails when:** an input is outside its range (`Invalid_Input`). The error names are `a`, `z_plus`, `z_minus` and `ionic_strength`, checked in that order. The `ba` check comes last. A result that is not finite or does not fit gives `No_Value`.

**Ada call:** `Electrolyte.Edh_Ln_Gamma (A, Ba : Real; Z_Plus, Z_Minus : Electrolyte.Charge; I : Real) return Model.Scalar_Result` (package `Ricemath_Activity.Electrolyte`).

**Example:** `Electrolyte.Edh_Ln_Gamma (1.0, 2.0, 1, 1, 0.25).Value` gives `-0.25`. These outputs are checked for both types in `ada/tests/electrolyte_tests.adb`.

### Davies_Ln_Gamma

**In plain words:** Tells you the mean ionic activity coefficient without ion-specific parameters, with the Davies equation.

**Inputs:** `A` is finite and above 0, in (kg/mol)^(1/2). `Z_Plus` and `Z_Minus` are unsigned 32-bit charge magnitudes, each at least 1. `I` is finite and at least 0, in mol/kg of solvent. Use up to about I = 0.5 mol/kg; the Davies coefficient is 0.3.

**Result:** The natural logarithm of the mean ionic activity coefficient, with no unit.

**It fails when:** an input is outside its range (`Invalid_Input`). The error names are `a`, `z_plus`, `z_minus` and `ionic_strength`, checked in that order. A result that is not finite or does not fit gives `No_Value`.

**Ada call:** `Electrolyte.Davies_Ln_Gamma (A : Real; Z_Plus, Z_Minus : Electrolyte.Charge; I : Real) return Model.Scalar_Result` (package `Ricemath_Activity.Electrolyte`).

**Example:** `Electrolyte.Davies_Ln_Gamma (1.0, 1, 1, 0.0).Value` gives `0.0`. These outputs are checked for both types in `ada/tests/electrolyte_tests.adb`.

### Pitzer_Ln_Gamma

**In plain words:** Tells you the mean molal activity coefficient of one salt, with fitted Pitzer parameters.

**Inputs:** `Salt` is a `Pitzer_Salt` record. `A_Phi` and `Alpha` are finite and above 0, in (kg/mol)^(1/2). `Beta0` and `Beta1` are finite, in kg/mol. `C_Phi` is finite, in (kg/mol)^2. `Z_M`, `Z_X`, `Nu_M` and `Nu_X` are unsigned 32-bit charge magnitudes and ion counts, each at least 1. The salt must be neutral: `Nu_M * Z_M = Nu_X * Z_X`. `Molality` is finite and at least 0, in mol/kg of solvent. The constant `b` is 1.2. There is no beta2 term. Use the fitted parameter range.

**Result:** The natural logarithm of the mean molal activity coefficient, with no unit.

**It fails when:** a salt field is outside its range, the salt is not neutral, or molality is invalid (`Invalid_Input`). Fields are checked in record order, then neutrality (`nu_x`), then `molality`. A result that is not finite or does not fit gives `No_Value`.

**Ada call:** `Electrolyte.Pitzer_Ln_Gamma (Salt : Electrolyte.Pitzer_Salt; Molality : Real) return Model.Scalar_Result` (package `Ricemath_Activity.Electrolyte`).

**Example:** `Electrolyte.Pitzer_Ln_Gamma (Salt, 0.0).Value` gives `0.0`. Here `Salt : constant Electrolyte.Pitzer_Salt := (0.39, 0.1, 0.2, 0.0, 2.0, 1, 1, 1, 1);`. These outputs are checked for both types in `ada/tests/electrolyte_tests.adb`.

### Pitzer_Osmotic_Coefficient

**In plain words:** Tells you the osmotic coefficient of one salt solution, with fitted Pitzer parameters.

**Inputs:** `Salt` is a `Pitzer_Salt` record. `A_Phi` and `Alpha` are finite and above 0, in (kg/mol)^(1/2). `Beta0` and `Beta1` are finite, in kg/mol. `C_Phi` is finite, in (kg/mol)^2. `Z_M`, `Z_X`, `Nu_M` and `Nu_X` are unsigned 32-bit charge magnitudes and ion counts, each at least 1. The salt must be neutral: `Nu_M * Z_M = Nu_X * Z_X`. `Molality` is finite and at least 0, in mol/kg of solvent. The constant `b` is 1.2. There is no beta2 term. Use the fitted parameter range.

**Result:** The osmotic coefficient, with no unit.

**It fails when:** a salt field is outside its range, the salt is not neutral, or molality is invalid (`Invalid_Input`). Fields are checked in record order, then neutrality (`nu_x`), then `molality`. A result that is not finite or does not fit gives `No_Value`.

**Ada call:** `Electrolyte.Pitzer_Osmotic_Coefficient (Salt : Electrolyte.Pitzer_Salt; Molality : Real) return Model.Scalar_Result` (package `Ricemath_Activity.Electrolyte`).

**Example:** `Electrolyte.Pitzer_Osmotic_Coefficient (Salt, 0.0).Value` gives `1.0`. Here `Salt : constant Electrolyte.Pitzer_Salt := (0.39, 0.1, 0.2, 0.0, 2.0, 1, 1, 1, 1);`. These outputs are checked for both types in `ada/tests/electrolyte_tests.adb`.

## Example

The program below is [ada/examples/activity_example.adb](../ada/examples/activity_example.adb). `show_example` prints its report. A test compares this text with the file and with the output.

```ada
with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Activity;
with Ricemath_Activity.Binary;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Wilson;

package body Activity_Example is
   use Ricemath_Activity;
   package Model is new Ricemath_Activity.Model_Support (Long_Float);
   package Binary is new Ricemath_Activity.Binary (Long_Float);
   package Wilson is new Ricemath_Activity.Wilson (Long_Float, Model);
   use Model;

   function Image (V : Long_Float) return String;
   function Image (V : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, V, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Left);
   end Image;

   function View (A : Real_Array) return Values.Real_Array_View
   is (new Real_Array'(A));

   --  Margules ln gamma of a binary mixture with x1 = 0.3.
   function Binary_Line return String;
   function Binary_Line return String is
      Result : constant Binary.Pair_Result :=
        Binary.Margules_Ln_Gamma (A12 => 1.2, A21 => 0.8, X1 => 0.3);
   begin
      if not Result.Ok then
         return "error: " & Message (Result.Fault);
      end if;
      return
        "margules ln_gamma: "
        & Image (Result.Value (0))
        & " "
        & Image (Result.Value (1));
   end Binary_Line;

   --  Wilson with ln Lambda = 800: exp overflows, so the call has no value.
   function Error_Lines return String;
   function Error_Lines return String is
      Empty  : constant Values.Real_Array_View := View ([1 .. 0 => 0.0]);
      Table  : constant Interaction_Result :=
        New_Interaction
          (2, View ([0.0, 800.0, 0.0, 0.0]), Empty, Empty, Empty);
      X      : constant Real_Array := [0.5, 0.5];
      Work   : Work_Array (0 .. 1) := [others => 0.0];
      Result : Real_Array (0 .. 1) := [others => 0.0];
   begin
      if not Table.Ok then
         return "error: " & Message (Table.Fault);
      end if;
      declare
         Fault : constant Status :=
           Wilson.Wilson_Ln_Gamma (Table.Value, 300.0, X, Work, Result);
      begin
         return
           "no value: "
           & Boolean'Image (Fault.Kind = No_Value)
           & Ada.Characters.Latin_1.LF
           & Message (Fault);
      end;
   end Error_Lines;

   function Report return String
   is (Binary_Line & Ada.Characters.Latin_1.LF & Error_Lines);
end Activity_Example;
```

<!-- expected output of ada/examples/show_example -->
```text
margules ln_gamma: 0.470400 0.122400
no value: TRUE
no value: the result is not a finite value of the type
```

## Release notes

- 0.1.1: the first release of the Ada package. It has the Margules, van Laar, Wilson, NRTL, UNIQUAC and regular solution models, the derivative functions, the group checks of UNIFAC and the bubble and dew pressures. The UNIFAC ln gamma functions are not in the Ada package yet.

## Numbers with an uncertainty

This section is optional. The plain calls above do not change: same signatures, same results, same error text. A caller who does not use it sees no difference.

Each function that takes real numbers has an overload with the same name in the package `Ricemath_Activity.Uncertain`. It takes one `Measured` (`Value`, `Std_Dev`) for each real input, in the order of the plain function. Charges and counts stay plain numbers. `Std_Dev` has the unit of its input; 0 is an exact input. The value of the result has the same bits as the plain result. The overload calls the C function with the ending `_propagate`, so a program that uses it links the C library `ricemath_activity_capi`.

```ada
use Ricemath_Activity.Uncertain;
--  plain call
Plain : constant Binary.Pair_Result := Binary.Margules_Ln_Gamma (1.2, 0.8, 0.3);
--  uncertain call: one (value, std_dev) for each input
R : constant Result := Margules_Ln_Gamma ((1.2, 0.01), (0.8, 0.01), (0.3, 0.01));
V : constant Long_Float := Value (R, 0);      --  value, same bits as Plain
U : constant Long_Float := Std_Dev (R, 0);    --  standard deviation
G : constant Long_Float := Gradient (R, 0, 2); --  d output 0 / d x1
```

An optional last argument `Corr` is the correlation matrix of the real inputs (independent inputs when it is `null`).

How to read the note: `Note_Of (R, K)` gives a `Note` for output `K`, and `Image (Note)` shows it. `Near_Limit` means that an input is within 2 standard deviations of its limit; the result is complete, `Fault` is `Success` and no exception is raised. `Unavailable` means that this output has no valid standard deviation near a jump; `Value (R, K)` of such an output raises `Unavailable_Output`. A std_dev that is negative, infinite or NaN gives `Fault = Bad_Std_Dev`.

## Licence

MIT or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
