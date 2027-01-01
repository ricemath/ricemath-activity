# pyrmathactivity

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

`pyrmathactivity` is a Python package for the thermodynamics of liquid mixtures.

Real liquid mixtures do not behave like simple blends. Alcohol and water, for example, pull on each other, and this changes how easily each one turns to vapour. This library gives you numbers that describe this effect. The numbers are called activity coefficients. Chemical engineers use them to design stills, to plan solvent mixes and to check lab results. You give the library a mixture and a temperature, and it tells you how far each liquid is from ideal behaviour. For example, you can ask about a mix of 30 parts ethanol and 70 parts water at 330 K. The library gives you one number for each liquid, and from these you can find the pressure at which the mix starts to boil. The library holds no chemical data. You bring your own parameters.

The package also gives the excess Gibbs energy of a mixture, and the bubble and dew pressures by the modified Raoult law.
The models are Wilson, NRTL, UNIQUAC, original and Dortmund UNIFAC, regular solution, Margules and Van Laar.
You supply all model and group parameters, because the package has no parameter tables.
You do not need to know Rust. The package has type hints and no runtime dependency.

## Install

```sh
pip install pyrmathactivity
```

Then import the package:

```python
import pyrmathactivity as activity
```

- You need Python 3.11 or newer.
- Release 0.1.1 is on PyPI.
- There are wheels for Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows x64.
- A wheel has no runtime dependency.

| Platform | Package | State |
| --- | --- | --- |
| Linux x86_64 and aarch64, macOS, Windows | abi3 wheel (Python 3.11 or newer) | on PyPI |
| Other systems that have Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel built with the feature `free-threaded` | built by the workflow, not on PyPI yet |

Read the [install guide](https://github.com/ricemath/ricemath-activity/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-activity/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-activity/blob/main/docs/python-notes.md).
For a build from source, and for details of the binding, read the [Python guide](https://github.com/ricemath/ricemath-activity/blob/main/docs/python.md).

## Quick start

This program uses the Wilson model at 350 K. The parameters are examples only. Use parameters that fit your mixture.
The list `x` holds the amounts of the two components. The lists `work` and `out` are lists that the function fills.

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

This program shows an error. The mole fraction `x1` must be from 0 to 1, so the call raises `InvalidInputError`.

```python
import pyrmathactivity as activity

try:
    activity.margules_ln_gamma(0.5, 0.8, 2.0)
except activity.InvalidInputError as error:
    print(f"{error.kind_name}: {error.name}: {error.reason}")
    print(f"position {error.position}")
```

Output:

```text
invalid_input: x1: must be between 0 and 1 inclusive
position 2
```

## Uncertain numbers

Plain calls do not change. A function of the Margules, Van Laar, Debye-Hueckel, Davies and Pitzer
groups also takes a measured number (an object with `nominal` and `std_dev`) for each real input:

```python
import pyrmathactivity as activity

plain = activity.margules_ln_gamma(1.3, 0.7, 0.35)
print(type(plain).__name__)
```

Output:

```text
tuple
```

The measured call has one change per input (here `Uncertain` is any class with these attributes):

```text
measured = activity.margules_ln_gamma(Uncertain(1.3, 0.01), 0.7, 0.35)
```

The value of the measured result has the bits of the plain result. See `docs/python.md`.

The [guide](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md) has the details.

## Functions

Each function has its own section below. `ln gamma` is the natural logarithm of the activity coefficient. `gE/(R T)` is the excess Gibbs energy divided by the gas constant `R` and the temperature `T`. Temperature is in K.
Each function also has an `_f32` form, for example `wilson_ln_gamma_f32`. It has the same arguments and result. It narrows the inputs to f32, calculates in f64 and rounds the outputs to f32. Python shows both as `float`.

Input classes: [`Interaction`](#interaction), [`Groups`](#groups).

- Electrolytes: [`dhll_ln_gamma`](#dhll_ln_gamma), [`edh_ln_gamma`](#edh_ln_gamma), [`davies_ln_gamma`](#davies_ln_gamma), [`pitzer_ln_gamma`](#pitzer_ln_gamma), [`pitzer_osmotic_coefficient`](#pitzer_osmotic_coefficient)
- Wilson: [`wilson_ln_gamma`](#wilson_ln_gamma), [`wilson_gibbs_excess`](#wilson_gibbs_excess), [`wilson_ln_gamma_dn`](#wilson_ln_gamma_dn), [`wilson_ln_gamma_dt`](#wilson_ln_gamma_dt), [`wilson_excess_enthalpy`](#wilson_excess_enthalpy)
- NRTL: [`nrtl_ln_gamma`](#nrtl_ln_gamma), [`nrtl_gibbs_excess`](#nrtl_gibbs_excess), [`nrtl_ln_gamma_dn`](#nrtl_ln_gamma_dn), [`nrtl_ln_gamma_dt`](#nrtl_ln_gamma_dt), [`nrtl_excess_enthalpy`](#nrtl_excess_enthalpy)
- UNIQUAC: [`uniquac_ln_gamma`](#uniquac_ln_gamma), [`uniquac_gibbs_excess`](#uniquac_gibbs_excess), [`uniquac_ln_gamma_dn`](#uniquac_ln_gamma_dn), [`uniquac_ln_gamma_dt`](#uniquac_ln_gamma_dt), [`uniquac_excess_enthalpy`](#uniquac_excess_enthalpy)
- Original UNIFAC: [`unifac_work_len`](#unifac_work_len), [`unifac_ln_gamma`](#unifac_ln_gamma), [`unifac_gibbs_excess`](#unifac_gibbs_excess)
- UNIFAC derivatives (original and Dortmund): `unifac_ln_gamma_dt`, `unifac_excess_enthalpy`, `unifac_ln_gamma_dn`, `unifac_dortmund_ln_gamma_dt`, `unifac_dortmund_excess_enthalpy`, `unifac_dortmund_ln_gamma_dn`. They take `(groups, psi, t, x, work[, out])`; the `_f32` forms have the same arguments. `work` needs `unifac_dt_work_len(g)` or `unifac_dn_work_len(g)` entries; `out` has `n` entries (`n * n` for `_dn`).
- Dortmund UNIFAC: [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma), [`unifac_dortmund_gibbs_excess`](#unifac_dortmund_gibbs_excess)
- Regular solution: [`regular_ln_gamma`](#regular_ln_gamma), [`regular_gibbs_excess`](#regular_gibbs_excess), [`regular_ln_gamma_dn`](#regular_ln_gamma_dn)
- Regular solution with Flory-Huggins term: [`regular_flory_huggins_ln_gamma`](#regular_flory_huggins_ln_gamma), [`regular_flory_huggins_gibbs_excess`](#regular_flory_huggins_gibbs_excess), [`regular_flory_huggins_ln_gamma_dn`](#regular_flory_huggins_ln_gamma_dn)
- Binary Margules: [`margules_ln_gamma`](#margules_ln_gamma), [`margules_gibbs_excess`](#margules_gibbs_excess), [`margules_ln_gamma_dx`](#margules_ln_gamma_dx), [`margules_stability`](#margules_stability)
- Binary Van Laar: [`van_laar_ln_gamma`](#van_laar_ln_gamma), [`van_laar_gibbs_excess`](#van_laar_gibbs_excess), [`van_laar_ln_gamma_dx`](#van_laar_ln_gamma_dx), [`van_laar_stability`](#van_laar_stability)
- Bubble and dew pressure: [`bubble_pressure`](#bubble_pressure), [`dew_pressure`](#dew_pressure)

### `dhll_ln_gamma`

- **In plain words:** Tells you the mean salt activity logarithm in a very dilute solution with the Debye-Hueckel limiting law.
- **Call:** `dhll_ln_gamma(a, z_plus, z_minus, ionic_strength) -> float`. Every input is a Python number. The `dhll_ln_gamma_f32` form has the same arguments and result type.
- **Inputs:** `a` is finite and above 0, in `(kg/mol)^(1/2)`. `z_plus` and `z_minus` are positive whole charge magnitudes, at most 4294967295. `ionic_strength` is finite and at least 0, in mol/kg of solvent. Use this model for very dilute solutions, about I < 0.001 mol/kg.
- **Result:** A dimensionless `float`, the natural logarithm of the mean salt activity coefficient.
- **Errors:** `InvalidInputError` if an input breaks these limits. Its `kind` is `ErrorKind.INVALID_INPUT` and its `name` identifies the argument. `NoValueError` if a calculation or result is not finite or cannot fit in the result type. Both derive from `ActivityError`.
- **Example:** These parameters are examples only.

```python
import pyrmathactivity as activity

print(f"{activity.dhll_ln_gamma(1.0, 1, 1, 0.25):.6f}")
```

Output:

```text
-0.500000
```

- **Method:** Uses the ionic strength and charge magnitudes in the model.

### `edh_ln_gamma`

- **In plain words:** Tells you the mean salt activity logarithm in a dilute solution with the extended Debye-Hueckel model.
- **Call:** `edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength) -> float`. Every input is a Python number. The `edh_ln_gamma_f32` form has the same arguments and result type.
- **Inputs:** `a` is finite and above 0, in `(kg/mol)^(1/2)`. `z_plus` and `z_minus` are positive whole charge magnitudes, at most 4294967295. `ionic_strength` is finite and at least 0, in mol/kg of solvent. `ba` is finite and at least 0, in `(kg/mol)^(1/2)`; it is B times ion size. Use this model for dilute solutions, about I < 0.1 mol/kg.
- **Result:** A dimensionless `float`, the natural logarithm of the mean salt activity coefficient.
- **Errors:** `InvalidInputError` if an input breaks these limits. Its `kind` is `ErrorKind.INVALID_INPUT` and its `name` identifies the argument. `NoValueError` if a calculation or result is not finite or cannot fit in the result type. Both derive from `ActivityError`.
- **Example:** These parameters are examples only.

```python
import pyrmathactivity as activity

print(f"{activity.edh_ln_gamma(1.0, 2.0, 1, 1, 0.25):.6f}")
```

Output:

```text
-0.250000
```

- **Method:** Uses the ionic strength and charge magnitudes in the model.

### `davies_ln_gamma`

- **In plain words:** Tells you the mean salt activity logarithm with the Davies model.
- **Call:** `davies_ln_gamma(a, z_plus, z_minus, ionic_strength) -> float`. Every input is a Python number. The `davies_ln_gamma_f32` form has the same arguments and result type.
- **Inputs:** `a` is finite and above 0, in `(kg/mol)^(1/2)`. `z_plus` and `z_minus` are positive whole charge magnitudes, at most 4294967295. `ionic_strength` is finite and at least 0, in mol/kg of solvent.
- **Result:** A dimensionless `float`, the natural logarithm of the mean salt activity coefficient.
- **Errors:** `InvalidInputError` if an input breaks these limits. Its `kind` is `ErrorKind.INVALID_INPUT` and its `name` identifies the argument. `NoValueError` if a calculation or result is not finite or cannot fit in the result type. Both derive from `ActivityError`.
- **Example:** These parameters are examples only.

```python
import pyrmathactivity as activity

print(f"{activity.davies_ln_gamma(1.0, 1, 1, 0.25):.6f}")
```

Output:

```text
-0.258333
```

- **Method:** Uses the ionic strength and charge magnitudes in the model.

### `pitzer_ln_gamma`

- **In plain words:** Tells you the mean activity logarithm of one salt with the Pitzer model.
- **Call:** `pitzer_ln_gamma(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality) -> float`. Every input is a Python number. The `pitzer_ln_gamma_f32` form has the same arguments and result type.
- **Inputs:** `a_phi` and `alpha` are finite and above 0, in `(kg/mol)^(1/2)`. `beta0` and `beta1` are finite, in kg/mol. `c_phi` is finite, in `(kg/mol)^2`. `z_m` and `z_x` are positive whole charge magnitudes; `nu_m` and `nu_x` are positive whole ion counts. Each is at most 4294967295, and `nu_m * z_m == nu_x * z_x`. `molality` is finite and at least 0, in mol/kg of solvent. The model fixes `b` at 1.2 `(kg/mol)^(1/2)` and has no `beta2` term. All parameters are caller inputs.
- **Result:** A dimensionless `float`, the natural logarithm of the mean salt activity coefficient.
- **Errors:** `InvalidInputError` if an input breaks these limits. Its `kind` is `ErrorKind.INVALID_INPUT` and its `name` identifies the argument. `NoValueError` if a calculation or result is not finite or cannot fit in the result type. Both derive from `ActivityError`.
- **Example:** These parameters are examples only.

```python
import pyrmathactivity as activity

print(f"{activity.pitzer_ln_gamma(0.39, 0.1, 0.2, 0.0, 2.0, 1, 1, 1, 1, 0.0):.6f}")
```

Output:

```text
0.000000
```

- **Method:** Uses the one-salt Pitzer model.

### `pitzer_osmotic_coefficient`

- **In plain words:** Tells you the osmotic coefficient of one salt with the Pitzer model.
- **Call:** `pitzer_osmotic_coefficient(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality) -> float`. Every input is a Python number. The `pitzer_osmotic_coefficient_f32` form has the same arguments and result type.
- **Inputs:** `a_phi` and `alpha` are finite and above 0, in `(kg/mol)^(1/2)`. `beta0` and `beta1` are finite, in kg/mol. `c_phi` is finite, in `(kg/mol)^2`. `z_m` and `z_x` are positive whole charge magnitudes; `nu_m` and `nu_x` are positive whole ion counts. Each is at most 4294967295, and `nu_m * z_m == nu_x * z_x`. `molality` is finite and at least 0, in mol/kg of solvent. The model fixes `b` at 1.2 `(kg/mol)^(1/2)` and has no `beta2` term. All parameters are caller inputs.
- **Result:** A dimensionless `float`, the osmotic coefficient. At zero molality it is 1.
- **Errors:** `InvalidInputError` if an input breaks these limits. Its `kind` is `ErrorKind.INVALID_INPUT` and its `name` identifies the argument. `NoValueError` if a calculation or result is not finite or cannot fit in the result type. Both derive from `ActivityError`.
- **Example:** These parameters are examples only.

```python
import pyrmathactivity as activity

print(f"{activity.pitzer_osmotic_coefficient(0.39, 0.1, 0.2, 0.0, 2.0, 1, 1, 1, 1, 0.0):.6f}")
```

Output:

```text
1.000000
```

- **Method:** Uses the one-salt Pitzer model.

### Interaction

- **In plain words:** Makes a table of interaction numbers between the components of a mixture. You need it for Wilson, NRTL, UNIQUAC and UNIFAC. The numbers can change with temperature.

- **Call:** `Interaction(n: int, a=(), b=(), e=(), f=())`
- **Fields:** `n`, `a`, `b`, `e`, `f`. The class keeps the values that you give. The functions check them when you call a model.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | Number of rows and columns. | Whole number above 0. |
| `a`, `b`, `e`, `f` | `Sequence[float]` | `a`, `e`: none. `b`: K. `f`: 1/K | Four tables of `n * n` numbers, row by row. The model uses `a + b/T + e ln T + f T`. | Empty (all 0) or `n * n` entries. Each finite. The diagonal is 0. |

- **Errors:** The class raises no error. A model function raises `InvalidInputError` for a table that breaks the limits.
- **Example:**

```python
import pyrmathactivity as activity

interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
print(interaction.n)
```

Output:

```text
2
```

- **Method:** It stores the inputs. The sum `a + b/T + e ln T + f T` gives each entry at the temperature `T`.

### Groups

- **In plain words:** Describes the molecules of a mixture as sets of groups. You need it before you call a UNIFAC function.

- **Call:** `Groups(n: int, m: int, r: Sequence[float], q: Sequence[float], main: Sequence[int], nu: Sequence[float])`
- **Fields:** `n`, `m`, `r`, `q`, `main`, `nu`. The class keeps the values that you give.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | Number of components. | Whole number above 0. |
| `m` | `int` | none | Number of main groups. | Whole number above 0. |
| `r` | `Sequence[float]` | none | Size number of each subgroup. | At least one entry. Each finite and above 0. |
| `q` | `Sequence[float]` | none | Surface number of each subgroup. | Same length as `r`. Each finite and above 0. |
| `main` | `Sequence[int]` | none | Main group of each subgroup, as an index. | Same length as `r`. Each below `m`. |
| `nu` | `Sequence[float]` | none | How many times each subgroup is in each component, one component after the other. | `n` times the length of `r` entries. Each a finite whole number, 0 or more. Each component has a group. |

- **Errors:** The class raises no error. A UNIFAC function raises `InvalidInputError` for groups that break the limits.
- **Example:** The numbers are examples only.

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
print(groups.n, groups.m)
```

Output:

```text
2 2
```

- **Method:** It stores the inputs. The UNIFAC functions check them.

### `wilson_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

- **Call:** `wilson_ln_gamma(lambda_: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `wilson_ln_gamma_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda_` | `Interaction` | none | Interaction table. Each entry is the natural logarithm of the Wilson number. | Its size sets n, the number of components. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `n` entries. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly one entry for each component. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
x = [0.4, 0.6]  # mole amounts
work, out = [0.0, 0.0], [0.0, 0.0]
result = activity.wilson_ln_gamma(interaction, 350, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
0.496197 0.208491
```

- **Method:** It sums the interaction terms of each component and takes the logarithm.

### `wilson_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

- **Call:** `wilson_gibbs_excess(lambda_: Interaction, t: float, x: Sequence[float]) -> float`
  - The `_f32` form is `wilson_gibbs_excess_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda_` | `Interaction` | none | Interaction table. Each entry is the natural logarithm of the Wilson number. | Its size sets n, the number of components. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |

- **Result:** Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `t`, `x`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
x = [0.4, 0.6]  # mole amounts
print(f"{activity.wilson_gibbs_excess(interaction, 350, x):.6f}")
```

Output:

```text
0.323574
```

- **Method:** It sums the logarithms of these terms, weighted by the mole fractions.

### `nrtl_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

- **Call:** `nrtl_ln_gamma(tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `nrtl_ln_gamma_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Interaction` | none | Interaction table. Each entry is the number `tau`. | Its size sets n. |
| `alpha` | `Sequence[float]` | none | Non-randness numbers, n times n entries, row by row. | Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `2 * n` entries. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly one entry for each component. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `alpha`, `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

tau = activity.Interaction(2, [0, 0.5, 0.8, 0])
alpha = [0, 0.3, 0.3, 0]
x = [0.4, 0.6]
work, out = [0.0] * 4, [0.0, 0.0]
result = activity.nrtl_ln_gamma(tau, alpha, 330, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
0.408130 0.198890
```

- **Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.

### `nrtl_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

- **Call:** `nrtl_gibbs_excess(tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float]) -> float`
  - The `_f32` form is `nrtl_gibbs_excess_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Interaction` | none | Interaction table. Each entry is the number `tau`. | Its size sets n. |
| `alpha` | `Sequence[float]` | none | Non-randness numbers, n times n entries, row by row. | Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |

- **Result:** Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `alpha`, `t`, `x`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

tau = activity.Interaction(2, [0, 0.5, 0.8, 0])
alpha = [0, 0.3, 0.3, 0]
x = [0.4, 0.6]
print(f"{activity.nrtl_gibbs_excess(tau, alpha, 330, x):.6f}")
```

Output:

```text
0.282586
```

- **Method:** It sums the NRTL logarithms, weighted by the mole fractions.

### `nrtl_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers of the NRTL model change when you add a little of one component. You need it for stability and phase-split work.

- **Call:** `nrtl_ln_gamma_dn(tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `nrtl_ln_gamma_dn_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Interaction` | none | Interaction table. Each entry is the number `tau`. | Its size sets n. |
| `alpha` | `Sequence[float]` | none | Non-randness numbers, n times n entries, row by row. | Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `2 * n` entries. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. | Exactly `n * n` entries. |

- **Result:** Returns a `tuple[float, ...]` with `n * n` entries, row by row. Entry `[i * n + j]` is the sum of the amounts times the change of `ln gamma` of component `i` when the amount of component `j` changes, at constant temperature. It has no unit. The function also writes the numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `alpha`, `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

tau = activity.Interaction(2, [0, 0.5, 0.8, 0])
alpha = [0, 0.3, 0.3, 0]
x = [0.4, 0.6]
work, out = [0.0] * 4, [0.0] * 4
result = activity.nrtl_ln_gamma_dn(tau, alpha, 330, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.854327 0.569552 0.569552 -0.379701
```

- **Method:** It differentiates the NRTL equations with the chain rule, in f64.

### `wilson_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers of the Wilson model change when you add a little of one component. You need it for stability and phase-split work.

- **Call:** `wilson_ln_gamma_dn(lambda_: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `wilson_ln_gamma_dn_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda_` | `Interaction` | none | Interaction table. Each entry is the natural logarithm of the Wilson number. | Its size sets n, the number of components. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `n` entries. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. | Exactly `n * n` entries. |

- **Result:** Returns a `tuple[float, ...]` with `n * n` entries, row by row. Entry `[i * n + j]` is the sum of the amounts times the change of `ln gamma` of component `i` when the amount of component `j` changes, at constant temperature. It has no unit. The function also writes the numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

w = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
x = [0.4, 0.6]
work, out = [0.0] * 2, [0.0] * 4
result = activity.wilson_ln_gamma_dn(w, 350, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.913710 0.609140 0.609140 -0.406093
```

- **Method:** It differentiates the Wilson equations with the chain rule, in f64.

### `wilson_ln_gamma_dt`

- **In plain words:** Tells you how fast each activity number of the Wilson model changes when the liquid gets one kelvin warmer. You need it for heat effects.

- **Call:** `wilson_ln_gamma_dt(lambda_: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `wilson_ln_gamma_dt_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda_` | `Interaction` | none | Interaction table. Each entry is the natural logarithm of the Wilson number. | Its size sets n, the number of components. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `2 * n` entries. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. | Exactly `n` entries. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the change of its `ln gamma` per kelvin, at fixed amounts. Unit 1/K. The function also writes the numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

w = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
x = [0.4, 0.6]
work, out = [0.0] * 4, [0.0] * 2
result = activity.wilson_ln_gamma_dt(w, 350, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.001029 -0.000332
```

- **Method:** It differentiates the Wilson equations with respect to the temperature, in f64.

### `wilson_excess_enthalpy`

- **In plain words:** Tells you the heat that mixing takes up or gives out with the Wilson model. You need it for energy balances of a mixer or a still.

- **Call:** `wilson_excess_enthalpy(lambda_: Interaction, t: float, x: Sequence[float], work: MutableSequence[float]) -> float`
  - The `_f32` form is `wilson_excess_enthalpy_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda_` | `Interaction` | none | Interaction table. Each entry is the natural logarithm of the Wilson number. | Its size sets n, the number of components. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `2 * n` entries. |

- **Result:** Returns a `float` in J/mol: the heat that mixing takes up (above 0) or gives out (below 0), for one mole of mixture.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `t`, `x`, `work`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

w = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
x = [0.4, 0.6]
work = [0.0] * 4
result = activity.wilson_excess_enthalpy(w, 350, x, work)
print(f"{result:.6f}")
```

Output:

```text
622.143077
```

- **Method:** It combines the temperature derivatives of `wilson_ln_gamma_dt` by the Gibbs-Helmholtz equation.

### `nrtl_ln_gamma_dt`

- **In plain words:** Tells you how fast each activity number of the NRTL model changes when the liquid gets one kelvin warmer. You need it for heat effects.

- **Call:** `nrtl_ln_gamma_dt(tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float], alpha_dt: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `nrtl_ln_gamma_dt_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Interaction` | none | Interaction table. Each entry is the number `tau`. | Its size sets n. |
| `alpha` | `Sequence[float]` | none | Non-randness numbers, n times n entries, row by row. | Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `alpha_dt` | `Sequence[float]` | 1/K | Change of each `alpha` entry per kelvin at `t`. You supply it. | Each finite. n times n entries. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `4 * n` entries. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. | Exactly `n` entries. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the change of its `ln gamma` per kelvin, at fixed amounts. Unit 1/K. The function also writes the numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `alpha`, `t`, `x`, `alpha_dt`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

tau = activity.Interaction(2, [0, 0.5, 0.8, 0], [0, 0.5, 0.8, 0])
alpha = [0, 0.3, 0.3, 0]
alpha_dt = [0, 0.001, 0.001, 0]
x = [0.4, 0.6]
work, out = [0.0] * 8, [0.0] * 2
result = activity.nrtl_ln_gamma_dt(tau, alpha, 330, x, alpha_dt, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.000200 -0.000035
```

- **Method:** It differentiates the NRTL equations with respect to the temperature, in f64.

### `nrtl_excess_enthalpy`

- **In plain words:** Tells you the heat that mixing takes up or gives out with the NRTL model. You need it for energy balances of a mixer or a still.

- **Call:** `nrtl_excess_enthalpy(tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float], alpha_dt: Sequence[float], work: MutableSequence[float]) -> float`
  - The `_f32` form is `nrtl_excess_enthalpy_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Interaction` | none | Interaction table. Each entry is the number `tau`. | Its size sets n. |
| `alpha` | `Sequence[float]` | none | Non-randness numbers, n times n entries, row by row. | Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `alpha_dt` | `Sequence[float]` | 1/K | Change of each `alpha` entry per kelvin at `t`. You supply it. | Each finite. n times n entries. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `4 * n` entries. |

- **Result:** Returns a `float` in J/mol: the heat that mixing takes up (above 0) or gives out (below 0), for one mole of mixture.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `alpha`, `t`, `x`, `alpha_dt`, `work`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

tau = activity.Interaction(2, [0, 0.5, 0.8, 0], [0, 0.5, 0.8, 0])
alpha = [0, 0.3, 0.3, 0]
alpha_dt = [0, 0.001, 0.001, 0]
x = [0.4, 0.6]
work = [0.0] * 8
result = activity.nrtl_excess_enthalpy(tau, alpha, 330, x, alpha_dt, work)
print(f"{result:.6f}")
```

Output:

```text
91.660514
```

- **Method:** It combines the temperature derivatives of `nrtl_ln_gamma_dt` by the Gibbs-Helmholtz equation.

### `uniquac_ln_gamma_dt`

- **In plain words:** Tells you how fast each activity number of the UNIQUAC model changes when the liquid gets one kelvin warmer. You need it for heat effects.

- **Call:** `uniquac_ln_gamma_dt(r: Sequence[float], q: Sequence[float], tau: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `uniquac_ln_gamma_dt_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `Sequence[float]` | none | Size number of each component. | Length n. |
| `q` | `Sequence[float]` | none | Surface number of each component. | Length n. |
| `tau` | `Interaction` | none | Interaction table of UNIQUAC. | Its size sets n. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `4 * n` entries. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. | Exactly `n` entries. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the change of its `ln gamma` per kelvin, at fixed amounts. Unit 1/K. The function also writes the numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `r`, `q`, `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

r, q = [1.0, 2.0], [1.2, 1.8]
tau = activity.Interaction(2, [0, 0.2, -0.1, 0], [0, 50, -30, 0])
x = [0.4, 0.6]
work, out = [0.0] * 8, [0.0] * 2
result = activity.uniquac_ln_gamma_dt(r, q, tau, 300, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
0.000189 0.000092
```

- **Method:** It differentiates the UNIQUAC equations with respect to the temperature, in f64.

### `uniquac_excess_enthalpy`

- **In plain words:** Tells you the heat that mixing takes up or gives out with the UNIQUAC model. You need it for energy balances of a mixer or a still.

- **Call:** `uniquac_excess_enthalpy(r: Sequence[float], q: Sequence[float], tau: Interaction, t: float, x: Sequence[float], work: MutableSequence[float]) -> float`
  - The `_f32` form is `uniquac_excess_enthalpy_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `Sequence[float]` | none | Size number of each component. | Length n. |
| `q` | `Sequence[float]` | none | Surface number of each component. | Length n. |
| `tau` | `Interaction` | none | Interaction table of UNIQUAC. | Its size sets n. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `4 * n` entries. |

- **Result:** Returns a `float` in J/mol: the heat that mixing takes up (above 0) or gives out (below 0), for one mole of mixture.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `r`, `q`, `t`, `x`, `work`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

r, q = [1.0, 2.0], [1.2, 1.8]
tau = activity.Interaction(2, [0, 0.2, -0.1, 0], [0, 50, -30, 0])
x = [0.4, 0.6]
work = [0.0] * 8
result = activity.uniquac_excess_enthalpy(r, q, tau, 300, x, work)
print(f"{result:.6f}")
```

Output:

```text
-97.826100
```

- **Method:** It combines the temperature derivatives of `uniquac_ln_gamma_dt` by the Gibbs-Helmholtz equation.

### `uniquac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

- **Call:** `uniquac_ln_gamma(r: Sequence[float], q: Sequence[float], tau: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `uniquac_ln_gamma_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `Sequence[float]` | none | Size number of each component. | Each finite and above 0. |
| `q` | `Sequence[float]` | none | Surface number of each component. | Same length as `r`. Each finite and above 0. |
| `tau` | `Interaction` | none | Interaction table. Each entry is the natural logarithm of the UNIQUAC number. | Its size sets n. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `n` entries. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly one entry for each component. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `r`, `q`, `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

tau = activity.Interaction(2, [0, -0.2, 0.3, 0])
r, q = [0.92, 2.11], [1.4, 1.97]
x = [0.4, 0.6]
work, out = [0.0, 0.0], [0.0, 0.0]
result = activity.uniquac_ln_gamma(r, q, tau, 300, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
0.169754 0.032983
```

- **Method:** It adds a part for the size of the molecules and a part for how the molecules touch.

### `uniquac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

- **Call:** `uniquac_gibbs_excess(r: Sequence[float], q: Sequence[float], tau: Interaction, t: float, x: Sequence[float]) -> float`
  - The `_f32` form is `uniquac_gibbs_excess_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `Sequence[float]` | none | Size number of each component. | Each finite and above 0. |
| `q` | `Sequence[float]` | none | Surface number of each component. | Same length as `r`. Each finite and above 0. |
| `tau` | `Interaction` | none | Interaction table. Each entry is the natural logarithm of the UNIQUAC number. | Its size sets n. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |

- **Result:** Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `r`, `q`, `t`, `x`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

tau = activity.Interaction(2, [0, -0.2, 0.3, 0])
r, q = [0.92, 2.11], [1.4, 1.97]
x = [0.4, 0.6]
print(f"{activity.uniquac_gibbs_excess(r, q, tau, 300, x):.6f}")
```

Output:

```text
0.087691
```

- **Method:** It sums these parts, weighted by the mole fractions.

### `uniquac_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers of the UNIQUAC model change when you add a little of one component. You need it for stability and phase-split work.

- **Call:** `uniquac_ln_gamma_dn(r: Sequence[float], q: Sequence[float], tau: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `uniquac_ln_gamma_dn_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `Sequence[float]` | none | Size number of each component. | Each finite and above 0. |
| `q` | `Sequence[float]` | none | Surface number of each component. | Same length as `r`. Each finite and above 0. |
| `tau` | `Interaction` | none | Interaction table. Each entry is the natural logarithm of the UNIQUAC number. | Its size sets n. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | Use at least `4 * n` entries to be safe. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. | Exactly `n * n` entries. |

- **Result:** Returns a `tuple[float, ...]` with `n * n` entries, row by row. Entry `[i * n + j]` is the sum of the amounts times the change of `ln gamma` of component `i` when the amount of component `j` changes, at constant temperature. It has no unit. The function also writes the numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `r`, `q`, `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

tau = activity.Interaction(2, [0, -0.2, 0.3, 0])
r, q = [0.92, 2.11], [1.4, 1.97]
x = [0.4, 0.6]
work, out = [0.0] * 8, [0.0] * 4
result = activity.uniquac_ln_gamma_dn(r, q, tau, 300, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.193589 0.129059 0.129059 -0.086040
```

- **Method:** It differentiates the UNIQUAC equations, in f64.

### `unifac_work_len`

- **In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

- **Call:** `unifac_work_len(n: int, g: int) -> int`
  - The `_f32` form is `unifac_work_len_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | Number of components. | Whole number above 0. |
| `g` | `int` | none | Number of subgroups. | Whole number above 0. |

- **Result:** Returns an `int`: the length `3 * g + n`, the number of f64 entries of the work list.
- **Errors:** This function raises no error for normal inputs.
- **Example:**

```python
import pyrmathactivity as activity

print(activity.unifac_work_len(2, 3))
```

Output:

```text
11
```

- **Method:** It computes `3 * g + n`.

### `unifac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `unifac_ln_gamma(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `unifac_ln_gamma_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_work_len(n, g)` entries. `g` is the number of subgroups. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly one entry for each component. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `psi`, `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_work_len(2, 3)
out = [0.0, 0.0]
result = activity.unifac_ln_gamma(groups, psi, 330, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.118388 -0.091342
```

- **Method:** It adds a part for the size and surface of the molecules and a part for the groups.

### `unifac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

- **Call:** `unifac_gibbs_excess(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float]) -> float`
  - The `_f32` form is `unifac_gibbs_excess_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_work_len(n, g)` entries. |

- **Result:** Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `psi`, `t`, `x`, `work`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_work_len(2, 3)
print(f"{activity.unifac_gibbs_excess(groups, psi, 330, x, work):.6f}")
```

Output:

```text
-0.102160
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

### `unifac_ln_gamma_dt`

- **In plain words:** Tells you how the logarithm of each activity coefficient changes with temperature, with the original UNIFAC model.
- **Call:** `unifac_ln_gamma_dt(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `unifac_ln_gamma_dt_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_dt_work_len(g)` entries. `g` is the number of subgroups. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly one for each component entries. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the derivative of its logarithm of the activity coefficient with respect to temperature, in 1/K. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_dt_work_len(3)
out = [0.0] * 2
result = activity.unifac_ln_gamma_dt(groups, psi, 330, x, work, out)
print(" ".join(f"{v:.6f}" for v in result))
```

Output:

```text
0.000000 0.000000
```

- **Method:** It differentiates the model equations in f64 (see the derivative notes of the library).

### `unifac_ln_gamma_dn`

- **In plain words:** Tells you how the logarithm of each activity coefficient changes with the amount of each component, with the original UNIFAC model.
- **Call:** `unifac_ln_gamma_dn(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `unifac_ln_gamma_dn_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_dn_work_len(g)` entries. `g` is the number of subgroups. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly `n * n` entries. |

- **Result:** Returns a `tuple[float, ...]` with `n * n` entries in row order: the derivatives of the logarithms of the activity coefficients with respect to the amounts. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_dn_work_len(3)
out = [0.0] * 4
result = activity.unifac_ln_gamma_dn(groups, psi, 330, x, work, out)
print(" ".join(f"{v:.6f}" for v in result))
```

Output:

```text
0.316584 -0.211056 -0.211056 0.140704
```

- **Method:** It differentiates the model equations in f64 (see the derivative notes of the library).

### `unifac_excess_enthalpy`

- **In plain words:** Tells you the excess enthalpy of the mixture, divided by `R`, with the original UNIFAC model.
- **Call:** `unifac_excess_enthalpy(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float]) -> float`
  - The `_f32` form is `unifac_excess_enthalpy_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_dt_work_len(g)` entries. `g` is the number of subgroups. |

- **Result:** Returns a `float`: the excess enthalpy of the mixture divided by `R`, in K.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_dt_work_len(3)
print(f"{activity.unifac_excess_enthalpy(groups, psi, 330, x, work):.6f}")
```

Output:

```text
-0.000000
```

- **Method:** It differentiates the model equations in f64 (see the derivative notes of the library).

### `unifac_dortmund_ln_gamma_dt`

- **In plain words:** Tells you how the logarithm of each activity coefficient changes with temperature, with the Dortmund UNIFAC model.
- **Call:** `unifac_dortmund_ln_gamma_dt(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `unifac_dortmund_ln_gamma_dt_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_dt_work_len(g)` entries. `g` is the number of subgroups. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly one for each component entries. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the derivative of its logarithm of the activity coefficient with respect to temperature, in 1/K. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_dt_work_len(3)
out = [0.0] * 2
result = activity.unifac_dortmund_ln_gamma_dt(groups, psi, 330, x, work, out)
print(" ".join(f"{v:.6f}" for v in result))
```

Output:

```text
0.000000 0.000000
```

- **Method:** It differentiates the model equations in f64 (see the derivative notes of the library).

### `unifac_dortmund_ln_gamma_dn`

- **In plain words:** Tells you how the logarithm of each activity coefficient changes with the amount of each component, with the Dortmund UNIFAC model.
- **Call:** `unifac_dortmund_ln_gamma_dn(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `unifac_dortmund_ln_gamma_dn_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_dn_work_len(g)` entries. `g` is the number of subgroups. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly `n * n` entries. |

- **Result:** Returns a `tuple[float, ...]` with `n * n` entries in row order: the derivatives of the logarithms of the activity coefficients with respect to the amounts. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_dn_work_len(3)
out = [0.0] * 4
result = activity.unifac_dortmund_ln_gamma_dn(groups, psi, 330, x, work, out)
print(" ".join(f"{v:.6f}" for v in result))
```

Output:

```text
0.308369 -0.205579 -0.205579 0.137053
```

- **Method:** It differentiates the model equations in f64 (see the derivative notes of the library).

### `unifac_dortmund_excess_enthalpy`

- **In plain words:** Tells you the excess enthalpy of the mixture, divided by `R`, with the Dortmund UNIFAC model.
- **Call:** `unifac_dortmund_excess_enthalpy(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float]) -> float`
  - The `_f32` form is `unifac_dortmund_excess_enthalpy_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_dt_work_len(g)` entries. `g` is the number of subgroups. |

- **Result:** Returns a `float`: the excess enthalpy of the mixture divided by `R`, in K.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_dt_work_len(3)
print(f"{activity.unifac_dortmund_excess_enthalpy(groups, psi, 330, x, work):.6f}")
```

Output:

```text
-0.000000
```

- **Method:** It differentiates the model equations in f64 (see the derivative notes of the library).

### `unifac_dt_work_len`

- **In plain words:** Tells you how long the work list must be for the UNIFAC temperature derivatives. You need it before you call them.
- **Call:** `unifac_dt_work_len(g: int) -> int`
  - The `_f32` form is `unifac_dt_work_len_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `int` | none | Number of subgroups. | Whole number above 0. |

- **Result:** Returns an `int`: the number of f64 entries of the work list.
- **Errors:** This function raises no error for normal inputs.
- **Example:**

```python
import pyrmathactivity as activity

print(activity.unifac_dt_work_len(3))
```

Output:

```text
21
```

- **Method:** It returns the length that the C library gives.

### `unifac_dn_work_len`

- **In plain words:** Tells you how long the work list must be for the UNIFAC amount derivatives. You need it before you call them.
- **Call:** `unifac_dn_work_len(g: int) -> int`
  - The `_f32` form is `unifac_dn_work_len_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `int` | none | Number of subgroups. | Whole number above 0. |

- **Result:** Returns an `int`: the number of f64 entries of the work list.
- **Errors:** This function raises no error for normal inputs.
- **Example:**

```python
import pyrmathactivity as activity

print(activity.unifac_dn_work_len(3))
```

Output:

```text
18
```

- **Method:** It returns the length that the C library gives.

### `unifac_dortmund_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `unifac_dortmund_ln_gamma(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `unifac_dortmund_ln_gamma_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_work_len(n, g)` entries. `g` is the number of subgroups. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly one entry for each component. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `psi`, `t`, `x`, `work`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_work_len(2, 3)
out = [0.0, 0.0]
result = activity.unifac_dortmund_ln_gamma(groups, psi, 330, x, work, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.114720 -0.089357
```

- **Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.

### `unifac_dortmund_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

- **Call:** `unifac_dortmund_gibbs_excess(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float]) -> float`
  - The `_f32` form is `unifac_dortmund_gibbs_excess_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `Groups` | none | The groups of the mixture. | See `Groups`. |
| `psi` | `Interaction` | none | Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number. | Its size equals the number of main groups (`m`). |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least `unifac_work_len(n, g)` entries. |

- **Result:** Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `psi`, `t`, `x`, `work`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

groups = activity.Groups(
    n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1]
)
psi = activity.Interaction(2, [0, 0.4, -0.2, 0])
x = [0.4, 0.6]
work = [0.0] * activity.unifac_work_len(2, 3)
print(f"{activity.unifac_dortmund_gibbs_excess(groups, psi, 330, x, work):.6f}")
```

Output:

```text
-0.099503
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

### `regular_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

- **Call:** `regular_ln_gamma(v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `regular_ln_gamma_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `Sequence[float]` | m^3/mol | Molar volume of each component. | At least one entry. Each finite and above 0. |
| `delta` | `Sequence[float]` | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly one entry for each component. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `v`, `delta`, `t`, `x`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

v = [1.0e-4, 5.0e-5]
delta = [15000.0, 22000.0]
x = [0.4, 0.6]
out = [0.0, 0.0]
result = activity.regular_ln_gamma(v, delta, 300, x, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
0.360817 0.320726
```

- **Method:** It uses the energy term alone.

### `regular_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

- **Call:** `regular_gibbs_excess(v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float]) -> float`
  - The `_f32` form is `regular_gibbs_excess_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `Sequence[float]` | m^3/mol | Molar volume of each component. | At least one entry. Each finite and above 0. |
| `delta` | `Sequence[float]` | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |

- **Result:** Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `v`, `delta`, `t`, `x`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

v = [1.0e-4, 5.0e-5]
delta = [15000.0, 22000.0]
x = [0.4, 0.6]
print(f"{activity.regular_gibbs_excess(v, delta, 300, x):.6f}")
```

Output:

```text
0.336763
```

- **Method:** It uses the energy term alone.

### `regular_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers of the regular solution model change when you add a little of one component. You need it for stability and phase-split work.

- **Call:** `regular_ln_gamma_dn(v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `regular_ln_gamma_dn_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `Sequence[float]` | m^3/mol | Molar volume of each component. | At least one entry. Each finite and above 0. |
| `delta` | `Sequence[float]` | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. | Exactly `n * n` entries. |

- **Result:** Returns a `tuple[float, ...]` with `n * n` entries, row by row. Entry `[i * n + j]` is the sum of the amounts times the change of `ln gamma` of component `i` when the amount of component `j` changes, at constant temperature. It has no unit. The function also writes the numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `v`, `delta`, `t`, `x`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

v = [1.0e-4, 5.0e-5]
delta = [15000.0, 22000.0]
x = [0.4, 0.6]
out = [0.0] * 4
result = activity.regular_ln_gamma_dn(v, delta, 300, x, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-1.030906 0.687271 0.687271 -0.458180
```

- **Method:** It differentiates the energy term alone.

### `regular_flory_huggins_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

- **Call:** `regular_flory_huggins_ln_gamma(v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `regular_flory_huggins_ln_gamma_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `Sequence[float]` | m^3/mol | Molar volume of each component. | At least one entry. Each finite and above 0. |
| `delta` | `Sequence[float]` | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. The function writes into it. | Exactly one entry for each component. |

- **Result:** Returns a `tuple[float, ...]` with one entry for each component: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour. The function also writes the same numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `v`, `delta`, `t`, `x`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

v = [1.0e-4, 5.0e-5]
delta = [15000.0, 22000.0]
x = [0.4, 0.6]
out = [0.0, 0.0]
result = activity.regular_flory_huggins_ln_gamma(v, delta, 300, x, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
0.288921 0.269968
```

- **Method:** It uses the energy term and the size term.

### `regular_flory_huggins_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

- **Call:** `regular_flory_huggins_gibbs_excess(v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float]) -> float`
  - The `_f32` form is `regular_flory_huggins_gibbs_excess_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `Sequence[float]` | m^3/mol | Molar volume of each component. | At least one entry. Each finite and above 0. |
| `delta` | `Sequence[float]` | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |

- **Result:** Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `v`, `delta`, `t`, `x`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

v = [1.0e-4, 5.0e-5]
delta = [15000.0, 22000.0]
x = [0.4, 0.6]
print(f"{activity.regular_flory_huggins_gibbs_excess(v, delta, 300, x):.6f}")
```

Output:

```text
0.277549
```

- **Method:** It uses the energy term and the size term.

### `regular_flory_huggins_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers of the regular solution model with the Flory-Huggins size term change when you add a little of one component. You need it for stability and phase-split work.

- **Call:** `regular_flory_huggins_ln_gamma_dn(v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float], out: MutableSequence[float]) -> tuple[float, ...]`
  - The `_f32` form is `regular_flory_huggins_ln_gamma_dn_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `Sequence[float]` | m^3/mol | Molar volume of each component. | At least one entry. Each finite and above 0. |
| `delta` | `Sequence[float]` | Pa^(1/2) | Solubility parameter of each component. | Same length as `v`. Each finite and at least 0. |
| `t` | `float` | K | Temperature. | Finite and above 0. Do not use degrees Celsius. |
| `x` | `Sequence[float]` | one amount unit, for example mol | Amount of each component. The function turns the amounts into fractions. | Each finite and at least 0. The sum is above 0. Length n. |
| `out` | `MutableSequence[float]` | none | List that gets the answers. | Exactly `n * n` entries. |

- **Result:** Returns a `tuple[float, ...]` with `n * n` entries, row by row. Entry `[i * n + j]` is the sum of the amounts times the change of `ln gamma` of component `i` when the amount of component `j` changes, at constant temperature. It has no unit. The function also writes the numbers into `out`.
- **Errors:** `InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: `v`, `delta`, `t`, `x`, `out`. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs.
- **Example:**

```python
import pyrmathactivity as activity

v = [1.0e-4, 5.0e-5]
delta = [15000.0, 22000.0]
x = [0.4, 0.6]
out = [0.0] * 4
result = activity.regular_flory_huggins_ln_gamma_dn(v, delta, 300, x, out)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.847232 0.564822 0.564822 -0.376548
```

- **Method:** It differentiates the energy term and the size term.

### `margules_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `margules_ln_gamma(a12: float, a21: float, x1: float) -> tuple[float, float]`
  - The `_f32` form is `margules_ln_gamma_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `float` | none | First parameter of the model. | Finite. |
| `a21` | `float` | none | Second parameter of the model. | Finite. |
| `x1` | `float` | none | Mole fraction of component 1. | Finite, from 0 to 1. |

- **Result:** Returns a `tuple` of two floats: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.
- **Errors:** `InvalidInputError` (also a `ValueError`): `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1.  Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type.
- **Example:**

```python
import pyrmathactivity as activity

result = activity.margules_ln_gamma(0.5, 0.8, 0.3)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
0.333200 0.034200
```

- **Method:** It evaluates the closed Margules equations for the two components.

### `margules_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

- **Call:** `margules_gibbs_excess(a12: float, a21: float, x1: float) -> float`
  - The `_f32` form is `margules_gibbs_excess_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `float` | none | First parameter of the model. | Finite. |
| `a21` | `float` | none | Second parameter of the model. | Finite. |
| `x1` | `float` | none | Mole fraction of component 1. | Finite, from 0 to 1. |

- **Result:** Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`.
- **Errors:** `InvalidInputError` (also a `ValueError`): `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1.  Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type.
- **Example:**

```python
import pyrmathactivity as activity

result = activity.margules_gibbs_excess(0.5, 0.8, 0.3)
print(f"{result:.6f}")
```

Output:

```text
0.123900
```

- **Method:** It evaluates the closed Margules formula for the mixture.

### `margules_ln_gamma_dx`

- **In plain words:** Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Margules equation. You need it for stability work.

- **Call:** `margules_ln_gamma_dx(a12: float, a21: float, x1: float) -> tuple[float, float]`
  - The `_f32` form is `margules_ln_gamma_dx_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `float` | none | First parameter of the model. | Finite. |
| `a21` | `float` | none | Second parameter of the model. | Finite. |
| `x1` | `float` | none | Mole fraction of component 1. | Finite, from 0 to 1. |

- **Result:** Returns a `tuple` of two floats: the change of `ln gamma` of component 1 and of component 2 when `x1` changes. They have no unit.
- **Errors:** `InvalidInputError` (also a `ValueError`): `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1.  Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type.
- **Example:**

```python
import pyrmathactivity as activity

result = activity.margules_ln_gamma_dx(0.5, 0.8, 0.3)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.658000 0.282000
```

- **Method:** It differentiates the closed Margules equations by `x1`.

### `margules_stability`

- **In plain words:** Tells you if a mixture of two liquids is stable, with the Margules equation. You need it to find out if the mixture can split into two liquid layers.

- **Call:** `margules_stability(a12: float, a21: float, x1: float) -> float`
  - The `_f32` form is `margules_stability_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `float` | none | First parameter of the model. | Finite. |
| `a21` | `float` | none | Second parameter of the model. | Finite. |
| `x1` | `float` | none | Mole fraction of component 1. | Finite, from 0 to 1. |

- **Result:** Returns a `float` with no unit: the stability number `D = 1 + x1 * d(ln gamma 1) / d(x1)`. A value below 0 means that the mixture is unstable and can split into two liquids.
- **Errors:** `InvalidInputError` (also a `ValueError`): `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1.  Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type.
- **Example:**

```python
import pyrmathactivity as activity

result = activity.margules_stability(0.5, 0.8, 0.3)
print(f"{result:.6f}")
```

Output:

```text
0.802600
```

- **Method:** It computes `D = 1 + x1 * d(ln gamma 1) / d(x1)` from the closed Margules equations.

### `van_laar_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `van_laar_ln_gamma(a12: float, a21: float, x1: float) -> tuple[float, float]`
  - The `_f32` form is `van_laar_ln_gamma_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `float` | none | First parameter of the model. | Finite. |
| `a21` | `float` | none | Second parameter of the model. | Finite. |
| `x1` | `float` | none | Mole fraction of component 1. | Finite, from 0 to 1. |

- **Result:** Returns a `tuple` of two floats: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.
- **Errors:** `InvalidInputError` (also a `ValueError`): `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1. The parameters `a12` and `a21` must be both 0, both above 0, or both below 0. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type.
- **Example:**

```python
import pyrmathactivity as activity

result = activity.van_laar_ln_gamma(0.5, 0.8, 0.3)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
0.311049 0.035707
```

- **Method:** It evaluates the closed Van Laar equations for the two components.

### `van_laar_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

- **Call:** `van_laar_gibbs_excess(a12: float, a21: float, x1: float) -> float`
  - The `_f32` form is `van_laar_gibbs_excess_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `float` | none | First parameter of the model. | Finite. |
| `a21` | `float` | none | Second parameter of the model. | Finite. |
| `x1` | `float` | none | Mole fraction of component 1. | Finite, from 0 to 1. |

- **Result:** Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`.
- **Errors:** `InvalidInputError` (also a `ValueError`): `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1. The parameters `a12` and `a21` must be both 0, both above 0, or both below 0. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type.
- **Example:**

```python
import pyrmathactivity as activity

result = activity.van_laar_gibbs_excess(0.5, 0.8, 0.3)
print(f"{result:.6f}")
```

Output:

```text
0.118310
```

- **Method:** It evaluates the closed Van Laar formula for the mixture.

### `van_laar_ln_gamma_dx`

- **In plain words:** Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Van Laar equation. You need it for stability work.

- **Call:** `van_laar_ln_gamma_dx(a12: float, a21: float, x1: float) -> tuple[float, float]`
  - The `_f32` form is `van_laar_ln_gamma_dx_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `float` | none | First parameter of the model. | Finite. |
| `a21` | `float` | none | Second parameter of the model. | Finite. |
| `x1` | `float` | none | Mole fraction of component 1. | Finite, from 0 to 1. |

- **Result:** Returns a `tuple` of two floats: the change of `ln gamma` of component 1 and of component 2 when `x1` changes. They have no unit.
- **Errors:** `InvalidInputError` (also a `ValueError`): `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1. The parameters `a12` and `a21` must be both 0, both above 0, or both below 0. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type.
- **Example:**

```python
import pyrmathactivity as activity

result = activity.van_laar_ln_gamma_dx(0.5, 0.8, 0.3)
print(" ".join(f"{value:.6f}" for value in result))
```

Output:

```text
-0.625854 0.268223
```

- **Method:** It differentiates the closed Van Laar equations by `x1`.

### `van_laar_stability`

- **In plain words:** Tells you if a mixture of two liquids is stable, with the Van Laar equation. You need it to find out if the mixture can split into two liquid layers.

- **Call:** `van_laar_stability(a12: float, a21: float, x1: float) -> float`
  - The `_f32` form is `van_laar_stability_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | `float` | none | First parameter of the model. | Finite. |
| `a21` | `float` | none | Second parameter of the model. | Finite. |
| `x1` | `float` | none | Mole fraction of component 1. | Finite, from 0 to 1. |

- **Result:** Returns a `float` with no unit: the stability number `D = 1 + x1 * d(ln gamma 1) / d(x1)`. A value below 0 means that the mixture is unstable and can split into two liquids.
- **Errors:** `InvalidInputError` (also a `ValueError`): `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1. The parameters `a12` and `a21` must be both 0, both above 0, or both below 0. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type.
- **Example:**

```python
import pyrmathactivity as activity

result = activity.van_laar_stability(0.5, 0.8, 0.3)
print(f"{result:.6f}")
```

Output:

```text
0.812244
```

- **Method:** It computes `D = 1 + x1 * d(ln gamma 1) / d(x1)` from the closed Van Laar equations.

### `bubble_pressure`

- **In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

- **Call:** `bubble_pressure(psat: Sequence[float], x: Sequence[float], ln_gamma: Callable[[Sequence[float], MutableSequence[float]], None], y: MutableSequence[float]) -> float`
  - The `_f32` form is `bubble_pressure_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | `Sequence[float]` | pressure unit, for example Pa | Saturation pressure of each pure component at the temperature of the model. | At least one entry. Each finite and above 0. |
| `x` | `Sequence[float]` | one amount unit | Amount of each component in the liquid. | Same length as `psat`. Each finite and at least 0. The sum is above 0. |
| `ln_gamma` | `Callable[[Sequence[float], MutableSequence[float]], None]` | none | Your function `ln_gamma(x, out)`. It gets the liquid composition and writes `ln gamma` of each component into `out`. It returns `None`. | Minus infinity is allowed. Plus infinity and NaN are not. |
| `y` | `MutableSequence[float]` | none | List that gets the vapour fractions. | Exactly one entry for each component. |

- **Result:** Returns a `float`: the bubble pressure, in the unit of `psat`. The function also writes the vapour fractions into `y`.
- **Errors:** `InvalidInputError` (also a `ValueError`): `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length. The function checks them in this order. Correct the input that `name` shows. `NoValueError`: the pressure or a fraction is not finite. Your `ln_gamma` function can also raise an exception. Python raises it again after the call.
- **Example:**

```python
import pyrmathactivity as activity

interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
psat = [1.0e5, 5.0e4]  # Pa


def ln_gamma(x, out):
    activity.wilson_ln_gamma(interaction, 350, x, [0.0, 0.0], out)


y = [0.0, 0.0]
pressure = activity.bubble_pressure(psat, [0.4, 0.6], ln_gamma, y)
print(f"{pressure:.2f} " + " ".join(f"{v:.6f}" for v in y))
```

Output:

```text
102653.06 0.640005 0.359995
```

- **Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

### `dew_pressure`

- **In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

- **Call:** `dew_pressure(psat: Sequence[float], y: Sequence[float], ln_gamma: Callable[[Sequence[float], MutableSequence[float]], None], work: MutableSequence[float], x: MutableSequence[float]) -> float`
  - The `_f32` form is `dew_pressure_f32`. It has the same arguments and result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | `Sequence[float]` | pressure unit, for example Pa | Saturation pressure of each pure component at the temperature of the model. | At least one entry. Each finite and above 0. |
| `y` | `Sequence[float]` | one amount unit | Amount of each component in the vapour. | Same length as `psat`. Each finite and at least 0. The sum is above 0. |
| `ln_gamma` | `Callable[[Sequence[float], MutableSequence[float]], None]` | none | Your function `ln_gamma(x, out)`. It gets the liquid composition and writes `ln gamma` of each component into `out`. It returns `None`. | Minus infinity is allowed. Plus infinity and NaN are not. |
| `work` | `MutableSequence[float]` | none | Spare list for the calculation. The function changes it. | At least as long as `psat`. |
| `x` | `MutableSequence[float]` | none | List that gets the liquid fractions. | Exactly one entry for each component. |

- **Result:** Returns a `float`: the dew pressure, in the unit of `psat`. The function also writes the liquid fractions into `x`.
- **Errors:** `InvalidInputError` (also a `ValueError`): `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length. The function checks them in this order. Correct the input that `name` shows. `NoValueError`: the pressure or a fraction is not finite. `NotConvergedError` (also an `ArithmeticError`): the search does not settle in 200 steps. Check `psat` and the model parameters. Your `ln_gamma` function can also raise an exception. Python raises it again after the call.
- **Example:**

```python
import pyrmathactivity as activity

interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
psat = [1.0e5, 5.0e4]  # Pa


def ln_gamma(x, out):
    activity.wilson_ln_gamma(interaction, 350, x, [0.0, 0.0], out)


x = [0.0, 0.0]
pressure = activity.dew_pressure(psat, [0.5, 0.5], ln_gamma, [0.0, 0.0], x)
print(f"{pressure:.2f} " + " ".join(f"{v:.6f}" for v in x))
```

Output:

```text
86216.09 0.172597 0.827403
```

- **Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

## Errors

Each numerical error is a subclass of `ActivityError`. Catch `ActivityError` to catch all of them.

- `InvalidInputError` (also a `ValueError`): an input breaks its rules.
- `NoValueError` (also an `ArithmeticError`): a value is not finite.
- `NotConvergedError` (also an `ArithmeticError`): `dew_pressure` does not converge in 200 iterations.
- `NullPointerError` (also a `ValueError`): the native library got a null pointer.
- `PanicError`: the native code stopped with a panic.
- `UnknownError`: the error kind is unknown.
- `LibraryNotFoundError` (also an `OSError`): the native library did not load.

An error has these attributes:

- `status`: the full status code, a whole number.
- `kind`: the kind of error, an `ErrorKind` value.
- `kind_name`: the name of the kind, for example `invalid_input`.
- `name`: the name of the input that caused the error.
- `reason`: a sentence that tells the cause.
- `position`: the zero-based position of the argument, or `None`.

Read the attributes in an `except` block:

```python
import pyrmathactivity as activity

try:
    activity.margules_ln_gamma(0.5, 0.8, 2.0)
except activity.ActivityError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.status, error.kind_name, error.name, error.position)
    print(error.reason)
```

Output:

```text
InvalidInputError True
769 invalid_input x1 2
must be between 0 and 1 inclusive
```

The [Python guide](https://github.com/ricemath/ricemath-activity/blob/main/docs/python.md) has more details of the binding.

## Number types

The function name stays the same. With Python `float` inputs, it keeps the original
f64 calculation and result bits. With only `int` and `fractions.Fraction` inputs,
the scalar functions use their ratio form. An exact result is a `Fraction`; a
rounded result is a `float` or a tuple of floats. Charge and stoichiometric counts
do not select a real-number form.

```python
from fractions import Fraction
import pyrmathactivity as activity

print(activity.margules_gibbs_excess(1.0, 1.0, 0.5))
print(activity.margules_gibbs_excess(1, 1, 0))
print(activity.margules_gibbs_excess(1, 1, Fraction(1, 2)))
```

Output:

```text
0.25
0
1/4
```

With a `float` beside an integer or a fraction, the call uses f64. Each integer
must fit that float exactly. For example, `2**53 + 1` raises an error in a rounded
ratio call or a mixed float call. Ratios use signed 64-bit numerators and positive
signed 64-bit denominators. A zero denominator raises an error when constructing
the `Fraction`. Boolean inputs are refused.

If you already use numpy, pass `numpy.float32` for every real input to select
f32. This includes the real fields of model structures and input lists. Counts
stay integers. The package does not import numpy. You can also select f32 with
the existing `_f32` ending; both ways return Python floats.

```python
import numpy as np
import pyrmathactivity as activity

print(activity.margules_gibbs_excess(np.float32(1), np.float32(1), np.float32(0.5)))
```

Output:

```text
0.25
```

The f32 calculation narrows inputs, computes in f64 and rounds results to f32.
Values outside its finite range raise an error. Pass mutable lists for `out`
and `work`. Those buffers do not select the input form. Functions with arrays,
model structures or callbacks keep their present floating-point bindings.
Their integers are checked before conversion; the table gives the unavailable
forms and their reasons.

<!-- python-number-omissions:begin -->
| Function | Unavailable form and reason |
| --- | --- |
| `bubble_pressure` | automatic f32: registry excludes this callback form; ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `dew_pressure` | automatic f32: registry excludes this callback form; ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `margules_gibbs_excess_batch` | all forms: existing Python binding has no batch-array interface |
| `margules_ln_gamma_batch` | all forms: existing Python binding has no batch-array interface |
| `nrtl_excess_enthalpy` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `nrtl_gibbs_excess` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `nrtl_ln_gamma` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `nrtl_ln_gamma_dn` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `nrtl_ln_gamma_dt` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `regular_flory_huggins_gibbs_excess` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `regular_flory_huggins_ln_gamma` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `regular_flory_huggins_ln_gamma_dn` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `regular_gibbs_excess` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `regular_ln_gamma` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `regular_ln_gamma_dn` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_dortmund_excess_enthalpy` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_dortmund_gibbs_excess` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_dortmund_ln_gamma` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_dortmund_ln_gamma_dn` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_dortmund_ln_gamma_dt` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_excess_enthalpy` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_gibbs_excess` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_ln_gamma` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_ln_gamma_dn` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `unifac_ln_gamma_dt` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `uniquac_excess_enthalpy` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `uniquac_gibbs_excess` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `uniquac_ln_gamma` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `uniquac_ln_gamma_dn` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `uniquac_ln_gamma_dt` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `van_laar_gibbs_excess_batch` | all forms: existing Python binding has no batch-array interface |
| `van_laar_ln_gamma_batch` | all forms: existing Python binding has no batch-array interface |
| `wilson_excess_enthalpy` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `wilson_gibbs_excess` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `wilson_ln_gamma` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `wilson_ln_gamma_dn` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
| `wilson_ln_gamma_dt` | ratio/integer: C ABI cannot carry ratio arrays, model structures or callbacks |
<!-- python-number-omissions:end -->

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-activity/blob/main/docs/validation-report.json) lists each numerical function that has reference rows, for the two float types.
For each function it gives the value rows, the error rows and the largest error.
The tests compare the results with a 60-digit mpmath oracle and check thermodynamic identities.
The `worst` values are the largest measured errors, in units of `eps * scale`. `eps` is the rounding step of the float type.
The largest value is 182.4 for `dew_pressure` with f32. The largest f64 value is 168.1 for `dew_pressure`.
These values are measured errors, not bounds for all inputs. No test compares with an independent library.

## Release notes

Newest first. The full list is in the [changelog](https://github.com/ricemath/ricemath-activity/blob/main/CHANGELOG.d/_frame.md).

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-10)

- First release on PyPI.
- Functions for the Wilson, NRTL, UNIQUAC, original UNIFAC, Dortmund UNIFAC, regular solution (with and without the Flory-Huggins term), Margules and Van Laar models.
- Mole number derivatives (`nrtl_ln_gamma_dn`, `uniquac_ln_gamma_dn`, `regular_ln_gamma_dn`, `regular_flory_huggins_ln_gamma_dn`).
- Composition derivatives and stability numbers for the binary models.
- Bubble and dew pressure by the modified Raoult law.
- An `_f32` form of each numerical function. Type hints. No runtime dependency.

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-activity/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
