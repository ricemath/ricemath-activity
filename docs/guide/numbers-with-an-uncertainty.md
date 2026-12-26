# Use numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

You can use the whole library with plain numbers. This page is for the case that you have a measured number and you want to know how sure the result is.

## When to use it

Use it when an input is a measurement or a fitted value, and you know how far it can be wrong. You give the number and its standard deviation. The library gives the result and its standard deviation.

The standard deviation (`std_dev`) says how far the number is likely to be from the true value. It has the unit of the number. For a temperature it is a difference. A `std_dev` of 0 means that the number is exact. The library gives an error that names `std_dev` when it is negative, infinite or NaN.

The functions that take real numbers and return a number or a few numbers have an uncertain form: Margules, Van Laar, Debye-Hueckel, Davies and Pitzer. The functions that take arrays say so in the [function pages](../pages/functions.md). Charges and counts are whole numbers and stay exact.

## Without uncertainty nothing changes

The plain call has the same name, the same arguments, the same result type and the same result bits as before. It is not slower. It needs no new argument and nothing more to install. You can ignore this page and your programs work as they did.

To add an uncertainty later, change each real input to one measured number: a value and a `std_dev`, in the order of the plain function. The name of the function stays the same, or has a short suffix in Go (`U`), Excel (`_U`), COBOL and Rust (`_u`).

## One worked example

The function is `margules_gibbs_excess`. It gives the excess Gibbs energy of a two-liquid mixture divided by `R T`. The plain call comes first, and the call with an uncertainty is below it.

**Rust, plain**

<!-- example: plain -->
```rust
let g = margules_gibbs_excess(1.3_f64, 0.7, 0.35)?;
let line = format!("gE/(R T) = {g:.6}");
```

It gives:

```text
gE/(R T) = 0.247975
```

**Rust, with an uncertainty**

<!-- example: uncertain -->
```rust
let a12 = Measured::new(1.3_f64, 0.01).unwrap();
let a21 = Measured::new(0.7, 0.01).unwrap();
let x1 = Measured::new(0.35, 0.005).unwrap();
let r = margules_gibbs_excess_u(a12, a21, x1).unwrap();
let line = format!("gE/(R T) = {:.6} +/- {:.6}", r.value, r.std_dev);
```

It gives:

```text
gE/(R T) = 0.247975 +/- 0.001931
```

The value is the same as in the plain call. The second number is the standard deviation of the result. The Rust code above is checked by the tests, and the text that it prints is the text on this page.

The same pair in the other languages. The first block of each pair is the plain call.

| Language | Plain | With an uncertainty |
|---|---|---|
| Python | `margules_gibbs_excess(1.3, 0.7, 0.35)` | `margules_gibbs_excess(Uncertain(1.3, 0.01), Uncertain(0.7, 0.01), Uncertain(0.35, 0.005))` |
| Java | `Activity.margulesGibbsExcess(1.3, 0.7, 0.35)` | `Activity.margulesGibbsExcess(new Measured(1.3, 0.01), new Measured(0.7, 0.01), new Measured(0.35, 0.005))` |
| C# | `ActivityApi.MargulesGibbsExcess(1.3, 0.7, 0.35)` | `ActivityApi.MargulesGibbsExcess(new Measured(1.3, 0.01), new Measured(0.7, 0.01), new Measured(0.35, 0.005))` |
| R | `margules_gibbs_excess(1.3, 0.7, 0.35)` | `margules_gibbs_excess(measured(1.3, 0.01), measured(0.7, 0.01), measured(0.35, 0.005))` |
| JavaScript | `margulesGibbsExcess({ a12: 1.3, a21: 0.7, x1: 0.35 })` | `margulesGibbsExcess({ a12: { value: 1.3, stdDev: 0.01 }, a21: { value: 0.7, stdDev: 0.01 }, x1: { value: 0.35, stdDev: 0.005 } })` |
| Perl | `margules_gibbs_excess(1.3, 0.7, 0.35)` | `margules_gibbs_excess({ value => 1.3, std_dev => 0.01 }, { value => 0.7, std_dev => 0.01 }, { value => 0.35, std_dev => 0.005 })` |
| MATLAB | `margules_gibbs_excess(1.3, 0.7, 0.35)` | `margules_gibbs_excess(struct('value', 1.3, 'std_dev', 0.01), struct('value', 0.7, 'std_dev', 0.01), struct('value', 0.35, 'std_dev', 0.005))` |

In JavaScript, Perl and MATLAB the inputs count as independent. If they are not, use the gradient that the result holds, with your own correlation matrix.

Each language page has the full example, the result type and the checked output: [Python](../../python/README.md), [Java](../../java/README.md), [C#](../../csharp/README.md), [R](../../r/README.md), [JavaScript](../../wasm/js/README.md), [Perl](../perl.md), [MATLAB](../matlab.md) and [Excel](../excel.md).

## A warning near a limit

An input has a range, for example `x1` is from 0 to 1. When the value plus or minus 2 standard deviations leaves the range, you get the full result and a warning `near_limit` that names the input. It is not a failure. A value outside the range is an error, as in the plain call.

<!-- example: warning -->
```rust
let a12 = Measured::new(1.3_f64, 0.01).unwrap();
let a21 = Measured::new(0.7, 0.01).unwrap();
let x1 = Measured::new(0.99, 0.01).unwrap();
let r = margules_gibbs_excess_u(a12, a21, x1).unwrap();
let w = r.warning.unwrap();
let line = format!("{:.6} +/- {:.6}, warning: {w}", r.value, r.std_dev);
```

It gives:

```text
0.006989 +/- 0.006979, warning: near_limit: x1
```

In Python, R, Perl and MATLAB the warning is a language warning, and in JavaScript, Java and C# it is a list of warnings in the result. At a corner of a function (a place where the formula changes but the value does not jump) the result is given with the larger of the two standard deviations, and the warning.

## An output that is unavailable

Where a slope has no single value, an output has no correct standard deviation. That output is unavailable, and the reason is given. The other outputs are normal. A function with one output gives an error then. Never trust a `+/-` that the library does not give.

<!-- example: unavailable -->
```rust
let a = Measured::new(0.0_f64, 0.1).unwrap();
let x1 = Measured::new(0.5, 0.01).unwrap();
let error = van_laar_gibbs_excess_u(a, a, x1).unwrap_err();
let line = format!("error: {error}");
```

It gives:

```text
error: unavailable: no single finite slope with respect to a12
```

What to do: move the nominal value away from the place, make its `std_dev` smaller, or use the plain call and your own check of the range.

## Correlated inputs

The library takes the inputs as independent when you give none. When two inputs are linked, give a correlation matrix: a square table with 1 on the diagonal and the correlation of each pair elsewhere. The variance of the result is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`, with `g` the partial derivatives, `u` the standard deviations and `r` the matrix. In Rust use the `_propagate` form; it also gives the gradient. In JavaScript, Perl and MATLAB use the gradient of the result with your own matrix.

## The method is first order

The standard deviation of the result uses the slope at the nominal point. It is a good guide when the standard deviations are small compared with the range over which the function curves. When they are large, the true spread can differ. Then calculate the result at a few points of your own.

## Release notes

- This page is new. The plain calls did not change.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The Rust type `Measured` (and `Uncertain`, `Warning`, `Unavailable`) is shared by the ricemath libraries: it is the type of `ricemath-core`, so a measured value of another ricemath library goes into a `_u` function with no conversion.
