# ricemath-activity

This crate calculates liquid activity coefficients (`ln gamma_i`, dimensionless) and excess Gibbs energy
(`gE/(R T)`, dimensionless). It also calculates bubble and dew pressures by the modified Raoult law.
It is for engineers and scientists who write Rust.
The models are Wilson, NRTL, UNIQUAC, original and Dortmund UNIFAC, regular solution, Margules and van Laar.

- `no_std`: disable the default feature `std`.
- No memory allocation: the caller supplies all scratch slices.
- No unsafe code (`#![forbid(unsafe_code)]`).
- `f32` and `f64` through the sealed `Float` trait.
- The same bits on every platform: all transcendental math uses `libm`.
- All model and group parameters come from the caller. The crate has no published parameter tables.

## Install

```sh
cargo add ricemath-activity
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-activity = "0.1"
```

For `no_std`, add `default-features = false` to the dependency entry.
The package name is `ricemath-activity`. Rust code imports `ricemath_activity`.

## Example

This example calculates Wilson activity logarithms at 350 K with example parameters.
Run it in a function that returns `Result<(), ricemath_activity::Error>`:

```rust
use ricemath_activity::{Interaction, WILSON_WORK, wilson_ln_gamma};
// Example parameters; replace them with parameters fitted for your mixture.
let a = [0.0_f64, -0.3, 0.2, 0.0];
let lambda = Interaction::new(2, &a, &[], &[], &[])?;
let x = [0.4, 0.6];
let mut work = [0.0; WILSON_WORK * 2];
let mut ln_gamma = [0.0; 2];
wilson_ln_gamma(&lambda, 350.0, &x, &mut work, &mut ln_gamma)?;
assert!(ln_gamma.iter().all(|value| value.is_finite()));
Ok::<(), ricemath_activity::Error>(())
```

The test [tests/doc_examples.rs](tests/doc_examples.rs) runs this example.
`ln_gamma` holds natural logarithms. Use `exp` to get the activity coefficients.

## What you can calculate

To select a method, use the [guide index and “Which function do I need?” map](docs/guide/index.md).

- [Calculate Wilson, NRTL and UNIQUAC activity coefficients](docs/guide/activity-coefficients-wilson-nrtl-uniquac.md).
- [Calculate original and Dortmund UNIFAC activity coefficients from groups](docs/guide/activity-coefficients-unifac-dortmund.md).
- [Calculate regular solution and Flory-Huggins activity coefficients](docs/guide/activity-coefficients-regular-solution-flory-huggins.md).
- [Calculate binary Margules and van Laar activity coefficients](docs/guide/activity-coefficients-margules-van-laar.md).
- [Calculate bubble and dew pressure by the modified Raoult law](docs/guide/bubble-dew-pressure-modified-raoult.md).

## Function index

This table shows every free function that [src/lib.rs](src/lib.rs) re-exports.
`ln gamma_i` and `gE/(R T)` have no units. To get the molar excess Gibbs energy in J/mol,
multiply `gE/(R T)` by `GAS_CONSTANT * T`, with `T` in K.
`x` and `y` are mole amounts. The functions normalize them. `x1` is a mole fraction.
`r`, `q`, group parameters and interaction values `E` are dimensionless.

| Function | Output (units) | Main inputs (units) | Note |
|---|---|---|---|
| `wilson_ln_gamma` | Writes `ln gamma_i` (dimensionless) | `ln Lambda = E` (dimensionless), T (K), x (mole amounts) | Wilson; caller work slice. |
| `wilson_gibbs_excess` | `gE/(R T)` (dimensionless) | `ln Lambda = E` (dimensionless), T (K), x (mole amounts) | Wilson; no work slice. |
| `nrtl_ln_gamma` | Writes `ln gamma_i` (dimensionless) | tau, alpha (dimensionless), T (K), x (mole amounts) | Renon–Prausnitz NRTL; caller work slice. |
| `nrtl_gibbs_excess` | `gE/(R T)` (dimensionless) | tau, alpha (dimensionless), T (K), x (mole amounts) | NRTL; no work slice. |
| `uniquac_ln_gamma` | Writes `ln gamma_i` (dimensionless) | ln tau, r, q (dimensionless), T (K), x (mole amounts) | Abrams–Prausnitz UNIQUAC; z = 10; caller work slice. |
| `uniquac_gibbs_excess` | `gE/(R T)` (dimensionless) | ln tau, r, q (dimensionless), T (K), x (mole amounts) | UNIQUAC; no work slice. |
| `unifac_ln_gamma` | Writes `ln gamma_i` (dimensionless) | Groups, ln psi (dimensionless), T (K), x (mole amounts) | Original UNIFAC; caller work slice. |
| `unifac_gibbs_excess` | `gE/(R T)` (dimensionless) | Groups, ln psi (dimensionless), T (K), x (mole amounts) | Original UNIFAC; caller work slice. |
| `unifac_dortmund_ln_gamma` | Writes `ln gamma_i` (dimensionless) | Groups, ln psi (dimensionless), T (K), x (mole amounts) | Weidlich–Gmehling modified UNIFAC; caller work slice. |
| `unifac_dortmund_gibbs_excess` | `gE/(R T)` (dimensionless) | Groups, ln psi (dimensionless), T (K), x (mole amounts) | Dortmund UNIFAC; caller work slice. |
| `unifac_work_len` | Scratch length (`usize`, f64 entry count) | n components, g subgroups (counts) | `3 * g + n`; original and Dortmund UNIFAC. |
| `regular_ln_gamma` | Writes `ln gamma_i` (dimensionless) | v (m³/mol), delta (Pa½), T (K), x (mole amounts) | Scatchard–Hildebrand regular solution; no work slice. |
| `regular_gibbs_excess` | `gE/(R T)` (dimensionless) | v (m³/mol), delta (Pa½), T (K), x (mole amounts) | Regular solution; no work slice. |
| `regular_flory_huggins_ln_gamma` | Writes `ln gamma_i` (dimensionless) | v (m³/mol), delta (Pa½), T (K), x (mole amounts) | Regular solution plus Flory–Huggins term; no work slice. |
| `regular_flory_huggins_gibbs_excess` | `gE/(R T)` (dimensionless) | v (m³/mol), delta (Pa½), T (K), x (mole amounts) | Includes Flory–Huggins term; no work slice. |
| `margules_ln_gamma` | `[ln gamma_1, ln gamma_2]` (dimensionless) | a12, a21, x1 (dimensionless) | Two-parameter binary Margules. |
| `margules_gibbs_excess` | `gE/(R T)` (dimensionless) | a12, a21, x1 (dimensionless) | Two-parameter binary Margules. |
| `van_laar_ln_gamma` | `[ln gamma_1, ln gamma_2]` (dimensionless) | a12, a21, x1 (dimensionless) | Binary van Laar. |
| `van_laar_gibbs_excess` | `gE/(R T)` (dimensionless) | a12, a21, x1 (dimensionless) | Binary van Laar. |
| `bubble_pressure` | Pressure (psat unit); writes vapor mole fractions (dimensionless) | psat (one pressure unit), liquid x (mole amounts), ln gamma callback (dimensionless) | Modified Raoult law; ideal vapor. |
| `dew_pressure` | Pressure (psat unit); writes liquid mole fractions (dimensionless) | psat (one pressure unit), vapor y (mole amounts), ln gamma callback (dimensionless) | Modified Raoult law; successive substitution. |

The modules also have module-qualified derivative functions, for example `nrtl::nrtl_ln_gamma_dn`.
See the [module docs](src/lib.rs) for them.

## Errors and valid inputs

The functions return `Result<_, Error>`. `Error` is non-exhaustive.

- `Error::InvalidInput { name, reason }`: a wrong length, NaN, infinity, or an argument outside its rules.
  The checks follow the documented argument order. Constructors check their fields when they make the value.
- `Error::NoValue`: an intermediate value or a result is not a finite value, for example after an overflow.
- `Error::NotConverged { steps }`: `dew_pressure` does not converge in `DEW_STEPS` (200) iterations.
  The bubble and dew functions return the errors of the activity callback. After an error, the outputs are unspecified.

Temperatures must be more than 0 K. A composition slice must have the component count of the model.
Its entries must be finite and not negative, and their sum must be finite and positive.
A zero entry is permitted, which includes infinite dilution. Binary `x1` must be in [0, 1].
All parameters must be finite. Regular solution volumes must be positive (m³/mol).
Solubility parameters must not be negative (Pa½). NRTL alpha values must not be negative.
UNIQUAC r and q must be positive. The two van Laar parameters must both be zero, or nonzero with the same sign.
Saturation pressures must be positive. They must use one common pressure unit at the model temperature.

`Interaction::new` takes row-major square tables with zero diagonals. An empty table means zero.
The shared form is `E(T) = ((a + b/T) + e ln T) + f T`. b is in K and f is in K⁻¹.
a and e are dimensionless, with T in K. The model sets the meaning of E.
`Groups::new` checks positive R and Q, the main-group indices, and whole subgroup counts that are not negative.
Each component must contain a group. All parameters must suit the mixture and the temperature.
The numerical input checks do not show that a model is physically valid.

For n components, activity output slices have exactly n entries. Supply a minimum of
`WILSON_WORK * n`, `NRTL_WORK * n` or `UNIQUAC_WORK * n` f64 scratch entries for those activity functions.
Both UNIFAC variants need `unifac_work_len(n, g)` f64 entries for each output.
Dew pressure needs n scratch entries of the input float type.

## Number types

The sealed `Float` trait supports `f32` and `f64`. Both types calculate in f64 and round the outputs
to the selected type. f32 is not a separate single-precision algorithm.
For the argument details, see the [module docs](src/lib.rs), the [specifications](spec/) and the [design rules](PLAN.md).

## Accuracy and validation

[The validation report](docs/validation-report.json) covers 20 numerical functions for the two float types:
2,651 f64 rows (292 error rows) and 2,643 f32 rows (296 error rows).
Route O compares the results with a 60-digit mpmath oracle.
Route S checks thermodynamic identities at 250 digits when it makes the fixtures.
Route P tests identities, ideal limits, composition scaling, permutations and float rounding in Rust.
The `worst` values of the report are errors in units of `eps * scale` over the successful fixtures.
For ln gamma and excess energy, scale is `max(abs(reference), 1)`.
For pressures and fractions, scale is `abs(reference)`, and a zero must be exact.
These numbers are measured fixture errors, not bounds over all inputs.
No route X compares with an independent library. See [validation routes](PLAN.md#sources-and-validation-routes).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathactivity`).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over the Rust core, with f64 and f32 functions.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module of the Rust core with a JavaScript wrapper.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).
Install from npm with `npm install @ricemath/activity`.

The `pyrmathactivity` package in `python/` uses ctypes to call the C library.
The PyPI package is `pyrmathactivity` (platform wheels with the C library inside); see [docs/python.md](docs/python.md).

### Go

The repository of this crate also contains a complete port for Go (package `activity`, standard library only).
Status: complete, not yet published. After the first tag `go/v0.1.1`, install with `go get ricemath.com/activity@latest`. Documentation: https://pkg.go.dev/ricemath.com/activity and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Activity`).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly module.
Status: partial. The bubble and dew pressure functions have no Excel form. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows.
Status: partial. The bubble and dew pressure functions have no worksheet function. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through a MEX gateway.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

All the recorded citations below have `read: none` and `locator: missing`.
The equations come from memory; nobody read the papers or the book for them.
This README keeps that state. See [provenance](PROVENANCE.md) and each linked specification.
No parameter tables and no source code of other libraries were used.

- [Wilson](spec/wilson.yaml): G. M. Wilson (1964), *Vapor-liquid equilibrium. XI. A new expression for the excess free energy of mixing*.
- [NRTL](spec/nrtl.yaml): H. Renon and J. M. Prausnitz (1968), *Local compositions in thermodynamic excess functions for liquid mixtures*.
- [UNIQUAC](spec/uniquac.yaml): D. S. Abrams and J. M. Prausnitz (1975), *Statistical thermodynamics of liquid mixtures: a new expression for the excess Gibbs energy of partly or completely miscible systems*.
- [Original UNIFAC](spec/unifac.yaml): A. Fredenslund, R. L. Jones and J. M. Prausnitz (1975), *Group-contribution estimation of activity coefficients in nonideal liquid mixtures*.
- [Dortmund UNIFAC](spec/unifac_dortmund.yaml): U. Weidlich and J. Gmehling (1987), *A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity*.
- [Regular solution and Flory–Huggins](spec/regular.yaml): J. H. Hildebrand and R. L. Scott, *The Solubility of Nonelectrolytes*; P. J. Flory (1942); M. L. Huggins (1942).
- [Binary models](spec/binary.yaml): M. Margules (1895); J. J. van Laar (1910), two-parameter forms.
- [Modified Raoult law](spec/vle.yaml): textbook relation for an ideal vapor and liquid activity coefficients; no source text read.

The licence is `MIT OR Apache-2.0`, as [Cargo.toml](Cargo.toml) states.
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
