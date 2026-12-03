# C library

`ricemath-activity-capi` is a thin C layer with no formula of its own. Its 28 model
functions, in f64 and f32, return the bits of the corresponding Rust result; it also
exports `unifac_work_len`. The library is not published. Caller inputs provide the
model and group parameters; no published parameter database is included.

## Build and link

Build the static and shared host libraries from the repository root:

```sh
cargo build --release -p ricemath-activity-capi
```

The generated header is `capi/include/ricemath_activity.h`. To regenerate it, run
`python3 -I tools/gen_capi.py`. On Linux, link a C99 program statically with:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_activity_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_activity_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller, install the `thumbv7em-none-eabihf` Rust target first, then:

```sh
cargo rustc --release -p ricemath-activity-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

Link `target/thumbv7em-none-eabihf/release/libricemath_activity_capi.a` with the firmware's
target linker and startup code, without `-ldl -lpthread -lm`. A firmware links only one
Rust static library. The freestanding panic handler spins forever. Panics are caught
and returned as codes only with `std`; invalid pointers are caller errors and cannot
be made safe by panic handling. `unsafe` is used only at the C boundary.

## Names, parameters and units

The name rule is `rm_activity_<function>` for double inputs and outputs, with `_f32`
for float inputs and outputs. Model scratch `work` uses `double` in both forms; dew scratch uses the result type. Integer
lengths and counts use `size_t`. Every fallible function has a final optional
`rm_activity_error_detail *detail` parameter. The three helpers for kinds and version
have no detail parameter.

There are six parameter structs, each also available with the `_f32` suffix:

| Struct (prefix `rm_activity_`) | Fields and meaning |
|---|---|
| `interaction` | `n`; `a`, `b`, `e`, `f` pointers, each with its `_len`; row-major square tables |
| `nrtl` | `tau` interaction and `alpha`, `alpha_len` (row-major `n * n`, dimensionless) |
| `uniquac` | `tau` interaction and `r`, `r_len`, `q`, `q_len` (component volume and area parameters) |
| `regular` | `v`, `v_len`, `delta`, `delta_len` (component molar volumes and solubility parameters) |
| `groups` | `n` components, `m` main groups; `r`, `q`, `main`, `nu` pointers with their `_len` fields |
| `unifac` | `groups` and `psi` (interaction over the `m` main groups) |

Interaction tables have either zero or `n * n` finite entries and zero diagonals.
Their temperature form is `E = ((a + b/t) + e ln(t)) + f t`: `a` and `e` are
dimensionless, `b` is in K, and `f` is in 1/K. Wilson uses `ln Lambda = E`, NRTL
uses `tau = E`, UNIQUAC uses `ln tau = E`, and UNIFAC uses `ln psi = E`.
UNIQUAC `r` and `q` are dimensionless positive arrays of length `n`.
For groups, `g = r_len` is the subgroup count: `r` and `q` are positive dimensionless
arrays of length `g`, `main` has `g` zero-based main-group indices below `m`, and
`nu` has `n * g` nonnegative whole counts in component-major order. Each component
has a positive sum of counts. `n`, `m` and `g` are positive.

Temperature `t` is positive and in K. Composition `x` holds `n` finite, nonnegative
mole amounts with a finite positive sum; the library normalizes them internally.
Binary `x1` is a mole fraction in [0, 1], and `a12`, `a21` are dimensionless.
Volumes `v` are positive, in m^3/mol; `delta` is nonnegative, in Pa^(1/2).
`ln gamma` and the returned excess Gibbs energy `gE/(R t)` are dimensionless.
Multiply the latter by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol.

The following table names the 26 functions before the `rm_activity_` prefix.
The 25 model functions each have an `_f32` form; `unifac_work_len` is shared.
Parameter order below omits only the final `detail`. A pointer's `_len` counts
entries, not bytes. `out` for `ln_gamma` holds one result per component (two for binary
models); scalar `out` holds one value. Array `out_len` must equal `n`, or `n * n`
for the row-major composition derivative matrix `ln_gamma_dn`.

| Function | C parameters before `detail` | Output / units |
|---|---|---|
| `margules_ln_gamma` | `a12, a21, x1, out` | 2 ln gamma, dimensionless |
| `margules_gibbs_excess` | `a12, a21, x1, out` | gE/(R t), dimensionless |
| `van_laar_ln_gamma` | `a12, a21, x1, out` | 2 ln gamma, dimensionless |
| `van_laar_gibbs_excess` | `a12, a21, x1, out` | gE/(R t), dimensionless |
| `wilson_ln_gamma` | `lambda, t, x, x_len, work, work_len, out, out_len` | n ln gamma, dimensionless |
| `wilson_gibbs_excess` | `lambda, t, x, x_len, out` | gE/(R t), dimensionless |
| `nrtl_ln_gamma` | `model, t, x, x_len, work, work_len, out, out_len` | n ln gamma, dimensionless |
| `nrtl_gibbs_excess` | `model, t, x, x_len, out` | gE/(R t), dimensionless |
| `uniquac_ln_gamma` | `model, t, x, x_len, work, work_len, out, out_len` | n ln gamma, dimensionless |
| `uniquac_gibbs_excess` | `model, t, x, x_len, out` | gE/(R t), dimensionless |
| `regular_ln_gamma` | `model, t, x, x_len, out, out_len` | n ln gamma, dimensionless |
| `regular_gibbs_excess` | `model, t, x, x_len, out` | gE/(R t), dimensionless |
| `regular_flory_huggins_ln_gamma` | `model, t, x, x_len, out, out_len` | n ln gamma, dimensionless |
| `regular_flory_huggins_gibbs_excess` | `model, t, x, x_len, out` | gE/(R t), dimensionless |
| `unifac_ln_gamma` | `model, t, x, x_len, work, work_len, out, out_len` | n ln gamma, dimensionless |
| `unifac_gibbs_excess` | `model, t, x, x_len, work, work_len, out` | gE/(R t), dimensionless |
| `unifac_dortmund_ln_gamma` | `model, t, x, x_len, work, work_len, out, out_len` | n ln gamma, dimensionless |
| `unifac_dortmund_gibbs_excess` | `model, t, x, x_len, work, work_len, out` | gE/(R t), dimensionless |
| `unifac_work_len` | `n, g, out` | scratch count in a `size_t`, 3 * g + n |
| `margules_ln_gamma_dx` | `a12, a21, x1, out` | 2 derivatives with respect to x1 |
| `margules_stability` | `a12, a21, x1, out` | stability D, dimensionless |
| `van_laar_ln_gamma_dx` | `a12, a21, x1, out` | 2 derivatives with respect to x1 |
| `van_laar_stability` | `a12, a21, x1, out` | stability D, dimensionless |
| `nrtl_ln_gamma_dn` | `model, t, x, x_len, work, work_len, out, out_len` | n * n derivatives with respect to mole amounts |
| `regular_ln_gamma_dn` | `model, t, x, x_len, out, out_len` | n * n derivatives with respect to mole amounts |
| `regular_flory_huggins_ln_gamma_dn` | `model, t, x, x_len, out, out_len` | n * n derivatives with respect to mole amounts |

For Wilson, NRTL and UNIQUAC `ln_gamma`, the minimum scratch length is respectively
`RM_ACTIVITY_WILSON_WORK * n` (n), `RM_ACTIVITY_NRTL_WORK * n` (2n), and
`RM_ACTIVITY_UNIQUAC_WORK * n` (n). Both UNIFAC models need
`rm_activity_unifac_work_len(n, g, &length, detail)` entries for either result.
NRTL `ln_gamma_dn` also needs `2 * n` scratch entries. Its output, and the regular
solution derivative outputs, store `d ln gamma_i / d N_j` at index `i * n + j`,
using the caller's mole amounts. Binary `ln_gamma_dx` differentiates with respect to
the mole fraction `x1`; stability returns `1 + x1 * d ln gamma_1 / d x1`.
The other functions have no scratch parameter. `bubble_pressure` and `dew_pressure`
have no C function because their argument is a Rust closure. `Interaction` and
`Groups` methods have no C function; callers supply the values in the structs.

## Pointer, output and thread rules

Top-level array, model and output pointers must be nonnull, even at length zero.
In a struct, null with length zero means absent or empty; null with positive length
returns `null_pointer` at the position of the enclosing struct parameter. An empty
field can still fail a model's length rule. Null `detail` is allowed and never
causes a null-pointer error.

Pointers must be aligned and valid for the stated lengths. Each slice must fit in
one allocation and its size in bytes must fit `isize::MAX`. Mutable storage must
be exclusive and disjoint from inputs and model structs. Output arrays must not
overlap other arrays; scratch and detail storage must not overlap another parameter.
Scalar outputs are written once, only on success. Output arrays are unspecified
after an error. On success the output is written before the detail struct.

The library has no state. Concurrent calls are safe with separate output arrays,
scratch buffers and detail structs, and inputs that remain valid during each call.
There is no `last_error` function and no stored error: async code and virtual threads
can change the OS thread between two calls. Error details belong to the caller;
use one struct for each call in progress.

## Error codes and details

Success is 0. An error is `kind + 256 * (position + 1)`, where `position` is the
0-based place in the C parameter list, counting lengths and outputs. Return the
kind alone when no parameter applies. The first null pointer in parameter order
wins, before core validation.

| Kind | Constant (prefix `RM_ACTIVITY_`) | Name / meaning |
|---|---|---|
| 0 | `OK` | `ok`, success |
| 1 | `INVALID_INPUT` | `invalid_input`, invalid core input |
| 2 | `NO_VALUE` | `no_value`, no finite result |
| 3 | `NOT_CONVERGED` | `not_converged`, iteration limit |
| 4 | `NULL_POINTER` | `null_pointer`, required pointer is null |
| 5 | `PANIC` | `panic`, Rust panic caught with std |
| 6 | `UNKNOWN_ERROR` | `unknown_error`, unrecognized core error variant |

Core error names map to C parameters as follows. `lambda` and `model` have position
0. Each other core error name is the name of a C parameter.

| Model | Core names | C parameter |
|---|---|---|
| Wilson | `n, a, b, e, f` | `lambda` |
| NRTL | `n, a, b, e, f, alpha` | `model` |
| UNIQUAC | `n, a, b, e, f, r, q` | `model` |
| Regular solution | `v, delta` | `model` |
| Both UNIFAC models | `n, m, r, q, main, nu, psi, a, b, e, f` | `model` |

For example, `rm_activity_wilson_ln_gamma` with `t = 0` returns 513:
`1 + 256 * (1 + 1)`. Kind 1 is invalid input and position 1 is `t`.
`rm_activity_error_kind(code)` extracts the low-byte kind. Pass that kind to
`rm_activity_error_kind_name(kind)` for its static nul-terminated UTF-8 name
(`unknown` for an unrecognized kind). `rm_activity_version()` returns the static
nul-terminated library version. Do not free these returned strings.

`rm_activity_error_detail` has this fixed layout: size 208 bytes, with the same
offsets on every target. It is shared by the f64 and f32 functions.

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the return code. The `set` mask tells which numeric fields are valid:
`RM_ACTIVITY_DETAIL_EXPECTED` = 1, `RM_ACTIVITY_DETAIL_FOUND` = 2,
`RM_ACTIVITY_DETAIL_INDEX` = 4, `RM_ACTIVITY_DETAIL_EXPECTED_VALUE` = 8, and
`RM_ACTIVITY_DETAIL_FOUND_VALUE` = 16. A number without its bit is 0; do not infer
that a zero value is present. `NotConverged` puts its `steps` in `found` and sets
`RM_ACTIVITY_DETAIL_FOUND`.

`field` retains the core name while the code identifies the C parameter: an invalid
`a` field of `lambda` has `field` equal to `a`, with position 0 in the code.
`reason` carries the core reason; a null pointer has the fixed reason
`the pointer is null`. Text fields are nul-terminated UTF-8, truncated at a character
boundary if needed. The library writes the entire struct once without reading its
previous contents. After success the struct is all zero, including text fields.

## Example

The C99 program is [capi/examples/example.c](../capi/examples/example.c). It passes
`NULL` for details on successful calls and prints the core field from a local detail
struct for the failing call. The gate links it statically and dynamically and compares
both outputs with the exact block below, copied from a run.

<!-- expected output of capi/examples/example.c -->
```text
wilson ln_gamma: 0.496196803656591 0.208491312550862
wilson gibbs_excess: 0.323573508993153
margules ln_gamma: 0.4704 0.1224
regular ln_gamma: 0.563776664262778 0.125283703169506
wilson gibbs_excess_f32: 0.323573
error: 513 kind=1 invalid_input position=1 field=t
```

## Composition derivatives and stability

Appended in both precisions: `margules_ln_gamma_dx`, `van_laar_ln_gamma_dx`
(two outputs), `margules_stability`, `van_laar_stability` (one output), with
`a12, a21, x1, out, detail`. `nrtl_ln_gamma_dn` takes the same arguments as
`nrtl_ln_gamma`; `regular_ln_gamma_dn` and `regular_flory_huggins_ln_gamma_dn`
take those of `regular_ln_gamma`. Their `out_len` is `n*n`, a row-major matrix of
`sum(x) * d(ln gamma_i)/dN_j`. NRTL scratch remains at least `2*n` doubles.

## Pressure callbacks and UNIQUAC derivatives

`rm_activity_uniquac_ln_gamma_dn` (and `_f32`) takes the same arguments as
`rm_activity_uniquac_ln_gamma`, with `n * n` output entries in row-major order.

`rm_activity_bubble_pressure(psat, psat_len, x, x_len, ln_gamma, y, y_len, out, detail)`
writes vapor fractions to `y` and pressure to `out`.
`rm_activity_dew_pressure(psat, psat_len, y, y_len, ln_gamma, work, work_len, x, x_len, out, detail)`
writes liquid fractions to `x` and pressure to `out`. Dew scratch holds at least `psat_len`
values, using `double` or `float` to match the export. Pressures share the unit of `psat`.

The synchronous `rm_activity_callback` (or `_f32`) receives a composition pointer,
its `size_t` length, and a writable activity logarithm pointer of the same length.
It writes all logarithms and returns zero on success or NaN on failure (`no_value`).
It must not retain pointers or unwind across C. Null callbacks return `null_pointer`.
Outputs and scratch must be exclusive and disjoint; no callback state is stored.
