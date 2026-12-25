# ricemath.activity, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

Real liquid mixtures do not behave like simple blends. Alcohol and water, for example, pull on each other, and this changes how easily each one turns to vapour. This library gives you numbers that describe this effect. The numbers are called activity coefficients. Chemical engineers use them to design stills, to plan solvent mixes and to check lab results. You give the library a mixture and a temperature, and it tells you how far each liquid is from ideal behaviour. For example, you can ask about a mix of 30 parts ethanol and 70 parts water at 330 K. The library gives you one number for each liquid, and from these you can find the pressure at which the mix starts to boil. The library holds no chemical data. You bring your own parameters.

## Install

This package is in this repository only. It is in no package registry. Build it from a checkout.
Octave 8 or newer works on Linux. MATLAB works on Linux with your own licence. Use the same host and the same Octave or MATLAB version for the build and for the use.

1. Build the C library: `cargo build --offline --locked --release -p ricemath-activity-capi`
2. Build the MEX file with `mkoctfile` (Octave) or `mex` (MATLAB). The full commands are in the technical notes at the end of this page.
3. Add the folders to the path. Then use the package name `ricemath.activity`:

```octave
addpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), fullfile(pwd(), 'target', 'matlab'));
ricemath.activity.version()
```

For Octave you can also build a package archive with `build_pkg` and install it with `pkg install -local`.
In MATLAB and Octave you call every function with the prefix `ricemath.activity.`.

**What differs between MATLAB and Octave:**

- Build the MEX file with `mkoctfile --mex` in Octave and with `mex -R2018a` in MATLAB.
- Only Octave has the package archive (`build_pkg`). MATLAB uses the source folders on the path.
- Single precision, structs and function handles work the same way in both.

## Quick start

One program gets results and shows one error. Run `matlab/examples/example.m` after the setup above:

```matlab
% EXAMPLE Caller-supplied illustrative parameters; no parameter database.
% Copyright (c) 2026 Kevin J. Rice
lambda = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
lg = ricemath.activity.wilson_ln_gamma(lambda, 350, [0.4 0.6]);
fprintf('Wilson ln gamma: %.12g %.12g\n', lg(1), lg(2));
ge = ricemath.activity.margules_gibbs_excess(1.2, 0.8, 0.4);
fprintf('Margules gE/(RT): %.12g\n', ge);
regular = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
ge = ricemath.activity.regular_gibbs_excess(regular, 350, [0.4 0.6]);
fprintf('Regular gE/(RT): %.12g\n', ge);
[p, y] = ricemath.activity.bubble_pressure([2 3], [0.4 0.6], @(x) zeros(size(x)));
fprintf('Bubble pressure: %.12g; vapor: %.12g %.12g\n', p, y(1), y(2));
[value, err] = ricemath.activity.wilson_gibbs_excess(lambda, 0, [0.4 0.6]);
fprintf('Error: %.12g %s (%s); empty result: %.12g\n', ...
        err.status, err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
Wilson ln gamma: 0.0221426408085 0.0130623574013
Margules gE/(RT): 0.2496
Regular gE/(RT): 0.0685155921474
Bubble pressure: 2.6; vapor: 0.307692307692 0.692307692308
Error: 513 invalid_input (t); empty result: 1
```

The last line shows an error: the temperature `t` is 0, so the call returns an error struct and an empty result.

## Functions

- All inputs are numbers. `t` is the temperature in kelvin (K). `x` holds mole amounts of the components, in one unit.
- A model struct holds the model parameters. You supply them: the package has no parameter table.
- The functions have no `work` or `out` input. The MEX file makes the scratch memory and the outputs for you.
- If any numeric input is `single`, the call uses the single-precision C function and returns `single`. Otherwise it uses double. Both compute in 64 bits and round at the end.
- Interaction structs have the fields `n`, `a`, `b`, `e`, `f`. Tables are row-major `n*n` vectors with zero diagonals, or empty for zero.
- Groups structs have `n`, `m`, `r`, `q`, `main` (zero-based) and `nu` (component-major).
- NRTL has `tau`, `alpha`. UNIQUAC has `tau`, `r`, `q`. Regular has `v`, `delta`. UNIFAC has `groups`, `psi`.

| Function | What it does |
|---|---|
| [`bubble_pressure`](#bubble_pressure) | Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. |
| [`dew_pressure`](#dew_pressure) | Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. |
| [`margules_gibbs_excess`](#margules_gibbs_excess) | Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. |
| [`margules_ln_gamma`](#margules_ln_gamma) | Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. |
| [`margules_ln_gamma_dx`](#margules_ln_gamma_dx) | Tells you how fast each activity logarithm of a two-component mixture changes with the mole fraction `x1`, with the Margules equation. |
| [`margules_stability`](#margules_stability) | Tells you a number `D` that shows if a two-component mixture is stable, with the Margules equation. |
| [`nrtl_gibbs_excess`](#nrtl_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. |
| [`nrtl_ln_gamma`](#nrtl_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. |
| [`nrtl_ln_gamma_dn`](#nrtl_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the NRTL model. |
| [`regular_flory_huggins_gibbs_excess`](#regular_flory_huggins_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. |
| [`regular_flory_huggins_ln_gamma`](#regular_flory_huggins_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. |
| [`regular_flory_huggins_ln_gamma_dn`](#regular_flory_huggins_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the regular solution model and the Flory-Huggins term. |
| [`regular_gibbs_excess`](#regular_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. |
| [`regular_ln_gamma`](#regular_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. |
| [`regular_ln_gamma_dn`](#regular_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the regular solution model. |
| [`unifac_dortmund_gibbs_excess`](#unifac_dortmund_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. |
| [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. |
| [`unifac_gibbs_excess`](#unifac_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. |
| [`unifac_ln_gamma`](#unifac_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. |
| [`unifac_work_len`](#unifac_work_len) | Tells you how long the work slice must be for the original UNIFAC functions. |
| [`uniquac_gibbs_excess`](#uniquac_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. |
| [`uniquac_ln_gamma`](#uniquac_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. |
| [`uniquac_ln_gamma_dn`](#uniquac_ln_gamma_dn) | Tells you how each activity logarithm changes when you add a little of each component, with the UNIQUAC model. |
| [`van_laar_gibbs_excess`](#van_laar_gibbs_excess) | Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. |
| [`van_laar_ln_gamma`](#van_laar_ln_gamma) | Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. |
| [`van_laar_ln_gamma_dx`](#van_laar_ln_gamma_dx) | Tells you how fast each activity logarithm of a two-component mixture changes with the mole fraction `x1`, with the Van Laar equation. |
| [`van_laar_stability`](#van_laar_stability) | Tells you a number `D` that shows if a two-component mixture is stable, with the Van Laar equation. |
| [`wilson_gibbs_excess`](#wilson_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. |
| [`wilson_ln_gamma`](#wilson_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. |

### `bubble_pressure`

- **In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

- **Call:** `[p, f] = ricemath.activity.bubble_pressure(psat, ln_gamma, x, y)`; with an error output: `[p, f, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | real numeric vector | one pressure unit | the saturation pressure of each pure component at the temperature of the model. | At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit. |
| `ln_gamma` | `function_handle` | none | a function of yours. | It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component in the liquid. | The same length as `psat`. Each must be finite and at least 0. The sum must be above 0. |
| `y` | real numeric vector | mole amount (any one unit) | the place for the vapour fractions. | It must have exactly one entry for each component. |

- **Result:** Two outputs, `[pressure, fractions]`: the pressure in the unit of `psat` and a vector with the length of `psat` (`y` for a bubble pressure, `x` for a dew pressure).
- **Errors:** `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`ricemath:activity:invalid_input`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`ricemath:activity:no_value`); this happens with `f32` when the pressure is too big. A callback that throws gives `ricemath:activity:callback`. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
[p, c] = ricemath.activity.bubble_pressure([2 3], [0.4 0.6], @(x) zeros(size(x)));
fprintf('%.12g ', p, c); fprintf('\n');
```

Printed result:

```text
2.6 0.307692307692 0.692307692308 
```

- **Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.


### `dew_pressure`

- **In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

- **Call:** `[p, f] = ricemath.activity.dew_pressure(psat, ln_gamma, y, x)`; with an error output: `[p, f, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | real numeric vector | one pressure unit | the saturation pressure of each pure component at the temperature of the model. | At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit. |
| `ln_gamma` | `function_handle` | none | a function of yours. | It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not. |
| `y` | real numeric vector | mole amount (any one unit) | the amount of each component in the vapour. | The same length as `psat`. Each must be finite and at least 0. The sum must be above 0. |
| `x` | real numeric vector | mole amount (any one unit) | the place for the liquid fractions. | It must have exactly one entry for each component. |

- **Result:** Two outputs, `[pressure, fractions]`: the pressure in the unit of `psat` and a vector with the length of `psat` (`y` for a bubble pressure, `x` for a dew pressure).
- **Errors:** `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`ricemath:activity:invalid_input`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`ricemath:activity:no_value`). Or the search does not settle within `DEW_STEPS` (200) steps (`ricemath:activity:not_converged`). A callback that throws gives `ricemath:activity:callback`. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
[p, c] = ricemath.activity.dew_pressure([2 3], [0.4 0.6], @(y) zeros(size(y)));
fprintf('%.12g ', p, c); fprintf('\n');
```

Printed result:

```text
2.5 0.5 0.5 
```

- **Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.


### `margules_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

- **Call:** `v = ricemath.activity.margules_gibbs_excess(a12, a21, x1)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` or `single`, scalar or array | none | the first parameter. | It must be finite. |
| `a21` | `double` or `single`, scalar or array | none | the second parameter. | It must be finite. |
| `x1` | `double` or `single`, scalar or array | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Scalar (`single` for `single` input): the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ricemath:activity:invalid_input`). Or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
v = ricemath.activity.margules_gibbs_excess(1.2, 0.8, 0.4);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.2496 
```

- **Method:** It evaluates the closed Margules formula for the mixture.


### `margules_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `[g1, g2] = ricemath.activity.margules_ln_gamma(a12, a21, x1)`; with an error output: `[g1, g2, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` or `single`, scalar or array | none | the first parameter. | It must be finite. |
| `a21` | `double` or `single`, scalar or array | none | the second parameter. | It must be finite. |
| `x1` | `double` or `single`, scalar or array | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Two outputs, `[ln_gamma1, ln_gamma2]`. Each has the shape of the inputs. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ricemath:activity:invalid_input`). Or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
[a, b] = ricemath.activity.margules_ln_gamma(1.2, 0.8, 0.4);
fprintf('%.12g ', a, b); fprintf('\n');
```

Printed result:

```text
0.3168 0.2048 
```

- **Method:** It evaluates the closed Margules equations for the two components.


### `margules_ln_gamma_dx`

- **In plain words:** Tells you how fast each activity logarithm of a two-component mixture changes with the mole fraction `x1`, with the Margules equation. You need it when you need the slope of the curve.

- **Call:** `[d1, d2] = ricemath.activity.margules_ln_gamma_dx(a12, a21, x1)`; with an error output: `[d1, d2, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` or `single`, scalar or array | none | the first parameter. | It must be finite. |
| `a21` | `double` or `single`, scalar or array | none | the second parameter. | It must be finite. |
| `x1` | `double` or `single`, scalar or array | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Two outputs, `[d1, d2]`: the derivative of each activity logarithm with respect to `x1`. Each has the shape of the inputs. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ricemath:activity:invalid_input`). Or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
[a, b] = ricemath.activity.margules_ln_gamma_dx(1.2, 0.8, 0.4);
fprintf('%.12g ', a, b); fprintf('\n');
```

Printed result:

```text
-1.344 0.896 
```

- **Method:** It differentiates the closed Margules equations with respect to `x1`.


### `margules_stability`

- **In plain words:** Tells you a number `D` that shows if a two-component mixture is stable, with the Margules equation. You need it to find out if the liquid can split into two layers.

- **Call:** `v = ricemath.activity.margules_stability(a12, a21, x1)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` or `single`, scalar or array | none | the first parameter. | It must be finite. |
| `a21` | `double` or `single`, scalar or array | none | the second parameter. | It must be finite. |
| `x1` | `double` or `single`, scalar or array | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Array with the shape of the inputs: the stability number `D`. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ricemath:activity:invalid_input`). Or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
v = ricemath.activity.margules_stability(1.2, 0.8, 0.4);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.4624 
```

- **Method:** It evaluates the second derivative of the mixing energy with the Margules equation.


### `nrtl_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

- **Call:** `v = ricemath.activity.nrtl_gibbs_excess(tau, alpha, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `struct` (interaction) | none | the interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | real numeric vector | none | the non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** Scalar (`single` for `single` input): the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `alpha`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
tau = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
alpha = [0 0.3 0.3 0];
v = ricemath.activity.nrtl_gibbs_excess(struct('tau', tau, 'alpha', alpha), 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
-0.0290792437466 
```

- **Method:** It sums the NRTL logarithms, weighted by the mole fractions.


### `nrtl_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

- **Call:** `v = ricemath.activity.nrtl_ln_gamma(tau, alpha, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `struct` (interaction) | none | the interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | real numeric vector | none | the non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n`-by-1 `double` column (`single` when any input is `single`): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `alpha`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
tau = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
alpha = [0 0.3 0.3 0];
v = ricemath.activity.nrtl_ln_gamma(struct('tau', tau, 'alpha', alpha), 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
-0.0411806912956 -0.0210116120472 
```

- **Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.


### `nrtl_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the NRTL model. You need it to study how stable a mixture is.

- **Call:** `v = ricemath.activity.nrtl_ln_gamma_dn(tau, alpha, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `struct` (interaction) | none | the interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | real numeric vector | none | the non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n*n`-by-1 column in row-major order: element `(i,j)` is at `(i-1)*n+j`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `alpha`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
tau = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
alpha = [0 0.3 0.3 0];
v = ricemath.activity.nrtl_ln_gamma_dn(struct('tau', tau, 'alpha', alpha), 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.0893484800466 -0.0595656533644 -0.0595656533644 0.0397104355763 
```

- **Method:** It differentiates the NRTL activity logarithms with respect to the mole amounts and scales the result.


### `regular_flory_huggins_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

- **Call:** `v = ricemath.activity.regular_flory_huggins_gibbs_excess(v, delta, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | real numeric vector | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | real numeric vector | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** Scalar (`single` for `single` input): the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `v`, `delta`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
model = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
v = ricemath.activity.regular_flory_huggins_gibbs_excess(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.0494303925448 
```

- **Method:** It uses the energy term and the size term.


### `regular_flory_huggins_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

- **Call:** `v = ricemath.activity.regular_flory_huggins_ln_gamma(v, delta, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | real numeric vector | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | real numeric vector | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n`-by-1 `double` column (`single` when any input is `single`): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `v`, `delta`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
model = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
v = ricemath.activity.regular_flory_huggins_ln_gamma(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.0869896450184 0.0243908908958 
```

- **Method:** It uses the energy term and the size term.


### `regular_flory_huggins_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the regular solution model and the Flory-Huggins term. You need it to study how stable a mixture is.

- **Call:** `v = ricemath.activity.regular_flory_huggins_ln_gamma_dn(v, delta, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | real numeric vector | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | real numeric vector | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n*n`-by-1 column in row-major order: element `(i,j)` is at `(i-1)*n+j`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `v`, `delta`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
model = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
v = ricemath.activity.regular_flory_huggins_ln_gamma_dn(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
-0.129183529387 0.0861223529244 0.0861223529244 -0.0574149019496 
```

- **Method:** It differentiates the regular solution and Flory-Huggins activity logarithms with respect to the mole amounts and scales the result.


### `regular_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

- **Call:** `v = ricemath.activity.regular_gibbs_excess(v, delta, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | real numeric vector | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | real numeric vector | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** Scalar (`single` for `single` input): the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `v`, `delta`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
model = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
v = ricemath.activity.regular_gibbs_excess(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.0685155921474 
```

- **Method:** It uses the energy term alone.


### `regular_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

- **Call:** `v = ricemath.activity.regular_ln_gamma(v, delta, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | real numeric vector | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | real numeric vector | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n`-by-1 `double` column (`single` when any input is `single`): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `v`, `delta`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
model = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
v = ricemath.activity.regular_ln_gamma(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.118584678717 0.0351362011012 
```

- **Method:** It uses the energy term alone.


### `regular_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the regular solution model. You need it to study how stable a mixture is.

- **Call:** `v = ricemath.activity.regular_ln_gamma_dn(v, delta, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | real numeric vector | m^3/mol | the molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | real numeric vector | Pa^(1/2) | the solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n*n`-by-1 column in row-major order: element `(i,j)` is at `(i-1)*n+j`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `v`, `delta`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
model = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
v = ricemath.activity.regular_ln_gamma_dn(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
-0.182437967256 0.121625311504 0.121625311504 -0.0810835410029 
```

- **Method:** It differentiates the regular solution activity logarithms with respect to the mole amounts and scales the result.


### `unifac_dortmund_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

- **Call:** `v = ricemath.activity.unifac_dortmund_gibbs_excess(groups, psi, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `struct` (groups) | none | the groups of the mixture, from `Groups::new`. | none |
| `psi` | `struct` (interaction) | none | the interaction table over the main groups. | Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** Scalar (`single` for `single` input): the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `psi`, `t`, `x`, `work`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
groups = struct('n', 2, 'm', 2, 'r', [0.9 1.1], 'q', [0.8 1], 'main', [0 1], 'nu', [1 0 0 1]);
psi = struct('n', 2, 'a', [0 0.2 -0.1 0], 'b', [], 'e', [], 'f', []);
model = struct('groups', groups, 'psi', psi);
v = ricemath.activity.unifac_dortmund_gibbs_excess(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
-0.0264345507661 
```

- **Method:** It sums the logarithms, weighted by the mole fractions.


### `unifac_dortmund_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `v = ricemath.activity.unifac_dortmund_ln_gamma(groups, psi, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `struct` (groups) | none | the groups of the mixture, from `Groups::new`. | none |
| `psi` | `struct` (interaction) | none | the interaction table over the main groups. | Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n`-by-1 `double` column (`single` when any input is `single`): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `psi`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
groups = struct('n', 2, 'm', 2, 'r', [0.9 1.1], 'q', [0.8 1], 'main', [0 1], 'nu', [1 0 0 1]);
psi = struct('n', 2, 'a', [0 0.2 -0.1 0], 'b', [], 'e', [], 'f', []);
model = struct('groups', groups, 'psi', psi);
v = ricemath.activity.unifac_dortmund_ln_gamma(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
-0.040867800421 -0.0168123843294 
```

- **Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.


### `unifac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

- **Call:** `v = ricemath.activity.unifac_gibbs_excess(groups, psi, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `struct` (groups) | none | the groups of the mixture, from `Groups::new`. | none |
| `psi` | `struct` (interaction) | none | the interaction table over the main groups. | Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** Scalar (`single` for `single` input): the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `psi`, `t`, `x`, `work`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
groups = struct('n', 2, 'm', 2, 'r', [0.9 1.1], 'q', [0.8 1], 'main', [0 1], 'nu', [1 0 0 1]);
psi = struct('n', 2, 'a', [0 0.2 -0.1 0], 'b', [], 'e', [], 'f', []);
model = struct('groups', groups, 'psi', psi);
v = ricemath.activity.unifac_gibbs_excess(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
-0.0285066066735 
```

- **Method:** It sums the logarithms, weighted by the mole fractions.


### `unifac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `v = ricemath.activity.unifac_ln_gamma(groups, psi, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `struct` (groups) | none | the groups of the mixture, from `Groups::new`. | none |
| `psi` | `struct` (interaction) | none | the interaction table over the main groups. | Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n`-by-1 `double` column (`single` when any input is `single`): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `psi`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
groups = struct('n', 2, 'm', 2, 'r', [0.9 1.1], 'q', [0.8 1], 'main', [0 1], 'nu', [1 0 0 1]);
psi = struct('n', 2, 'a', [0 0.2 -0.1 0], 'b', [], 'e', [], 'f', []);
model = struct('groups', groups, 'psi', psi);
v = ricemath.activity.unifac_ln_gamma(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
-0.0441912294098 -0.018050191516 
```

- **Method:** It adds a part for the size and surface of the molecules and a part for the groups.


### `unifac_work_len`

- **In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

- **Call:** `v = ricemath.activity.unifac_work_len(n, g)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole `double` scalar | none | the number of components. | none |
| `g` | whole `double` scalar | none | the number of subgroups. | none |

- **Result:** `double` scalar: the number of `f64` entries that the C library needs as scratch for these sizes. The MEX file makes the scratch for you.
- **Errors:** It does not fail. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
v = ricemath.activity.unifac_work_len(2, 2);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
8 
```

- **Method:** It computes `3 * g + n`.


### `uniquac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

- **Call:** `v = ricemath.activity.uniquac_gibbs_excess(r, q, tau, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real numeric vector | none | the size number of each component. | Each must be finite and above 0. No unit. |
| `q` | real numeric vector | none | the surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | `struct` (interaction) | none | the interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** Scalar (`single` for `single` input): the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `r`, `q`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
tau = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
model = struct('tau', tau, 'r', [1 2], 'q', [1 1.5]);
v = ricemath.activity.uniquac_gibbs_excess(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.0187248009756 
```

- **Method:** It sums these parts, weighted by the mole fractions.


### `uniquac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

- **Call:** `v = ricemath.activity.uniquac_ln_gamma(r, q, tau, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real numeric vector | none | the size number of each component. | Each must be finite and above 0. No unit. |
| `q` | real numeric vector | none | the surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | `struct` (interaction) | none | the interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n`-by-1 `double` column (`single` when any input is `single`): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `r`, `q`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
tau = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
model = struct('tau', tau, 'r', [1 2], 'q', [1 1.5]);
v = ricemath.activity.uniquac_ln_gamma(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.0389669115365 0.00523006060171 
```

- **Method:** It adds a part for the size of the molecules and a part for how the molecules touch.


### `uniquac_ln_gamma_dn`

- **In plain words:** Tells you how each activity logarithm changes when you add a little of each component, with the UNIQUAC model. You need it to study how stable a mixture is.

- **Call:** `v = ricemath.activity.uniquac_ln_gamma_dn(r, q, tau, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real numeric vector | none | the size number of each component. | Each must be finite and above 0. No unit. |
| `q` | real numeric vector | none | the surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | `struct` (interaction) | none | the interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n*n`-by-1 column in row-major order: element `(i,j)` is at `(i-1)*n+j`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `r`, `q`, `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
tau = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
model = struct('tau', tau, 'r', [1 2], 'q', [1 1.5]);
v = ricemath.activity.uniquac_ln_gamma_dn(model, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
-0.0362805156839 0.024187010456 0.024187010456 -0.0161246736373 
```

- **Method:** It differentiates the UNIQUAC activity logarithms with respect to the mole amounts and scales the result.


### `van_laar_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

- **Call:** `v = ricemath.activity.van_laar_gibbs_excess(a12, a21, x1)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` or `single`, scalar or array | none | the first parameter. | It must be finite. |
| `a21` | `double` or `single`, scalar or array | none | the second parameter. | It must be finite. |
| `x1` | `double` or `single`, scalar or array | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Scalar (`single` for `single` input): the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ricemath:activity:invalid_input`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
v = ricemath.activity.van_laar_gibbs_excess(1.2, 0.8, 0.4);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.24 
```

- **Method:** It evaluates the closed Van Laar formula for the mixture.


### `van_laar_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `[g1, g2] = ricemath.activity.van_laar_ln_gamma(a12, a21, x1)`; with an error output: `[g1, g2, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` or `single`, scalar or array | none | the first parameter. | It must be finite. |
| `a21` | `double` or `single`, scalar or array | none | the second parameter. | It must be finite. |
| `x1` | `double` or `single`, scalar or array | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Two outputs, `[ln_gamma1, ln_gamma2]`. Each has the shape of the inputs. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ricemath:activity:invalid_input`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
[a, b] = ricemath.activity.van_laar_ln_gamma(1.2, 0.8, 0.4);
fprintf('%.12g ', a, b); fprintf('\n');
```

Printed result:

```text
0.3 0.2 
```

- **Method:** It evaluates the closed Van Laar equations for the two components.


### `van_laar_ln_gamma_dx`

- **In plain words:** Tells you how fast each activity logarithm of a two-component mixture changes with the mole fraction `x1`, with the Van Laar equation. You need it when you need the slope of the curve.

- **Call:** `[d1, d2] = ricemath.activity.van_laar_ln_gamma_dx(a12, a21, x1)`; with an error output: `[d1, d2, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` or `single`, scalar or array | none | the first parameter. | It must be finite. |
| `a21` | `double` or `single`, scalar or array | none | the second parameter. | It must be finite. |
| `x1` | `double` or `single`, scalar or array | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Two outputs, `[d1, d2]`: the derivative of each activity logarithm with respect to `x1`. Each has the shape of the inputs. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ricemath:activity:invalid_input`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
[a, b] = ricemath.activity.van_laar_ln_gamma_dx(1.2, 0.8, 0.4);
fprintf('%.12g ', a, b); fprintf('\n');
```

Printed result:

```text
-1.25 0.833333333333 
```

- **Method:** It differentiates the closed Van Laar equations with respect to `x1`.


### `van_laar_stability`

- **In plain words:** Tells you a number `D` that shows if a two-component mixture is stable, with the Van Laar equation. You need it to find out if the liquid can split into two layers.

- **Call:** `v = ricemath.activity.van_laar_stability(a12, a21, x1)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` or `single`, scalar or array | none | the first parameter. | It must be finite. |
| `a21` | `double` or `single`, scalar or array | none | the second parameter. | It must be finite. |
| `x1` | `double` or `single`, scalar or array | none (mole fraction) | the mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** Array with the shape of the inputs: the stability number `D`. No unit.
- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ricemath:activity:invalid_input`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
v = ricemath.activity.van_laar_stability(1.2, 0.8, 0.4);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.5 
```

- **Method:** It evaluates the second derivative of the mixing energy with the Van Laar equation.


### `wilson_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

- **Call:** `v = ricemath.activity.wilson_gibbs_excess(lambda, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `struct` (Wilson interaction) | none | the interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** Scalar (`single` for `single` input): the excess Gibbs energy divided by `R t`. No unit.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
lambda = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
v = ricemath.activity.wilson_gibbs_excess(lambda, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.0166944707642 
```

- **Method:** It sums the logarithms of these terms, weighted by the mole fractions.


### `wilson_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

- **Call:** `v = ricemath.activity.wilson_ln_gamma(lambda, t, x)`; with an error output: `[v, err] = ...`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `struct` (Wilson interaction) | none | the interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. |
| `t` | real numeric scalar | K | the temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | real numeric vector | mole amount (any one unit) | the amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** `n`-by-1 `double` column (`single` when any input is `single`): the natural logarithm of the activity coefficient of each component. No unit. Zero means ideal behaviour.
- **Errors:** An input check fails (`ricemath:activity:invalid_input` names the input; the order is `t`, `x`), or `ricemath:activity:no_value` when the result is not finite or does not fit in the output type. Catch it with `try ... catch err ... end` and read `err.identifier`. Or add one more output to get a struct `err` with `status`, `kind_name`, `field` and `message` instead of an exception. Correct the input that `field` names.
- **Example:**

```matlab
lambda = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
v = ricemath.activity.wilson_ln_gamma(lambda, 350, [0.4 0.6]);
fprintf('%.12g ', v); fprintf('\n');
```

Printed result:

```text
0.0221426408085 0.0130623574013 
```

- **Method:** It sums the interaction terms of each component and takes the logarithm.

### `version`

- **In plain words:** Gives the version text of the library.

- **Call:** `v = ricemath.activity.version()`
- **Inputs:** none.
- **Result:** a character vector with the version of the library.
- **Errors:** none. This call has no error output.
- **Example:** `ricemath.activity.version()` prints the version text of your build.
- **Method:** It returns the version text that the C library holds.

## Errors

- Without an error output, a failed call throws an exception. Catch it with `try ... catch err ... end` and read `err.identifier`.
- The identifiers are `ricemath:activity:invalid_input` (an input is wrong), `ricemath:activity:no_value` (the result is not finite), `ricemath:activity:not_converged` (a search did not settle), `ricemath:activity:null_pointer`, `ricemath:activity:panic`, `ricemath:activity:unknown_error`, and `ricemath:activity:callback` (your callback was not valid or threw).
- With one extra output, for example `[value, err] = ricemath.activity.wilson_gibbs_excess(...)`, the call returns a struct `err` and leaves the result empty. A call with two results uses `[first, second, err]`. On success `err` is empty.
- `err` has `status`, `kind_name`, `field`, `reason` and `message`. It can also have `expected`, `found`, `index`, `expected_value` and `found_value`.
- A wrong shape or type, and an exception in your callback, always throw.

## Number types

- Inputs are real `double` or `single` arrays. Sparse and complex inputs are rejected. Counts must be whole numbers.
- Binary functions take arrays with scalar broadcasting. Non-scalar shapes must agree, and the output keeps the shape.
- Activity logarithms and flattened derivatives are columns. Work lengths are `double`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-activity/blob/main/docs/validation-report.json) lists each numerical function that has reference rows, for the two float types.
For each function it gives the value rows, the error rows and the largest error.
The tests compare the results with a 60-digit mpmath oracle and check thermodynamic identities.
The `worst` values are measured errors in units of `eps * scale`. They are not bounds for all inputs.
The MEX file returns the same bits as the Rust core. A test compares the hexadecimal results and the error codes for both precisions.

## Release notes

Newest first. Read the [full change log](https://github.com/ricemath/ricemath-activity/blob/main/CHANGELOG.md).

- **Unreleased:** the `ricemath.activity` package for MATLAB and Octave. It has 29 functions with double and single precision, error structs and exception identifiers, and the Octave package builder. It is in this repository only.

## Help

Open an issue on the [issues page](https://github.com/ricemath/ricemath-activity/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


## Temperature derivatives and excess enthalpy

### wilson_ln_gamma_dt

`wilson_ln_gamma_dt`

`result = ricemath.activity.wilson_ln_gamma_dt(lambda, t, x)`

Supply the existing WILSON model, positive temperature in K and nonnegative
mole amounts with a finite positive sum. The result is an n-element column vector of derivatives in 1/K.
Model arrays, temperature and x use the same real type: double or single.
The gateway allocates double scratch for either type. Invalid model values, lengths,
temperature or amounts raise an error; nonfinite calculations report no value.

Ideal example:

```matlab
lambda = struct('n', 1, 'a', [], 'b', [], 'e', [], 'f', []);
result = ricemath.activity.wilson_ln_gamma_dt(lambda, 320, 1);
fprintf('%g\n', result(1) + 0);
```

```text
0
```

### wilson_excess_enthalpy

`wilson_excess_enthalpy`

`result = ricemath.activity.wilson_excess_enthalpy(lambda, t, x)`

Supply the existing WILSON model, positive temperature in K and nonnegative
mole amounts with a finite positive sum. The result is molar excess enthalpy in J/mol.
Model arrays, temperature and x use the same real type: double or single.
The gateway allocates double scratch for either type. Invalid model values, lengths,
temperature or amounts raise an error; nonfinite calculations report no value.

Ideal example:

```matlab
lambda = struct('n', 1, 'a', [], 'b', [], 'e', [], 'f', []);
result = ricemath.activity.wilson_excess_enthalpy(lambda, 320, 1);
fprintf('%g\n', result(1) + 0);
```

```text
0
```

### wilson_ln_gamma_dn

`wilson_ln_gamma_dn`

`result = ricemath.activity.wilson_ln_gamma_dn(lambda, t, x)`

Supply the existing WILSON model, positive temperature in K and nonnegative
mole amounts with a finite positive sum. The result is an n by n dimensionless matrix stored as a row-major vector.
Entry (i,j) equals sum(x) times d ln(gamma_i)/dN_j.
Model arrays, temperature and x use the same real type: double or single.
The gateway allocates double scratch for either type. Invalid model values, lengths,
temperature or amounts raise an error; nonfinite calculations report no value.

Ideal example:

```matlab
lambda = struct('n', 1, 'a', [], 'b', [], 'e', [], 'f', []);
result = ricemath.activity.wilson_ln_gamma_dn(lambda, 320, 1);
fprintf('%g\n', result(1) + 0);
```

```text
0
```

### nrtl_ln_gamma_dt

`nrtl_ln_gamma_dt`

`result = ricemath.activity.nrtl_ln_gamma_dt(model, t, x, alpha_dt)`

Supply the existing NRTL model, positive temperature in K and nonnegative
mole amounts with a finite positive sum. The result is an n-element column vector of derivatives in 1/K.
Supply alpha at t in the model and its n by n row-major derivative `alpha_dt` in 1/K.
Model arrays, temperature and x use the same real type: double or single.
The gateway allocates double scratch for either type. Invalid model values, lengths,
temperature or amounts raise an error; nonfinite calculations report no value.

Ideal example:

```matlab
lambda = struct('n', 1, 'a', [], 'b', [], 'e', [], 'f', []);
model = struct('tau', lambda, 'alpha', 0);
result = ricemath.activity.nrtl_ln_gamma_dt(model, 320, 1, 0);
fprintf('%g\n', result(1) + 0);
```

```text
0
```

### nrtl_excess_enthalpy

`nrtl_excess_enthalpy`

`result = ricemath.activity.nrtl_excess_enthalpy(model, t, x, alpha_dt)`

Supply the existing NRTL model, positive temperature in K and nonnegative
mole amounts with a finite positive sum. The result is molar excess enthalpy in J/mol.
Supply alpha at t in the model and its n by n row-major derivative `alpha_dt` in 1/K.
Model arrays, temperature and x use the same real type: double or single.
The gateway allocates double scratch for either type. Invalid model values, lengths,
temperature or amounts raise an error; nonfinite calculations report no value.

Ideal example:

```matlab
lambda = struct('n', 1, 'a', [], 'b', [], 'e', [], 'f', []);
model = struct('tau', lambda, 'alpha', 0);
result = ricemath.activity.nrtl_excess_enthalpy(model, 320, 1, 0);
fprintf('%g\n', result(1) + 0);
```

```text
0
```

### uniquac_ln_gamma_dt

`uniquac_ln_gamma_dt`

`result = ricemath.activity.uniquac_ln_gamma_dt(model, t, x)`

Supply the existing UNIQUAC model, positive temperature in K and nonnegative
mole amounts with a finite positive sum. The result is an n-element column vector of derivatives in 1/K.
Model arrays, temperature and x use the same real type: double or single.
The gateway allocates double scratch for either type. Invalid model values, lengths,
temperature or amounts raise an error; nonfinite calculations report no value.

Ideal example:

```matlab
lambda = struct('n', 1, 'a', [], 'b', [], 'e', [], 'f', []);
model = struct('tau', lambda, 'r', 1, 'q', 1);
result = ricemath.activity.uniquac_ln_gamma_dt(model, 320, 1);
fprintf('%g\n', result(1) + 0);
```

```text
0
```

### uniquac_excess_enthalpy

`uniquac_excess_enthalpy`

`result = ricemath.activity.uniquac_excess_enthalpy(model, t, x)`

Supply the existing UNIQUAC model, positive temperature in K and nonnegative
mole amounts with a finite positive sum. The result is molar excess enthalpy in J/mol.
Model arrays, temperature and x use the same real type: double or single.
The gateway allocates double scratch for either type. Invalid model values, lengths,
temperature or amounts raise an error; nonfinite calculations report no value.

Ideal example:

```matlab
lambda = struct('n', 1, 'a', [], 'b', [], 'e', [], 'f', []);
model = struct('tau', lambda, 'r', 1, 'q', 1);
result = ricemath.activity.uniquac_excess_enthalpy(model, 320, 1);
fprintf('%g\n', result(1) + 0);
```

```text
0
```

### UNIFAC derivatives and excess enthalpy

These functions use the same model struct as `unifac_ln_gamma` and
`unifac_dortmund_ln_gamma`. The call form is `result = ricemath.activity.<name>(model, t, x)`.
Temperature `t` is in K. The mole amounts `x` are nonnegative and have a finite positive sum.
The gateway makes the scratch for you. Invalid model values, lengths, temperature or amounts
raise an error.

- `unifac_ln_gamma_dt`: derivative of ln gamma with temperature, in 1/K. The result is a column vector.
- `unifac_ln_gamma_dn`: derivative of n times ln gamma with the mole amounts. The result is a column vector.
- `unifac_excess_enthalpy`: molar excess enthalpy in J/mol.
- `unifac_dortmund_ln_gamma_dt`: the same as `unifac_ln_gamma_dt`, with the Dortmund model.
- `unifac_dortmund_ln_gamma_dn`: the same as `unifac_ln_gamma_dn`, with the Dortmund model.
- `unifac_dortmund_excess_enthalpy`: the same as `unifac_excess_enthalpy`, with the Dortmund model.
- `unifac_dt_work_len`: length of the scratch that the temperature derivative needs.
- `unifac_dn_work_len`: length of the scratch that the mole-amount derivative needs.

## Technical notes

## Status

The `ricemath.activity` functions are not published. They call the Rust core through
one MEX gateway and the C library. Model and group parameters are caller inputs;
no parameter database is included. The Octave binary package requires Octave 8 or
newer and a compatible host architecture and Octave MEX ABI.

## Build with Octave

From the repository root, use the gate's Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-activity-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_activity_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_activity_mex.mex
```

In Octave, add absolute paths so running a script from another folder also works:

```octave
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'pkg'));
run(fullfile(root, 'matlab', 'examples', 'example.m'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target', 'matlab', 'ricemath_activity_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-activity');
ricemath.activity.version()
```

`build_pkg(out_dir, mex_file)` returns the absolute archive path; `out_dir` must be
outside the checkout. It stages `matlab/src/*.m`, generated `+ricemath`, and the MEX
in `inst/`, copies `DESCRIPTION` and both licences (MIT also as mandatory `COPYING`),
and writes `INDEX` from `python3 -I tools/matlab/gen_mex.py --list` plus `version`.
Staging is removed on exit; only the tarball remains. Building requires Python 3;
using the package does not. Rebuild for a different host or incompatible Octave ABI.

## Build with MATLAB

Build the C static library with the cargo command above. On Linux, from MATLAB at
the repository root, use:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_activity_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_activity_mex');
addpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
        fullfile(pwd(), 'target', 'matlab'));
```

MATLAB requires the owner's licence; the gate does not run this command.
Under D54, MATLAB `checkcode` is an owner step; the gate uses miss_hit and Octave.
MATLAB users use source paths and their MATLAB MEX; the package builder needs Octave.

## API

Prefix MATLAB calls with `ricemath.activity.`. Numerical C exports except
`unifac_work_len` also have `_f32` forms, selected when any numeric input (including
nested fields) is `single`; otherwise double is used. Work lengths return double.
Sizes/counts are whole numeric values. Sparse and complex inputs are rejected.

Binary arguments accept arrays with scalar broadcasting; nonscalar shapes must
agree, and outputs keep that shape. Compositions are real vectors; activity and
flattened derivative outputs are columns. The MEX allocates outputs and scratch;
callers pass no C pointers, lengths or work arrays. Derivatives use row-major
order: element `(i,j)` is at `(i-1)*n+j` in the output vector.

| Function | C export | MATLAB call arguments | Result fields / outputs |
|---|---|---|---|
| `bubble_pressure` | `rm_activity_bubble_pressure` | `bubble_pressure(psat, x, ln_gamma)` | pressure, phase fractions (`y` for bubble; `x` for dew) |
| `dew_pressure` | `rm_activity_dew_pressure` | `dew_pressure(psat, y, ln_gamma)` | pressure, phase fractions (`y` for bubble; `x` for dew) |
| `margules_gibbs_excess` | `rm_activity_margules_gibbs_excess` | `margules_gibbs_excess(a12, a21, x1)` | dimensionless gE/(RT) |
| `margules_ln_gamma` | `rm_activity_margules_ln_gamma` | `margules_ln_gamma(a12, a21, x1)` | component 1, component 2 (separate arrays) |
| `margules_ln_gamma_dx` | `rm_activity_margules_ln_gamma_dx` | `margules_ln_gamma_dx(a12, a21, x1)` | component 1, component 2 (separate arrays) |
| `margules_stability` | `rm_activity_margules_stability` | `margules_stability(a12, a21, x1)` | dimensionless stability D |
| `nrtl_gibbs_excess` | `rm_activity_nrtl_gibbs_excess` | `nrtl_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `nrtl_ln_gamma` | `rm_activity_nrtl_ln_gamma` | `nrtl_ln_gamma(model, t, x)` | n activity logarithms |
| `nrtl_ln_gamma_dn` | `rm_activity_nrtl_ln_gamma_dn` | `nrtl_ln_gamma_dn(model, t, x)` | n*n derivatives, row-major vector |
| `regular_flory_huggins_gibbs_excess` | `rm_activity_regular_flory_huggins_gibbs_excess` | `regular_flory_huggins_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `regular_flory_huggins_ln_gamma` | `rm_activity_regular_flory_huggins_ln_gamma` | `regular_flory_huggins_ln_gamma(model, t, x)` | n activity logarithms |
| `regular_flory_huggins_ln_gamma_dn` | `rm_activity_regular_flory_huggins_ln_gamma_dn` | `regular_flory_huggins_ln_gamma_dn(model, t, x)` | n*n derivatives, row-major vector |
| `regular_gibbs_excess` | `rm_activity_regular_gibbs_excess` | `regular_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `regular_ln_gamma` | `rm_activity_regular_ln_gamma` | `regular_ln_gamma(model, t, x)` | n activity logarithms |
| `regular_ln_gamma_dn` | `rm_activity_regular_ln_gamma_dn` | `regular_ln_gamma_dn(model, t, x)` | n*n derivatives, row-major vector |
| `unifac_dortmund_gibbs_excess` | `rm_activity_unifac_dortmund_gibbs_excess` | `unifac_dortmund_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `unifac_dortmund_ln_gamma` | `rm_activity_unifac_dortmund_ln_gamma` | `unifac_dortmund_ln_gamma(model, t, x)` | n activity logarithms |
| `unifac_gibbs_excess` | `rm_activity_unifac_gibbs_excess` | `unifac_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `unifac_ln_gamma` | `rm_activity_unifac_ln_gamma` | `unifac_ln_gamma(model, t, x)` | n activity logarithms |
| `unifac_work_len` | `rm_activity_unifac_work_len` | `unifac_work_len(n, g)` | scratch entry count |
| `uniquac_gibbs_excess` | `rm_activity_uniquac_gibbs_excess` | `uniquac_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `uniquac_ln_gamma` | `rm_activity_uniquac_ln_gamma` | `uniquac_ln_gamma(model, t, x)` | n activity logarithms |
| `uniquac_ln_gamma_dn` | `rm_activity_uniquac_ln_gamma_dn` | `uniquac_ln_gamma_dn(model, t, x)` | n*n derivatives, row-major vector |
| `van_laar_gibbs_excess` | `rm_activity_van_laar_gibbs_excess` | `van_laar_gibbs_excess(a12, a21, x1)` | dimensionless gE/(RT) |
| `van_laar_ln_gamma` | `rm_activity_van_laar_ln_gamma` | `van_laar_ln_gamma(a12, a21, x1)` | component 1, component 2 (separate arrays) |
| `van_laar_ln_gamma_dx` | `rm_activity_van_laar_ln_gamma_dx` | `van_laar_ln_gamma_dx(a12, a21, x1)` | component 1, component 2 (separate arrays) |
| `van_laar_stability` | `rm_activity_van_laar_stability` | `van_laar_stability(a12, a21, x1)` | dimensionless stability D |
| `version` | `rm_activity_version` | `version()` | character vector |
| `wilson_gibbs_excess` | `rm_activity_wilson_gibbs_excess` | `wilson_gibbs_excess(lambda, t, x)` | dimensionless gE/(RT) |
| `wilson_ln_gamma` | `rm_activity_wilson_ln_gamma` | `wilson_ln_gamma(lambda, t, x)` | n activity logarithms |

Interactions have fields `n`, `a`, `b`, `e`, `f`; tables are row-major n*n vectors
with zero diagonals, or empty for zero. `lambda` is a Wilson interaction. NRTL has
`tau` (interaction), `alpha`; UNIQUAC has `tau`, `r`, `q`; regular has `v`, `delta`.
UNIFAC has `groups`, `psi` (main-group interaction). Groups have `n`, `m`, `r`, `q`,
`main` (zero-based indices), `nu` (component-major). See [C API](c-api.md) for lengths,
units and validation. t is in K; x/y are nonnegative mole amounts with positive finite
sum; binary x1 is in [0,1]; psat uses one pressure unit. Pressure callbacks take a
composition column and return one real activity logarithm per component; original
callback exceptions are rethrown after C returns.

Ordinary outputs throw on C errors. One extra output returns an error struct:
`[value, err] = ricemath.activity.wilson_gibbs_excess(...)`; two-result functions
(binary activity logarithms, pressure/fractions) use `[first, second, err]`.
Success leaves `err` empty; failure leaves numerical outputs empty. `version()` has
no error output. Shape/type validation and callback exceptions always throw.

An error has `status` (full C code), `kind_name`, `field` (core field), `reason`
and `message`. Optional fields `expected`, `found`, `index` are uint64;
`expected_value`, `found_value` are double. A field exists only when its C detail
bit is set. `status = kind + 256*(position+1)` when a zero-based C parameter
position applies; otherwise it is just the kind. Exceptions use identifiers
`ricemath:activity:invalid_input`, `ricemath:activity:no_value`,
`ricemath:activity:not_converged`, `ricemath:activity:null_pointer`,
`ricemath:activity:panic`, `ricemath:activity:unknown_error`; callback validation
uses `ricemath:activity:callback`. Details are per call, with no saved error state.

## Bits

Both precisions compute in f64 with libm and round at the end; single inputs are
first narrowed to f32. The gateway returns C export bits. Fixture replay compares
hexadecimal results, error codes and details against Rust exports for both
precisions, including bubble/dew callbacks. Example parameters are caller inputs.

## Lint and tests

Run `nice -n 10 tools/gate.sh`. MATLAB steps run the generated check
`python3 -I tools/matlab/gen_mex.py --check`, `mh_style matlab`, `mh_lint matlab`,
`mh_metric --ci matlab`, C gateway lint, MEX build, and every `matlab/tests/test_*.m`
through `matlab/tests/run_tests.m`. Missing optional tools print SKIPPED. Replay uses
generated fixtures and gate-produced Rust exports; shape, callback and error tests run.
A lint exception must use `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`.

`test_docs.m` checks script equality, `evalc` output lines and API coverage, then
changes one output line in memory to verify its diagnostic. `test_pkg.m` builds,
installs, loads, calls and uninstalls in a separate Octave process with a temporary
prefix and package list, verifies the loaded MEX location, and cleans up with
`onCleanup`. Neither test needs network access.

## Example

Run [matlab/examples/example.m](../matlab/examples/example.m) after setup:

```matlab
% EXAMPLE Caller-supplied illustrative parameters; no parameter database.
% Copyright (c) 2026 Kevin J. Rice
lambda = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
lg = ricemath.activity.wilson_ln_gamma(lambda, 350, [0.4 0.6]);
fprintf('Wilson ln gamma: %.12g %.12g\n', lg(1), lg(2));
ge = ricemath.activity.margules_gibbs_excess(1.2, 0.8, 0.4);
fprintf('Margules gE/(RT): %.12g\n', ge);
regular = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
ge = ricemath.activity.regular_gibbs_excess(regular, 350, [0.4 0.6]);
fprintf('Regular gE/(RT): %.12g\n', ge);
[p, y] = ricemath.activity.bubble_pressure([2 3], [0.4 0.6], @(x) zeros(size(x)));
fprintf('Bubble pressure: %.12g; vapor: %.12g %.12g\n', p, y(1), y(2));
[value, err] = ricemath.activity.wilson_gibbs_excess(lambda, 0, [0.4 0.6]);
fprintf('Error: %.12g %s (%s); empty result: %.12g\n', ...
        err.status, err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
Wilson ln gamma: 0.0221426408085 0.0130623574013
Margules gE/(RT): 0.2496
Regular gE/(RT): 0.0685155921474
Bubble pressure: 2.6; vapor: 0.307692307692 0.692307692308
Error: 513 invalid_input (t); empty result: 1
```


## Electrolyte functions

`ricemath.activity` also has `dhll_ln_gamma`, `edh_ln_gamma`, `davies_ln_gamma`, `pitzer_ln_gamma` and `pitzer_osmotic_coefficient`. Inputs are real numbers or arrays (a scalar is broadcast); any `single` input gives a `single` result. The result is dimensionless and `ln` is natural. An extra final output returns the error struct instead of throwing. Molality and ionic strength are in mol/kg; `a`, `ba` and `a_phi` are in (kg/mol)^(1/2). The Pitzer `b` is fixed at 1.2. You supply every parameter.

```text
ln_g = ricemath.activity.dhll_ln_gamma(a, z_plus, z_minus, ionic_strength)
ln_g = ricemath.activity.edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength)
ln_g = ricemath.activity.davies_ln_gamma(a, z_plus, z_minus, ionic_strength)
ln_g = ricemath.activity.pitzer_ln_gamma(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)
phi = ricemath.activity.pitzer_osmotic_coefficient(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)
```

## Numbers with an uncertainty

Plain calls do not change: the same arguments give the same result, with the same bits.

A caller who knows the standard deviation of a measured input passes a scalar struct with the fields `value` and `std_dev` for that argument. The other arguments stay plain numbers. This covers the Margules, van Laar and electrolyte functions that docs/uncertainty-scope.md marks as in scope.

```matlab
plain = ricemath.activity.margules_gibbs_excess(1.3, 0.7, 0.35);
r = ricemath.activity.margules_gibbs_excess(struct('value', 1.3, 'std_dev', 0.05), 0.7, ...
                                            struct('value', 0.35, 'std_dev', 0.01));
fprintf('%.6f +/- %.6f\n', r.value, r.std_dev);
```

The result is a scalar struct with `value` (the same bits as the plain result), `std_dev`, `gradient` (the partial derivatives of every real input), `warnings` (a cell array) and `unavailable` (the reason, or an empty text). A pair function returns two such structs. The inputs count as independent. When they are not, use `gradient` with your own correlation matrix.

An input within 2 standard deviations of its limit gives the full result and a call of `warning` with the identifier `ricemath:activity:near_limit`. A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`. An array of structs is not in scope and gives an error. A value of the RiceMath uncertain library is a handle in a plain double: the wrapper cannot recognize it, so do not pass one.

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md).

