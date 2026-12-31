# ricemath-activity C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

`ricemath-activity` calculates activity coefficients of liquid mixtures. Real liquid mixtures do not behave like simple blends. Alcohol and water, for example, pull on each other, and this changes how easily each one turns to vapour. This library gives you numbers that describe this effect. The numbers are called activity coefficients. Chemical engineers use them to design stills, to plan solvent mixes and to check lab results. You give the library a mixture and a temperature, and it tells you how far each liquid is from ideal behaviour. For example, you can ask about a mix of 30 parts ethanol and 70 parts water at 330 K. The library gives you one number for each liquid, and from these you can find the pressure at which the mix starts to boil. The library holds no chemical data. You bring your own parameters.

The C library `ricemath-activity-capi` has no formula of its own. Each function returns the bits of the Rust result. Your program supplies all model and group parameters. The library holds no parameter database. The library keeps no state and allocates no memory.

## Install

The library is in this repository. It is in no package registry. Build it from a checkout with a Rust toolchain (Rust 1.85 or later) and a C compiler:

```sh
cargo build --release -p ricemath-activity-capi
```

- This builds a static library, `target/release/libricemath_activity_capi.a`, and a shared library. The header is `capi/include/ricemath_activity.h`.
- A program finds the shared library by its name in the file: `libricemath_activity_capi.so` on Linux and `@rpath/libricemath_activity_capi.dylib` on macOS. Link with `-L` and an rpath to the folder that holds it, or install it in a standard folder (for example `/usr/local/lib`), so that the build folder is not needed at run time.
- Platforms: Linux with a C99 compiler. A microcontroller build also exists (see Technical notes).
- The header also works in C++ (C++11 or later). Include it as it is.

Include line:

```c
#include "ricemath_activity.h"
```

Link a C99 program statically on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_activity_capi.a -ldl -lpthread -lm -o prog
```

Or link the shared library and set its search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_activity_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Quick start

This program gets a result. It checks the status code and prints `ln gamma` of both components.

```c
#include "ricemath_activity.h"
#include <stdio.h>

int main(void)
{
    double out[2] = {0};
    if (rm_activity_margules_ln_gamma(0.7, 1.3, 0.3, out, NULL) != RM_ACTIVITY_OK) {
        return 1;
    }
    printf("%.15g %.15g\n", out[0], out[1]);
    return 0;
}
```

```text
0.5194 0.0414
```

This program shows an error. The temperature is 0, so the call fails. It prints the code, the kind, the position and the detail.

```c
#include "ricemath_activity.h"
#include <stdio.h>

int main(void)
{
    const double a[] = {0, -0.3, 0.2, 0};
    const double x[] = {0.4, 0.6};
    const rm_activity_interaction lambda = {2, a, 4, NULL, 0, NULL, 0, NULL, 0};
    double work[2] = {0};
    double out[2] = {0};
    rm_activity_error_detail detail;
    int32_t code = rm_activity_wilson_ln_gamma(&lambda, 0, x, 2, work, 2, out, 2, &detail);
    printf("code %d, kind %d (%s), position %d\n", (int)code, (int)rm_activity_error_kind(code),
           rm_activity_error_kind_name(rm_activity_error_kind(code)), (int)(code / 256 - 1));
    printf("field %s: %s\n", detail.field, detail.reason);
    return 0;
}
```

```text
code 513, kind 1 (invalid_input), position 1
field t: must be finite and greater than 0
```

A longer program is [capi/examples/example.c](https://github.com/ricemath/ricemath-activity/blob/main/capi/examples/example.c). The block below is its exact output.

<!-- expected output of capi/examples/example.c -->
```text
wilson ln_gamma: 0.496196803656591 0.208491312550862
wilson gibbs_excess: 0.323573508993153
margules ln_gamma: 0.4704 0.1224
regular ln_gamma: 0.563776664262778 0.125283703169506
wilson gibbs_excess_f32: 0.323573
error: 513 kind=1 invalid_input position=1 field=t
```

## Functions

The name rule is `rm_activity_<function>` for `double`, and `rm_activity_<function>_f32` for `float`. The section of each function covers both. Each section uses the name before the prefix. Every fallible function ends with an optional `rm_activity_error_detail *detail` argument. Each name in the table links to its section.

| Function | Result |
|---|---|
| [`margules_ln_gamma`](#margules_ln_gamma) | `out`: `ln gamma` of each component |
| [`margules_gibbs_excess`](#margules_gibbs_excess) | `out`: excess Gibbs energy over `R t` |
| [`van_laar_ln_gamma`](#van_laar_ln_gamma) | `out`: `ln gamma` of each component |
| [`van_laar_gibbs_excess`](#van_laar_gibbs_excess) | `out`: excess Gibbs energy over `R t` |
| [`wilson_ln_gamma`](#wilson_ln_gamma) | `out`: `ln gamma` of each component |
| [`wilson_gibbs_excess`](#wilson_gibbs_excess) | `out`: excess Gibbs energy over `R t` |
| [`nrtl_ln_gamma`](#nrtl_ln_gamma) | `out`: `ln gamma` of each component |
| [`nrtl_gibbs_excess`](#nrtl_gibbs_excess) | `out`: excess Gibbs energy over `R t` |
| [`uniquac_ln_gamma`](#uniquac_ln_gamma) | `out`: `ln gamma` of each component |
| [`uniquac_gibbs_excess`](#uniquac_gibbs_excess) | `out`: excess Gibbs energy over `R t` |
| [`regular_ln_gamma`](#regular_ln_gamma) | `out`: `ln gamma` of each component |
| [`regular_gibbs_excess`](#regular_gibbs_excess) | `out`: excess Gibbs energy over `R t` |
| [`regular_flory_huggins_ln_gamma`](#regular_flory_huggins_ln_gamma) | `out`: `ln gamma` of each component |
| [`regular_flory_huggins_gibbs_excess`](#regular_flory_huggins_gibbs_excess) | `out`: excess Gibbs energy over `R t` |
| [`unifac_ln_gamma`](#unifac_ln_gamma) | `out`: `ln gamma` of each component |
| [`unifac_gibbs_excess`](#unifac_gibbs_excess) | `out`: excess Gibbs energy over `R t` |
| [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma) | `out`: `ln gamma` of each component |
| [`unifac_dortmund_gibbs_excess`](#unifac_dortmund_gibbs_excess) | `out`: excess Gibbs energy over `R t` |
| [`unifac_work_len`](#unifac_work_len) | `out`: scratch entries |
| [`margules_ln_gamma_dx`](#margules_ln_gamma_dx) | `out`: 2 derivatives |
| [`margules_stability`](#margules_stability) | `out`: stability |
| [`van_laar_ln_gamma_dx`](#van_laar_ln_gamma_dx) | `out`: 2 derivatives |
| [`van_laar_stability`](#van_laar_stability) | `out`: stability |
| [`nrtl_ln_gamma_dn`](#nrtl_ln_gamma_dn) | `out`: `n * n` derivatives |
| [`regular_ln_gamma_dn`](#regular_ln_gamma_dn) | `out`: `n * n` derivatives |
| [`regular_flory_huggins_ln_gamma_dn`](#regular_flory_huggins_ln_gamma_dn) | `out`: `n * n` derivatives |
| [`uniquac_ln_gamma_dn`](#uniquac_ln_gamma_dn) | `out`: `n * n` derivatives |
| [`dhll_ln_gamma`](#dhll_ln_gamma) | `out`: ln gamma |
| [`edh_ln_gamma`](#edh_ln_gamma) | `out`: ln gamma |
| [`davies_ln_gamma`](#davies_ln_gamma) | `out`: ln gamma |
| [`pitzer_ln_gamma`](#pitzer_ln_gamma) | `out`: ln gamma |
| [`pitzer_osmotic_coefficient`](#pitzer_osmotic_coefficient) | `out`: osmotic coefficient |
| [`bubble_pressure`](#bubble_pressure) | `out`: pressure, `y`: vapour fractions |
| [`dew_pressure`](#dew_pressure) | `out`: pressure, `x`: liquid fractions |

### Parameter structs

| Struct (prefix `rm_activity_`) | Fields and meaning |
|---|---|
| `interaction` | `n`; `a`, `b`, `e`, `f` pointers, each with its `_len`; row-major square tables |
| `nrtl` | `tau` interaction and `alpha`, `alpha_len` (row-major `n * n`, dimensionless) |
| `uniquac` | `tau` interaction and `r`, `r_len`, `q`, `q_len` (component volume and area parameters) |
| `regular` | `v`, `v_len`, `delta`, `delta_len` (component molar volumes and solubility parameters) |
| `groups` | `n` components, `m` main groups; `r`, `q`, `main`, `nu` pointers with their `_len` fields |
| `unifac` | `groups` and `psi` (interaction over the `m` main groups) |

Interaction tables have either zero or `n * n` finite entries and zero diagonals. Their temperature form is `E = ((a + b/t) + e ln(t)) + f t`: `a` and `e` are dimensionless, `b` is in K, and `f` is in 1/K. Wilson uses `ln Lambda = E`, NRTL uses `tau = E`, UNIQUAC uses `ln tau = E`, and UNIFAC uses `ln psi = E`. For groups, `g = r_len` is the subgroup count: `r` and `q` are positive dimensionless arrays of length `g`, `main` has `g` zero-based main-group indices below `m`, and `nu` has `n * g` nonnegative whole counts in component-major order. Each component has a positive sum of counts.

### Pointers and memory

- The caller owns every buffer: inputs, `work`, `out` and `detail`. The library keeps no pointer after the call returns.
- Top-level array, model and output pointers must not be null, even at length 0.
- In a struct, a null pointer with length 0 means absent or empty. A null pointer with a positive length gives `RM_ACTIVITY_NULL_POINTER`.
- `detail` may be null. Then no detail is written.
- Output arrays must not overlap other arrays. Scratch and detail memory must not overlap another argument.
- The library has no state. Calls are safe from several threads when each call has its own `out`, `work` and `detail`.
- `rm_activity_error_kind_name` and `rm_activity_version` return static strings. Do not free them.

Each example below runs inside `main`, after this shared block. The block after each example is its printed result.

<!-- shared data of the examples -->
```c
#include "ricemath_activity.h"
#include <stdio.h>

static const double a[] = {0, -0.3, 0.2, 0};
static const double b[] = {0, -150, -420, 0};
static const double alpha[] = {0, 0.3, 0.3, 0};
static const double x[] = {0.4, 0.6};
static const double r[] = {1.5, 2.1};
static const double q[] = {1.4, 1.9};
static const double v[] = {1e-4, 2e-4};
static const double delta[] = {20000, 15000};
static const double gr[] = {0.9, 1.1, 1.3};
static const double gq[] = {0.85, 1, 1.2};
static const size_t gmain[] = {0, 0, 1};
static const double gnu[] = {1, 1, 0, 0, 0, 2};
static const double psat[] = {80000, 40000};

static const rm_activity_interaction lambda = {2, a, 4, b, 4, NULL, 0, NULL, 0};
static const rm_activity_nrtl nrtl = {{2, a, 4, b, 4, NULL, 0, NULL, 0}, alpha, 4};
static const rm_activity_uniquac uniquac = {{2, a, 4, b, 4, NULL, 0, NULL, 0}, r, 2, q, 2};
static const rm_activity_regular regular = {v, 2, delta, 2};
static const rm_activity_unifac unifac = {
    {2, 2, gr, 3, gq, 3, gmain, 3, gnu, 6}, {2, a, 4, b, 4, NULL, 0, NULL, 0}};

/* A host function for the pressure calls: it writes ln gamma of each component. */
static double ln_gamma(const double *c, size_t n, double *out)
{
    (void)n;
    out[0] = 0.5 * c[1] * c[1];
    out[1] = 0.5 * c[0] * c[0];
    return 0.0;
}
```

### margules_ln_gamma

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `rm_activity_margules_ln_gamma`. The `float` form is `rm_activity_margules_ln_gamma_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_margules_ln_gamma(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | `double` | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | `double` | mole fraction | Share of component 1. | From 0 to 1. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n` numbers: `ln gamma` of each component. No unit. 0 means ideal behaviour. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out[2] = {0};
int32_t code = rm_activity_margules_ln_gamma(0.7, 1.3, 0.3, out, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 0.5194 0.0414
```

- **Method:** It evaluates the closed Margules equations for the two components.

### margules_gibbs_excess

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

- **Call:** `rm_activity_margules_gibbs_excess`. The `float` form is `rm_activity_margules_gibbs_excess_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_margules_gibbs_excess(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | `double` | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | `double` | mole fraction | Share of component 1. | From 0 to 1. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the excess Gibbs energy divided by `R t`. Multiply it by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out = 0;
int32_t code = rm_activity_margules_gibbs_excess(0.7, 1.3, 0.3, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.1848
```

- **Method:** It evaluates the closed Margules formula for the mixture.

### van_laar_ln_gamma

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `rm_activity_van_laar_ln_gamma`. The `float` form is `rm_activity_van_laar_ln_gamma_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_van_laar_ln_gamma(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | `double` | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | `double` | mole fraction | Share of component 1. | From 0 to 1. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n` numbers: `ln gamma` of each component. No unit. 0 means ideal behaviour. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out[2] = {0};
int32_t code = rm_activity_van_laar_ln_gamma(0.7, 1.3, 0.3, out, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 0.462109375 0.045703125
```

- **Method:** It evaluates the closed Van Laar equations for the two components.

### van_laar_gibbs_excess

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

- **Call:** `rm_activity_van_laar_gibbs_excess`. The `float` form is `rm_activity_van_laar_gibbs_excess_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_van_laar_gibbs_excess(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | `double` | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | `double` | mole fraction | Share of component 1. | From 0 to 1. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the excess Gibbs energy divided by `R t`. Multiply it by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out = 0;
int32_t code = rm_activity_van_laar_gibbs_excess(0.7, 1.3, 0.3, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.170625
```

- **Method:** It evaluates the closed Van Laar formula for the mixture.

### wilson_ln_gamma

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

- **Call:** `rm_activity_wilson_ln_gamma`. The `float` form is `rm_activity_wilson_ln_gamma_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_wilson_ln_gamma(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `const rm_activity_interaction *` | see structs | The Wilson interaction table, as `rm_activity_interaction` (`ln Lambda`). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. The library writes it. It is always `double`. | Not null. At least `work_len` entries. Not shared with another argument. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least `RM_ACTIVITY_WILSON_WORK * n` (n). |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n` numbers: `ln gamma` of each component. No unit. 0 means ideal behaviour. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `lambda`, `x`, `work`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double work[16] = {0};
double out[2] = {0};
int32_t code = rm_activity_wilson_ln_gamma(&lambda, 350, x, 2, work, 2, out, 2, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 0.496196803656591 0.208491312550862
```

- **Method:** It sums the interaction terms of each component and takes the logarithm.

### wilson_gibbs_excess

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

- **Call:** `rm_activity_wilson_gibbs_excess`. The `float` form is `rm_activity_wilson_gibbs_excess_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_wilson_gibbs_excess(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `const rm_activity_interaction *` | see structs | The Wilson interaction table, as `rm_activity_interaction` (`ln Lambda`). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the excess Gibbs energy divided by `R t`. Multiply it by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `lambda`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out = 0;
int32_t code = rm_activity_wilson_gibbs_excess(&lambda, 350, x, 2, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.323573508993153
```

- **Method:** It sums the logarithms of these terms, weighted by the mole fractions.

### nrtl_ln_gamma

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

- **Call:** `rm_activity_nrtl_ln_gamma`. The `float` form is `rm_activity_nrtl_ln_gamma_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_nrtl_ln_gamma(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_nrtl *` | see structs | The model parameters, as the struct `rm_activity_nrtl` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. The library writes it. It is always `double`. | Not null. At least `work_len` entries. Not shared with another argument. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least `RM_ACTIVITY_NRTL_WORK * n` (2n). |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n` numbers: `ln gamma` of each component. No unit. 0 means ideal behaviour. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `work`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double work[16] = {0};
double out[2] = {0};
int32_t code = rm_activity_nrtl_ln_gamma(&nrtl, 350, x, 2, work, 4, out, 2, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 -0.718936453226844 -0.297317699213171
```

- **Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.

### nrtl_gibbs_excess

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

- **Call:** `rm_activity_nrtl_gibbs_excess`. The `float` form is `rm_activity_nrtl_gibbs_excess_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_nrtl_gibbs_excess(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_nrtl *` | see structs | The model parameters, as the struct `rm_activity_nrtl` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the excess Gibbs energy divided by `R t`. Multiply it by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out = 0;
int32_t code = rm_activity_nrtl_gibbs_excess(&nrtl, 350, x, 2, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 -0.46596520081864
```

- **Method:** It sums the NRTL logarithms, weighted by the mole fractions.

### uniquac_ln_gamma

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

- **Call:** `rm_activity_uniquac_ln_gamma`. The `float` form is `rm_activity_uniquac_ln_gamma_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_uniquac_ln_gamma(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_uniquac *` | see structs | The model parameters, as the struct `rm_activity_uniquac` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. The library writes it. It is always `double`. | Not null. At least `work_len` entries. Not shared with another argument. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least `RM_ACTIVITY_UNIQUAC_WORK * n` (n). |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n` numbers: `ln gamma` of each component. No unit. 0 means ideal behaviour. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `work`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double work[16] = {0};
double out[2] = {0};
int32_t code = rm_activity_uniquac_ln_gamma(&uniquac, 350, x, 2, work, 2, out, 2, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 0.805343531546721 0.312291666290588
```

- **Method:** It adds a part for the size of the molecules and a part for how the molecules touch.

### uniquac_gibbs_excess

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

- **Call:** `rm_activity_uniquac_gibbs_excess`. The `float` form is `rm_activity_uniquac_gibbs_excess_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_uniquac_gibbs_excess(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_uniquac *` | see structs | The model parameters, as the struct `rm_activity_uniquac` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the excess Gibbs energy divided by `R t`. Multiply it by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out = 0;
int32_t code = rm_activity_uniquac_gibbs_excess(&uniquac, 350, x, 2, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.509512412393041
```

- **Method:** It sums these parts, weighted by the mole fractions.

### regular_ln_gamma

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

- **Call:** `rm_activity_regular_ln_gamma`. The `float` form is `rm_activity_regular_ln_gamma_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_regular_ln_gamma(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_regular *` | see structs | The model parameters, as the struct `rm_activity_regular` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n` numbers: `ln gamma` of each component. No unit. 0 means ideal behaviour. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out[2] = {0};
int32_t code = rm_activity_regular_ln_gamma(&regular, 300, x, 2, out, 2, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 0.563776664262778 0.125283703169506
```

- **Method:** It uses the energy term alone.

### regular_gibbs_excess

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

- **Call:** `rm_activity_regular_gibbs_excess`. The `float` form is `rm_activity_regular_gibbs_excess_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_regular_gibbs_excess(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_regular *` | see structs | The model parameters, as the struct `rm_activity_regular` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the excess Gibbs energy divided by `R t`. Multiply it by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out = 0;
int32_t code = rm_activity_regular_gibbs_excess(&regular, 300, x, 2, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.300680887606815
```

- **Method:** It uses the energy term alone.

### regular_flory_huggins_ln_gamma

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

- **Call:** `rm_activity_regular_flory_huggins_ln_gamma`. The `float` form is `rm_activity_regular_flory_huggins_ln_gamma_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_regular_flory_huggins_ln_gamma(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_regular *` | see structs | The model parameters, as the struct `rm_activity_regular` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n` numbers: `ln gamma` of each component. No unit. 0 means ideal behaviour. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out[2] = {0};
int32_t code = rm_activity_regular_flory_huggins_ln_gamma(&regular, 300, x, 2, out, 2, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 0.468773035017043 0.098427254483716
```

- **Method:** It uses the energy term and the size term.

### regular_flory_huggins_gibbs_excess

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

- **Call:** `rm_activity_regular_flory_huggins_gibbs_excess`. The `float` form is `rm_activity_regular_flory_huggins_gibbs_excess_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_regular_flory_huggins_gibbs_excess(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_regular *` | see structs | The model parameters, as the struct `rm_activity_regular` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the excess Gibbs energy divided by `R t`. Multiply it by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out = 0;
int32_t code = rm_activity_regular_flory_huggins_gibbs_excess(&regular, 300, x, 2, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.246565566697047
```

- **Method:** It uses the energy term and the size term.

### unifac_ln_gamma

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `rm_activity_unifac_ln_gamma`. The `float` form is `rm_activity_unifac_ln_gamma_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_unifac_ln_gamma(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | The model parameters, as the struct `rm_activity_unifac` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. The library writes it. It is always `double`. | Not null. At least `work_len` entries. Not shared with another argument. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of `rm_activity_unifac_work_len(n, g, &len, NULL)`. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n` numbers: `ln gamma` of each component. No unit. 0 means ideal behaviour. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `work`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double work[16] = {0};
double out[2] = {0};
int32_t code = rm_activity_unifac_ln_gamma(&unifac, 330, x, 2, work, 11, out, 2, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 1.08063645816103 0.445140892282622
```

- **Method:** It adds a part for the size and surface of the molecules and a part for the groups.

### unifac_gibbs_excess

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

- **Call:** `rm_activity_unifac_gibbs_excess`. The `float` form is `rm_activity_unifac_gibbs_excess_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_unifac_gibbs_excess(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | The model parameters, as the struct `rm_activity_unifac` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. The library writes it. It is always `double`. | Not null. At least `work_len` entries. Not shared with another argument. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of `rm_activity_unifac_work_len(n, g, &len, NULL)`. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the excess Gibbs energy divided by `R t`. Multiply it by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `work`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double work[16] = {0};
double out = 0;
int32_t code = rm_activity_unifac_gibbs_excess(&unifac, 330, x, 2, work, 11, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.699339118633987
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

### unifac_dortmund_ln_gamma

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `rm_activity_unifac_dortmund_ln_gamma`. The `float` form is `rm_activity_unifac_dortmund_ln_gamma_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_unifac_dortmund_ln_gamma(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | The model parameters, as the struct `rm_activity_unifac` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. The library writes it. It is always `double`. | Not null. At least `work_len` entries. Not shared with another argument. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of `rm_activity_unifac_work_len(n, g, &len, NULL)`. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n` numbers: `ln gamma` of each component. No unit. 0 means ideal behaviour. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `work`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double work[16] = {0};
double out[2] = {0};
int32_t code = rm_activity_unifac_dortmund_ln_gamma(&unifac, 330, x, 2, work, 11, out, 2, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 1.08638612637479 0.447169164362891
```

- **Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.

### unifac_dortmund_gibbs_excess

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

- **Call:** `rm_activity_unifac_dortmund_gibbs_excess`. The `float` form is `rm_activity_unifac_dortmund_gibbs_excess_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_unifac_dortmund_gibbs_excess(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | The model parameters, as the struct `rm_activity_unifac` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. The library writes it. It is always `double`. | Not null. At least `work_len` entries. Not shared with another argument. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of `rm_activity_unifac_work_len(n, g, &len, NULL)`. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the excess Gibbs energy divided by `R t`. Multiply it by `RM_ACTIVITY_GAS_CONSTANT * t` for J/mol. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `work`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double work[16] = {0};
double out = 0;
int32_t code = rm_activity_unifac_dortmund_gibbs_excess(&unifac, 330, x, 2, work, 11, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.70285594916765
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

### unifac_work_len

- **In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

- **Call:** `rm_activity_unifac_work_len`. The `float` form is `rm_activity_unifac_work_len_f32`. The declaration is:

```c
int32_t rm_activity_unifac_work_len(size_t n, size_t g, size_t *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | Number of components. | 1 or more. |
| `g` | `size_t` | count | Number of subgroups. | 1 or more. |
| `out` | `size_t *` | entries | Place for the count. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives a `size_t`: the scratch entries that a UNIFAC call needs, `3 * g + n`. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
size_t len = 0;
int32_t code = rm_activity_unifac_work_len(2, 3, &len, NULL);
printf("%d %zu\n", (int)code, len);
```

```text
0 11
```

- **Method:** It computes `3 * g + n`.

### margules_ln_gamma_dx

- **In plain words:** Tells you how the activity numbers of a two-component mixture change when the share of the first component changes, with the Margules model. You need it for a phase check.

- **Call:** `rm_activity_margules_ln_gamma_dx`. The `float` form is `rm_activity_margules_ln_gamma_dx_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_margules_ln_gamma_dx(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | `double` | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | `double` | mole fraction | Share of component 1. | From 0 to 1. |
| `out` | `double *` | none | Place for 2 numbers. The caller owns it. | Not null. 2 entries. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives 2 numbers: the derivative of `ln gamma` of each component with respect to `x1`. No unit. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out[2] = {0};
int32_t code = rm_activity_margules_ln_gamma_dx(0.7, 1.3, 0.3, out, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 -0.896 0.384
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole fraction of the first component.

### margules_stability

- **In plain words:** Tells you if a two-component mixture is stable, with the Margules model. A value above 0 means one liquid phase is stable. A value of 0 or less means the mixture can split into two liquids.

- **Call:** `rm_activity_margules_stability`. The `float` form is `rm_activity_margules_stability_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_margules_stability(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | `double` | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | `double` | mole fraction | Share of component 1. | From 0 to 1. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the stability, `1 + x1 * d ln gamma_1 / d x1`. Above 0 means the mixture is stable. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out = 0;
int32_t code = rm_activity_margules_stability(0.7, 1.3, 0.3, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.7312
```

- **Method:** It returns 1 + x1 * d ln gamma_1 / d x1, with the derivative of the model equation.

### van_laar_ln_gamma_dx

- **In plain words:** Tells you how the activity numbers of a two-component mixture change when the share of the first component changes, with the Van Laar model. You need it for a phase check.

- **Call:** `rm_activity_van_laar_ln_gamma_dx`. The `float` form is `rm_activity_van_laar_ln_gamma_dx_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_van_laar_ln_gamma_dx(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | `double` | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | `double` | mole fraction | Share of component 1. | From 0 to 1. |
| `out` | `double *` | none | Place for 2 numbers. The caller owns it. | Not null. 2 entries. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives 2 numbers: the derivative of `ln gamma` of each component with respect to `x1`. No unit. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out[2] = {0};
int32_t code = rm_activity_van_laar_ln_gamma_dx(0.7, 1.3, 0.3, out, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 -0.8251953125 0.353655133928571
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole fraction of the first component.

### van_laar_stability

- **In plain words:** Tells you if a two-component mixture is stable, with the Van Laar model. A value above 0 means one liquid phase is stable. A value of 0 or less means the mixture can split into two liquids.

- **Call:** `rm_activity_van_laar_stability`. The `float` form is `rm_activity_van_laar_stability_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_van_laar_stability(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `double` | none | Interaction parameter of component 1 in component 2. | Finite. |
| `a21` | `double` | none | Interaction parameter of component 2 in component 1. | Finite. |
| `x1` | `double` | mole fraction | Share of component 1. | From 0 to 1. |
| `out` | `double *` | none | Place for one number. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives one number with no unit: the stability, `1 + x1 * d ln gamma_1 / d x1`. Above 0 means the mixture is stable. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out = 0;
int32_t code = rm_activity_van_laar_stability(0.7, 1.3, 0.3, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.75244140625
```

- **Method:** It returns 1 + x1 * d ln gamma_1 / d x1, with the derivative of the model equation.

### nrtl_ln_gamma_dn

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the NRTL model. You need it to build stability and phase-split checks.

- **Call:** `rm_activity_nrtl_ln_gamma_dn`. The `float` form is `rm_activity_nrtl_ln_gamma_dn_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_nrtl_ln_gamma_dn(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_nrtl *` | see structs | The model parameters, as the struct `rm_activity_nrtl` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. The library writes it. It is always `double`. | Not null. At least `work_len` entries. Not shared with another argument. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least `2 * n`. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n * n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`. No unit. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `work`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double work[16] = {0};
double out[4] = {0};
int32_t code = rm_activity_nrtl_ln_gamma_dn(&nrtl, 350, x, 2, work, 4, out, 4, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
0 1.35471925095546 -0.903146167303637 -0.903146167303637 0.602097444869091
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole amounts, and scales the result by the sum of the amounts.

### regular_ln_gamma_dn

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the regular solution model. You need it to build stability and phase-split checks.

- **Call:** `rm_activity_regular_ln_gamma_dn`. The `float` form is `rm_activity_regular_ln_gamma_dn_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_regular_ln_gamma_dn(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_regular *` | see structs | The model parameters, as the struct `rm_activity_regular` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n * n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`. No unit. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out[4] = {0};
int32_t code = rm_activity_regular_ln_gamma_dn(&regular, 300, x, 2, out, 4, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
0 -0.704720830328473 0.469813886885649 0.469813886885649 -0.313209257923766
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole amounts, and scales the result by the sum of the amounts.

### regular_flory_huggins_ln_gamma_dn

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the Flory-Huggins form of the regular solution model. You need it to build stability and phase-split checks.

- **Call:** `rm_activity_regular_flory_huggins_ln_gamma_dn`. The `float` form is `rm_activity_regular_flory_huggins_ln_gamma_dn_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_regular_flory_huggins_ln_gamma_dn(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_regular *` | see structs | The model parameters, as the struct `rm_activity_regular` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n * n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`. No unit. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double out[4] = {0};
int32_t code = rm_activity_regular_flory_huggins_ln_gamma_dn(&regular, 300, x, 2, out, 4, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
0 -0.564095830328473 0.376063886885649 0.376063886885649 -0.250709257923766
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole amounts, and scales the result by the sum of the amounts.

### uniquac_ln_gamma_dn

- **In plain words:** Tells you how the activity number of each component changes when you add moles of each other component, with the UNIQUAC model. You need it to build stability and phase-split checks.

- **Call:** `rm_activity_uniquac_ln_gamma_dn`. The `float` form is `rm_activity_uniquac_ln_gamma_dn_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_uniquac_ln_gamma_dn(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_uniquac *` | see structs | The model parameters, as the struct `rm_activity_uniquac` (the fields are in the table of parameter structs). The caller owns it. | Not null. A null table pointer with length 0 means an empty table. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. The library writes it. It is always `double`. | Not null. At least `work_len` entries. Not shared with another argument. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least `RM_ACTIVITY_UNIQUAC_WORK * n` (n). |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n * n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `out` receives `n * n` numbers, row by row. Entry `i * n + j` is the derivative of `ln gamma` of component `i` with respect to the amount of component `j`. No unit. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `model`, `x`, `work`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double work[16] = {0};
double out[4] = {0};
int32_t code = rm_activity_uniquac_ln_gamma_dn(&uniquac, 350, x, 2, work, 2, out, 4, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
0 -1.40864045870721 0.939093639138136 0.939093639138136 -0.626062426092092
```

- **Method:** It differentiates the model equation for ln gamma with respect to the mole amounts, and scales the result by the sum of the amounts.

### dhll_ln_gamma

- **In plain words:** The mean ionic activity logarithm of a dilute salt, by the Debye-Hueckel limiting law.

- **Call:** `rm_activity_dhll_ln_gamma`. The `float` form is `rm_activity_dhll_ln_gamma_f32` (same arguments with `float`). The declaration is:

```c
int32_t rm_activity_dhll_ln_gamma(double a, double z_plus, double z_minus, double ionic_strength, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` | (kg/mol)^(1/2) | Debye-Hueckel slope for `ln`. | As in the Rust documentation. |
| `z_plus` | `double` | none | Cation charge number. | A whole number from 0 to 4294967295, then the Rust limits. |
| `z_minus` | `double` | none | Anion charge number, without sign. | As `z_plus`. |
| `ionic_strength` | `double` | mol/kg | Ionic strength. | As in the Rust documentation. |
| `out` | `double *` | none | Place for the result. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. | May be null. |

- **Result:** `out` receives the natural logarithm. The function returns 0 on success.

- **Errors:** `1` `RM_ACTIVITY_INVALID_INPUT`, `2` `RM_ACTIVITY_NO_VALUE`, `4` `RM_ACTIVITY_NULL_POINTER`.

- **Example:** this example calls all five electrolyte functions with invented inputs.

```c
double v[5] = {0};
rm_activity_dhll_ln_gamma(1.17, 1, 1, 0.01, &v[0], NULL);
rm_activity_edh_ln_gamma(1.17, 3.28, 1, 1, 0.1, &v[1], NULL);
rm_activity_davies_ln_gamma(1.17, 1, 1, 0.1, &v[2], NULL);
rm_activity_pitzer_ln_gamma(0.39, 0.08, 0.27, 0.001, 2, 1, 1, 1, 1, 0.5, &v[3], NULL);
rm_activity_pitzer_osmotic_coefficient(0.39, 0.08, 0.27, 0.001, 2, 1, 1, 1, 1, 0.5, &v[4], NULL);
printf("%.10g %.10g %.10g %.10g %.10g\n", v[0], v[1], v[2], v[3], v[4]);
```

```text
-0.117 -0.1816127869 -0.2459960958 -0.3795783266 0.9238863139
```

- **Method:** The Debye-Hueckel limiting law.

### edh_ln_gamma

- **In plain words:** The mean ionic activity logarithm by the extended Debye-Hueckel equation, which adds an ion size term.

- **Call:** `rm_activity_edh_ln_gamma`. The `float` form is `rm_activity_edh_ln_gamma_f32`. The declaration is:

```c
int32_t rm_activity_edh_ln_gamma(double a, double ba, double z_plus, double z_minus, double ionic_strength, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` | (kg/mol)^(1/2) | Debye-Hueckel slope for `ln`. | As in the Rust documentation. |
| `ba` | `double` | (kg/mol)^(1/2) | Product of the slope B and the ion size. | As in the Rust documentation. |
| `z_plus` | `double` | none | Cation charge number. | A whole number from 0 to 4294967295, then the Rust limits. |
| `z_minus` | `double` | none | Anion charge number, without sign. | As `z_plus`. |
| `ionic_strength` | `double` | mol/kg | Ionic strength. | As in the Rust documentation. |
| `out` | `double *` | none | Place for the result. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. | May be null. |

- **Result:** `out` receives the natural logarithm. The function returns 0 on success.

- **Errors:** `1` `RM_ACTIVITY_INVALID_INPUT`, `2` `RM_ACTIVITY_NO_VALUE`, `4` `RM_ACTIVITY_NULL_POINTER`.

- **Example:** see the example of `dhll_ln_gamma`.

- **Method:** The extended Debye-Hueckel equation.

### davies_ln_gamma

- **In plain words:** The mean ionic activity logarithm by the Davies equation.

- **Call:** `rm_activity_davies_ln_gamma`. The `float` form is `rm_activity_davies_ln_gamma_f32`. The declaration is:

```c
int32_t rm_activity_davies_ln_gamma(double a, double z_plus, double z_minus, double ionic_strength, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` | (kg/mol)^(1/2) | Debye-Hueckel slope for `ln`. | As in the Rust documentation. |
| `z_plus` | `double` | none | Cation charge number. | A whole number from 0 to 4294967295, then the Rust limits. |
| `z_minus` | `double` | none | Anion charge number, without sign. | As `z_plus`. |
| `ionic_strength` | `double` | mol/kg | Ionic strength. | As in the Rust documentation. |
| `out` | `double *` | none | Place for the result. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. | May be null. |

- **Result:** `out` receives the natural logarithm. The function returns 0 on success.

- **Errors:** `1` `RM_ACTIVITY_INVALID_INPUT`, `2` `RM_ACTIVITY_NO_VALUE`, `4` `RM_ACTIVITY_NULL_POINTER`.

- **Example:** see the example of `dhll_ln_gamma`.

- **Method:** The Davies equation.

### pitzer_ln_gamma

- **In plain words:** The mean ionic activity logarithm of one salt in water, by the Pitzer equation.

- **Call:** `rm_activity_pitzer_ln_gamma`. The `float` form is `rm_activity_pitzer_ln_gamma_f32`. The declaration is:

```c
int32_t rm_activity_pitzer_ln_gamma(double a_phi, double beta0, double beta1, double c_phi, double alpha, double z_m, double z_x, double nu_m, double nu_x, double molality, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a_phi` | `double` | (kg/mol)^(1/2) | Debye-Hueckel slope of the osmotic coefficient. | As in the Rust documentation. |
| `beta0`, `beta1`, `c_phi`, `alpha` | `double` | as in Rust | Parameters of the salt. The caller supplies them. | As in the Rust documentation. |
| `z_m`, `z_x` | `double` | none | Charge numbers of cation and anion, without sign. | Whole numbers from 0 to 4294967295, then the Rust limits. |
| `nu_m`, `nu_x` | `double` | none | Ions of each kind in one formula unit. | As `z_m`. |
| `molality` | `double` | mol/kg | Molality of the salt. | As in the Rust documentation. |
| `out` | `double *` | none | Place for the result. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. | May be null. |

- **Result:** `out` receives the natural logarithm. The function returns 0 on success.

- **Errors:** `1` `RM_ACTIVITY_INVALID_INPUT`, `2` `RM_ACTIVITY_NO_VALUE`, `4` `RM_ACTIVITY_NULL_POINTER`.

- **Example:** see the example of `dhll_ln_gamma`.

- **Method:** The Pitzer equation for one salt, with `b` fixed at 1.2.

### pitzer_osmotic_coefficient

- **In plain words:** The osmotic coefficient of one salt in water, by the Pitzer equation.

- **Call:** `rm_activity_pitzer_osmotic_coefficient`. The `float` form is `rm_activity_pitzer_osmotic_coefficient_f32`. The declaration is:

```c
int32_t rm_activity_pitzer_osmotic_coefficient(double a_phi, double beta0, double beta1, double c_phi, double alpha, double z_m, double z_x, double nu_m, double nu_x, double molality, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a_phi` | `double` | (kg/mol)^(1/2) | Debye-Hueckel slope of the osmotic coefficient. | As in the Rust documentation. |
| `beta0`, `beta1`, `c_phi`, `alpha` | `double` | as in Rust | Parameters of the salt. The caller supplies them. | As in the Rust documentation. |
| `z_m`, `z_x` | `double` | none | Charge numbers of cation and anion, without sign. | Whole numbers from 0 to 4294967295, then the Rust limits. |
| `nu_m`, `nu_x` | `double` | none | Ions of each kind in one formula unit. | As `z_m`. |
| `molality` | `double` | mol/kg | Molality of the salt. | As in the Rust documentation. |
| `out` | `double *` | none | Place for the result. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. | May be null. |

- **Result:** `out` receives the osmotic coefficient. No unit. The function returns 0 on success.

- **Errors:** `1` `RM_ACTIVITY_INVALID_INPUT`, `2` `RM_ACTIVITY_NO_VALUE`, `4` `RM_ACTIVITY_NULL_POINTER`.

- **Example:** see the example of `dhll_ln_gamma`.

- **Method:** The Pitzer equation for one salt, with `b` fixed at 1.2.

### bubble_pressure

- **In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

- **Call:** `rm_activity_bubble_pressure`. The `float` form is `rm_activity_bubble_pressure_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_bubble_pressure(const double *psat, size_t psat_len, const double *x, size_t x_len, rm_activity_callback ln_gamma, double *y, size_t y_len, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | `const double *` | pressure (one unit) | Saturation pressure of each pure component. | Not null. Each finite and above 0. |
| `psat_len` | `size_t` | entries | Number of entries in `psat`. | 1 or more. |
| `x` | `const double *` | mole amounts | Amount of each component in the liquid. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `psat_len`. |
| `ln_gamma` | `rm_activity_callback` | none | Your function. It gets the liquid composition and writes `ln gamma` of each component. It has the type `rm_activity_callback`. | Not null. It returns 0, or NaN for a failure. It must not keep the pointers. |
| `y` | `double *` | mole fractions | Place for the vapour fractions. | Not null. `y_len` entries. The caller owns it. |
| `y_len` | `size_t` | entries | Number of entries in `y`. | Equals `psat_len`. |
| `out` | `double *` | psat unit | Place for the pressure. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives the bubble pressure, in the unit of `psat`. `y` receives the vapour fraction of each component. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite, or your function returned NaN. Check for extreme values in the inputs.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `psat`, `x`, `y`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double y[2] = {0};
double p = 0;
int32_t code = rm_activity_bubble_pressure(psat, 2, x, 2, ln_gamma, y, 2, &p, NULL);
printf("%d %.15g %.15g %.15g\n", (int)code, p, y[0], y[1]);
```

```text
0 64309.8452440969 0.595724581119475 0.404275418880525
```

- **Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

### dew_pressure

- **In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

- **Call:** `rm_activity_dew_pressure`. The `float` form is `rm_activity_dew_pressure_f32` (same arguments with `float` instead of `double`; `work` stays `double`). The declaration is:

```c
int32_t rm_activity_dew_pressure(const double *psat, size_t psat_len, const double *y, size_t y_len, rm_activity_callback ln_gamma, double *work, size_t work_len, double *x, size_t x_len, double *out, rm_activity_error_detail *detail);
```

- **Inputs:** the table lists each parameter in order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | `const double *` | pressure (one unit) | Saturation pressure of each pure component. | Not null. Each finite and above 0. |
| `psat_len` | `size_t` | entries | Number of entries in `psat`. | 1 or more. |
| `y` | `const double *` | mole amounts | Amount of each component in the vapour. | Not null. Each finite and 0 or more. Sum above 0. |
| `y_len` | `size_t` | entries | Number of entries in `y`. | Equals `psat_len`. |
| `ln_gamma` | `rm_activity_callback` | none | Your function. It gets the liquid composition and writes `ln gamma` of each component. It has the type `rm_activity_callback`. | Not null. It returns 0, or NaN for a failure. It must not keep the pointers. |
| `work` | `double *` | none | Scratch memory that you own. | Not null. At least `psat_len` entries. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least `psat_len`. |
| `x` | `double *` | mole fractions | Place for the liquid fractions. | Not null. `x_len` entries. The caller owns it. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `psat_len`. |
| `out` | `double *` | psat unit | Place for the pressure. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

- **Result:** `*out` receives the dew pressure, in the unit of `psat`. `x` receives the liquid fraction of each component. The function returns an `int32_t` status code. 0 means success.

- **Errors:** these status codes can come back.

- `1` `RM_ACTIVITY_INVALID_INPUT`: an input is outside its limits. `detail.field` names the input and `detail.reason` tells why. Correct that input.

- `2` `RM_ACTIVITY_NO_VALUE`: the result is not finite, or your function returned NaN. Check for extreme values in the inputs.

- `3` `RM_ACTIVITY_NOT_CONVERGED`: the search did not settle within 200 steps. `detail.found` holds the steps.

- `4` `RM_ACTIVITY_NULL_POINTER`: one of `psat`, `y`, `work`, `x`, `out` is null. Pass a valid pointer. The code holds the position of the first null pointer.

The return value is `kind + 256 * (position + 1)`. `position` counts the parameters of the call from 0. Use `rm_activity_error_kind(code)` for the kind.

- **Example:**

```c
double xl[2] = {0};
double work[2] = {0};
double p = 0;
int32_t code = rm_activity_dew_pressure(psat, 2, x, 2, ln_gamma, work, 2, xl, 2, &p, NULL);
printf("%d %.15g %.15g %.15g\n", (int)code, p, xl[0], xl[1]);
```

```text
0 54544.1634388281 0.197665991275631 0.802334008724369
```

- **Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

## Errors

Success is 0. An error is `kind + 256 * (position + 1)`. `position` is the place of the parameter in the C parameter list, counted from 0 and counting lengths and outputs. The code is the kind alone when no parameter applies. The first null pointer in parameter order wins, before other checks.

| Kind | Constant (prefix `RM_ACTIVITY_`) | Name / meaning |
|---|---|---|
| 0 | `OK` | `ok`, success |
| 1 | `INVALID_INPUT` | `invalid_input`, invalid core input |
| 2 | `NO_VALUE` | `no_value`, no finite result |
| 3 | `NOT_CONVERGED` | `not_converged`, iteration limit |
| 4 | `NULL_POINTER` | `null_pointer`, required pointer is null |
| 5 | `PANIC` | `panic`, Rust panic caught with std |
| 6 | `UNKNOWN_ERROR` | `unknown_error`, unrecognized core error variant |

`rm_activity_error_kind(code)` gives the kind. `rm_activity_error_kind_name(kind)` gives its name as a static string (`unknown` for an unknown kind). `rm_activity_version()` gives the library version.

For example, `rm_activity_wilson_ln_gamma` with `t = 0` returns 513, which is `1 + 256 * (1 + 1)`: kind 1 (invalid input) at position 1 (`t`).

Read the detail with the struct `rm_activity_error_detail`. After a success it is all zero.

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | The return code. |
| `set` | `uint32_t` | Bit mask of the number fields that are valid: `RM_ACTIVITY_DETAIL_EXPECTED` 1, `RM_ACTIVITY_DETAIL_FOUND` 2, `RM_ACTIVITY_DETAIL_INDEX` 4, `RM_ACTIVITY_DETAIL_EXPECTED_VALUE` 8, `RM_ACTIVITY_DETAIL_FOUND_VALUE` 16. |
| `expected` | `uint64_t` | The expected count or size. |
| `found` | `uint64_t` | The count or size found. For `NOT_CONVERGED` it holds the steps. |
| `index` | `uint64_t` | The index of the entry that failed. |
| `expected_value` | `double` | The expected value. |
| `found_value` | `double` | The value found. |
| `field` | `char[32]` | The name of the input that failed. |
| `reason` | `char[128]` | A sentence about the cause. For a null pointer it is `the pointer is null`. |

A number field without its bit in `set` is 0. Do not read a 0 as a real value. Text fields are nul-terminated UTF-8.

## Number types

The plain functions take and return `double`. The `_f32` forms take and return
`float`; model fields and arrays use the same type. Scratch storage follows the
existing declaration (usually `double`). Both forms compute in double precision.

The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each real
input. Exact forms return a reduced `rm_ratio`, with a positive denominator.
An exact result whose numerator or denominator does not fit `int64_t` is an error.
Other ratio forms return `double` (or two doubles), after rounding each ratio once.
A zero denominator is an error. An integral ratio that double cannot represent
exactly is refused, including 9007199254740993.

The `_i64` forms take `int64_t` and return the same type as `_ratio`. Use these
when passing integers: C silently converts `int64_t` to `double`, even above 2^53,
where it can lose digits. An `int32_t` fits `_i64` without loss. Rounded forms
refuse an integer that double cannot hold exactly; exact forms retain it.

For example, with writable outputs and a null detail pointer:

```c
float single;
rm_ratio exact;
double rounded;
rm_activity_margules_gibbs_excess_f32(1, 1, 0.5f, &single, NULL); /* 0.25 */
rm_activity_margules_gibbs_excess_ratio((rm_ratio){1, 1}, (rm_ratio){1, 1},
                                     (rm_ratio){1, 2}, &exact, NULL); /* {1, 4} */
rm_activity_van_laar_gibbs_excess_i64(1, 1, 0, &rounded, NULL); /* 0 */
printf("%.2f %lld/%lld %.0f\n", (double)single,
       (long long)exact.num, (long long)exact.den, rounded);
```

```text
0.25 1/4 0
```

The forms of functions with caller arrays, model structures or callbacks are kept
only where the existing C binding can carry them without extra library storage.
The [named omissions](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-number-form-omissions.md)
state the reason for each function without an additional form. The index entry `-`
means that form is unavailable. Lengths remain `size_t`; error codes remain `int32_t`.

## Accuracy

Each result of the C library has the same bits as the result of the Rust library for the same inputs. The tests compare the number of the library with the Rust library for the same inputs, over all the test cases. The bits are equal, so the difference is 0.

The Rust results were compared with a 60-digit reference. The unit of the error is machine epsilon times a scale of about the size of the result. The largest error is 168.1 of these units for double precision and 182.4 for single precision. These are measured errors for the test cases. They are not bounds for all inputs.

## Release notes

- **Unreleased** (the library is in this repository only): 28 model functions in double and single precision with the bits of the Rust result, `unifac_work_len`, stateless error codes with optional error details, the generated header `capi/include/ricemath_activity.h`, and a `no_std` static library.
- The Rust library `ricemath-activity` has releases 0.1.0 (2026-12-07) and 0.1.1 (2026-12-08) on crates.io.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-activity/blob/main/CHANGELOG.d/_frame.md).

## Prebuilt archives

Prebuilt archives are on the releases page: <https://github.com/ricemath/ricemath-activity/releases>.
A tag that starts with `v` or `c-v` makes a release.

The archive name is `ricemath-activity-capi-<version>-<target>.tar.gz`.
On Windows the archive name ends in `.zip`.
The archives for a fixed processor level add `-<level>` after the target.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-activity-capi-<version>-<target>` | all 6 targets below | baseline | Normal archive. Use this one. |
| `ricemath-activity-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | Linux x86-64 | x86-64-v3 | Processors with AVX2 |
| `ricemath-activity-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | Linux x86-64 | x86-64-v4 | Processors with AVX-512 |
| `ricemath-activity-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | Windows x86-64 | x86-64-v3 | Processors with AVX2 |
| `ricemath-activity-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | Windows x86-64 | x86-64-v4 | Processors with AVX-512 |

The targets of the normal archive are:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

The level archives are built without fused multiply-add, so the results have the same bits as the normal archive.
Before the release, each level archive is replayed against the results of the normal build.
If a build machine has no AVX-512, the x86-64-v4 archive is built and not run.
The release text then says `<target> <level>: built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end shows `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for each level that the processor has.
A program stops on a processor below the level of its archive.
If you do not know the level, use the normal archive.

Each archive has `include/ricemath_activity.h`, `include/ricemath_activity_uncertain.h`, the shared and static libraries in `lib/`, and the license files.
Include `ricemath_activity.h` for plain calls, and `ricemath_activity_uncertain.h` for the calls that accept numbers with an uncertainty.

Each release has a file `SHA256SUMS.txt`.
Download it with the archives.
Then run `sha256sum -c SHA256SUMS.txt` in the same folder.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-activity/issues).


## Temperature derivatives and excess enthalpy

### wilson_ln_gamma_dt

**Call:**

`rm_activity_wilson_ln_gamma_dt`

`int32_t status = rm_activity_wilson_ln_gamma_dt(&lambda, 320.0, x, n, work, work_len, out, out_len, &detail);`

Inputs are the existing caller-owned WILSON model, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

The result has n temperature derivatives in 1/K, with mole amounts held fixed.

Use at least 2 * n doubles of scratch. The output length must equal n. The `_f32` export takes float model inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Compute temperature derivatives of activity logarithms.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `const rm_activity_interaction *` | none | Wilson interaction coefficients | See buffer lengths above |
| `t` | `double` | K | Temperature | Positive finite |
| `x` | `const double *` | none | Mole amounts | Nonnegative; finite positive sum |
| `x_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `work` | `double *` | none | Double scratch | See buffer lengths above |
| `work_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `out` | `double *` | 1/K | Result buffer | See buffer lengths above |
| `out_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `detail` | `rm_activity_error_detail *` | none | Caller-owned error details | Null allowed |

**Result:** Activity logarithm temperature derivatives in 1/K.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the existing model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_wilson_ln_gamma_dt(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

**Example:**

Ideal example (include `<stdio.h>`):

```c
rm_activity_interaction lambda = {0};
lambda.n = 1;
double x[] = {1}, work[4], out[1];
rm_activity_error_detail detail;
int32_t code = rm_activity_wilson_ln_gamma_dt(&lambda, 320, x, 1, work, 4, out, 1, &detail);
if (code == 0) printf("%g\n", out[0] + 0.0);
```

```text
0
```

### wilson_excess_enthalpy

**Call:**

`rm_activity_wilson_excess_enthalpy`

`int32_t status = rm_activity_wilson_excess_enthalpy(&lambda, 320.0, x, n, work, work_len, &result, &detail);`

Inputs are the existing caller-owned WILSON model, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

The result is molar excess enthalpy in J/mol.

Use at least 2 * n doubles of scratch. The scalar output needs one value. The `_f32` export takes float model inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Compute molar excess enthalpy.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `const rm_activity_interaction *` | none | Wilson interaction coefficients | See buffer lengths above |
| `t` | `double` | K | Temperature | Positive finite |
| `x` | `const double *` | none | Mole amounts | Nonnegative; finite positive sum |
| `x_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `work` | `double *` | none | Double scratch | See buffer lengths above |
| `work_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `out` | `double *` | J/mol | Result buffer | See buffer lengths above |
| `detail` | `rm_activity_error_detail *` | none | Caller-owned error details | Null allowed |

**Result:** Molar excess enthalpy in J/mol.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the existing model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_wilson_excess_enthalpy(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);
```

**Example:**

Ideal example (include `<stdio.h>`):

```c
rm_activity_interaction lambda = {0};
lambda.n = 1;
double x[] = {1}, work[4], out[1];
rm_activity_error_detail detail;
int32_t code = rm_activity_wilson_excess_enthalpy(&lambda, 320, x, 1, work, 4, out, &detail);
if (code == 0) printf("%g\n", out[0] + 0.0);
```

```text
0
```

### nrtl_ln_gamma_dt

**Call:**

`rm_activity_nrtl_ln_gamma_dt`

`int32_t status = rm_activity_nrtl_ln_gamma_dt(&model, 320.0, x, n, alpha_dt, n * n, work, work_len, out, out_len, &detail);`

Inputs are the existing caller-owned NRTL model, positive temperature in K, and nonnegative mole amounts with a positive finite sum. Supply alpha at that temperature and its n by n derivative `alpha_dt` in 1/K. The interaction uses a + b/T + e ln(T) + f T.

The result has n temperature derivatives in 1/K, with mole amounts held fixed.

Use at least 4 * n doubles of scratch. The output length must equal n. The `_f32` export takes float model inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Compute temperature derivatives of activity logarithms.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_nrtl *` | none | Caller-owned model parameters | See buffer lengths above |
| `t` | `double` | K | Temperature | Positive finite |
| `x` | `const double *` | none | Mole amounts | Nonnegative; finite positive sum |
| `x_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `alpha_dt` | `const double *` | 1/K | Derivative of alpha at t | Finite n*n entries |
| `alpha_dt_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `work` | `double *` | none | Double scratch | See buffer lengths above |
| `work_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `out` | `double *` | 1/K | Result buffer | See buffer lengths above |
| `out_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `detail` | `rm_activity_error_detail *` | none | Caller-owned error details | Null allowed |

**Result:** Activity logarithm temperature derivatives in 1/K.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the existing model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_nrtl_ln_gamma_dt(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, const double *alpha_dt, size_t alpha_dt_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

**Example:**

Ideal example (include `<stdio.h>`):

```c
rm_activity_interaction lambda = {0};
lambda.n = 1;
double x[] = {1}, zero[] = {0}, work[4], out[1];
rm_activity_error_detail detail;
rm_activity_nrtl model = {lambda, zero, 1};
int32_t code = rm_activity_nrtl_ln_gamma_dt(&model, 320, x, 1, zero, 1, work, 4, out, 1, &detail);
if (code == 0) printf("%g\n", out[0] + 0.0);
```

```text
0
```

### nrtl_excess_enthalpy

**Call:**

`rm_activity_nrtl_excess_enthalpy`

`int32_t status = rm_activity_nrtl_excess_enthalpy(&model, 320.0, x, n, alpha_dt, n * n, work, work_len, &result, &detail);`

Inputs are the existing caller-owned NRTL model, positive temperature in K, and nonnegative mole amounts with a positive finite sum. Supply alpha at that temperature and its n by n derivative `alpha_dt` in 1/K. The interaction uses a + b/T + e ln(T) + f T.

The result is molar excess enthalpy in J/mol.

Use at least 4 * n doubles of scratch. The scalar output needs one value. The `_f32` export takes float model inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Compute molar excess enthalpy.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_nrtl *` | none | Caller-owned model parameters | See buffer lengths above |
| `t` | `double` | K | Temperature | Positive finite |
| `x` | `const double *` | none | Mole amounts | Nonnegative; finite positive sum |
| `x_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `alpha_dt` | `const double *` | 1/K | Derivative of alpha at t | Finite n*n entries |
| `alpha_dt_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `work` | `double *` | none | Double scratch | See buffer lengths above |
| `work_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `out` | `double *` | J/mol | Result buffer | See buffer lengths above |
| `detail` | `rm_activity_error_detail *` | none | Caller-owned error details | Null allowed |

**Result:** Molar excess enthalpy in J/mol.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the existing model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_nrtl_excess_enthalpy(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, const double *alpha_dt, size_t alpha_dt_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);
```

**Example:**

Ideal example (include `<stdio.h>`):

```c
rm_activity_interaction lambda = {0};
lambda.n = 1;
double x[] = {1}, zero[] = {0}, work[4], out[1];
rm_activity_error_detail detail;
rm_activity_nrtl model = {lambda, zero, 1};
int32_t code = rm_activity_nrtl_excess_enthalpy(&model, 320, x, 1, zero, 1, work, 4, out, &detail);
if (code == 0) printf("%g\n", out[0] + 0.0);
```

```text
0
```

### uniquac_ln_gamma_dt

**Call:**

`rm_activity_uniquac_ln_gamma_dt`

`int32_t status = rm_activity_uniquac_ln_gamma_dt(&model, 320.0, x, n, work, work_len, out, out_len, &detail);`

Inputs are the existing caller-owned UNIQUAC model, positive temperature in K, and nonnegative mole amounts with a positive finite sum. Structural r and q are held fixed. The interaction uses a + b/T + e ln(T) + f T.

The result has n temperature derivatives in 1/K, with mole amounts held fixed.

Use at least 2 * n doubles of scratch. The output length must equal n. The `_f32` export takes float model inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Compute temperature derivatives of activity logarithms.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_uniquac *` | none | Caller-owned model parameters | See buffer lengths above |
| `t` | `double` | K | Temperature | Positive finite |
| `x` | `const double *` | none | Mole amounts | Nonnegative; finite positive sum |
| `x_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `work` | `double *` | none | Double scratch | See buffer lengths above |
| `work_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `out` | `double *` | 1/K | Result buffer | See buffer lengths above |
| `out_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `detail` | `rm_activity_error_detail *` | none | Caller-owned error details | Null allowed |

**Result:** Activity logarithm temperature derivatives in 1/K.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the existing model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_uniquac_ln_gamma_dt(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

**Example:**

Ideal example (include `<stdio.h>`):

```c
rm_activity_interaction lambda = {0};
lambda.n = 1;
double x[] = {1}, work[4], out[1];
rm_activity_error_detail detail;
rm_activity_uniquac model = {lambda, x, 1, x, 1};
int32_t code = rm_activity_uniquac_ln_gamma_dt(&model, 320, x, 1, work, 4, out, 1, &detail);
if (code == 0) printf("%g\n", out[0] + 0.0);
```

```text
0
```

### uniquac_excess_enthalpy

**Call:**

`rm_activity_uniquac_excess_enthalpy`

`int32_t status = rm_activity_uniquac_excess_enthalpy(&model, 320.0, x, n, work, work_len, &result, &detail);`

Inputs are the existing caller-owned UNIQUAC model, positive temperature in K, and nonnegative mole amounts with a positive finite sum. Structural r and q are held fixed. The interaction uses a + b/T + e ln(T) + f T.

The result is molar excess enthalpy in J/mol.

Use at least 2 * n doubles of scratch. The scalar output needs one value. The `_f32` export takes float model inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Compute molar excess enthalpy.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_uniquac *` | none | Caller-owned model parameters | See buffer lengths above |
| `t` | `double` | K | Temperature | Positive finite |
| `x` | `const double *` | none | Mole amounts | Nonnegative; finite positive sum |
| `x_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `work` | `double *` | none | Double scratch | See buffer lengths above |
| `work_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `out` | `double *` | J/mol | Result buffer | See buffer lengths above |
| `detail` | `rm_activity_error_detail *` | none | Caller-owned error details | Null allowed |

**Result:** Molar excess enthalpy in J/mol.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the existing model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_uniquac_excess_enthalpy(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);
```

**Example:**

Ideal example (include `<stdio.h>`):

```c
rm_activity_interaction lambda = {0};
lambda.n = 1;
double x[] = {1}, work[4], out[1];
rm_activity_error_detail detail;
rm_activity_uniquac model = {lambda, x, 1, x, 1};
int32_t code = rm_activity_uniquac_excess_enthalpy(&model, 320, x, 1, work, 4, out, &detail);
if (code == 0) printf("%g\n", out[0] + 0.0);
```

```text
0
```

### wilson_ln_gamma_dn

**Call:**

`rm_activity_wilson_ln_gamma_dn`

`int32_t status = rm_activity_wilson_ln_gamma_dn(&lambda, 320.0, x, n, work, work_len, out, out_len, &detail);`

Inputs are the existing caller-owned WILSON model, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

The result has n by n entries in row-major order: sum(x) times d ln(gamma_i)/dN_j, dimensionless.

Use at least 1 * n doubles of scratch. The output length must equal n * n. The `_f32` export takes float model inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

For an ideal one-component model, this example prints `0`.

```c
rm_activity_interaction lambda = {0};
lambda.n = 1;
double x[] = {1}, work[2], out[1];
rm_activity_error_detail detail;
int32_t status = rm_activity_wilson_ln_gamma_dt(&lambda, 320, x, 1, work, 2, out, 1, &detail);
if (status == 0) printf("%g\n", out[0] + 0.0);
```

```text
0
```

**In plain words:** Compute the composition derivative matrix.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `const rm_activity_interaction *` | none | Wilson interaction coefficients | See buffer lengths above |
| `t` | `double` | K | Temperature | Positive finite |
| `x` | `const double *` | none | Mole amounts | Nonnegative; finite positive sum |
| `x_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `work` | `double *` | none | Double scratch | See buffer lengths above |
| `work_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `out` | `double *` | none | Result buffer | See buffer lengths above |
| `out_len` | `size_t` | none | Number of entries | See buffer lengths above |
| `detail` | `rm_activity_error_detail *` | none | Caller-owned error details | Null allowed |

**Result:** Composition derivative matrix, dimensionless and row-major.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the existing model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_wilson_ln_gamma_dn(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

**Example:**

Ideal example (include `<stdio.h>`):

```c
rm_activity_interaction lambda = {0};
lambda.n = 1;
double x[] = {1}, work[4], out[1];
rm_activity_error_detail detail;
int32_t code = rm_activity_wilson_ln_gamma_dn(&lambda, 320, x, 1, work, 4, out, 1, &detail);
if (code == 0) printf("%g\n", out[0] + 0.0);
```

```text
0
```

### unifac_ln_gamma_dt

**Call:**

`rm_activity_unifac_ln_gamma_dt`

`int32_t status = rm_activity_unifac_ln_gamma_dt(&model, 330.0, x, n, work, work_len, out, out_len, &detail);`

Calculates the temperature derivatives of the activity logarithms with the UNIFAC model. Inputs are the caller-owned UNIFAC model, positive temperature in K, and nonnegative mole amounts with a positive finite sum.

The result is in 1/K: `n`.

Use at least `7 * g` doubles of scratch, with g the number of subgroups. Get the length with `rm_activity_unifac_dt_work_len`. The `_f32` export takes float inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Gives the change of each activity logarithm with temperature, for the original UNIFAC model.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | UNIFAC model parameters. The caller owns it. | Not null. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. It is always `double`. | Not null. At least `work_len` entries. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of the work length function. |
| `out` | `double *` | 1/K | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

**Result:** `out` receives `n` derivatives in 1/K, with the amounts held fixed. The function returns an `int32_t` status code. 0 means success.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the UNIFAC model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_unifac_ln_gamma_dt(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

**Example:**

```c
double work[32] = {0};
double out[2] = {0};
int32_t code = rm_activity_unifac_ln_gamma_dt(&unifac, 330, x, 2, work, 32, out, 2, NULL);
printf("%d", (int)code);
for (int i = 0; i < 2; i++) printf(" %.15g", out[i]);
printf("\n");
```

```text
0 -0.00191674987242258 -0.00126645886907484
```

### unifac_excess_enthalpy

**Call:**

`rm_activity_unifac_excess_enthalpy`

`int32_t status = rm_activity_unifac_excess_enthalpy(&model, 330.0, x, n, work, work_len, &result, &detail);`

Calculates the molar excess enthalpy with the UNIFAC model. Inputs are the caller-owned UNIFAC model, positive temperature in K, and nonnegative mole amounts with a positive finite sum.

The result is in J/mol: one value.

Use at least `7 * g` doubles of scratch, with g the number of subgroups. Get the length with `rm_activity_unifac_dt_work_len`. The `_f32` export takes float inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Gives the excess enthalpy of the mixture, for the original UNIFAC model.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | UNIFAC model parameters. The caller owns it. | Not null. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. It is always `double`. | Not null. At least `work_len` entries. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of the work length function. |
| `out` | `double *` | J/mol | Place for the excess enthalpy. The caller owns it. | Not null. One entry. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

**Result:** `*out` receives the molar excess enthalpy in J/mol. The function returns an `int32_t` status code. 0 means success.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic temperature derivative of the excess Gibbs energy: H = G - T dG/dT.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_unifac_excess_enthalpy(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);
```

**Example:**

```c
double work[32] = {0};
double out[1] = {0};
int32_t code = rm_activity_unifac_excess_enthalpy(&unifac, 330, x, 2, work, 32, out, NULL);
printf("%d", (int)code);
for (int i = 0; i < 1; i++) printf(" %.15g", out[i]);
printf("\n");
```

```text
0 1382.2299138403
```

### unifac_ln_gamma_dn

**Call:**

`rm_activity_unifac_ln_gamma_dn`

`int32_t status = rm_activity_unifac_ln_gamma_dn(&model, 330.0, x, n, work, work_len, out, out_len, &detail);`

Calculates the composition derivative matrix of the activity logarithms with the UNIFAC model. Inputs are the caller-owned UNIFAC model, positive temperature in K, and nonnegative mole amounts with a positive finite sum.

The result is in no unit: `n * n` values, row by row.

Use at least `6 * g` doubles of scratch, with g the number of subgroups. Get the length with `rm_activity_unifac_dn_work_len`. The `_f32` export takes float inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Gives how each activity logarithm changes with the amounts, for the original UNIFAC model.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | UNIFAC model parameters. The caller owns it. | Not null. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. It is always `double`. | Not null. At least `work_len` entries. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of the work length function. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n * n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

**Result:** `out` receives `n * n` numbers, row by row. No unit. The function returns an `int32_t` status code. 0 means success.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the UNIFAC model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_unifac_ln_gamma_dn(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

**Example:**

```c
double work[32] = {0};
double out[4] = {0};
int32_t code = rm_activity_unifac_ln_gamma_dn(&unifac, 330, x, 2, work, 32, out, 4, NULL);
printf("%d", (int)code);
for (int i = 0; i < 4; i++) printf(" %.15g", out[i]);
printf("\n");
```

```text
0 -1.95225818763107 1.30150545842071 1.30150545842071 -0.867670305613808
```

### unifac_dortmund_ln_gamma_dt

**Call:**

`rm_activity_unifac_dortmund_ln_gamma_dt`

`int32_t status = rm_activity_unifac_dortmund_ln_gamma_dt(&model, 330.0, x, n, work, work_len, out, out_len, &detail);`

Calculates the temperature derivatives of the activity logarithms with the Dortmund UNIFAC model. Inputs are the caller-owned UNIFAC model, positive temperature in K, and nonnegative mole amounts with a positive finite sum.

The result is in 1/K: `n`.

Use at least `7 * g` doubles of scratch, with g the number of subgroups. Get the length with `rm_activity_unifac_dt_work_len`. The `_f32` export takes float inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Gives the change of each activity logarithm with temperature, for the Dortmund UNIFAC model.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | UNIFAC model parameters. The caller owns it. | Not null. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. It is always `double`. | Not null. At least `work_len` entries. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of the work length function. |
| `out` | `double *` | 1/K | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

**Result:** `out` receives `n` derivatives in 1/K, with the amounts held fixed. The function returns an `int32_t` status code. 0 means success.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the UNIFAC model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_unifac_dortmund_ln_gamma_dt(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

**Example:**

```c
double work[32] = {0};
double out[2] = {0};
int32_t code = rm_activity_unifac_dortmund_ln_gamma_dt(&unifac, 330, x, 2, work, 32, out, 2, NULL);
printf("%d", (int)code);
for (int i = 0; i < 2; i++) printf(" %.15g", out[i]);
printf("\n");
```

```text
0 -0.00191674987242258 -0.00126645886907484
```

### unifac_dortmund_excess_enthalpy

**Call:**

`rm_activity_unifac_dortmund_excess_enthalpy`

`int32_t status = rm_activity_unifac_dortmund_excess_enthalpy(&model, 330.0, x, n, work, work_len, &result, &detail);`

Calculates the molar excess enthalpy with the Dortmund UNIFAC model. Inputs are the caller-owned UNIFAC model, positive temperature in K, and nonnegative mole amounts with a positive finite sum.

The result is in J/mol: one value.

Use at least `7 * g` doubles of scratch, with g the number of subgroups. Get the length with `rm_activity_unifac_dt_work_len`. The `_f32` export takes float inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Gives the excess enthalpy of the mixture, for the Dortmund UNIFAC model.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | UNIFAC model parameters. The caller owns it. | Not null. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. It is always `double`. | Not null. At least `work_len` entries. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of the work length function. |
| `out` | `double *` | J/mol | Place for the excess enthalpy. The caller owns it. | Not null. One entry. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

**Result:** `*out` receives the molar excess enthalpy in J/mol. The function returns an `int32_t` status code. 0 means success.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic temperature derivative of the excess Gibbs energy: H = G - T dG/dT.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_unifac_dortmund_excess_enthalpy(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);
```

**Example:**

```c
double work[32] = {0};
double out[1] = {0};
int32_t code = rm_activity_unifac_dortmund_excess_enthalpy(&unifac, 330, x, 2, work, 32, out, NULL);
printf("%d", (int)code);
for (int i = 0; i < 1; i++) printf(" %.15g", out[i]);
printf("\n");
```

```text
0 1382.2299138403
```

### unifac_dortmund_ln_gamma_dn

**Call:**

`rm_activity_unifac_dortmund_ln_gamma_dn`

`int32_t status = rm_activity_unifac_dortmund_ln_gamma_dn(&model, 330.0, x, n, work, work_len, out, out_len, &detail);`

Calculates the composition derivative matrix of the activity logarithms with the Dortmund UNIFAC model. Inputs are the caller-owned UNIFAC model, positive temperature in K, and nonnegative mole amounts with a positive finite sum.

The result is in no unit: `n * n` values, row by row.

Use at least `6 * g` doubles of scratch, with g the number of subgroups. Get the length with `rm_activity_unifac_dn_work_len`. The `_f32` export takes float inputs and outputs with double scratch.

Invalid model values, temperature, compositions or lengths fail with a nonzero status and caller-owned error detail. Nonfinite calculations report no value.

**In plain words:** Gives how each activity logarithm changes with the amounts, for the Dortmund UNIFAC model.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `const rm_activity_unifac *` | see structs | UNIFAC model parameters. The caller owns it. | Not null. |
| `t` | `double` | K | Temperature. | Finite and above 0. |
| `x` | `const double *` | mole amounts | Amount of each component. The caller owns it. | Not null. Each finite and 0 or more. Sum above 0. |
| `x_len` | `size_t` | entries | Number of entries in `x`. | Equals `n`. |
| `work` | `double *` | none | Scratch memory that you own. It is always `double`. | Not null. At least `work_len` entries. |
| `work_len` | `size_t` | entries | Number of entries in `work`. | At least the value of the work length function. |
| `out` | `double *` | none | Place for the result. The caller owns it. | Not null. `out_len` entries. |
| `out_len` | `size_t` | entries | Number of entries in `out`. | Equals `n * n`. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

**Result:** `out` receives `n * n` numbers, row by row. No unit. The function returns an `int32_t` status code. 0 means success.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** Analytic differentiation of the UNIFAC model.

Declaration (the `_f32` form uses float inputs and results, with double scratch):

```text
int32_t rm_activity_unifac_dortmund_ln_gamma_dn(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);
```

**Example:**

```c
double work[32] = {0};
double out[4] = {0};
int32_t code = rm_activity_unifac_dortmund_ln_gamma_dn(&unifac, 330, x, 2, work, 32, out, 4, NULL);
printf("%d", (int)code);
for (int i = 0; i < 4; i++) printf(" %.15g", out[i]);
printf("\n");
```

```text
0 -1.96220545497046 1.30813696998031 1.30813696998031 -0.872091313320206
```

### unifac_dt_work_len

**Call:**

`rm_activity_unifac_dt_work_len`

`int32_t status = rm_activity_unifac_dt_work_len(g, &length, &detail);`

Gives the scratch length for the UNIFAC temperature derivative functions: `7 * g` doubles, with g the number of subgroups. It has no `_f32` form.

**In plain words:** Gives the scratch length for the UNIFAC temperature derivative functions and the excess enthalpy.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `size_t` | count | Number of subgroups. | 1 or more. |
| `out` | `size_t *` | entries | Place for the count. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

**Result:** `*out` receives a `size_t`: `7 * g` doubles. The function returns an `int32_t` status code. 0 means success.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** It multiplies the number of subgroups by a fixed factor.

Declaration:

```text
int32_t rm_activity_unifac_dt_work_len(size_t g, size_t *out, rm_activity_error_detail *detail);
```

**Example:**

```c
size_t len = 0;
int32_t code = rm_activity_unifac_dt_work_len(3, &len, NULL);
printf("%d %zu\n", (int)code, len);
```

```text
0 21
```

### unifac_dn_work_len

**Call:**

`rm_activity_unifac_dn_work_len`

`int32_t status = rm_activity_unifac_dn_work_len(g, &length, &detail);`

Gives the scratch length for the UNIFAC composition derivative functions: `6 * g` doubles, with g the number of subgroups. It has no `_f32` form.

**In plain words:** Gives the scratch length for the UNIFAC composition derivative functions.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `size_t` | count | Number of subgroups. | 1 or more. |
| `out` | `size_t *` | entries | Place for the count. The caller owns it. | Not null. |
| `detail` | `rm_activity_error_detail *` | none | Place for the error detail. The caller owns it. | May be null. Then no detail is written. |

**Result:** `*out` receives a `size_t`: `6 * g` doubles. The function returns an `int32_t` status code. 0 means success.

**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.

**Method:** It multiplies the number of subgroups by a fixed factor.

Declaration:

```text
int32_t rm_activity_unifac_dn_work_len(size_t g, size_t *out, rm_activity_error_detail *detail);
```

**Example:**

```c
size_t len = 0;
int32_t code = rm_activity_unifac_dn_work_len(3, &len, NULL);
printf("%d %zu\n", (int)code, len);
```

```text
0 18
```

## Technical notes

For a microcontroller, install the `thumbv7em-none-eabihf` Rust target first, then:

```sh
cargo rustc --release -p ricemath-activity-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

Link `target/thumbv7em-none-eabihf/release/libricemath_activity_capi.a` with the firmware's
target linker and startup code, without `-ldl -lpthread -lm`. A firmware links only one
Rust static library. The freestanding panic handler spins forever. Panics are caught
and returned as codes only with `std`; invalid pointers are caller errors and cannot
be made safe by panic handling. `unsafe` is used only at the C boundary.

The gate builds the header with `python3 -I tools/gen_capi.py` and checks that the exported symbols equal the declared ones. It compiles the header as C99 and as C++11, runs a smoke test, and runs the examples of this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
