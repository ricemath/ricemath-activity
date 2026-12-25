# ACTIVITY, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

Real liquid mixtures do not behave like simple blends. Alcohol and water, for example, pull on each other, and this changes how easily each one turns to vapour. This library gives you numbers that describe this effect. The numbers are called activity coefficients. Chemical engineers use them to design stills, to plan solvent mixes and to check lab results. You give the library a mixture and a temperature, and it tells you how far each liquid is from ideal behaviour. For example, you can ask about a mix of 30 parts ethanol and 70 parts water at 330 K. The library gives you one number for each liquid, and from these you can find the pressure at which the mix starts to boil. The library holds no chemical data. You bring your own parameters.

## Install

Two routes put the `ACTIVITY` functions in Excel. Both are in this repository only. They are in no store and no package registry. You build them from a checkout.

- **Office add-in** (Office.js): choose it for Excel on the web, on a Mac or on Windows when you can sideload an add-in. It runs the WebAssembly module inside Excel. The steps are in the technical notes at the end of this page.
- **XLL** (a native Windows file): choose it for desktop Excel on Windows when you want a file that loads with no web host. The install steps, the unblock step and the build are on the [XLL page](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel-xll.md).

Both routes give the same formulas and the same results. After you load the add-in, you type `=ACTIVITY.NAME(...)` in a cell. There is no import line.

## Quick start

Type this formula in a cell. It gives two values that spill down two cells:

```text
=ACTIVITY.MARGULES_LN_GAMMA(0.7,1.3,0.3)
```

The cells show `0.519400000000` and `0.0414000000000`. This formula has a bad `x1` and shows an error:

```text
=ACTIVITY.MARGULES_LN_GAMMA(0.7,1.3,-1)
```

The cell shows `#NUM!`. Hover over the cell to read the reason: `invalid_input (x1): must be between 0 and 1 inclusive`.
The checked example program runs more formulas. It is in the technical notes at the end of this page.

## Functions

All calls use double precision. Excel has no single-precision form. There are 39 functions; the XLL and the add-in both have the electrolyte functions. The two functions `bubble_pressure` and `dew_pressure` need a callback and have no cell form.

Not in this language: bubble_pressure, dew_pressure

- Formulas use English separators: commas between arguments and across a row, semicolons between rows. Adapt them to your Excel locale.
- Every number must be finite. A range is read row by row.
- A packed range holds one table in a row of cells: `n, length(a), a..., length(b), b..., length(e), e..., length(f), f...`. For example `{2,0,0,0,0}` is an ideal two-component interaction. Wilson takes ln Lambda, NRTL takes tau, UNIQUAC takes ln tau and UNIFAC takes ln psi.
- A packed `groups` range holds `n,m,[R],[Q],[main],[nu]`, where `[v]` means `length(v),v...`.
- Activity logarithms spill down as `n` cells. Derivative matrices spill as `n*n` cells. Binary derivatives spill as two cells.
- There is no parameter table: you supply every parameter.

| Formula | What it does |
|---|---|
| [`ACTIVITY.MARGULES_GIBBS_EXCESS`](#margules_gibbs_excess) | Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. |
| [`ACTIVITY.MARGULES_LN_GAMMA`](#margules_ln_gamma) | Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. |
| [`ACTIVITY.MARGULES_LN_GAMMA_DX`](#margules_ln_gamma_dx) | Tells you how fast each activity logarithm of a two-component mixture changes with the mole fraction `x1`, with the Margules equation. |
| [`ACTIVITY.MARGULES_STABILITY`](#margules_stability) | Tells you a number `D` that shows if a two-component mixture is stable, with the Margules equation. |
| [`ACTIVITY.NRTL_GIBBS_EXCESS`](#nrtl_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. |
| [`ACTIVITY.NRTL_LN_GAMMA`](#nrtl_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. |
| [`ACTIVITY.NRTL_LN_GAMMA_DN`](#nrtl_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the NRTL model. |
| [`ACTIVITY.REGULAR_FLORY_HUGGINS_GIBBS_EXCESS`](#regular_flory_huggins_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. |
| [`ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA`](#regular_flory_huggins_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. |
| [`ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA_DN`](#regular_flory_huggins_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the regular solution model and the Flory-Huggins term. |
| [`ACTIVITY.REGULAR_GIBBS_EXCESS`](#regular_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. |
| [`ACTIVITY.REGULAR_LN_GAMMA`](#regular_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. |
| [`ACTIVITY.REGULAR_LN_GAMMA_DN`](#regular_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the regular solution model. |
| [`ACTIVITY.UNIFAC_DORTMUND_GIBBS_EXCESS`](#unifac_dortmund_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. |
| [`ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA`](#unifac_dortmund_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. |
| [`ACTIVITY.UNIFAC_GIBBS_EXCESS`](#unifac_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. |
| [`ACTIVITY.UNIFAC_LN_GAMMA`](#unifac_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. |
| [`ACTIVITY.UNIFAC_LN_GAMMA_DT`](#unifac_ln_gamma_dt) | Tells you how each activity logarithm changes with temperature, with the original UNIFAC model. |
| [`ACTIVITY.UNIFAC_EXCESS_ENTHALPY`](#unifac_excess_enthalpy) | Tells you the molar excess enthalpy of the mixture, with the original UNIFAC model. |
| [`ACTIVITY.UNIFAC_LN_GAMMA_DN`](#unifac_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the original UNIFAC model. |
| [`ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DT`](#unifac_dortmund_ln_gamma_dt) | Tells you how each activity logarithm changes with temperature, with the Dortmund UNIFAC model. |
| [`ACTIVITY.UNIFAC_DORTMUND_EXCESS_ENTHALPY`](#unifac_dortmund_excess_enthalpy) | Tells you the molar excess enthalpy of the mixture, with the Dortmund UNIFAC model. |
| [`ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DN`](#unifac_dortmund_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the Dortmund UNIFAC model. |
| [`ACTIVITY.UNIFAC_WORK_LEN`](#unifac_work_len) | Tells you how long the work slice must be for the original UNIFAC functions. |
| [`ACTIVITY.UNIQUAC_GIBBS_EXCESS`](#uniquac_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. |
| [`ACTIVITY.UNIQUAC_LN_GAMMA`](#uniquac_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. |
| [`ACTIVITY.UNIQUAC_LN_GAMMA_DN`](#uniquac_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the UNIQUAC model. |
| [`ACTIVITY.VAN_LAAR_GIBBS_EXCESS`](#van_laar_gibbs_excess) | Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. |
| [`ACTIVITY.VAN_LAAR_LN_GAMMA`](#van_laar_ln_gamma) | Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. |
| [`ACTIVITY.VAN_LAAR_LN_GAMMA_DX`](#van_laar_ln_gamma_dx) | Tells you how fast each activity logarithm of a two-component mixture changes with the mole fraction `x1`, with the Van Laar equation. |
| [`ACTIVITY.VAN_LAAR_STABILITY`](#van_laar_stability) | Tells you a number `D` that shows if a two-component mixture is stable, with the Van Laar equation. |
| [`ACTIVITY.WILSON_GIBBS_EXCESS`](#wilson_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. |
| [`ACTIVITY.WILSON_LN_GAMMA`](#wilson_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. |
| [`ACTIVITY.NRTL_EXCESS_ENTHALPY`](#nrtl_excess_enthalpy) | Tells you the excess enthalpy of the mixture, in the unit of the coefficients, with the NRTL model. |
| [`ACTIVITY.NRTL_LN_GAMMA_DT`](#nrtl_ln_gamma_dt) | Tells you how each activity logarithm changes with temperature, with the NRTL model. |
| [`ACTIVITY.UNIQUAC_EXCESS_ENTHALPY`](#uniquac_excess_enthalpy) | Tells you the excess enthalpy of the mixture, with the UNIQUAC model. |
| [`ACTIVITY.UNIQUAC_LN_GAMMA_DT`](#uniquac_ln_gamma_dt) | Tells you how each activity logarithm changes with temperature, with the UNIQUAC model. |
| [`ACTIVITY.WILSON_EXCESS_ENTHALPY`](#wilson_excess_enthalpy) | Tells you the excess enthalpy of the mixture, with the Wilson model. |
| [`ACTIVITY.WILSON_LN_GAMMA_DN`](#wilson_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the Wilson model. |
| [`ACTIVITY.WILSON_LN_GAMMA_DT`](#wilson_ln_gamma_dt) | Tells you how each activity logarithm changes with temperature, with the Wilson model. |

### `margules_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

- **Call:** `=ACTIVITY.MARGULES_GIBBS_EXCESS(a12,a21,x1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | cell | none | the first parameter. | It must be finite. |
| `a21` | cell | none | the second parameter. | It must be finite. |
| `x1` | cell | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** One cell: the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`#NUM!`). Or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.MARGULES_GIBBS_EXCESS(1.2,0.8,0.4)
```

Cell values:

```text
0.249600000000
```

- **Method:** It evaluates the closed Margules formula for the mixture.


### `margules_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `=ACTIVITY.MARGULES_LN_GAMMA(a12,a21,x1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | cell | none | the first parameter. | It must be finite. |
| `a21` | cell | none | the second parameter. | It must be finite. |
| `x1` | cell | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Two cells (spills down): the activity logarithm of component 1, then of component 2. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`#NUM!`). Or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.MARGULES_LN_GAMMA(1.2,0.8,0.4)
```

Cell values:

```text
0.316800000000 ; 0.204800000000
```

- **Method:** It evaluates the closed Margules equations for the two components.


### `margules_ln_gamma_dx`

- **In plain words:** Tells you how fast each activity logarithm of a two-component mixture changes with the mole fraction `x1`, with the Margules equation. You need it when you need the slope of the curve.

- **Call:** `=ACTIVITY.MARGULES_LN_GAMMA_DX(a12,a21,x1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | cell | none | the first parameter. | It must be finite. |
| `a21` | cell | none | the second parameter. | It must be finite. |
| `x1` | cell | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Two cells (spills down): the derivative with respect to `x1` for component 1, then component 2. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`#NUM!`). Or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.MARGULES_LN_GAMMA_DX(1.2,0.8,0.4)
```

Cell values:

```text
-1.34400000000 ; 0.896000000000
```

- **Method:** It differentiates the closed Margules equations with respect to `x1`.


### `margules_stability`

- **In plain words:** Tells you a number `D` that shows if a two-component mixture is stable, with the Margules equation. You need it to find out if the liquid can split into two layers.

- **Call:** `=ACTIVITY.MARGULES_STABILITY(a12,a21,x1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | cell | none | the first parameter. | It must be finite. |
| `a21` | cell | none | the second parameter. | It must be finite. |
| `x1` | cell | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** One cell: the stability number `D`. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`#NUM!`). Or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.MARGULES_STABILITY(1.2,0.8,0.4)
```

Cell values:

```text
0.462400000000
```

- **Method:** It evaluates the second derivative of the mixing energy with the Margules equation.


### `nrtl_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

- **Call:** `=ACTIVITY.NRTL_GIBBS_EXCESS(tau,alpha,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | range (packed numbers) | none | the interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | cell or range | none | the non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** One cell: the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `alpha`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.NRTL_GIBBS_EXCESS({2,4,0,-0.3,0.2,0,0,0,0},{0,0.3,0.3,0},350,{0.4;0.6})
```

Cell values:

```text
-0.0290792437466
```

- **Method:** It sums the NRTL logarithms, weighted by the mole fractions.


### `nrtl_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

- **Call:** `=ACTIVITY.NRTL_LN_GAMMA(tau,alpha,t,x,work,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | range (packed numbers) | none | the interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | cell or range | none | the non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n` cells (spills down): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `alpha`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.NRTL_LN_GAMMA({2,4,0,-0.3,0.2,0,0,0,0},{0,0.3,0.3,0},350,{0.4;0.6})
```

Cell values:

```text
-0.0411806912956 ; -0.0210116120472
```

- **Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.


### `nrtl_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the NRTL model. You need it to study how stable a mixture is.

- **Call:** `=ACTIVITY.NRTL_LN_GAMMA_DN(tau,alpha,t,x,work,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | range (packed numbers) | none | the interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | cell or range | none | the non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n*n` cells in row-major order. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `alpha`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.NRTL_LN_GAMMA_DN({2,4,0,-0.3,0.2,0,0,0,0},{0,0.3,0.3,0},350,{0.4;0.6})
```

Cell values:

```text
0.0893484800466 ; -0.0595656533644 ; -0.0595656533644 ; 0.0397104355763
```

- **Method:** It differentiates the NRTL activity logarithms with respect to the mole amounts and scales the result.


### `regular_flory_huggins_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

- **Call:** `=ACTIVITY.REGULAR_FLORY_HUGGINS_GIBBS_EXCESS(v,delta,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | cell or range | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | cell or range | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** One cell: the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `v`, `delta`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.REGULAR_FLORY_HUGGINS_GIBBS_EXCESS({0.00008;0.00012},{15000;18000},350,{0.4;0.6})
```

Cell values:

```text
0.0494303925448
```

- **Method:** It uses the energy term and the size term.


### `regular_flory_huggins_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

- **Call:** `=ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA(v,delta,t,x,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | cell or range | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | cell or range | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n` cells (spills down): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `v`, `delta`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA({0.00008;0.00012},{15000;18000},350,{0.4;0.6})
```

Cell values:

```text
0.0869896450184 ; 0.0243908908958
```

- **Method:** It uses the energy term and the size term.


### `regular_flory_huggins_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the regular solution model and the Flory-Huggins term. You need it to study how stable a mixture is.

- **Call:** `=ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA_DN(v,delta,t,x,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | cell or range | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | cell or range | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n*n` cells in row-major order. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `v`, `delta`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA_DN({0.00008;0.00012},{15000;18000},350,{0.4;0.6})
```

Cell values:

```text
-0.129183529387 ; 0.0861223529244 ; 0.0861223529244 ; -0.0574149019496
```

- **Method:** It differentiates the regular solution and Flory-Huggins activity logarithms with respect to the mole amounts and scales the result.


### `regular_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

- **Call:** `=ACTIVITY.REGULAR_GIBBS_EXCESS(v,delta,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | cell or range | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | cell or range | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** One cell: the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `v`, `delta`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.REGULAR_GIBBS_EXCESS({0.00008;0.00012},{15000;18000},350,{0.4;0.6})
```

Cell values:

```text
0.0685155921474
```

- **Method:** It uses the energy term alone.


### `regular_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

- **Call:** `=ACTIVITY.REGULAR_LN_GAMMA(v,delta,t,x,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | cell or range | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | cell or range | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n` cells (spills down): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `v`, `delta`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.REGULAR_LN_GAMMA({0.00008;0.00012},{15000;18000},350,{0.4;0.6})
```

Cell values:

```text
0.118584678717 ; 0.0351362011012
```

- **Method:** It uses the energy term alone.


### `regular_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the regular solution model. You need it to study how stable a mixture is.

- **Call:** `=ACTIVITY.REGULAR_LN_GAMMA_DN(v,delta,t,x,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | cell or range | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | cell or range | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n*n` cells in row-major order. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `v`, `delta`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.REGULAR_LN_GAMMA_DN({0.00008;0.00012},{15000;18000},350,{0.4;0.6})
```

Cell values:

```text
-0.182437967256 ; 0.121625311504 ; 0.121625311504 ; -0.0810835410029
```

- **Method:** It differentiates the regular solution activity logarithms with respect to the mole amounts and scales the result.


### `unifac_dortmund_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

- **Call:** `=ACTIVITY.UNIFAC_DORTMUND_GIBBS_EXCESS(groups,psi,t,x,work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture, from `Groups::new`. | none |
| `psi` | range (packed numbers) | none | the interaction table over the main groups. | Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** One cell: the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `psi`, `t`, `x`, `work`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_DORTMUND_GIBBS_EXCESS({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
-0.0264345507661
```

- **Method:** It sums the logarithms, weighted by the mole fractions.


### `unifac_dortmund_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `=ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA(groups,psi,t,x,work,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture, from `Groups::new`. | none |
| `psi` | range (packed numbers) | none | the interaction table over the main groups. | Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n` cells (spills down): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `psi`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
-0.0408678004210 ; -0.0168123843294
```

- **Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.


### `unifac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

- **Call:** `=ACTIVITY.UNIFAC_GIBBS_EXCESS(groups,psi,t,x,work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture, from `Groups::new`. | none |
| `psi` | range (packed numbers) | none | the interaction table over the main groups. | Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** One cell: the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `psi`, `t`, `x`, `work`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_GIBBS_EXCESS({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
-0.0285066066735
```

- **Method:** It sums the logarithms, weighted by the mole fractions.


### `unifac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `=ACTIVITY.UNIFAC_LN_GAMMA(groups,psi,t,x,work,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture, from `Groups::new`. | none |
| `psi` | range (packed numbers) | none | the interaction table over the main groups. | Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n` cells (spills down): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `psi`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_LN_GAMMA({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
-0.0441912294098 ; -0.0180501915160
```

- **Method:** It adds a part for the size and surface of the molecules and a part for the groups.


### `unifac_ln_gamma_dt`

- **In plain words:** Tells you how each activity logarithm changes with temperature, with the original UNIFAC model.

- **Call:** `=ACTIVITY.UNIFAC_LN_GAMMA_DT(groups,psi,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture: `n`, `m`, then the length and the values of `R`, `Q`, `main` and `nu`. | Packed numbers. |
| `psi` | range (packed numbers) | none | the interaction table over the main groups, as ln psi. | Its size must equal `m`. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** A column of `n` cells (spills down): the derivative of each activity logarithm with respect to temperature at fixed amounts, in 1/K.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_LN_GAMMA_DT({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.000447592245 ; 0.000224727958
```

- **Method:** It differentiates the group contribution equations with respect to temperature.

### `unifac_excess_enthalpy`

- **In plain words:** Tells you the molar excess enthalpy of the mixture, with the original UNIFAC model.

- **Call:** `=ACTIVITY.UNIFAC_EXCESS_ENTHALPY(groups,psi,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture: `n`, `m`, then the length and the values of `R`, `Q`, `main` and `nu`. | Packed numbers. |
| `psi` | range (packed numbers) | none | the interaction table over the main groups, as ln psi. | Its size must equal `m`. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** One number: the molar excess enthalpy in J/mol.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_EXCESS_ENTHALPY({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
-319.687137578404
```

- **Method:** It uses the temperature derivative and the Gibbs-Helmholtz equation.

### `unifac_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the original UNIFAC model.

- **Call:** `=ACTIVITY.UNIFAC_LN_GAMMA_DN(groups,psi,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture: `n`, `m`, then the length and the values of `R`, `Q`, `main` and `nu`. | Packed numbers. |
| `psi` | range (packed numbers) | none | the interaction table over the main groups, as ln psi. | Its size must equal `m`. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** A column of `n*n` cells in row-major order. No unit.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_LN_GAMMA_DN({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.393315547752 ; -0.262210365168 ; -0.262210365168 ; 0.174806910112
```

- **Method:** It gives the scaled derivative of each activity logarithm with respect to each mole amount.

### `unifac_dortmund_ln_gamma_dt`

- **In plain words:** Tells you how each activity logarithm changes with temperature, with the Dortmund UNIFAC model.

- **Call:** `=ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DT(groups,psi,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture: `n`, `m`, then the length and the values of `R`, `Q`, `main` and `nu`. | Packed numbers. |
| `psi` | range (packed numbers) | none | the interaction table over the main groups, as ln psi. | Its size must equal `m`. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** A column of `n` cells (spills down): the derivative of each activity logarithm with respect to temperature at fixed amounts, in 1/K.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DT({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.000447592245 ; 0.000224727958
```

- **Method:** It differentiates the group contribution equations with respect to temperature.

### `unifac_dortmund_excess_enthalpy`

- **In plain words:** Tells you the molar excess enthalpy of the mixture, with the Dortmund UNIFAC model.

- **Call:** `=ACTIVITY.UNIFAC_DORTMUND_EXCESS_ENTHALPY(groups,psi,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture: `n`, `m`, then the length and the values of `R`, `Q`, `main` and `nu`. | Packed numbers. |
| `psi` | range (packed numbers) | none | the interaction table over the main groups, as ln psi. | Its size must equal `m`. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** One number: the molar excess enthalpy in J/mol.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_DORTMUND_EXCESS_ENTHALPY({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
-319.687137578404
```

- **Method:** It uses the temperature derivative and the Gibbs-Helmholtz equation.

### `unifac_dortmund_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the Dortmund UNIFAC model.

- **Call:** `=ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DN(groups,psi,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | range (packed numbers) | none | the groups of the mixture: `n`, `m`, then the length and the values of `R`, `Q`, `main` and `nu`. | Packed numbers. |
| `psi` | range (packed numbers) | none | the interaction table over the main groups, as ln psi. | Its size must equal `m`. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** A column of `n*n` cells in row-major order. No unit.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DN({2,2,2,0.9,1.1,2,0.8,1,2,0,1,4,1,0,0,1},{2,4,0,0.2,-0.1,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.387359771486 ; -0.258239847657 ; -0.258239847657 ; 0.172159898438
```

- **Method:** It gives the scaled derivative of each activity logarithm with respect to each mole amount.

### `unifac_work_len`

- **In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

- **Call:** `=ACTIVITY.UNIFAC_WORK_LEN(n,g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell | none | the number of components. | none |
| `g` | cell | none | the number of subgroups. | none |

- **Result:** One cell: the number of scratch entries of type `f64` that the core needs for these sizes.
- **Errors:** It does not fail. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIFAC_WORK_LEN(2,2)
```

Cell values:

```text
8.00000000000
```

- **Method:** It computes `3 * g + n`.


### `uniquac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

- **Call:** `=ACTIVITY.UNIQUAC_GIBBS_EXCESS(r,q,tau,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | cell or range | none | the size number of each component. | Each must be finite and above 0. No unit. |
| `q` | cell or range | none | the surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | range (packed numbers) | none | the interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** One cell: the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `r`, `q`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIQUAC_GIBBS_EXCESS({1;2},{1;1.5},{2,4,0,-0.3,0.2,0,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.0187248009756
```

- **Method:** It sums these parts, weighted by the mole fractions.


### `uniquac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

- **Call:** `=ACTIVITY.UNIQUAC_LN_GAMMA(r,q,tau,t,x,work,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | cell or range | none | the size number of each component. | Each must be finite and above 0. No unit. |
| `q` | cell or range | none | the surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | range (packed numbers) | none | the interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n` cells (spills down): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `r`, `q`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIQUAC_LN_GAMMA({1;2},{1;1.5},{2,4,0,-0.3,0.2,0,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.0389669115365 ; 0.00523006060171
```

- **Method:** It adds a part for the size of the molecules and a part for how the molecules touch.


### `uniquac_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the UNIQUAC model. You need it to study how stable a mixture is.

- **Call:** `=ACTIVITY.UNIQUAC_LN_GAMMA_DN(r,q,tau,t,x,work,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | cell or range | none | the size number of each component. | Each must be finite and above 0. No unit. |
| `q` | cell or range | none | the surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | range (packed numbers) | none | the interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n*n` cells in row-major order. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `r`, `q`, `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIQUAC_LN_GAMMA_DN({1;2},{1;1.5},{2,4,0,-0.3,0.2,0,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
-0.0362805156839 ; 0.0241870104560 ; 0.0241870104560 ; -0.0161246736373
```

- **Method:** It differentiates the UNIQUAC activity logarithms with respect to the mole amounts and scales the result.


### `van_laar_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

- **Call:** `=ACTIVITY.VAN_LAAR_GIBBS_EXCESS(a12,a21,x1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | cell | none | the first parameter. | It must be finite. |
| `a21` | cell | none | the second parameter. | It must be finite. |
| `x1` | cell | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** One cell: the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`#NUM!`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.VAN_LAAR_GIBBS_EXCESS(1.2,0.8,0.4)
```

Cell values:

```text
0.240000000000
```

- **Method:** It evaluates the closed Van Laar formula for the mixture.


### `van_laar_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `=ACTIVITY.VAN_LAAR_LN_GAMMA(a12,a21,x1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | cell | none | the first parameter. | It must be finite. |
| `a21` | cell | none | the second parameter. | It must be finite. |
| `x1` | cell | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Two cells (spills down): the activity logarithm of component 1, then of component 2. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`#NUM!`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.VAN_LAAR_LN_GAMMA(1.2,0.8,0.4)
```

Cell values:

```text
0.300000000000 ; 0.200000000000
```

- **Method:** It evaluates the closed Van Laar equations for the two components.


### `van_laar_ln_gamma_dx`

- **In plain words:** Tells you how fast each activity logarithm of a two-component mixture changes with the mole fraction `x1`, with the Van Laar equation. You need it when you need the slope of the curve.

- **Call:** `=ACTIVITY.VAN_LAAR_LN_GAMMA_DX(a12,a21,x1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | cell | none | the first parameter. | It must be finite. |
| `a21` | cell | none | the second parameter. | It must be finite. |
| `x1` | cell | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Two cells (spills down): the derivative with respect to `x1` for component 1, then component 2. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`#NUM!`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.VAN_LAAR_LN_GAMMA_DX(1.2,0.8,0.4)
```

Cell values:

```text
-1.25000000000 ; 0.833333333333
```

- **Method:** It differentiates the closed Van Laar equations with respect to `x1`.


### `van_laar_stability`

- **In plain words:** Tells you a number `D` that shows if a two-component mixture is stable, with the Van Laar equation. You need it to find out if the liquid can split into two layers.

- **Call:** `=ACTIVITY.VAN_LAAR_STABILITY(a12,a21,x1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | cell | none | the first parameter. | It must be finite. |
| `a21` | cell | none | the second parameter. | It must be finite. |
| `x1` | cell | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** One cell: the stability number `D`. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`#NUM!`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.VAN_LAAR_STABILITY(1.2,0.8,0.4)
```

Cell values:

```text
0.500000000000
```

- **Method:** It evaluates the second derivative of the mixing energy with the Van Laar equation.


### `wilson_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

- **Call:** `=ACTIVITY.WILSON_GIBBS_EXCESS(lambda,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | range (packed numbers) | none | the interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** One cell: the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.WILSON_GIBBS_EXCESS({2,4,0,-0.3,0.2,0,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.0166944707642
```

- **Method:** It sums the logarithms of these terms, weighted by the mole fractions.


### `wilson_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

- **Call:** `=ACTIVITY.WILSON_LN_GAMMA(lambda,t,x,work,out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | range (packed numbers) | none | the interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** A column of `n` cells (spills down): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`#NUM!` names the input; the order is `t`, `x`), or `#NUM!` when the result is not finite or does not fit in the output type. The cell shows `#NUM!` for a bad input or a result that is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.WILSON_LN_GAMMA({2,4,0,-0.3,0.2,0,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.0221426408085 ; 0.0130623574013
```

- **Method:** It sums the interaction terms of each component and takes the logarithm.

### `nrtl_excess_enthalpy`

- **In plain words:** Tells you the excess enthalpy of the mixture, in the unit of the coefficients, with the NRTL model.

- **Call:** `=ACTIVITY.NRTL_EXCESS_ENTHALPY(tau,alpha,alpha_dt,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | range (packed numbers) | none | the interaction table. | Packed numbers: `n`, then the length and the values of each of the four coefficient lists. Finite, zero diagonal. |
| `alpha` | cell or range | none | the non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `alpha_dt` | cell or range | 1/K | the temperature derivative of `alpha`, `n * n` entries, row by row. | Each must be finite. Unit 1/K. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** One cell: the excess enthalpy, in the energy unit that follows from the coefficients.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.NRTL_EXCESS_ENTHALPY({2,4,0,-0.3,0.2,0,4,0,100,50,0,0,0},{0,0.3,0.3,0},{0,0.001,0.001,0},350,{0.4;0.6})
```

Cell values:

```text
303.756840612
```

- **Method:** It gives the excess enthalpy of the mixture for the NRTL model.

### `nrtl_ln_gamma_dt`

- **In plain words:** Tells you how each activity logarithm changes with temperature, with the NRTL model.

- **Call:** `=ACTIVITY.NRTL_LN_GAMMA_DT(tau,alpha,alpha_dt,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | range (packed numbers) | none | the interaction table. | Packed numbers: `n`, then the length and the values of each of the four coefficient lists. Finite, zero diagonal. |
| `alpha` | cell or range | none | the non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `alpha_dt` | cell or range | 1/K | the temperature derivative of `alpha`, `n * n` entries, row by row. | Each must be finite. Unit 1/K. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** A column of `n` cells. Unit: 1/K times the unit of the activity logarithm.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.NRTL_LN_GAMMA_DT({2,4,0,-0.3,0.2,0,4,0,100,50,0,0,0},{0,0.3,0.3,0},{0,0.001,0.001,0},350,{0.4;0.6})
```

Cell values:

```text
-0.000450617852198 ; -0.000196643208472
```

- **Method:** It gives the derivative of each activity logarithm with respect to temperature for the NRTL model.

### `uniquac_excess_enthalpy`

- **In plain words:** Tells you the excess enthalpy of the mixture, with the UNIQUAC model.

- **Call:** `=ACTIVITY.UNIQUAC_EXCESS_ENTHALPY(r,q,tau,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | cell or range | none | the size number of each component. | Each must be finite and above 0. No unit. |
| `q` | cell or range | none | the surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | range (packed numbers) | none | the interaction table. | Packed numbers: `n`, then the length and the values of each of the four coefficient lists. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** One cell: the excess enthalpy, in the energy unit that follows from the coefficients.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIQUAC_EXCESS_ENTHALPY({1;2},{1;1.5},{2,4,0,-0.3,0.2,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
-354.389194165
```

- **Method:** It gives the excess enthalpy of the mixture for the UNIQUAC model.

### `uniquac_ln_gamma_dt`

- **In plain words:** Tells you how each activity logarithm changes with temperature, with the UNIQUAC model.

- **Call:** `=ACTIVITY.UNIQUAC_LN_GAMMA_DT(r,q,tau,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | cell or range | none | the size number of each component. | Each must be finite and above 0. No unit. |
| `q` | cell or range | none | the surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | range (packed numbers) | none | the interaction table. | Packed numbers: `n`, then the length and the values of each of the four coefficient lists. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** A column of `n` cells. Unit: 1/K times the unit of the activity logarithm.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.UNIQUAC_LN_GAMMA_DT({1;2},{1;1.5},{2,4,0,-0.3,0.2,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.000624976790465 ; 0.000163256602065
```

- **Method:** It gives the derivative of each activity logarithm with respect to temperature for the UNIQUAC model.

### `wilson_excess_enthalpy`

- **In plain words:** Tells you the excess enthalpy of the mixture, with the Wilson model.

- **Call:** `=ACTIVITY.WILSON_EXCESS_ENTHALPY(lambda,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | range (packed numbers) | none | the interaction table. | Packed numbers: `n`, then the length and the values of each of the four coefficient lists. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** One cell: the excess enthalpy, in the energy unit that follows from the coefficients.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.WILSON_EXCESS_ENTHALPY({2,4,0,-0.3,0.2,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
-319.219298983
```

- **Method:** It gives the excess enthalpy of the mixture for the Wilson model.

### `wilson_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the Wilson model.

- **Call:** `=ACTIVITY.WILSON_LN_GAMMA_DN(lambda,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | range (packed numbers) | none | the interaction table. | Packed numbers: `n`, then the length and the values of each of the four coefficient lists. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** A column of `n*n` cells in row-major order. No unit.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.WILSON_LN_GAMMA_DN({2,4,0,-0.3,0.2,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.269471507981 ; -0.179647671988 ; -0.179647671988 ; 0.119765114658
```

- **Method:** It gives the scaled derivative of each activity logarithm with respect to each mole amount for the Wilson model.

### `wilson_ln_gamma_dt`

- **In plain words:** Tells you how each activity logarithm changes with temperature, with the Wilson model.

- **Call:** `=ACTIVITY.WILSON_LN_GAMMA_DT(lambda,t,x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | range (packed numbers) | none | the interaction table. | Packed numbers: `n`, then the length and the values of each of the four coefficient lists. Finite, zero diagonal. |
| `t` | cell | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | cell or range | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |

- **Result:** A column of `n` cells. Unit: 1/K times the unit of the activity logarithm.
- **Errors:** An input check fails (`#NUM!` names the input), or `#NUM!` when the result is not finite. Hover over the cell to read the field and the reason. Correct the cell or the range that the message names.
- **Example:**

```text
=ACTIVITY.WILSON_LN_GAMMA_DT({2,4,0,-0.3,0.2,0,4,0,100,50,0,0,0},350,{0.4;0.6})
```

Cell values:

```text
0.000443435157713 ; 0.000226733797766
```

- **Method:** It gives the derivative of each activity logarithm with respect to temperature for the Wilson model.

## Errors

| Cell shows | Cause | What to correct |
|---|---|---|
| `#NUM!` | An input is not valid (wrong length, bad packed range, value not finite or out of range), or the result is not finite. | Read the hover message. It names the input and the reason. |
| `#VALUE!` | Another kind of error: not converged, null pointer, panic or unknown error. | Report it on the issues page with the formula. |

## Number types

- All numbers are double precision (`f64`). There is no `f32` form in Excel.
- Whole numbers (`n`, `m`, `g`, group counts) must be whole values from 0 to 4294967295.
- Text and empty cells are not numbers and give an error.

## Uncertainty

The formulas above take plain numbers and do not change. When an input is a measurement with a standard deviation, use the matching formula that ends in `_U`. The same name cannot take a number with an uncertainty, because one cell holds one number. So each `_U` formula is a separate function.

The `_U` formula takes the inputs in the same order, then one standard deviation for each real input in the same order. The whole-number inputs (charges and counts) are exact and have no standard deviation. The result is a row for each output with three cells: the value, the standard deviation, and a note.

Plain formula and `_U` formula side by side:

```text
=ACTIVITY.MARGULES_GIBBS_EXCESS(1.3,0.7,0.35)
=ACTIVITY.MARGULES_GIBBS_EXCESS_U(1.3,0.7,0.35,0.05,0.05,0.01)
```

The first formula shows `0.247975000000`. The second formula shows three cells in a row: the same value `0.247975000000`, the standard deviation `0.00861086033013`, and an empty note. The standard deviation has the unit of the input; for a temperature it is a difference.

- An empty standard deviation cell counts as 0. If all standard deviations are 0, the standard deviation of the result is 0.
- When an input, plus or minus 2 standard deviations, leaves its range, you still get the full result. The note cell names that input, for example `near_limit: x1 is within 2 standard deviations of its limit`. A nominal value outside the range is an error, as in the plain formula.
- An output that is unavailable shows `#N/A` in the first two cells and the reason in the note cell. When the only output is unavailable, the cell shows an error.
- A standard deviation that is negative, infinite or not a number gives an error that names `std_dev`.
- The inputs count as independent.

Existing formulas do not change: the names, the arguments and the results are the same as before.

Every function that Excel has and that the scope page marks as in scope has a `_U` form. There is no function in scope that Excel does not have. The functions that take ranges (Wilson, NRTL, UNIQUAC, UNIFAC, regular solution) and the functions that need a callback have no `_U` form.

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-activity/blob/main/docs/validation-report.json) lists each numerical function that has reference rows, for the two float types.
For each function it gives the value rows, the error rows and the largest error.
The tests compare the results with a 60-digit mpmath oracle and check thermodynamic identities.
The `worst` values are measured errors in units of `eps * scale`. They are not bounds for all inputs.
Excel uses the f64 results of the same core. A test replays the example formulas through the add-in code.

## Release notes

Newest first. Read the [full change log](https://github.com/ricemath/ricemath-activity/blob/main/CHANGELOG.md).

- **Unreleased:** the `ACTIVITY` functions for Excel as an Office add-in and as an XLL. There are 32 functions. They are in this repository only.

## Help

Open an issue on the [issues page](https://github.com/ricemath/ricemath-activity/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

## Status

The Office.js add-in in `excel/` is implemented and private. Nothing is published to
AppSource or npm. The XLL chain follows; this guide covers Office.js only.
The core, C library and WebAssembly module are also unpublished.

## Functions

The namespace is `ACTIVITY`: enter `=ACTIVITY.<ID>(...)` in a worksheet.
All calls use double precision (`f64`) only. There is no Excel `f32` form.
Every model and group parameter comes from the caller; no parameter database is included.

The table lists every ID in `excel/generated/functions.json`, in argument order,
and the Rust function called through the wasm wrapper. All numeric inputs must be finite.
Ranges flatten in row-major order. Activity logarithms spill as an n-row column;
composition derivative matrices spill as an n*n-row column in row-major order.
Binary derivatives spill as two rows. Energy, stability and work length are scalars.
`ln gamma`, `gE/(R t)`, stability and scaled derivatives are dimensionless.

Packed interaction ranges (`lambda`, `tau`, `psi`) contain
`n, length(a), a..., length(b), b..., length(e), e..., length(f), f...`.
Each coefficient list is empty (all zero) or has n*n entries with zero diagonals.
Coefficients a and e are dimensionless, b is in K and f is in K⁻¹.
Wilson takes ln Lambda, NRTL takes tau, UNIQUAC takes ln tau, and UNIFAC takes ln psi.
For psi the leading dimension is the number of main groups m.
For example, `{2,0,0,0,0}` is an ideal two-component interaction range.
No trailing entries or padding cells are allowed in a packed range.

Packed `groups` ranges contain `n,m,[R],[Q],[main],[nu]`, where `[v]` means
`length(v),v...`. There are g subgroups: R and Q are positive dimensionless
vectors of length g, main has g whole indices from 0 through m-1, and nu has
n*g nonnegative whole counts in component-major order. Every component has a group.
Positive dimensions and nonnegative lengths and indices must be whole u32 values
(at most 4294967295); argument storage is also limited by the wasm wrapper.
Mole amounts x have n nonnegative entries with a finite positive sum and are
normalized internally; zero entries are valid. Temperature t is greater than 0 K.
The `unifac_work_len` utility accepts zero counts as well as positive counts.

| Excel name and arguments | Arguments: units and ranges | Rust function |
|---|---|---|
| `ACTIVITY.MARGULES_LN_GAMMA(a12, a21, x1)` | **a12**: Dimensionless finite infinite-dilution logarithm of component 1.<br>**a21**: Dimensionless finite infinite-dilution logarithm of component 2.<br>**x1**: Dimensionless finite mole fraction of component 1 in [0, 1]. | `margules_ln_gamma` |
| `ACTIVITY.MARGULES_GIBBS_EXCESS(a12, a21, x1)` | **a12**: Dimensionless finite infinite-dilution logarithm of component 1.<br>**a21**: Dimensionless finite infinite-dilution logarithm of component 2.<br>**x1**: Dimensionless finite mole fraction of component 1 in [0, 1]. | `margules_gibbs_excess` |
| `ACTIVITY.VAN_LAAR_LN_GAMMA(a12, a21, x1)` | **a12**: Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.<br>**a21**: Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.<br>**x1**: Dimensionless finite mole fraction of component 1 in [0, 1]. | `van_laar_ln_gamma` |
| `ACTIVITY.VAN_LAAR_GIBBS_EXCESS(a12, a21, x1)` | **a12**: Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.<br>**a21**: Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.<br>**x1**: Dimensionless finite mole fraction of component 1 in [0, 1]. | `van_laar_gibbs_excess` |
| `ACTIVITY.MARGULES_LN_GAMMA_DX(a12, a21, x1)` | **a12**: Finite dimensionless logarithm.<br>**a21**: Finite dimensionless infinite-dilution logarithm.<br>**x1**: Finite dimensionless mole fraction in [0,1]. | `margules_ln_gamma_dx` |
| `ACTIVITY.MARGULES_STABILITY(a12, a21, x1)` | **a12**: Finite dimensionless logarithm.<br>**a21**: Finite dimensionless infinite-dilution logarithm.<br>**x1**: Finite dimensionless mole fraction in [0,1]. | `margules_stability` |
| `ACTIVITY.VAN_LAAR_LN_GAMMA_DX(a12, a21, x1)` | **a12**: Finite dimensionless logarithm.<br>**a21**: Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.<br>**x1**: Finite dimensionless mole fraction in [0,1]. | `van_laar_ln_gamma_dx` |
| `ACTIVITY.VAN_LAAR_STABILITY(a12, a21, x1)` | **a12**: Finite dimensionless logarithm.<br>**a21**: Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.<br>**x1**: Finite dimensionless mole fraction in [0,1]. | `van_laar_stability` |
| `ACTIVITY.NRTL_LN_GAMMA_DN(tau, alpha, t, x)` | **tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `nrtl_ln_gamma_dn` |
| `ACTIVITY.NRTL_LN_GAMMA(tau, alpha, t, x)` | **tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `nrtl_ln_gamma` |
| `ACTIVITY.NRTL_GIBBS_EXCESS(tau, alpha, t, x)` | **tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `nrtl_gibbs_excess` |
| `ACTIVITY.REGULAR_LN_GAMMA(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `regular_ln_gamma` |
| `ACTIVITY.REGULAR_GIBBS_EXCESS(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `regular_gibbs_excess` |
| `ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `regular_flory_huggins_ln_gamma` |
| `ACTIVITY.REGULAR_FLORY_HUGGINS_GIBBS_EXCESS(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `regular_flory_huggins_gibbs_excess` |
| `ACTIVITY.REGULAR_LN_GAMMA_DN(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `regular_ln_gamma_dn` |
| `ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA_DN(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `regular_flory_huggins_ln_gamma_dn` |
| `ACTIVITY.UNIFAC_WORK_LEN(n, g)` | **n**: Whole component count in [0,4294967295], dimensionless.<br>**g**: Whole subgroup count in [0,4294967295], dimensionless. | `unifac_work_len` |
| `ACTIVITY.UNIFAC_LN_GAMMA(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_ln_gamma` |
| `ACTIVITY.UNIFAC_GIBBS_EXCESS(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_gibbs_excess` |
| `ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_dortmund_ln_gamma` |
| `ACTIVITY.UNIFAC_DORTMUND_GIBBS_EXCESS(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_dortmund_gibbs_excess` |
| `ACTIVITY.UNIFAC_LN_GAMMA_DT(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_ln_gamma_dt` |
| `ACTIVITY.UNIFAC_EXCESS_ENTHALPY(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_excess_enthalpy` |
| `ACTIVITY.UNIFAC_LN_GAMMA_DN(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_ln_gamma_dn` |
| `ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DT(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_dortmund_ln_gamma_dt` |
| `ACTIVITY.UNIFAC_DORTMUND_EXCESS_ENTHALPY(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_dortmund_excess_enthalpy` |
| `ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DN(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `unifac_dortmund_ln_gamma_dn` |
| `ACTIVITY.UNIQUAC_LN_GAMMA(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `uniquac_ln_gamma` |
| `ACTIVITY.UNIQUAC_LN_GAMMA_DN(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `uniquac_ln_gamma_dn` |
| `ACTIVITY.UNIQUAC_GIBBS_EXCESS(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `uniquac_gibbs_excess` |
| `ACTIVITY.WILSON_LN_GAMMA(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `wilson_ln_gamma` |
| `ACTIVITY.WILSON_GIBBS_EXCESS(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `wilson_gibbs_excess` |
| `ACTIVITY.NRTL_EXCESS_ENTHALPY(tau, alpha, alpha_dt, t, x)` | **tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**alpha_dt**: Finite temperature derivative of alpha, n*n entries, row-major, 1/K.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `nrtl_excess_enthalpy` |
| `ACTIVITY.NRTL_LN_GAMMA_DT(tau, alpha, alpha_dt, t, x)` | **tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**alpha_dt**: Finite temperature derivative of alpha, n*n entries, row-major, 1/K.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `nrtl_ln_gamma_dt` |
| `ACTIVITY.UNIQUAC_EXCESS_ENTHALPY(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `uniquac_excess_enthalpy` |
| `ACTIVITY.UNIQUAC_LN_GAMMA_DT(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `uniquac_ln_gamma_dt` |
| `ACTIVITY.WILSON_EXCESS_ENTHALPY(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `wilson_excess_enthalpy` |
| `ACTIVITY.WILSON_LN_GAMMA_DN(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `wilson_ln_gamma_dn` |
| `ACTIVITY.WILSON_LN_GAMMA_DT(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `wilson_ln_gamma_dt` |

For van Laar, both parameters must be zero or nonzero with the same sign, for
all four van Laar functions. NRTL alpha is an n*n row-major dimensionless range,
including the diagonal. UNIQUAC r and q each have n positive dimensionless entries.
Regular solution v and delta each have n entries: positive m³/mol and nonnegative
Pa½ respectively. Binary x1 is a mole fraction in [0,1]. These numerical checks do
not establish that caller parameters suit a physical mixture or temperature.

### Uncertain numbers: the `_U` formulas

Each formula takes the inputs of the plain formula in the same order, then one standard deviation for each real input in the same order (an empty cell counts as 0). The result has one row for each output: value, std_dev, note. An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell. Whole-number inputs are exact. The add-in and the XLL give the same rows.

| Formula | Result |
|---|---|
| `ACTIVITY.MARGULES_LN_GAMMA_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | rows value, std_dev, note |
| `ACTIVITY.MARGULES_GIBBS_EXCESS_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | rows value, std_dev, note |
| `ACTIVITY.VAN_LAAR_LN_GAMMA_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | rows value, std_dev, note |
| `ACTIVITY.VAN_LAAR_GIBBS_EXCESS_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | rows value, std_dev, note |
| `ACTIVITY.MARGULES_LN_GAMMA_DX_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | rows value, std_dev, note |
| `ACTIVITY.MARGULES_STABILITY_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | rows value, std_dev, note |
| `ACTIVITY.VAN_LAAR_LN_GAMMA_DX_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | rows value, std_dev, note |
| `ACTIVITY.VAN_LAAR_STABILITY_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | rows value, std_dev, note |
| `ACTIVITY.DHLL_LN_GAMMA_U(a, z_plus, z_minus, ionic_strength, a_sd, ionic_strength_sd)` | rows value, std_dev, note |
| `ACTIVITY.EDH_LN_GAMMA_U(a, ba, z_plus, z_minus, ionic_strength, a_sd, ba_sd, ionic_strength_sd)` | rows value, std_dev, note |
| `ACTIVITY.DAVIES_LN_GAMMA_U(a, z_plus, z_minus, ionic_strength, a_sd, ionic_strength_sd)` | rows value, std_dev, note |
| `ACTIVITY.PITZER_LN_GAMMA_U(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality, a_phi_sd, beta0_sd, beta1_sd, c_phi_sd, alpha_sd, molality_sd)` | rows value, std_dev, note |
| `ACTIVITY.PITZER_OSMOTIC_COEFFICIENT_U(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality, a_phi_sd, beta0_sd, beta1_sd, c_phi_sd, alpha_sd, molality_sd)` | rows value, std_dev, note |

### Electrolyte models

Each gives one number. The charges and ion counts are whole numbers of 1 or more. The limits are those of the [JavaScript functions](wasm.md); an input outside them gives `#NUM!`. You supply the Debye-Hueckel slope and the salt parameters.

| Formula | Result |
|---|---|
| `ACTIVITY.DHLL_LN_GAMMA(a, z_plus, z_minus, ionic_strength)` | ln of the mean ionic activity coefficient, limiting law |
| `ACTIVITY.EDH_LN_GAMMA(a, ba, z_plus, z_minus, ionic_strength)` | the same, extended Debye-Hueckel |
| `ACTIVITY.DAVIES_LN_GAMMA(a, z_plus, z_minus, ionic_strength)` | the same, Davies |
| `ACTIVITY.PITZER_LN_GAMMA(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)` | the same, Pitzer for one salt |
| `ACTIVITY.PITZER_OSMOTIC_COEFFICIENT(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)` | osmotic coefficient, Pitzer for one salt |

The callback functions `bubble_pressure` and `dew_pressure` have no Excel form.
They remain available through the [JavaScript wasm wrapper](wasm.md), where a host
callback supplies activity logarithms; worksheet formulas cannot supply that callback.

## Errors

| Condition | Excel cell |
|---|---|
| Invalid input: wrong length, invalid packed range, nonfinite value or out-of-range input | `#NUM!` |
| No finite value: intermediate or result overflow | `#NUM!` |
| Other ActivityError kinds, including not converged, null pointer, panic, unknown error and bad_call | `#VALUE!` |

The low byte of the status selects the mapping, including statuses carrying a
parameter position. The original ActivityError message is preserved in the
`CustomFunctions.Error`; hover over the error cell for its message, including the
input field and reason when present. For example, an invalid x1 identifies `x1`
and its [0,1] requirement. `#N/A` is available to the runtime error factory, but
no current ActivityError maps to it. Unrelated JavaScript errors propagate;
an uninitialized engine or a wasm trap does not pass through this mapping.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and
`register.js`. After Office is ready, registration loads `activity.wasm`, sets
the engine and the Office error factory, then associates all 32 function IDs.
The manifest gives the script, shared page and metadata URLs and the `ACTIVITY`
namespace. Its long-lived runtime serves all worksheet calls.

`excel/generated/functions.json` is generated from the custom-function JSDoc in
`excel/src/functions.ts`. Do not edit it by hand. The worksheet functions reshape
ranges and outputs; the dependency-free `wasm/js/activity.js` wrapper marshals
arguments to the Rust `ricemath-activity-wasm` module. The Rust bits compute the
results using the same core crate and libm as other bindings. TypeScript adds no
numerical model. The build emits JavaScript, copies the manifest, metadata, page
and wrapper, and copies the wasm binary if it has already been built. No wasm
binary is generated by the add-in build itself.

## Build and sideload

These are **owner steps**, not sideload actions run by the gate. Use Excel with
CustomFunctionsRuntime and SharedRuntime support. Install the wasm target and
host development tools separately if needed; nothing is published by these steps.

1. From the repository root, build the module and place it at the path used by the add-in tool:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-activity-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_activity_wasm.wasm target/wasm/activity.wasm
   ```

2. With tsc on PATH, build the static add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the HTTPS document root on `localhost:3000`, with
   a locally trusted certificate. Preserve the `excel/` and `wasm/` paths. The
   manifest URLs are placeholders for local sideloading, not deployed endpoints.
   The runtime page is `https://localhost:3000/excel/src/functions.html` and metadata
   is `https://localhost:3000/excel/generated/functions.json`.
4. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Availability of this owner action
   depends on the Excel host and organization policy. Enter an ACTIVITY formula
   after the runtime loads. Leave spill cells empty for column results.
5. As a separate online owner check, use `office-addin-manifest validate` with the
   manifest path. The gate runs its local manifest check only; it does not run
   this online validator, start HTTPS, upload an add-in or automate Excel.

## Lint and tests

Provision host tools separately (never from the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select a different host tool prefix. Use Node 22 or later
with TypeScript stripping support. TypeScript must support erasable syntax and
relative import extension rewriting. Source uses erasable TypeScript, no runtime
dependency. The only lint exception syntax is
`// eslint-disable-next-line <rule> -- <reason>` with one named rule and a reason.
Every Excel file must be prettier clean.

Run `tools/gate.sh` from the repository root. Its Excel steps are:

- **Excel: functions.json matches the JSDoc**: checks generated metadata without rewriting it.
- **Excel: tsc --strict --noEmit**: checks source and, with Node types installed, test types.
- **Excel: eslint (typescript-eslint strict) and prettier --check**: checks source and tests with strict typed linting, exception syntax, and formatting of the whole Excel tree.
- **Excel: manifest check**: checks local XML, namespace, version and resource paths.
- **Excel: custom functions under Node over the wasm module**: runs every `excel/tests/*.test.ts`, including fixture replay and the documentation checks; Excel is not required.
- **Excel: add-in build**: compiles and copies static runtime assets to `target/excel/dist`.

Earlier gate steps build wasm and generate native fixture results. Missing host
tools or the wasm target produce the gate’s stated SKIPPED steps. A successful
gate ends with `GATE GREEN`. The gate neither installs npm packages nor sideloads.
The documentation tests await every test and check all metadata IDs, exact source,
exact output and changed-line diagnostics. Each new test runs under one minute.

For a focused documentation check after building wasm:

```sh
RICEMATH_ACTIVITY_WASM="$PWD/target/wasm/activity.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

Run the checked example from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/activity.wasm
```

These illustrative parameters are caller inputs, not published parameter data.
The five formulas use English Excel separators: commas between arguments and
horizontal array entries, semicolons between vertical entries. Adapt separators
to the Excel locale. The printed semicolons separate cells that spill downward.
Numbers are formatted to 12 significant digits; worksheet display formats can differ.
The `#NUM!` row calls a formula with invalid x1. The `#VALUE!` row explicitly
simulates a host protocol error through the same mapping; it is not a worksheet
formula or an error induced by the valid numerical inputs above.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Cell values (spilled downward, 12 significant digits)
=ACTIVITY.MARGULES_LN_GAMMA(0.7,1.3,0.3) | 0.519400000000 ; 0.0414000000000
=ACTIVITY.VAN_LAAR_GIBBS_EXCESS(0.7,1.3,0.3) | 0.170625000000
=ACTIVITY.WILSON_LN_GAMMA({2,4,0,-0.3,0.2,0,0,0,0},350,{0.4;0.6}) | 0.0221426408085 ; 0.0130623574013
=ACTIVITY.REGULAR_GIBBS_EXCESS({0.0001;0.00012},{18000;22000},300,{0.4;0.6}) | 0.164944944059
=ACTIVITY.UNIQUAC_GIBBS_EXCESS({1;2},{1;1.5},{2,0,0,0,0},300,{0.4;0.6}) | 0.000971224115807
=ACTIVITY.MARGULES_LN_GAMMA(0.7,1.3,-1) | #NUM!: invalid_input (x1): must be between 0 and 1 inclusive
Host bad_call (simulated) | #VALUE!: bad_call: example host failure
```

```ts
import { readFile } from "node:fs/promises";
import { ActivityError, load, STATUS } from "../../wasm/js/activity.js";
import { call, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function row(formula: string, compute: () => number | number[][]): void {
  const result = compute();
  const cells = typeof result === "number" ? [result] : result.flat();
  console.log(
    `${formula} | ${cells.map((value: number): string => value.toPrecision(12)).join(" ; ")}`,
  );
}
function errorRow(label: string, compute: () => unknown): void {
  try {
    compute();
    throw new Error("Expected an Excel error");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
    console.log(`${label} | ${error.message}`);
  }
}

console.log("Formula | Cell values (spilled downward, 12 significant digits)");
row("=ACTIVITY.MARGULES_LN_GAMMA(0.7,1.3,0.3)", (): number[][] =>
  functions.margules_ln_gamma(0.7, 1.3, 0.3),
);
row("=ACTIVITY.VAN_LAAR_GIBBS_EXCESS(0.7,1.3,0.3)", (): number =>
  functions.van_laar_gibbs_excess(0.7, 1.3, 0.3),
);
row("=ACTIVITY.WILSON_LN_GAMMA({2,4,0,-0.3,0.2,0,0,0,0},350,{0.4;0.6})", (): number[][] =>
  functions.wilson_ln_gamma([[2, 4, 0, -0.3, 0.2, 0, 0, 0, 0]], 350, [[0.4], [0.6]]),
);
row("=ACTIVITY.REGULAR_GIBBS_EXCESS({0.0001;0.00012},{18000;22000},300,{0.4;0.6})", (): number =>
  functions.regular_gibbs_excess([[0.0001], [0.00012]], [[18000], [22000]], 300, [[0.4], [0.6]]),
);
row("=ACTIVITY.UNIQUAC_GIBBS_EXCESS({1;2},{1;1.5},{2,0,0,0,0},300,{0.4;0.6})", (): number =>
  functions.uniquac_gibbs_excess([[1], [2]], [[1], [1.5]], [[2, 0, 0, 0, 0]], 300, [[0.4], [0.6]]),
);
errorRow("=ACTIVITY.MARGULES_LN_GAMMA(0.7,1.3,-1)", (): number[][] =>
  functions.margules_ln_gamma(0.7, 1.3, -1),
);
// Exercise a host protocol failure without corrupting a working engine.
errorRow("Host bad_call (simulated)", (): never =>
  call((): never => {
    throw new ActivityError(STATUS.BAD_CALL, "bad_call", "", "example host failure");
  }),
);
```

