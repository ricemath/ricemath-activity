# ricemath-activity

Compute liquid activity coefficients (`ln gamma_i`, dimensionless), excess Gibbs energy
(`gE/(R T)`, dimensionless), and bubble and dew pressures in Rust for engineers and scientists
using Wilson, NRTL, UNIQUAC, UNIFAC, regular solution, Margules, van Laar and modified Raoult law.

## What you can compute

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a method.
The function index below covers the implemented API.

- [Compute Wilson, NRTL and UNIQUAC activity coefficients](docs/guide/activity-coefficients-wilson-nrtl-uniquac.md).
- [Compute original and Dortmund UNIFAC activity coefficients from groups](docs/guide/activity-coefficients-unifac-dortmund.md).
- [Compute regular solution and Flory-Huggins activity coefficients](docs/guide/activity-coefficients-regular-solution-flory-huggins.md).
- [Compute binary Margules and van Laar activity coefficients](docs/guide/activity-coefficients-margules-van-laar.md).
- [Compute bubble and dew pressure by modified Raoult law](docs/guide/bubble-dew-pressure-modified-raoult.md).

All model and group parameters come from the caller. No published parameter tables are included.

## Install and compute Wilson activity coefficients

The package is `ricemath-activity`; Rust imports use `ricemath_activity`.
Release 0.1.0 is implemented but has not been published to crates.io. Until the owner publishes,
use a local checkout; see the [release checklist](docs/release-checklist-0.1.md).
Add this dependency, adjusting the path to your checkout:

```toml
[dependencies]
ricemath-activity = { path = "../ricemath-activity" }
```

After publication, the registry dependency line will be `ricemath-activity = "0.1.0"`.
This example computes Wilson activity logarithms at 350 K with illustrative parameters.
Run it in a function returning `Result<(), ricemath_activity::Error>`:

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

The example runs in [tests/doc_examples.rs](tests/doc_examples.rs).
`ln_gamma` contains natural logarithms; exponentiate them to obtain activity coefficients.

## Function index

Every free function re-exported by [src/lib.rs](src/lib.rs) appears here.
`ln gamma_i` and `gE/(R T)` have no units. To obtain molar excess Gibbs energy in J/mol,
multiply `gE/(R T)` by `GAS_CONSTANT * T`, with `T` in K.
`x` and `y` are mole amounts, normalized internally; `x1` is a mole fraction.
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

## Handle errors and supply valid inputs

Functions return `Result<_, Error>`; `Error` is non-exhaustive.

- `Error::InvalidInput { name, reason }`: wrong lengths, NaN, infinity or an argument outside its rules.
  Checks follow the documented argument order; constructors check their fields when created.
- `Error::NoValue`: an intermediate or result cannot be represented as a finite value, including overflow.
- `Error::NotConverged { steps }`: `dew_pressure` fails to converge within `DEW_STEPS` (200) iterations.
  Bubble and dew functions propagate errors from the activity callback. Outputs are unspecified on error.

Temperatures must be greater than 0 K. Composition slices must have the model's component count,
finite nonnegative entries and a finite positive sum. A zero entry is allowed, including infinite dilution.
Binary `x1` must be in [0, 1]. All parameters must be finite. Regular solution volumes must be positive
(m³/mol) and solubility parameters nonnegative (Pa½). NRTL alpha values must be nonnegative;
UNIQUAC r and q must be positive. Van Laar parameters must both be zero or nonzero with the same sign.
Saturation pressures must be positive and use one common pressure unit at the model temperature.

`Interaction::new` takes row-major square tables with zero diagonals; an empty table means zero.
The shared form is `E(T) = ((a + b/T) + e ln T) + f T`: b is in K, f in K⁻¹,
and a and e are dimensionless with T expressed in K. The model determines the meaning of E.
`Groups::new` checks positive R and Q, main-group indices, and nonnegative whole subgroup counts;
each component must contain a group. All parameters must suit the mixture and temperature;
the numerical input checks do not establish a model's physical validity.

For n components, activity output slices have exactly n entries. Supply at least
`WILSON_WORK * n`, `NRTL_WORK * n` or `UNIQUAC_WORK * n` f64 scratch entries for those
activity functions. Both UNIFAC variants require `unifac_work_len(n, g)` f64 entries for either output.
Dew pressure requires n scratch entries of the input float type. The crate allocates no memory.

The sealed `Float` trait supports `f32` and `f64`. Both compute in f64 and round outputs to the chosen
type; f32 is not a separate single-precision algorithm. Transcendental math uses `libm`.
For `no_std`, add `default-features = false` to the dependency entry. See the
[module docs](src/lib.rs), [specifications](spec/) and [design rules](PLAN.md) for argument details.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers 20 numerical functions for both float types:
2,651 f64 rows (292 error rows) and 2,643 f32 rows (296 error rows).
Route O compares against a 60-digit mpmath oracle; route S checks thermodynamic identities at 250 digits during generation.
Route P tests identities, ideal limits, composition scaling and permutations, and float rounding in Rust.
Report `worst` values are errors in units of `eps * scale` over successful fixtures; scale is `max(abs(reference), 1)` for ln gamma and excess energy, and `abs(reference)` for pressures and fractions (zero must be exact).
These are measured fixture errors, not bounds over all inputs; no independent-library route X is present. See [validation routes](PLAN.md#sources-and-validation-routes).

## C library

The C library provides 18 model functions in f64 and f32, with the bits of the Rust result, and `unifac_work_len`. It adds no `bubble_pressure` or `dew_pressure`, and no module-qualified derivative functions (such as `nrtl::nrtl_ln_gamma_dn`), which only the Rust crate offers. These bindings are present in the repository, not published; parameters stay caller-owned and no parameter database is included.
The functions return stateless error codes with optional caller-owned error details; `unsafe` is used only at the C boundary.
The library is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `activity`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
- MATLAB/Octave functions call the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).

## JavaScript and WebAssembly

A WebAssembly module and an ES-module wrapper in `wasm/` call the same core from JavaScript, in f64 and f32.
The module and the wrapper are not published; see [docs/wasm.md](docs/wasm.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## Python

The `pyrmathactivity` package in `python/` uses ctypes to call the C library.
The PyPI package is `pyrmathactivity` (platform wheels with the C library inside); see [docs/python.md](docs/python.md).

## Perl

The `Math::RiceMath::Activity` dist in `perl/` uses FFI::Platypus to call the C library.
It is not on CPAN; see [docs/perl.md](docs/perl.md).

## Citations and licence

The recorded citations below all have `read: none` and `locator: missing`: the seed recalled the equations
and did not read the papers or book. This README preserves that state; see [provenance](PROVENANCE.md)
and each linked specification. No parameter tables or other libraries' source code were used.

- [Wilson](spec/wilson.yaml): G. M. Wilson (1964), *Vapor-liquid equilibrium. XI. A new expression for the excess free energy of mixing*.
- [NRTL](spec/nrtl.yaml): H. Renon and J. M. Prausnitz (1968), *Local compositions in thermodynamic excess functions for liquid mixtures*.
- [UNIQUAC](spec/uniquac.yaml): D. S. Abrams and J. M. Prausnitz (1975), *Statistical thermodynamics of liquid mixtures: a new expression for the excess Gibbs energy of partly or completely miscible systems*.
- [Original UNIFAC](spec/unifac.yaml): A. Fredenslund, R. L. Jones and J. M. Prausnitz (1975), *Group-contribution estimation of activity coefficients in nonideal liquid mixtures*.
- [Dortmund UNIFAC](spec/unifac_dortmund.yaml): U. Weidlich and J. Gmehling (1987), *A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity*.
- [Regular solution and Flory–Huggins](spec/regular.yaml): J. H. Hildebrand and R. L. Scott, *The Solubility of Nonelectrolytes*; P. J. Flory (1942); M. L. Huggins (1942).
- [Binary models](spec/binary.yaml): M. Margules (1895); J. J. van Laar (1910), two-parameter forms.
- [Modified Raoult law](spec/vle.yaml): textbook relation for an ideal vapor and liquid activity coefficients; no source text read.

Licence: `MIT OR Apache-2.0`, as stated in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
