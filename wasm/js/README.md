# @ricemath/activity, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

This package calculates activity coefficients of liquid mixtures. Real liquid mixtures do not behave like simple blends. Alcohol and water, for example, pull on each other, and this changes how easily each one turns to vapour. This library gives you numbers that describe this effect. The numbers are called activity coefficients. Chemical engineers use them to design stills, to plan solvent mixes and to check lab results. You give the library a mixture and a temperature, and it tells you how far each liquid is from ideal behaviour. For example, you can ask about a mix of 30 parts ethanol and 70 parts water at 330 K. The library gives you one number for each liquid, and from these you can find the pressure at which the mix starts to boil. The library holds no chemical data. You bring your own parameters.

The package runs in Node and in a browser. It has type declarations for TypeScript. Every number comes from a WebAssembly file (`activity.wasm`) that is part of the package. The JavaScript code around it only moves values in and out.

## Install

```sh
npm install @ricemath/activity
```

- Version 0.1.1 is on npm since 2026-12-10.
- Node 22 or later, or a browser with WebAssembly support. Any operating system works. The result bits are the same on every platform.
- The package is an ES module only. It has no `require` entry.

Import line:

```js
import { load } from '@ricemath/activity';
```

## Quick start

### Node

This program gets a result. `load()` returns the module. The `f64` members compute in double precision.

```js
import { load } from '@ricemath/activity';

const m = await load();
const result = m.f64.margulesLnGamma({ a12: 0.7, a21: 1.3, x1: 0.3 });
console.log(result.ln_gamma.join(' '));
```

```text
0.5194 0.04139999999999999
```

### Error

A call with an input outside its limits throws `ActivityError`. This program uses temperature 0.

```js
import { load, ActivityError } from '@ricemath/activity';

const m = await load();
try {
  m.f64.wilsonLnGamma({ n: 2, a: [0, -0.3, 0.2, 0], b: [], e: [], f: [], t: 0, x: [0.4, 0.6] });
} catch (e) {
  if (!(e instanceof ActivityError)) throw e;
  console.log(e.status, e.code, e.input);
  console.log(e.reason);
}
```

```text
513 invalid_input t
must be finite and greater than 0
```

### Browser

Call `load()` with no argument. It reads the `activity.wasm` file that is next to `activity.js`. A bundler can move the file. Then fetch the bytes yourself and pass them to `load`. You can also pass a `WebAssembly.Module`. `wasmUrl` is the URL that your bundler gives for `activity.wasm`. This block needs a browser, so the tests do not run it.

```js
import { load } from '@ricemath/activity';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.margulesLnGamma({ a12: 0.7, a21: 1.3, x1: 0.3 }).ln_gamma);
```

## Functions

`m.f64` and `m.f32` have the same members. `f32` rounds each input to single precision. Each member takes one object of named arguments and returns a frozen object. In the table, each name links to its section.

| Function | Result field |
|---|---|
| [`margulesLnGamma`](#marguleslngamma) | `ln_gamma` |
| [`margulesGibbsExcess`](#margulesgibbsexcess) | `gibbs_excess` |
| [`vanLaarLnGamma`](#vanlaarlngamma) | `ln_gamma` |
| [`vanLaarGibbsExcess`](#vanlaargibbsexcess) | `gibbs_excess` |
| [`wilsonLnGamma`](#wilsonlngamma) | `ln_gamma` |
| [`wilsonGibbsExcess`](#wilsongibbsexcess) | `gibbs_excess` |
| [`nrtlLnGamma`](#nrtllngamma) | `ln_gamma` |
| [`nrtlGibbsExcess`](#nrtlgibbsexcess) | `gibbs_excess` |
| [`uniquacLnGamma`](#uniquaclngamma) | `ln_gamma` |
| [`uniquacGibbsExcess`](#uniquacgibbsexcess) | `gibbs_excess` |
| [`regularLnGamma`](#regularlngamma) | `ln_gamma` |
| [`regularGibbsExcess`](#regulargibbsexcess) | `gibbs_excess` |
| [`regularFloryHugginsLnGamma`](#regularfloryhugginslngamma) | `ln_gamma` |
| [`regularFloryHugginsGibbsExcess`](#regularfloryhugginsgibbsexcess) | `gibbs_excess` |
| [`unifacLnGamma`](#unifaclngamma) | `ln_gamma` |
| [`unifacGibbsExcess`](#unifacgibbsexcess) | `gibbs_excess` |
| [`unifacDortmundLnGamma`](#unifacdortmundlngamma) | `ln_gamma` |
| [`unifacDortmundGibbsExcess`](#unifacdortmundgibbsexcess) | `gibbs_excess` |
| [`unifacWorkLen`](#unifacworklen) | `work_len` |
| [`margulesLnGammaDx`](#marguleslngammadx) | `derivatives` |
| [`margulesStability`](#margulesstability) | `stability` |
| [`vanLaarLnGammaDx`](#vanlaarlngammadx) | `derivatives` |
| [`vanLaarStability`](#vanlaarstability) | `stability` |
| [`nrtlLnGammaDn`](#nrtllngammadn) | `derivatives` |
| [`regularLnGammaDn`](#regularlngammadn) | `derivatives` |
| [`regularFloryHugginsLnGammaDn`](#regularfloryhugginslngammadn) | `derivatives` |
| [`uniquacLnGammaDn`](#uniquaclngammadn) | `derivatives` |
| [`bubblePressure`](#bubblepressure) | `pressure`, `y` |
| [`dewPressure`](#dewpressure) | `pressure`, `x` |
| [`wilsonLnGammaDt`](#wilsonlngammadt) | `derivatives` |
| [`wilsonExcessEnthalpy`](#wilsonexcessenthalpy) | `excess_enthalpy` |
| [`nrtlLnGammaDt`](#nrtllngammadt) | `derivatives` |
| [`nrtlExcessEnthalpy`](#nrtlexcessenthalpy) | `excess_enthalpy` |
| [`uniquacLnGammaDt`](#uniquaclngammadt) | `derivatives` |
| [`uniquacExcessEnthalpy`](#uniquacexcessenthalpy) | `excess_enthalpy` |
| [`wilsonLnGammaDn`](#wilsonlngammadn) | `derivatives` |
| [`unifacLnGammaDt`](#unifaclngammadt) | `derivatives` |
| [`unifacExcessEnthalpy`](#unifacexcessenthalpy) | `excess_enthalpy` |
| [`unifacLnGammaDn`](#unifaclngammadn) | `derivatives` |
| [`unifacDortmundLnGammaDt`](#unifacdortmundlngammadt) | `derivatives` |
| [`unifacDortmundExcessEnthalpy`](#unifacdortmundexcessenthalpy) | `excess_enthalpy` |
| [`unifacDortmundLnGammaDn`](#unifacdortmundlngammadn) | `derivatives` |

`call(name, args)` calls a function by its name, for example `m.f64.call('margules_ln_gamma', args)`. `m.version`, `m.functionNames` and `m.exports` describe the module. The `callbacks` argument of `load` holds your functions for `bubblePressure` and `dewPressure`.

Each example below runs after this shared block. The block after each example is its printed result.

<!-- shared data of the examples -->
```js
import { load } from '@ricemath/activity';

const m = await load();
const bin = { a12: 0.7, a21: 1.3, x1: 0.3 };
const x = [0.4, 0.6];
const table = { n: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: 350, x };
const nrtl = { ...table, alpha: [0, 0.3, 0.3, 0] };
const uniquac = { ...table, r: [1.5, 2.1], q: [1.4, 1.9] };
const regular = { v: [1e-4, 2e-4], delta: [20000, 15000], t: 300, x };
const unifac = {
  n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2],
  psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: 330, x,
};
const psat = [80000, 40000];
const nrtlDt = { ...nrtl, alpha_dt: [0, 0.001, 0.001, 0] };
```

### `margulesLnGamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `m.f64.margulesLnGamma(args)`. `m.f32.margulesLnGamma(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | number | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | number | mole fraction | Share of component 1. | From 0 to 1. |

- **Result:** An object with `ln_gamma`: an array of `n` numbers, the natural logarithm of the activity coefficient of each component. No unit. 0 means ideal behaviour. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.margulesLnGamma(bin).ln_gamma.join(' '));
```

```text
0.5194 0.04139999999999999
```

- **Method:** It evaluates the closed Margules equations for the two components.

### `margulesGibbsExcess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

- **Call:** `m.f64.margulesGibbsExcess(args)`. `m.f32.margulesGibbsExcess(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | number | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | number | mole fraction | Share of component 1. | From 0 to 1. |

- **Result:** An object with `gibbs_excess`: a number with no unit. It is the excess Gibbs energy divided by `R t`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.margulesGibbsExcess(bin).gibbs_excess);
```

```text
0.18479999999999996
```

- **Method:** It evaluates the closed Margules formula for the mixture.

### `vanLaarLnGamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `m.f64.vanLaarLnGamma(args)`. `m.f32.vanLaarLnGamma(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | number | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | number | mole fraction | Share of component 1. | From 0 to 1. |

- **Result:** An object with `ln_gamma`: an array of `n` numbers, the natural logarithm of the activity coefficient of each component. No unit. 0 means ideal behaviour. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.vanLaarLnGamma(bin).ln_gamma.join(' '));
```

```text
0.462109375 0.045703125000000004
```

- **Method:** It evaluates the closed Van Laar equations for the two components.

### `vanLaarGibbsExcess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

- **Call:** `m.f64.vanLaarGibbsExcess(args)`. `m.f32.vanLaarGibbsExcess(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | number | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | number | mole fraction | Share of component 1. | From 0 to 1. |

- **Result:** An object with `gibbs_excess`: a number with no unit. It is the excess Gibbs energy divided by `R t`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.vanLaarGibbsExcess(bin).gibbs_excess);
```

```text
0.170625
```

- **Method:** It evaluates the closed Van Laar formula for the mixture.

### `wilsonLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

- **Call:** `m.f64.wilsonLnGamma(args)`. `m.f32.wilsonLnGamma(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `ln_gamma`: an array of `n` numbers, the natural logarithm of the activity coefficient of each component. No unit. 0 means ideal behaviour. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.wilsonLnGamma(table).ln_gamma.join(' '));
```

```text
0.4961968036565906 0.20849131255086162
```

- **Method:** It sums the interaction terms of each component and takes the logarithm.

### `wilsonGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

- **Call:** `m.f64.wilsonGibbsExcess(args)`. `m.f32.wilsonGibbsExcess(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `gibbs_excess`: a number with no unit. It is the excess Gibbs energy divided by `R t`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.wilsonGibbsExcess(table).gibbs_excess);
```

```text
0.3235735089931533
```

- **Method:** It sums the logarithms of these terms, weighted by the mole fractions.

### `nrtlLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

- **Call:** `m.f64.nrtlLnGamma(args)`. `m.f32.nrtlLnGamma(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `alpha` | List | none | NRTL non-randomness table, row by row. | Length `n * n`. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `ln_gamma`: an array of `n` numbers, the natural logarithm of the activity coefficient of each component. No unit. 0 means ideal behaviour. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.nrtlLnGamma(nrtl).ln_gamma.join(' '));
```

```text
-0.7189364532268439 -0.2973176992131713
```

- **Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.

### `nrtlGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

- **Call:** `m.f64.nrtlGibbsExcess(args)`. `m.f32.nrtlGibbsExcess(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `alpha` | List | none | NRTL non-randomness table, row by row. | Length `n * n`. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `gibbs_excess`: a number with no unit. It is the excess Gibbs energy divided by `R t`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.nrtlGibbsExcess(nrtl).gibbs_excess);
```

```text
-0.46596520081864046
```

- **Method:** It sums the NRTL logarithms, weighted by the mole fractions.

### `uniquacLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

- **Call:** `m.f64.uniquacLnGamma(args)`. `m.f32.uniquacLnGamma(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `r` | List | none | Volume parameter of each component. | Length `n`. Each above 0. |
| `q` | List | none | Surface parameter of each component. | Length `n`. Each above 0. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `ln_gamma`: an array of `n` numbers, the natural logarithm of the activity coefficient of each component. No unit. 0 means ideal behaviour. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.uniquacLnGamma(uniquac).ln_gamma.join(' '));
```

```text
0.8053435315467214 0.312291666290588
```

- **Method:** It adds a part for the size of the molecules and a part for how the molecules touch.

### `uniquacGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

- **Call:** `m.f64.uniquacGibbsExcess(args)`. `m.f32.uniquacGibbsExcess(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `r` | List | none | Volume parameter of each component. | Length `n`. Each above 0. |
| `q` | List | none | Surface parameter of each component. | Length `n`. Each above 0. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `gibbs_excess`: a number with no unit. It is the excess Gibbs energy divided by `R t`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.uniquacGibbsExcess(uniquac).gibbs_excess);
```

```text
0.5095124123930412
```

- **Method:** It sums these parts, weighted by the mole fractions.

### `regularLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

- **Call:** `m.f64.regularLnGamma(args)`. `m.f32.regularLnGamma(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | List | m^3/mol | Molar volume of each component. | Each above 0. |
| `delta` | List | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each 0 or more. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `ln_gamma`: an array of `n` numbers, the natural logarithm of the activity coefficient of each component. No unit. 0 means ideal behaviour. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.regularLnGamma(regular).ln_gamma.join(' '));
```

```text
0.5637766642627783 0.1252837031695063
```

- **Method:** It uses the energy term alone.

### `regularGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

- **Call:** `m.f64.regularGibbsExcess(args)`. `m.f32.regularGibbsExcess(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | List | m^3/mol | Molar volume of each component. | Each above 0. |
| `delta` | List | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each 0 or more. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `gibbs_excess`: a number with no unit. It is the excess Gibbs energy divided by `R t`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.regularGibbsExcess(regular).gibbs_excess);
```

```text
0.3006808876068151
```

- **Method:** It uses the energy term alone.

### `regularFloryHugginsLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

- **Call:** `m.f64.regularFloryHugginsLnGamma(args)`. `m.f32.regularFloryHugginsLnGamma(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | List | m^3/mol | Molar volume of each component. | Each above 0. |
| `delta` | List | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each 0 or more. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `ln_gamma`: an array of `n` numbers, the natural logarithm of the activity coefficient of each component. No unit. 0 means ideal behaviour. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.regularFloryHugginsLnGamma(regular).ln_gamma.join(' '));
```

```text
0.4687730350170427 0.098427254483716
```

- **Method:** It uses the energy term and the size term.

### `regularFloryHugginsGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

- **Call:** `m.f64.regularFloryHugginsGibbsExcess(args)`. `m.f32.regularFloryHugginsGibbsExcess(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | List | m^3/mol | Molar volume of each component. | Each above 0. |
| `delta` | List | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each 0 or more. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `gibbs_excess`: a number with no unit. It is the excess Gibbs energy divided by `R t`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.regularFloryHugginsGibbsExcess(regular).gibbs_excess);
```

```text
0.2465655666970467
```

- **Method:** It uses the energy term and the size term.

### `unifacLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `m.f64.unifacLnGamma(args)`. `m.f32.unifacLnGamma(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `ln_gamma`: an array of `n` numbers, the natural logarithm of the activity coefficient of each component. No unit. 0 means ideal behaviour. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacLnGamma(unifac).ln_gamma.join(' '));
```

```text
1.0806364581610342 0.4451408922826217
```

- **Method:** It adds a part for the size and surface of the molecules and a part for the groups.

### `unifacGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

- **Call:** `m.f64.unifacGibbsExcess(args)`. `m.f32.unifacGibbsExcess(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `gibbs_excess`: a number with no unit. It is the excess Gibbs energy divided by `R t`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacGibbsExcess(unifac).gibbs_excess);
```

```text
0.6993391186339867
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

### `unifacDortmundLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `m.f64.unifacDortmundLnGamma(args)`. `m.f32.unifacDortmundLnGamma(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `ln_gamma`: an array of `n` numbers, the natural logarithm of the activity coefficient of each component. No unit. 0 means ideal behaviour. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacDortmundLnGamma(unifac).ln_gamma.join(' '));
```

```text
1.086386126374789 0.4471691643628908
```

- **Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.

### `unifacDortmundGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

- **Call:** `m.f64.unifacDortmundGibbsExcess(args)`. `m.f32.unifacDortmundGibbsExcess(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `gibbs_excess`: a number with no unit. It is the excess Gibbs energy divided by `R t`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacDortmundGibbsExcess(unifac).gibbs_excess);
```

```text
0.70285594916765
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

### `unifacWorkLen`

- **In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

- **Call:** `m.f64.unifacWorkLen(args)`. `m.f32.unifacWorkLen(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `g` | number | count | Number of subgroups. | A whole number, 1 or more. |

- **Result:** An object with `work_len`: the number of spare memory entries that a UNIFAC call needs, `3 * g + n`. It is a `number`, or a `bigint` above 2^53.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacWorkLen({ n: 2, g: 3 }).work_len);
```

```text
11
```

- **Method:** It computes `3 * g + n`.

### `margulesLnGammaDx`

- **In plain words:** Tells you how the activity numbers of a two-component mixture change when the share of the first component changes, with the Margules model. You need it for a phase check.

- **Call:** `m.f64.margulesLnGammaDx(args)`. `m.f32.margulesLnGammaDx(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | number | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | number | mole fraction | Share of component 1. | From 0 to 1. |

- **Result:** An object with `derivatives`: an array of 2 numbers, the derivative of `ln gamma` of each component with respect to `x1`. No unit. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.margulesLnGammaDx(bin).derivatives.join(' '));
```

```text
-0.896 0.384
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole fraction of the first component.

### `margulesStability`

- **In plain words:** Tells you if a two-component mixture is stable, with the Margules model. A value above 0 means one liquid phase is stable. A value of 0 or less means the mixture can split into two liquids.

- **Call:** `m.f64.margulesStability(args)`. `m.f32.margulesStability(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | number | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | number | mole fraction | Share of component 1. | From 0 to 1. |

- **Result:** An object with `stability`: a number with no unit. Above 0 means the mixture is stable. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.margulesStability(bin).stability);
```

```text
0.7312000000000001
```

- **Method:** It returns 1 + x1 * d ln gamma_1 / d x1, with the derivative of the model equation.

### `vanLaarLnGammaDx`

- **In plain words:** Tells you how the activity numbers of a two-component mixture change when the share of the first component changes, with the Van Laar model. You need it for a phase check.

- **Call:** `m.f64.vanLaarLnGammaDx(args)`. `m.f32.vanLaarLnGammaDx(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | number | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | number | mole fraction | Share of component 1. | From 0 to 1. |

- **Result:** An object with `derivatives`: an array of 2 numbers, the derivative of `ln gamma` of each component with respect to `x1`. No unit. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.vanLaarLnGammaDx(bin).derivatives.join(' '));
```

```text
-0.8251953124999999 0.3536551339285714
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole fraction of the first component.

### `vanLaarStability`

- **In plain words:** Tells you if a two-component mixture is stable, with the Van Laar model. A value above 0 means one liquid phase is stable. A value of 0 or less means the mixture can split into two liquids.

- **Call:** `m.f64.vanLaarStability(args)`. `m.f32.vanLaarStability(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | number | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | number | mole fraction | Share of component 1. | From 0 to 1. |

- **Result:** An object with `stability`: a number with no unit. Above 0 means the mixture is stable. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.vanLaarStability(bin).stability);
```

```text
0.75244140625
```

- **Method:** It returns 1 + x1 * d ln gamma_1 / d x1, with the derivative of the model equation.

### `nrtlLnGammaDn`

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the NRTL model. You need it to build stability and phase-split checks.

- **Call:** `m.f64.nrtlLnGammaDn(args)`. `m.f32.nrtlLnGammaDn(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `alpha` | List | none | NRTL non-randomness table, row by row. | Length `n * n`. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`. No unit. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.nrtlLnGammaDn(nrtl).derivatives.join(' '));
```

```text
1.3547192509554555 -0.9031461673036371 -0.9031461673036371 0.6020974448690913
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole amounts, and scales the result by the sum of the amounts.

### `regularLnGammaDn`

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the regular solution model. You need it to build stability and phase-split checks.

- **Call:** `m.f64.regularLnGammaDn(args)`. `m.f32.regularLnGammaDn(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | List | m^3/mol | Molar volume of each component. | Each above 0. |
| `delta` | List | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each 0 or more. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`. No unit. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.regularLnGammaDn(regular).derivatives.join(' '));
```

```text
-0.7047208303284729 0.46981388688564857 0.46981388688564857 -0.3132092579237657
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole amounts, and scales the result by the sum of the amounts.

### `regularFloryHugginsLnGammaDn`

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the Flory-Huggins form of the regular solution model. You need it to build stability and phase-split checks.

- **Call:** `m.f64.regularFloryHugginsLnGammaDn(args)`. `m.f32.regularFloryHugginsLnGammaDn(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | List | m^3/mol | Molar volume of each component. | Each above 0. |
| `delta` | List | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each 0 or more. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`. No unit. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.regularFloryHugginsLnGammaDn(regular).derivatives.join(' '));
```

```text
-0.5640958303284729 0.37606388688564857 0.37606388688564857 -0.2507092579237657
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole amounts, and scales the result by the sum of the amounts.

### `uniquacLnGammaDn`

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the UNIQUAC model. You need it to build stability and phase-split checks.

- **Call:** `m.f64.uniquacLnGammaDn(args)`. `m.f32.uniquacLnGammaDn(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `r` | List | none | Volume parameter of each component. | Length `n`. Each above 0. |
| `q` | List | none | Surface parameter of each component. | Length `n`. Each above 0. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`. No unit. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.uniquacLnGammaDn(uniquac).derivatives.join(' '));
```

```text
-1.408640458707206 0.9390936391381361 0.9390936391381364 -0.6260624260920924
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole amounts, and scales the result by the sum of the amounts.

### `bubblePressure`

- **In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

- **Call:** `m.f64.bubblePressure(args)`. `m.f32.bubblePressure(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | List | pressure (one unit) | Saturation pressure of each pure component. | At least one entry. Each finite and above 0. |
| `x` | List | mole amounts | Amount of each component in the liquid. | Same length as `psat`. Each finite and 0 or more. Sum above 0. |
| `slot` | number | index | Place of your function in the `callbacks` list of `load`. | A whole number below the length of `callbacks`. |

- **Result:** An object with `pressure`, the bubble pressure in the unit of `psat`, and `y`, an array with the vapour fraction of each component. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite, or your function returned NaN. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
const mv = await load(undefined, [(c) => [0.5 * c[1] ** 2, 0.5 * c[0] ** 2]]);
const r = mv.f64.bubblePressure({ psat, x, slot: 0 });
console.log(r.pressure, r.y.join(' '));
```

```text
64309.845244096934 0.5957245811194752 0.4042754188805247
```

- **Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

### `dewPressure`

- **In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

- **Call:** `m.f64.dewPressure(args)`. `m.f32.dewPressure(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | List | pressure (one unit) | Saturation pressure of each pure component. | At least one entry. Each finite and above 0. |
| `y` | List | mole amounts | Amount of each component in the vapour. | Same length as `psat`. Each finite and 0 or more. Sum above 0. |
| `slot` | number | index | Place of your function in the `callbacks` list of `load`. | A whole number below the length of `callbacks`. |

- **Result:** An object with `pressure`, the dew pressure in the unit of `psat`, and `x`, an array with the liquid fraction of each component. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite, or your function returned NaN. Check for extreme values in the inputs.

- `NOT_CONVERGED` (status 3): the search did not settle within 200 steps. Try other `psat` values or a smoother `ln_gamma` function.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
const mv = await load(undefined, [(c) => [0.5 * c[1] ** 2, 0.5 * c[0] ** 2]]);
const r = mv.f64.dewPressure({ psat, y: x, slot: 0 });
console.log(r.pressure, r.x.join(' '));
```

```text
54544.163438828145 0.197665991275631 0.8023340087243691
```

- **Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

### `dhllLnGamma`

- **In plain words:** Estimates how far a dilute salt solution is from ideal. Use it only at very low concentration.

- **Call:** `m.f64.dhllLnGamma(args)` or `m.f32.dhllLnGamma(args)`.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | (kg/mol)^(1/2) | Debye-Hueckel slope. | Finite and above 0. |
| `z_plus` | number | none | Charge of the cation. | Whole number, 1 or more. |
| `z_minus` | number | none | Size of the charge of the anion. | Whole number, 1 or more. |
| `ionic_strength` | number | mol/kg | Ionic strength. | Finite and 0 or more. |

- **Result:** `ln_gamma`, the natural logarithm of the mean ionic activity coefficient.

- **Errors:** `INVALID_INPUT` if an input is outside its limits; `NO_VALUE` if the result is not finite.

- **Example:**

```js
console.log(m.f64.dhllLnGamma({ a: 1.1743, z_plus: 1, z_minus: 1, ionic_strength: 0.001 }).ln_gamma.toFixed(9));
```

```text
-0.037134627
```

- **Method:** Debye-Hueckel limiting law.

### `edhLnGamma`

- **In plain words:** Like `dhllLnGamma`, with a correction for the size of the ions.

- **Call:** `m.f64.edhLnGamma(args)` or `m.f32.edhLnGamma(args)`.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | (kg/mol)^(1/2) | Debye-Hueckel slope. | Finite and above 0. |
| `ba` | number | (kg/mol)^(1/2) | Ion size term. | Finite and 0 or more. |
| `z_plus` | number | none | Charge of the cation. | Whole number, 1 or more. |
| `z_minus` | number | none | Size of the charge of the anion. | Whole number, 1 or more. |
| `ionic_strength` | number | mol/kg | Ionic strength. | Finite and 0 or more. |

- **Result:** `ln_gamma`, the natural logarithm of the mean ionic activity coefficient.

- **Errors:** `INVALID_INPUT` if an input is outside its limits; `NO_VALUE` if the result is not finite.

- **Example:**

```js
console.log(m.f64.edhLnGamma({ a: 1.1743, ba: 1.5, z_plus: 1, z_minus: 1, ionic_strength: 0.001 }).ln_gamma.toFixed(9));
```

```text
-0.035452946
```

- **Method:** Extended Debye-Hueckel equation.

### `daviesLnGamma`

- **In plain words:** An estimate for moderately dilute salt solutions that needs no ion size.

- **Call:** `m.f64.daviesLnGamma(args)` or `m.f32.daviesLnGamma(args)`.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | (kg/mol)^(1/2) | Debye-Hueckel slope. | Finite and above 0. |
| `z_plus` | number | none | Charge of the cation. | Whole number, 1 or more. |
| `z_minus` | number | none | Size of the charge of the anion. | Whole number, 1 or more. |
| `ionic_strength` | number | mol/kg | Ionic strength. | Finite and 0 or more. |

- **Result:** `ln_gamma`, the natural logarithm of the mean ionic activity coefficient.

- **Errors:** `INVALID_INPUT` if an input is outside its limits; `NO_VALUE` if the result is not finite.

- **Example:**

```js
console.log(m.f64.daviesLnGamma({ a: 1.1743, z_plus: 1, z_minus: 1, ionic_strength: 0.001 }).ln_gamma.toFixed(9));
```

```text
-0.035644033
```

- **Method:** Davies equation.

### `pitzerLnGamma`

- **In plain words:** Gives the mean activity coefficient of one salt in water, also at higher concentration. You supply the salt parameters.

- **Call:** `m.f64.pitzerLnGamma(args)` or `m.f32.pitzerLnGamma(args)`.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a_phi` | number | (kg/mol)^(1/2) | Debye-Hueckel slope of the osmotic coefficient. | Finite and above 0. |
| `beta0` | number | kg/mol | Salt parameter. | Finite. |
| `beta1` | number | kg/mol | Salt parameter. | Finite. |
| `c_phi` | number | (kg/mol)^2 | Salt parameter. | Finite. |
| `alpha` | number | (kg/mol)^(1/2) | Salt parameter. | Finite and above 0. |
| `z_m` | number | none | Charge of the cation. | Whole number, 1 or more. |
| `z_x` | number | none | Size of the charge of the anion. | Whole number, 1 or more. |
| `nu_m` | number | none | Cations in one formula unit. | Whole number, 1 or more. |
| `nu_x` | number | none | Anions in one formula unit. | Whole number, 1 or more; the salt is neutral. |
| `molality` | number | mol/kg | Molality of the salt. | Finite and 0 or more. |

- **Result:** `ln_gamma`, the natural logarithm of the mean ionic activity coefficient.

- **Errors:** `INVALID_INPUT` if an input is outside its limits; `NO_VALUE` if the result is not finite.

- **Example:**

```js
const salt = { a_phi: 0.3915, beta0: 0.08, beta1: 0.27, c_phi: 0.001, alpha: 2, z_m: 1, z_x: 1, nu_m: 1, nu_x: 1 };
console.log(m.f64.pitzerLnGamma({ ...salt, molality: 1 }).ln_gamma.toFixed(9));
```

```text
-0.414193236
```

- **Method:** Pitzer equations for a single salt, with b fixed at 1.2.

### `pitzerOsmoticCoefficient`

- **In plain words:** Gives the osmotic coefficient of one salt in water. You supply the salt parameters.

- **Call:** `m.f64.pitzerOsmoticCoefficient(args)` or `m.f32.pitzerOsmoticCoefficient(args)`.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a_phi`, `beta0`, `beta1`, `c_phi`, `alpha` | number | as for `pitzerLnGamma` | Salt parameters. | As for `pitzerLnGamma`. |
| `z_m`, `z_x`, `nu_m`, `nu_x` | number | none | Charges and ion counts. | Whole numbers, 1 or more; the salt is neutral. |
| `molality` | number | mol/kg | Molality of the salt. | Finite and 0 or more. |

- **Result:** `osmotic_coefficient`, a number without unit.

- **Errors:** `INVALID_INPUT` if an input is outside its limits; `NO_VALUE` if the result is not finite.

- **Example:**

```js
const salt = { a_phi: 0.3915, beta0: 0.08, beta1: 0.27, c_phi: 0.001, alpha: 2, z_m: 1, z_x: 1, nu_m: 1, nu_x: 1 };
console.log(m.f64.pitzerOsmoticCoefficient({ ...salt, molality: 1 }).osmotic_coefficient.toFixed(9));
```

```text
0.939585981
```

- **Method:** Pitzer equations for a single salt, with b fixed at 1.2.

### `wilsonLnGammaDt`

- **In plain words:** Tells you how fast the activity logarithm of each component changes when the liquid gets one kelvin warmer, with the Wilson model. You need it for heat effects or to move to another temperature.

- **Call:** `m.f64.wilsonLnGammaDt(args)`. `m.f32.wilsonLnGammaDt(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n` numbers in 1/K, the derivative of `ln gamma` of each component with respect to temperature at fixed mole amounts. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.wilsonLnGammaDt(table).derivatives.join(' '));
```

```text
-0.0010293154412693566 -0.00033183886236726537
```

- **Method:** It differentiates the Wilson equation with respect to temperature.

### `wilsonExcessEnthalpy`

- **In plain words:** Tells you the heat that mixing takes up or gives out, with the Wilson model, in J/mol. You need it for energy balances of a mixer or a still.

- **Call:** `m.f64.wilsonExcessEnthalpy(args)`. `m.f32.wilsonExcessEnthalpy(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `excess_enthalpy`: one number in J/mol, the molar excess enthalpy. The value does not depend on the scale of `x`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.wilsonExcessEnthalpy(table).excess_enthalpy);
```

```text
622.1430766830064
```

- **Method:** It differentiates the Wilson equation with respect to temperature and uses the Gibbs-Helmholtz equation to get the enthalpy.

### `nrtlLnGammaDt`

- **In plain words:** Tells you how fast the activity logarithm of each component changes when the liquid gets one kelvin warmer, with the NRTL model. You need it for heat effects or to move to another temperature.

- **Call:** `m.f64.nrtlLnGammaDt(args)`. `m.f32.nrtlLnGammaDt(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `alpha` | List | none | NRTL non-randomness table, row by row. | Length `n * n`. |
| `alpha_dt` | List | 1/K | Temperature derivative of `alpha` at `t`, row by row. | Length `n * n`. Finite. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n` numbers in 1/K, the derivative of `ln gamma` of each component with respect to temperature at fixed mole amounts. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.nrtlLnGammaDt(nrtlDt).derivatives.join(' '));
```

```text
0.0019908692691002713 0.0006969977385585422
```

- **Method:** It differentiates the NRTL equation with respect to temperature.

### `nrtlExcessEnthalpy`

- **In plain words:** Tells you the heat that mixing takes up or gives out, with the NRTL model, in J/mol. You need it for energy balances of a mixer or a still.

- **Call:** `m.f64.nrtlExcessEnthalpy(args)`. `m.f32.nrtlExcessEnthalpy(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `alpha` | List | none | NRTL non-randomness table, row by row. | Length `n * n`. |
| `alpha_dt` | List | 1/K | Temperature derivative of `alpha` at `t`, row by row. | Length `n * n`. Finite. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `excess_enthalpy`: one number in J/mol, the molar excess enthalpy. The value does not depend on the scale of `x`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.nrtlExcessEnthalpy(nrtlDt).excess_enthalpy);
```

```text
-1237.0417783630514
```

- **Method:** It differentiates the NRTL equation with respect to temperature and uses the Gibbs-Helmholtz equation to get the enthalpy.

### `uniquacLnGammaDt`

- **In plain words:** Tells you how fast the activity logarithm of each component changes when the liquid gets one kelvin warmer, with the UNIQUAC model. You need it for heat effects or to move to another temperature.

- **Call:** `m.f64.uniquacLnGammaDt(args)`. `m.f32.uniquacLnGammaDt(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `r` | List | none | Volume number of each component. | Length `n`. Finite and above 0. |
| `q` | List | none | Surface number of each component. | Length `n`. Finite and above 0. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n` numbers in 1/K, the derivative of `ln gamma` of each component with respect to temperature at fixed mole amounts. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.uniquacLnGammaDt(uniquac).derivatives.join(' '));
```

```text
-0.0014207599735391245 -0.0008689482288346794
```

- **Method:** It differentiates the UNIQUAC equation with respect to temperature.

### `uniquacExcessEnthalpy`

- **In plain words:** Tells you the heat that mixing takes up or gives out, with the UNIQUAC model, in J/mol. You need it for energy balances of a mixer or a still.

- **Call:** `m.f64.uniquacExcessEnthalpy(args)`. `m.f32.uniquacExcessEnthalpy(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `r` | List | none | Volume number of each component. | Length `n`. Finite and above 0. |
| `q` | List | none | Surface number of each component. | Length `n`. Finite and above 0. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `excess_enthalpy`: one number in J/mol, the molar excess enthalpy. The value does not depend on the scale of `x`. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.uniquacExcessEnthalpy(uniquac).excess_enthalpy);
```

```text
1109.8554898617083
```

- **Method:** It differentiates the UNIQUAC equation with respect to temperature and uses the Gibbs-Helmholtz equation to get the enthalpy.

### `wilsonLnGammaDn`

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the Wilson model. You need it to build stability and phase-split checks.

- **Call:** `m.f64.wilsonLnGammaDn(args)`. `m.f32.wilsonLnGammaDn(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the interaction table, row by row. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the interaction table. | Length 0 or `n * n`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`. No unit. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.wilsonLnGammaDn(table).derivatives.join(' '));
```

```text
-0.9137099445905469 0.6091399630603644 0.6091399630603644 -0.40609330870690963
```

- **Method:** It differentiates the Wilson equation for ln gamma with respect to the mole amounts, and scales the result by the sum of the amounts.

### `unifacLnGammaDt`

- **In plain words:** Tells you how fast the activity number of each component changes when the temperature goes up, with the original UNIFAC model. The amounts stay the same. You need it for heat balances and for the change of phase equilibria with temperature.

- **Call:** `m.f64.unifacLnGammaDt(args)`. `m.f32.unifacLnGammaDt(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n` numbers, the derivative of `ln gamma` of each component with respect to temperature. The unit is 1/K. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacLnGammaDt(unifac).derivatives.join(' '));
```

```text
-0.0019167498724225835 -0.0012664588690748364
```

- **Method:** It differentiates the group contribution equations with respect to temperature at fixed amounts.

### `unifacExcessEnthalpy`

- **In plain words:** Tells you the heat that mixing gives off or takes in, per mole of mixture, with the original UNIFAC model. You need it for energy balances.

- **Call:** `m.f64.unifacExcessEnthalpy(args)`. `m.f32.unifacExcessEnthalpy(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `excess_enthalpy`: one number, the molar excess enthalpy in J/mol. For `f32` the number is a single precision value widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacExcessEnthalpy(unifac).excess_enthalpy);
```

```text
1382.229913840303
```

- **Method:** It uses the temperature derivative of ln gamma and the Gibbs-Helmholtz equation.

### `unifacLnGammaDn`

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the original UNIFAC model. You need it to build stability and phase-split checks.

- **Call:** `m.f64.unifacLnGammaDn(args)`. `m.f32.unifacLnGammaDn(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`, scaled by the sum of the amounts. No unit. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacLnGammaDn(unifac).derivatives.join(' '));
```

```text
-1.9522581876310667 1.3015054584207113 1.3015054584207117 -0.8676703056138076
```

- **Method:** It differentiates the group contribution equations with respect to the mole amounts, and scales the result by the sum of the amounts.

### `unifacDortmundLnGammaDt`

- **In plain words:** Tells you how fast the activity number of each component changes when the temperature goes up, with the Dortmund UNIFAC model. The amounts stay the same. You need it for heat balances and for the change of phase equilibria with temperature.

- **Call:** `m.f64.unifacDortmundLnGammaDt(args)`. `m.f32.unifacDortmundLnGammaDt(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n` numbers, the derivative of `ln gamma` of each component with respect to temperature. The unit is 1/K. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacDortmundLnGammaDt(unifac).derivatives.join(' '));
```

```text
-0.0019167498724225835 -0.0012664588690748364
```

- **Method:** It differentiates the group contribution equations with respect to temperature at fixed amounts.

### `unifacDortmundExcessEnthalpy`

- **In plain words:** Tells you the heat that mixing gives off or takes in, per mole of mixture, with the Dortmund UNIFAC model. You need it for energy balances.

- **Call:** `m.f64.unifacDortmundExcessEnthalpy(args)`. `m.f32.unifacDortmundExcessEnthalpy(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `excess_enthalpy`: one number, the molar excess enthalpy in J/mol. For `f32` the number is a single precision value widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacDortmundExcessEnthalpy(unifac).excess_enthalpy);
```

```text
1382.229913840303
```

- **Method:** It uses the temperature derivative of ln gamma and the Gibbs-Helmholtz equation.

### `unifacDortmundLnGammaDn`

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the Dortmund UNIFAC model. You need it to build stability and phase-split checks.

- **Call:** `m.f64.unifacDortmundLnGammaDn(args)`. `m.f32.unifacDortmundLnGammaDn(args)` takes the same arguments and rounds each input to single precision.

- **Inputs:** `args` is one object with these members.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | Number of components. | A whole number, 1 or more. |
| `m` | number | count | Number of main groups. | A whole number, 1 or more. |
| `r` | List | none | Volume parameter of each subgroup. | Length `g`. Each above 0. |
| `q` | List | none | Surface parameter of each subgroup. | Length `g`. Each above 0. |
| `main` | List | index | Main group of each subgroup, counted from 0. | Length `g`. Each below `m`. |
| `nu` | List | count | How many times each subgroup occurs in each component, component by component. | Length `n * g`. Whole numbers, 0 or more. Each component has a sum above 0. |
| `psiN` | number | count | Size of the group interaction table. It equals `m`. | A whole number, 1 or more. |
| `a` | List | none | Constant term of the group interaction table, row by row. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `b` | List | K | Term in `1/t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `e` | List | none | Term in `ln(t)` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `f` | List | 1/K | Term in `t` of the group interaction table. | Length 0 or `psiN * psiN`. Finite. Zero diagonal. |
| `t` | number | K | Temperature. | Finite and above 0. |
| `x` | List | mole amounts | Amount of each component. The function turns them into fractions. | Length `n`. Each finite and 0 or more. Sum above 0. |

- **Result:** An object with `derivatives`: an array of `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`, scaled by the sum of the amounts. No unit. For `f32` the numbers are single precision values widened to double.

- **Errors:** the call throws `ActivityError` in these cases.

- `INVALID_INPUT` (status 1): an input is outside its limits. `input` names the input and `reason` tells why. Correct that input.

- `NO_VALUE` (status 2): the result is not finite. Check for extreme values in the inputs.

- `BAD_CALL` (status 100): an argument is missing, is not a number or a list, or a list has more than 16777216 slots.

- **Example:**

```js
console.log(m.f64.unifacDortmundLnGammaDn(unifac).derivatives.join(' '));
```

```text
-1.9622054549704622 1.3081369699803085 1.308136969980309 -0.8720913133202057
```

- **Method:** It differentiates the group contribution equations with respect to the mole amounts, and scales the result by the sum of the amounts.

## Errors

A failed call throws `ActivityError`. It extends `Error`. It has `status` (a number), `code` (the name), `input` (the name of the input that failed) and `reason` (a sentence).

| Status | Code | Meaning |
|---|---|---|
| 0 | `OK` | Success. No error is thrown. |
| 1 | `INVALID_INPUT` | An input is outside its limits. |
| 2 | `NO_VALUE` | The result is not finite. |
| 3 | `NOT_CONVERGED` | An iteration did not settle. |
| 4 | `NULL_POINTER` | A required pointer is null. The wrapper does not give this. |
| 5 | `PANIC` | A panic in the library, reported as a code. |
| 6 | `UNKNOWN_ERROR` | An error kind that this version does not know. |
| 100 | `BAD_CALL` | The call itself is wrong: an unknown function name, a bad argument or a list that is too long. |

An unknown function name throws status 100 and makes no module call. A panic in the module that is not an error code is a `WebAssembly.RuntimeError`, not an `ActivityError`. The `STATUS` export holds the numbers.

## Number types

Plain calls accept JavaScript `number` values and return double precision results.
The `F32` ending rounds each real input with `Math.fround` and returns single precision results.
The existing `m.f32` namespace has the same rounding rules. Counts and charges stay integers.

The `Ratio` ending accepts `bigint` integers or `{ num, den }` pairs with `bigint` parts.
You can mix the two forms in one call. Each part must fit a signed 64-bit integer, and the denominator
must be nonzero. Charges and counts remain ordinary integer numbers.
An exact result is a reduced `{ num, den }` pair; other results are numbers (or lists of numbers).
Rounded forms reject an integer that double precision cannot represent exactly, including `2^53 + 1`.
Exact forms can accept it. `I64` is the same operation with only `bigint` real inputs.
These endings are available on both namespaces; `Ratio` and `I64` use double precision for rounded results.

```js
import { load } from '@ricemath/activity';
const m = await load();
console.log(m.f64.margulesGibbsExcess({ a12: 1, a21: 1, x1: 0.5 }).gibbs_excess);
console.log(m.f64.margulesGibbsExcessF32({ a12: 1, a21: 1, x1: 0.5 }).gibbs_excess);
const exact = m.f64.margulesGibbsExcessRatio({ a12: 1n, a21: 1n, x1: { num: 1n, den: 2n } });
console.log(String(exact.gibbs_excess.num), String(exact.gibbs_excess.den));
const integer = m.f64.margulesGibbsExcessI64({ a12: 1n, a21: 1n, x1: 0n });
console.log(String(integer.gibbs_excess.num), String(integer.gibbs_excess.den));
```

```text
0.25
0.25
1 4
0 1
```

<!-- wasm-number-omissions:begin -->
Additional forms that the current binding cannot carry:

| Function | Forms | Reason |
| --- | --- | --- |
| `margules_gibbs_excess_batch` | F32, Ratio, I64 | No plain JavaScript binding. |
| `margules_ln_gamma_batch` | F32, Ratio, I64 | No plain JavaScript binding. |
| `nrtl_gibbs_excess` | Ratio, I64 | Array, structure or callback conversion requires additional library storage; the current C ratio ABI has no such form. |
| `regular_flory_huggins_gibbs_excess` | Ratio, I64 | Array, structure or callback conversion requires additional library storage; the current C ratio ABI has no such form. |
| `regular_gibbs_excess` | Ratio, I64 | Array, structure or callback conversion requires additional library storage; the current C ratio ABI has no such form. |
| `uniquac_gibbs_excess` | Ratio, I64 | Array, structure or callback conversion requires additional library storage; the current C ratio ABI has no such form. |
| `van_laar_gibbs_excess_batch` | F32, Ratio, I64 | No plain JavaScript binding. |
| `van_laar_ln_gamma_batch` | F32, Ratio, I64 | No plain JavaScript binding. |
| `wilson_gibbs_excess` | Ratio, I64 | Array, structure or callback conversion requires additional library storage; the current C ratio ABI has no such form. |
<!-- wasm-number-omissions:end -->

## Accuracy

The module uses a math library (`libm`) for every logarithm and power, so the same inputs give the same bits on every platform. The tests compare the number of the library with the Rust library for the same inputs, over all the test cases. The bits are equal, so the difference is 0.

The Rust results were compared with a 60-digit reference. The unit of the error is machine epsilon times a scale of about the size of the result. The largest error is 168.1 of these units for double precision and 182.4 for single precision. These are measured errors for the test cases. They are not bounds for all inputs.

## Release notes

- **0.1.1** (npm, 2026-12-10): the first npm release of `@ricemath/activity`. It has 29 functions in double and single precision, TypeScript declarations, and the error class `ActivityError`.
- The Rust library `ricemath-activity` has releases 0.1.0 (2026-12-07) and 0.1.1 (2026-12-08) on crates.io.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-activity/blob/main/CHANGELOG.d/_frame.md).

## Numbers with an uncertainty

Plain calls do not change. To give a measured number, pass `{ value, stdDev }` in place of a number, for the same names and in the same order. The value of the result has the same bits as the plain result. `stdDev` is in the unit of the input; for a temperature it is a difference. A `stdDev` of 0 is an exact input.

```js
const plain = activity.f64.margulesGibbsExcess({ a12: 1.3, a21: 0.7, x1: 0.35 });
const measured = activity.f64.margulesGibbsExcess({
  a12: { value: 1.3, stdDev: 0.01 },
  a21: { value: 0.7, stdDev: 0.01 },
  x1: { value: 0.35, stdDev: 0.01 },
});
// measured.gibbs_excess is { value, stdDev, gradient }; measured.warnings and measured.unavailable are also set.
```

The inputs count as independent. When they are not, use `gradient` (the partial derivatives, in the order of the inputs) with your own correlation matrix: the variance is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`.

When the nominal value plus or minus 2 standard deviations leaves the range of an input, the result is complete, `warnings` names the input and `console.warn` is called. An output with no single correct slope is `null`, and `unavailable` maps its name to the reason. A `stdDev` that is negative, infinite or NaN gives an error that names `std_dev`. An `Uncertain` object of the uncertain library gives an error, because its correlations would be lost.

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-activity/issues).

## Technical notes

This part is for maintainers. The wire format of the module, its exports and its build checks are in [docs/wasm.md](https://github.com/ricemath/ricemath-activity/blob/main/docs/wasm.md). The wrapper `activity.js` flattens the named arguments to a list of numbers, calls `call` or `call_f32` of the module, and reads the result slots. The gate runs the examples of this page on the built module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


