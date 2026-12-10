# @ricemath/activity

This package calculates liquid activity coefficients and excess Gibbs energy. The models are Wilson, NRTL, UNIQUAC, UNIFAC, regular solution, Margules and van Laar. The JavaScript wrapper computes nothing. Every number comes from the packaged .wasm file.

## Install

```sh
npm install @ricemath/activity
```

Use Node 22 or later. The package is an ES module only. It has no `require` entry.

## Example (Node)

```js
import { load } from '@ricemath/activity';

const m = await load();
const mar = { a12: 0.7, a21: 1.3, x1: 0.3 };
console.log(m.f64.margulesLnGamma(mar).ln_gamma.join(' '));
// 0.5194 0.04139999999999999
console.log(m.f64.margulesStability(mar).stability);
// 0.7312000000000001
console.log(m.f64.unifacWorkLen({ n: 2, g: 3 }).work_len);
// 11
```

## Example (browser)

Call `load()` with no argument. It reads the activity.wasm file that is next to activity.js.

A bundler can move the .wasm file. Then fetch the bytes yourself and pass them to `load`. You can also pass a `WebAssembly.Module`.

```js
import { load } from '@ricemath/activity';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
```

`wasmUrl` is the URL that your bundler gives for activity.wasm.

## Functions

`m.f64` and `m.f32` have the same members. `f32` rounds each input to single precision. Each member takes one object of named arguments and returns a frozen object.

| Member | Result |
|---|---|
| `margulesLnGamma`, `vanLaarLnGamma`, `wilsonLnGamma`, `nrtlLnGamma`, `uniquacLnGamma`, `regularLnGamma`, `regularFloryHugginsLnGamma`, `unifacLnGamma`, `unifacDortmundLnGamma` | `ln_gamma`: the logarithms of the activity coefficients |
| `margulesGibbsExcess`, `vanLaarGibbsExcess`, `wilsonGibbsExcess`, `nrtlGibbsExcess`, `uniquacGibbsExcess`, `regularGibbsExcess`, `regularFloryHugginsGibbsExcess`, `unifacGibbsExcess`, `unifacDortmundGibbsExcess` | `gibbs_excess`: the excess Gibbs energy |
| `margulesLnGammaDx`, `vanLaarLnGammaDx`, `nrtlLnGammaDn`, `uniquacLnGammaDn`, `regularLnGammaDn`, `regularFloryHugginsLnGammaDn` | `derivatives` of ln gamma |
| `margulesStability`, `vanLaarStability` | `stability` |
| `unifacWorkLen` | `work_len`: the work length of a UNIFAC call |
| `bubblePressure`, `dewPressure` | `pressure` with `y` or `x` |
| `call(name, args)` | A call by function name |

`m.version`, `m.functionNames` and `m.exports` describe the module. The `callbacks` argument of `load` holds host functions for the vapour-liquid calls.

## Errors

A failed call throws `ActivityError`. It extends `Error`. It has `status`, `code`, `input` and `reason`.

| Status | Code |
|---|---|
| 0 | `OK` |
| 1 | `INVALID_INPUT` |
| 2 | `NO_VALUE` |
| 3 | `NOT_CONVERGED` |
| 4 | `NULL_POINTER` |
| 5 | `PANIC` |
| 6 | `UNKNOWN_ERROR` |
| 100 | `BAD_CALL` |

An unknown function name throws status 100 and makes no module call. A panic in the module is a `WebAssembly.RuntimeError`, not an `ActivityError`.

## Numbers and accuracy

Arguments are JavaScript numbers. A list is a number array or a `Float64Array`. A `work_len` result is a `bigint` above 2^53. A list has at most 16777216 slots.

The module uses `libm` for all transcendental math. The same inputs give the same bits on every platform. Use one instance for each thread. Two calls on one instance must not overlap.

## Documentation

https://github.com/ricemath/ricemath-activity/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. The package has the files LICENSE-MIT, LICENSE-APACHE and NOTICE.
