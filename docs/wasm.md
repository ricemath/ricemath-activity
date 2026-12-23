# WebAssembly module and JavaScript wrapper
## Status
| Part | Status |
|---|---|
| 1: numbered module calls | done; native tests cover functions 0 to 28 in both types; the fixture replay covers 29 to 33 in f64 |
| 2: JavaScript wrapper | done |
| 3: gate, types and fixture replay | done |
| 4: wrapper documentation and example | done |
## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-activity-wasm`.
The target must already be installed. The intended import list is exactly one function:
`env.rm_activity_host_call(slot: u32, x: f64) -> f64`. This checkout's native validation
cannot measure the wasm import list or binary size because the target is unavailable.
The module uses the core API directly and C library error encoding and detail functions.

All export names below start with `rm_activity_wasm_`; addresses and counts are u32.
| Export | Arguments → result |
|---|---|
| `args` | count → writable f64 argument address (0 if count exceeds 16777216) |
| `call`, `call_f32` | function number → i32 status |
| `result_ptr`, `result_len` | none → f64 result address, number of slots |
| `error_ptr` | none → detail record address |
| `function_count` | none → 34 |
| `function_name` | function number → static nul-terminated name address, or 0 |
| `status_name` | status → static nul-terminated kind name address |
| `version` | none → static nul-terminated version address |

Call `args`, refresh the memory view, write its slots, call `call` or `call_f32`,
then refresh views and read the status, result and detail. Argument storage lasts until
`args`; result storage lasts until `args` or a call. Details last until either operation.
Memory growth can invalidate JavaScript views. Copy results before another call.
Strings are static UTF-8 without the export prefix. `call_f32` rounds each floating input
and each callback result to f32; result slots widen the core f32 outputs exactly to f64.
Lengths, dimensions, indices and callback slots retain their integer values.
Lists above 16777216 slots, unknown functions and malformed counts return 100 (`bad_call`)
and empty results. Core errors use the C codes; 0 means success and clears every detail field.
For existing C functions, parameter positions match the C ABI. Derivatives use their model's
C activity-call positions. VLE uses psat, composition, callback, work, output positions.
The detail record is the C library's 208-byte little-endian record: code i32 at 0, set u32
at 4, expected/found/index u64 at 8/16/24, expected_value/found_value f64 at 32/40,
field char[32] at 48, reason char[128] at 80. See [C error details](c-api.md#error-codes-and-details).

In the table, `[v]` means a length slot followed by that many values; a final `x` or `y`
is the rest of the list, with exactly n values (VLE prefixes both slices). `I` is `n,[a],[b],[e],[f]` in interaction
field order. `G` is `n,m,[r],[q],[main],[nu]` in group field order, then a separate `I`
for psi. All matrices are row-major. Scratch and output space are allocated internally.
Scalar results occupy one slot; activity vectors have n slots and derivative matrices n*n.
Integers through 2^53 use numeric slots; larger integers use `f64::from_bits(integer)`.
A wrapper must decode the latter through an integer view as BigInt. This applies to the
work-length result; wasm32 size_t itself is limited to 32 bits. Structural counts are capped
at 16777216. On native builds, VLE calls need the unit-test host or return NoValue.

| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | margules_ln_gamma | a12,a21,x1 | ln_gamma[2] |
| 1 | margules_gibbs_excess | a12,a21,x1 | gibbs_excess |
| 2 | van_laar_ln_gamma | a12,a21,x1 | ln_gamma[2] |
| 3 | van_laar_gibbs_excess | a12,a21,x1 | gibbs_excess |
| 4 | wilson_ln_gamma | I,t,x | ln_gamma[n] |
| 5 | wilson_gibbs_excess | I,t,x | gibbs_excess |
| 6 | nrtl_ln_gamma | I,[alpha],t,x | ln_gamma[n] |
| 7 | nrtl_gibbs_excess | I,[alpha],t,x | gibbs_excess |
| 8 | uniquac_ln_gamma | [r],[q],I,t,x | ln_gamma[n] |
| 9 | uniquac_gibbs_excess | [r],[q],I,t,x | gibbs_excess |
| 10 | regular_ln_gamma | [v],[delta],t,x | ln_gamma[n] |
| 11 | regular_gibbs_excess | [v],[delta],t,x | gibbs_excess |
| 12 | regular_flory_huggins_ln_gamma | [v],[delta],t,x | ln_gamma[n] |
| 13 | regular_flory_huggins_gibbs_excess | [v],[delta],t,x | gibbs_excess |
| 14 | unifac_ln_gamma | G,I,t,x | ln_gamma[n] |
| 15 | unifac_gibbs_excess | G,I,t,x | gibbs_excess |
| 16 | unifac_dortmund_ln_gamma | G,I,t,x | ln_gamma[n] |
| 17 | unifac_dortmund_gibbs_excess | G,I,t,x | gibbs_excess |
| 18 | unifac_work_len | n,g | work_len (integer) |
| 19 | margules_ln_gamma_dx | a12,a21,x1 | derivatives[2] |
| 20 | margules_stability | a12,a21,x1 | stability |
| 21 | van_laar_ln_gamma_dx | a12,a21,x1 | derivatives[2] |
| 22 | van_laar_stability | a12,a21,x1 | stability |
| 23 | nrtl_ln_gamma_dn | I,[alpha],t,x | derivatives[n*n] |
| 24 | regular_ln_gamma_dn | [v],[delta],t,x | derivatives[n*n] |
| 25 | regular_flory_huggins_ln_gamma_dn | [v],[delta],t,x | derivatives[n*n] |
| 26 | uniquac_ln_gamma_dn | [r],[q],I,t,x | derivatives[n*n] |
| 27 | bubble_pressure | [psat],[x],slot | pressure,y[n] |
| 28 | dew_pressure | [psat],[y],slot | pressure,x[n] |
| 29 | dhll_ln_gamma | a,z_plus,z_minus,ionic_strength | ln_gamma |
| 30 | edh_ln_gamma | a,ba,z_plus,z_minus,ionic_strength | ln_gamma |
| 31 | davies_ln_gamma | a,z_plus,z_minus,ionic_strength | ln_gamma |
| 32 | pitzer_ln_gamma | a_phi,beta0,beta1,c_phi,alpha,z_m,z_x,nu_m,nu_x,molality | ln_gamma |
| 33 | pitzer_osmotic_coefficient | as 32 | osmotic_coefficient |

Numbers 0–18 follow the current C export declarations, including work_len; the remaining
requested functions are present in core but have no current C export, so are appended in
task order. None of the 29 requested core functions is omitted.
For a VLE callback, x in the host import is the numeric byte address of an f64 frame
`n, composition[n], ln_gamma[n]`. The host reads the full composition and writes all
ln_gamma entries in place, then returns 0; any other return gives core NoValue. The slot
selects the host callback. The host must refresh its memory view, must not retain the frame,
and must not reenter the module. The frame exists only for the synchronous callback.

## JavaScript wrapper

`wasm/js/activity.js` is an ES module for Node 22 and browsers (types: `activity.d.ts`).
It has no import, no `require` and no network access, and computes nothing.

| Export | Meaning |
|---|---|
| `STATUS` | Frozen C error kinds (`OK` 0 … `UNKNOWN_ERROR` 6) and `BAD_CALL: 100` |
| `ActivityError` | `extends Error`; `status` (C code), `code` (kind name), `input` (detail field), `reason` |
| `load(source?, callbacks?)` | `source` is an `ArrayBuffer`, typed array or `WebAssembly.Module`, or none for the packaged `activity.wasm`; resolves to exactly `version`, `exports`, `functionNames`, `f64`, `f32` |

A function number is the index of its name in `functionNames`. `callbacks[slot]` is a
host function for VLE: it takes the composition array and returns the ln_gamma values.
`f64` and `f32` have `call(name, args)` and one camelCase member per function, made
from one table. `args` is an object keyed by the argument names, or a raw list of slots.
In the argument names, a list is sent with its length slot and `x` is the rest of the
list. An unknown name throws status 100 and makes no module call. Every result is a
frozen object; its fields are `ln_gamma`, `gibbs_excess`, `derivatives`, `stability`,
`work_len` (a `bigint` above 2^53), or `pressure` with `y` or `x`.

| Member | Function | Argument names |
|---|---|---|
| `margulesLnGamma`, `margulesGibbsExcess`, `margulesLnGammaDx`, `margulesStability`, and the `vanLaar` ones | the same name in snake case | `a12, a21, x1` |
| `wilsonLnGamma`, `wilsonGibbsExcess` | `wilson_*` | `n, a, b, e, f, t, x` |
| `nrtlLnGamma`, `nrtlGibbsExcess`, `nrtlLnGammaDn` | `nrtl_*` | `n, a, b, e, f, alpha, t, x` |
| `uniquacLnGamma`, `uniquacGibbsExcess`, `uniquacLnGammaDn` | `uniquac_*` | `r, q, n, a, b, e, f, t, x` |
| `regular*`, `regularFloryHuggins*` (also `Dn`) | `regular_*` | `v, delta, t, x` |
| `unifac*`, `unifacDortmund*` | `unifac_*` | `n, m, r, q, main, nu, psiN, a, b, e, f, t, x` |
| `unifacWorkLen` | `unifac_work_len` | `n, g` |
| `bubblePressure`, `dewPressure` | `bubble_pressure`, `dew_pressure` | `psat, x` (or `y`), `slot` |

```js
import { readFile } from 'node:fs/promises';
import { load, ActivityError } from './wasm/js/activity.js';

const m = await load(await readFile('ricemath_activity_wasm.wasm'));
console.log(m.f64.margulesLnGamma({ a12: 0.7, a21: 1.3, x1: 0.3 }).ln_gamma);
try {
  m.f64.margulesGibbsExcess({ a12: 0.7, a21: 1.3, x1: -1 });
} catch (e) {
  if (e instanceof ActivityError) console.log(e.status, e.code, e.input);
}
```

## Numbers with an uncertainty

Plain calls do not change. The module has a second set of exports `rm_activity_wasm_u_args`, `_u_call(function, single)`, `_u_result_ptr`, `_u_result_len`, `_u_text_ptr`, `_u_text_len` and `_u_status_name` for the 13 functions that docs/uncertainty-scope.md marks as in scope (function numbers 0 to 3, 19 to 22 and 29 to 33). The arguments are the plain arguments, but each real input is a pair (value, std_dev); charges and counts stay single numbers. Each output is `kind` (0 valid, 1 near_limit, 2 unavailable), `value`, `std_dev` and the full gradient. The text buffer has one NUL-ended text per output (the input of a warning, or the reason of an unavailable output); after an error it has the message. Status codes 101 (bad std_dev), 102 (bad correlation) and 103 (unavailable) are new. The inputs count as independent.

In JavaScript, pass `{ value, stdDev }` in place of a number: the plain call comes first and does not change.

```js
const plain = activity.f64.margulesGibbsExcess({ a12: 1.3, a21: 0.7, x1: 0.35 });
const measured = activity.f64.margulesGibbsExcess({
  a12: { value: 1.3, stdDev: 0.01 }, a21: { value: 0.7, stdDev: 0.01 }, x1: { value: 0.35, stdDev: 0.01 },
});
```

`wasm/tests/uncertain.mjs` compares value, std_dev and gradient with `tests/data/uncertain_reference.tsv`, also for a `stdDev` of 0.

## Install from npm

```sh
npm install @ricemath/activity
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/activity.
The package holds the compiled module, so it needs no build.

## Build

Installing the compile target is an owner step: `rustup target add wasm32-unknown-unknown`.
Then build the module from the repository root:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-activity-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_activity_wasm.wasm`.

## Use from Node

Node 22 or later. Read the `.wasm` file, pass the bytes to `load`, and call the members of
`f64` or `f32` as in the sample above. The gate step "WebAssembly: example of docs/wasm.md"
runs `node wasm/js/example.mjs target/wasm/activity.wasm` and compares the output with the
block in [Example](#example).

## Rules

- Use one instance per thread. An instance has one argument area and one result area, so
  two calls must not overlap.
- The module has exactly one import, `env.rm_activity_host_call`. `load` supplies it from
  `callbacks`.
- `f32` rounds each floating input and each callback result to f32 before the core call.
- A list has at most 16777216 slots. A longer list gives status 100 (`bad_call`).
- A panic in the module is a `WebAssembly.RuntimeError`, not an `ActivityError`.
- `wasm/js/` is the npm package `@ricemath/activity`. `wasm/build-npm.sh` builds the module and
  copies it as `wasm/js/activity.wasm`, with the licence files; `.github/workflows/npm.yml`
  publishes it on a tag `npm-v<version>` through npm trusted publishing.

## Example

`wasm/js/example.mjs` prints one line for several members and one line for an error.
Every number comes from the module.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2 functions 41
margules ln_gamma f64 0.5194 0.04139999999999999
margules ln_gamma f32 0.5194000005722046 0.0414000041782856
van Laar G^E 0.170625
margules stability 0.7312000000000001
regular ln_gamma 2.4024933116948275 3.440607705637037
unifac work_len 11
error 769 invalid_input x1 must be between 0 and 1 inclusive
```
