# Excel Office.js add-in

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
| `ACTIVITY.UNIQUAC_LN_GAMMA(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `uniquac_ln_gamma` |
| `ACTIVITY.UNIQUAC_LN_GAMMA_DN(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `uniquac_ln_gamma_dn` |
| `ACTIVITY.UNIQUAC_GIBBS_EXCESS(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `uniquac_gibbs_excess` |
| `ACTIVITY.WILSON_LN_GAMMA(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `wilson_ln_gamma` |
| `ACTIVITY.WILSON_GIBBS_EXCESS(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `wilson_gibbs_excess` |

For van Laar, both parameters must be zero or nonzero with the same sign, for
all four van Laar functions. NRTL alpha is an n*n row-major dimensionless range,
including the diagonal. UNIQUAC r and q each have n positive dimensionless entries.
Regular solution v and delta each have n entries: positive m³/mol and nonnegative
Pa½ respectively. Binary x1 is a mole fraction in [0,1]. These numerical checks do
not establish that caller parameters suit a physical mixture or temperature.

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
the engine and the Office error factory, then associates all 27 function IDs.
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
