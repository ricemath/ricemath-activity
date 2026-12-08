# pyrmathactivity

`pyrmathactivity` calculates liquid activity coefficients and excess Gibbs energy.
It also calculates bubble and dew pressures by the modified Raoult law.
It is for engineers and scientists who write Python.
The models are Wilson, NRTL, UNIQUAC, original and Dortmund UNIFAC, regular solution, Margules and van Laar.
You supply all model and group parameters, because the package has no parameter tables.

## Install

```sh
pip install pyrmathactivity
```

You need Python 3.11 or newer.
There are wheels for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows x64

A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-activity/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-activity/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-activity/blob/main/docs/python-notes.md).

## Example

This example uses the Wilson model at 350 K.
The parameters are examples only. Use parameters that fit your mixture.

```python
import pyrmathactivity as activity

interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
x = [0.4, 0.6]  # mole amounts
work, out = [0.0, 0.0], [0.0, 0.0]
ln_gamma = activity.wilson_ln_gamma(interaction, 350, x, work, out)
print(f"ln gamma: {ln_gamma[0]:.6f} {ln_gamma[1]:.6f}")
ge = activity.wilson_gibbs_excess(interaction, 350, x)
print(f"gE/(R T): {ge:.6f}")
```

Output:

```text
ln gamma: 0.496197 0.208491
gE/(R T): 0.323574
```

## What you can calculate

`ln gamma` and `gE/(R T)` have no units. Temperature is in K.
Each numerical function also has an `_f32` form, for example `wilson_ln_gamma_f32`.

- Wilson: `wilson_ln_gamma`, `wilson_gibbs_excess`.
- NRTL: `nrtl_ln_gamma`, `nrtl_gibbs_excess`, `nrtl_ln_gamma_dn` (mole number derivatives).
- UNIQUAC: `uniquac_ln_gamma`, `uniquac_gibbs_excess`, `uniquac_ln_gamma_dn` (mole number derivatives).
- Original UNIFAC: `unifac_ln_gamma`, `unifac_gibbs_excess`.
- Dortmund UNIFAC: `unifac_dortmund_ln_gamma`, `unifac_dortmund_gibbs_excess`.
- UNIFAC scratch length: `unifac_work_len`.
- Regular solution: `regular_ln_gamma`, `regular_gibbs_excess`, `regular_ln_gamma_dn`.
- Regular solution with Flory-Huggins term: `regular_flory_huggins_ln_gamma`,
  `regular_flory_huggins_gibbs_excess`, `regular_flory_huggins_ln_gamma_dn`.
- Binary Margules: `margules_ln_gamma`, `margules_gibbs_excess`, `margules_ln_gamma_dx`,
  `margules_stability`.
- Binary van Laar: `van_laar_ln_gamma`, `van_laar_gibbs_excess`, `van_laar_ln_gamma_dx`,
  `van_laar_stability`.
- Bubble and dew pressure: `bubble_pressure`, `dew_pressure`.

The classes `Interaction` and `Groups` hold the model inputs.
The [Python guide](https://github.com/ricemath/ricemath-activity/blob/main/docs/python.md) gives the arguments.

## Errors and number types

All numerical errors are subclasses of `ActivityError`:

- `InvalidInputError` (also a `ValueError`): an input breaks its rules.
- `NoValueError` (also an `ArithmeticError`): a value is not finite.
- `NotConvergedError` (also an `ArithmeticError`): `dew_pressure` does not converge in 200 iterations.
- `NullPointerError` (also a `ValueError`): the native library got a null pointer.
- `PanicError`: the native code stopped with a panic.
- `UnknownError`: the error kind is unknown.

An error has `status`, `kind` (`ErrorKind`), `kind_name`, `name`, `reason` and `position`.
`LibraryNotFoundError` (an `OSError`) shows that the native library did not load.

Pass numbers as Python `float` or `int` values.
Plain functions use f64 inputs and results.
`_f32` functions narrow the inputs to f32, calculate in f64 and round the outputs to f32.
Python shows both as `float`. Supply mutable lists for output and scratch arguments.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-activity/blob/main/docs/validation-report.json)
covers 20 numerical functions for the two float types.
It has 2,651 f64 rows (292 error rows) and 2,643 f32 rows (296 error rows).
The tests compare the results with a 60-digit mpmath oracle and check thermodynamic identities.
The `worst` values are measured errors in units of `eps * scale`.
They are not bounds for all inputs. No test compares with an independent library.

## Rust core

The package calls the Rust crate [`ricemath-activity`](https://crates.io/crates/ricemath-activity).
A wheel holds a compiled module of this core.
It also holds the C library of the core for use through `ctypes`.

## Licence

`MIT OR Apache-2.0`
