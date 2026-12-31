# ricemath-activity

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

Real liquid mixtures do not behave like simple blends. Alcohol and water, for example, pull on each other, and this changes how easily each one turns to vapour. This library gives you numbers that describe this effect. The numbers are called activity coefficients. Chemical engineers use them to design stills, to plan solvent mixes and to check lab results. You give the library a mixture and a temperature, and it tells you how far each liquid is from ideal behaviour. For example, you can ask about a mix of 30 parts ethanol and 70 parts water at 330 K. The library gives you one number for each liquid, and from these you can find the pressure at which the mix starts to boil. The library holds no chemical data. You bring your own parameters.

**Perl install:** `cpanm Math::RiceMath::Activity`. See [docs/perl.md](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md#install).

The crate is for Rust. It allocates no memory. No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only. You supply all parameters. The crate holds no table of published parameters.

## Install

Run this command in your project:

```sh
cargo add ricemath-activity
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-activity = "0.1"
```

- Versions on crates.io: 0.1.0 (2026-12-07), 0.1.1 (2026-12-08) and 0.1.2 (2026-12-14).
- Rust 1.85 or newer (edition 2024).
- Platforms: every platform that Rust supports. The results are the same bits on every platform, because all transcendental math uses `libm`.
- `no_std`: add `default-features = false` to the dependency entry. The feature `std` is optional.
- The package name is `ricemath-activity`. Rust code imports `ricemath_activity`.

The import line:

```rust,no_run
use ricemath_activity::{Interaction, WILSON_WORK, wilson_ln_gamma};
```

## Quick start

See [worked examples](docs/pages/examples.md) for activity coefficients, excess Gibbs energy and bubble pressure.

This program calculates Wilson activity logarithms at 350 K. The parameters are example values. Replace them with parameters that you fitted for your mixture.

```rust
use ricemath_activity::{
    Error, Interaction, WILSON_WORK, wilson_ln_gamma,
};

fn main() -> Result<(), Error> {
    // Example parameters; replace them with parameters fitted
    // for your mixture.
    let a = [0.0_f64, -0.3, 0.2, 0.0];
    let lambda = Interaction::new(2, &a, &[], &[], &[])?;
    let x = [0.4, 0.6]; // mole amounts
    let mut work = [0.0; WILSON_WORK * 2];
    let mut ln_gamma = [0.0; 2];
    wilson_ln_gamma(
        &lambda,
        350.0,
        &x,
        &mut work,
        &mut ln_gamma,
    )?; // 350 K
    println!("ln gamma = {ln_gamma:?}");
    Ok(())
}
```

It prints:

```text
ln gamma = [0.022142640808548997, 0.013062357401335323]
```

`ln_gamma` holds natural logarithms of the activity coefficients. Use `exp` to get the coefficients. A value of 0 means ideal behaviour.

This program shows an error. The temperature is 0 K, and a temperature must be more than 0 K:

```rust
use ricemath_activity::{
    Error, Interaction, WILSON_WORK, wilson_ln_gamma,
};

fn main() -> Result<(), Error> {
    let lambda = Interaction::new(2, &[], &[], &[], &[])?;
    let mut work = [0.0; WILSON_WORK * 2];
    let mut ln_gamma = [0.0; 2];
    // The temperature must be more than 0 K, so this call
    // gives an error.
    let result = wilson_ln_gamma(
        &lambda,
        0.0,
        &[0.4, 0.6],
        &mut work,
        &mut ln_gamma,
    );
    match result {
        Ok(()) => println!("ln gamma = {ln_gamma:?}"),
        Err(error) => println!("error: {error}"),
    }
    Ok(())
}
```

It prints:

```text
error: invalid input t: must be finite and greater than 0
```

## SIMD kernels

The batch functions in `ricemath_activity::batch` can use a SIMD kernel on ARM64 (NEON). On x86-64 the AVX2 kernels were not faster than the scalar kernel and were removed, so the batch functions use the scalar kernel there.

- Turn the feature on: `cargo add ricemath-activity --features simd`, or `features = ["simd"]` in Cargo.toml.
- The feature is off by default. No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- Results have the same bits as the scalar functions. Errors are the same too.
- Speed gain depends on the function and the processor. See `docs/benchmarks.md` for measured values. Repeat them with `cargo bench --features simd --bench batch`.

## Functions

The [Python electrolyte functions](python/README.md#dhll_ln_gamma) are `dhll_ln_gamma`,
`edh_ln_gamma`, `davies_ln_gamma`, `pitzer_ln_gamma` and `pitzer_osmotic_coefficient`,
each also with an `_f32` form.

Every function works with `f32` and `f64`. The type `T` in a call is `f32` or `f64`. Each section covers both types.

- `ln gamma_i` is the natural logarithm of the activity coefficient of component `i`. It has no unit.
- `gE/(R T)` is the excess Gibbs energy divided by `R T`. It has no unit. To get the molar excess Gibbs energy in J/mol, multiply it by `GAS_CONSTANT * T`, with `T` in K.
- `x` and `y` are mole amounts. The functions turn them into fractions. `x1` is a mole fraction.

To select a method, use the guide index and its "Which function do I need?" map: [docs/guide/index.md](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/index.md). The task guides are:

- [Calculate Wilson, NRTL and UNIQUAC activity coefficients](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/activity-coefficients-wilson-nrtl-uniquac.md).
- [Calculate original and Dortmund UNIFAC activity coefficients from groups](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/activity-coefficients-unifac-dortmund.md).
- [Calculate regular solution and Flory-Huggins activity coefficients](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/activity-coefficients-regular-solution-flory-huggins.md).
- [Calculate binary Margules and van Laar activity coefficients](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/activity-coefficients-margules-van-laar.md).
- [Calculate bubble and dew pressure by the modified Raoult law](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/bubble-dew-pressure-modified-raoult.md).

Ada also provides the five native electrolyte functions for both float types: [`Dhll_Ln_Gamma`](docs/ada.md#dhll_ln_gamma), [`Edh_Ln_Gamma`](docs/ada.md#edh_ln_gamma), [`Davies_Ln_Gamma`](docs/ada.md#davies_ln_gamma), [`Pitzer_Ln_Gamma`](docs/ada.md#pitzer_ln_gamma) and [`Pitzer_Osmotic_Coefficient`](docs/ada.md#pitzer_osmotic_coefficient).

Index of the functions:

- [`wilson_ln_gamma`](#wilson_ln_gamma): Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model.
- [`wilson_gibbs_excess`](#wilson_gibbs_excess): Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model.
- [`nrtl_ln_gamma`](#nrtl_ln_gamma): Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model.
- [`nrtl_gibbs_excess`](#nrtl_gibbs_excess): Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model.
- [`uniquac_ln_gamma`](#uniquac_ln_gamma): Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape.
- [`uniquac_gibbs_excess`](#uniquac_gibbs_excess): Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC.
- [`unifac_work_len`](#unifac_work_len): Tells you how long the work slice must be for the original UNIFAC functions.
- [`unifac_ln_gamma`](#unifac_ln_gamma): Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model.
- [`unifac_gibbs_excess`](#unifac_gibbs_excess): Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model.
- [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma): Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model.
- [`unifac_dortmund_gibbs_excess`](#unifac_dortmund_gibbs_excess): Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model.
- [`regular_ln_gamma`](#regular_ln_gamma): Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model.
- [`regular_gibbs_excess`](#regular_gibbs_excess): Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model.
- [`regular_flory_huggins_ln_gamma`](#regular_flory_huggins_ln_gamma): Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term.
- [`regular_flory_huggins_gibbs_excess`](#regular_flory_huggins_gibbs_excess): Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term.
- [`margules_ln_gamma`](#margules_ln_gamma): Tells you how far each of two liquids is from ideal behaviour, with the Margules equation.
- [`margules_gibbs_excess`](#margules_gibbs_excess): Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation.
- [`van_laar_ln_gamma`](#van_laar_ln_gamma): Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation.
- [`van_laar_gibbs_excess`](#van_laar_gibbs_excess): Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation.
- [`bubble_pressure`](#bubble_pressure): Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds.
- [`dew_pressure`](#dew_pressure): Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds.

The modules also have module-qualified derivative functions, for example `nrtl::nrtl_ln_gamma_dn`. See the [module docs](https://docs.rs/ricemath-activity) for them.

### `wilson_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

- **Call:**

```rust,ignore
pub fn wilson_ln_gamma<T: Float>(
    lambda: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `lambda`: type `&Interaction<'_, T>`; unit none; the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: type `&mut [f64]`; unit f64 entries; spare memory of f64 numbers. It needs at least `WILSON_WORK * n` entries. `WILSON_WORK` is 1.
- `out`: type `&mut [T]`; unit none; the place for the answers. It must have exactly one entry for each component.

- **Result:** `()`. The values go into `out`, and they have no unit. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{Interaction, WILSON_WORK, wilson_ln_gamma};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let lambda = Interaction::new(2, &a, &[], &[], &[])?;
let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
let mut work = [0.0; WILSON_WORK * 2];
let mut out = [0.0; 2];
wilson_ln_gamma(&lambda, t, &x, &mut work, &mut out)?;
println!("ln gamma = {out:?}");
```

It prints:

```text
ln gamma = [0.022142640808548997, 0.013062357401335323]
```

- **Method:** Wilson model: it sums the interaction terms of each component and takes the logarithm.

#### Type `Interaction`

`Interaction` is a checked square table of interaction numbers. Wilson, NRTL, UNIQUAC and UNIFAC need it. Its fields are private. You make it with `Interaction::new(n, a, b, e, f)`:

- `n` (`usize`): the number of components. It must be more than 0.
- `a`, `b`, `e`, `f` (`&[T]`): four tables of `n * n` numbers each, row by row. A table can be empty, and then all its numbers are 0. The number for a pair is `a + b/T + e ln T + f T`, with `T` in K. `a` and `e` have no unit. `b` is in K. `f` is in 1/K. Each number must be finite. The numbers on the diagonal must be 0.
- `Interaction::count()` returns `n`.
- Error: `Error::InvalidInput` (name `n`, `a`, `b`, `e` or `f`) when `n` is 0, when a table has a length other than 0 or `n * n`, when a number is not finite, or when a diagonal number is not 0.

### `wilson_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

- **Call:**

```rust,ignore
pub fn wilson_gibbs_excess<T: Float>(
    lambda: &Interaction<'_, T>,
    t: T,
    x: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `lambda`: type `&Interaction<'_, T>`; unit none; the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

- **Result:** `T` (`f32` or `f64`), no unit. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{Interaction, wilson_gibbs_excess};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let lambda = Interaction::new(2, &a, &[], &[], &[])?;
let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
let g = wilson_gibbs_excess(&lambda, t, &x)?;
println!("gE/(R T) = {g}");
```

It prints:

```text
gE/(R T) = 0.016694470764220842
```

- **Method:** Wilson model: it sums the logarithms of these terms, weighted by the mole fractions.

### `nrtl_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

- **Call:**

```rust,ignore
pub fn nrtl_ln_gamma<T: Float>(
    tau: &Interaction<'_, T>,
    alpha: &[T],
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `tau`: type `&Interaction<'_, T>`; unit none; the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: type `&[T]`; unit none; the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: type `&mut [f64]`; unit f64 entries; spare memory of f64 numbers. It needs at least `NRTL_WORK * n` entries. `NRTL_WORK` is 2.
- `out`: type `&mut [T]`; unit none; the place for the answers. It must have exactly one entry for each component.

- **Result:** `()`. The values go into `out`, and they have no unit. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{Interaction, NRTL_WORK, nrtl_ln_gamma};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let tau = Interaction::new(2, &a, &[], &[], &[])?;
let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
let alpha = [0.0, 0.3, 0.3, 0.0]; // dimensionless, row by row
let mut work = [0.0; NRTL_WORK * 2];
let mut out = [0.0; 2];
nrtl_ln_gamma(&tau, &alpha, t, &x, &mut work, &mut out)?;
println!("ln gamma = {out:?}");
```

It prints:

```text
ln gamma = [-0.0411806912955678, -0.021011612047245942]
```

- **Method:** Nrtl model (renon and prausnitz): it applies the NRTL equations, with `G = exp(-alpha tau)`.

### `nrtl_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

- **Call:**

```rust,ignore
pub fn nrtl_gibbs_excess<T: Float>(
    tau: &Interaction<'_, T>,
    alpha: &[T],
    t: T,
    x: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `tau`: type `&Interaction<'_, T>`; unit none; the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: type `&[T]`; unit none; the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

- **Result:** `T` (`f32` or `f64`), no unit. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `alpha`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{Interaction, nrtl_gibbs_excess};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let tau = Interaction::new(2, &a, &[], &[], &[])?;
let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
let alpha = [0.0, 0.3, 0.3, 0.0]; // dimensionless, row by row
let g = nrtl_gibbs_excess(&tau, &alpha, t, &x)?;
println!("gE/(R T) = {g}");
```

It prints:

```text
gE/(R T) = -0.029079243746574668
```

- **Method:** Nrtl model (renon and prausnitz): it sums the NRTL logarithms, weighted by the mole fractions.

### `uniquac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

- **Call:**

```rust,ignore
pub fn uniquac_ln_gamma<T: Float>(
    r: &[T],
    q: &[T],
    tau: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `r`: type `&[T]`; unit none; the size number of each component. Each must be finite and above 0. No unit.
- `q`: type `&[T]`; unit none; the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: type `&Interaction<'_, T>`; unit none; the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: type `&mut [f64]`; unit f64 entries; spare memory of f64 numbers. It needs at least `UNIQUAC_WORK * n` entries. `UNIQUAC_WORK` is 1.
- `out`: type `&mut [T]`; unit none; the place for the answers. It must have exactly one entry for each component.

- **Result:** `()`. The values go into `out`, and they have no unit. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{Interaction, UNIQUAC_WORK, uniquac_ln_gamma};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let tau = Interaction::new(2, &a, &[], &[], &[])?;
let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
let (r, q) = ([2.1, 0.92], [1.97, 1.4]); // dimensionless
let mut work = [0.0; UNIQUAC_WORK * 2];
let mut out = [0.0; 2];
uniquac_ln_gamma(&r, &q, &tau, t, &x, &mut work, &mut out)?;
println!("ln gamma = {out:?}");
```

It prints:

```text
ln gamma = [0.20077667745269523, 0.16641623948928275]
```

- **Method:** Uniquac model (abrams and prausnitz): it adds a part for the size of the molecules and a part for how the molecules touch.

### `uniquac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

- **Call:**

```rust,ignore
pub fn uniquac_gibbs_excess<T: Float>(
    r: &[T],
    q: &[T],
    tau: &Interaction<'_, T>,
    t: T,
    x: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `r`: type `&[T]`; unit none; the size number of each component. Each must be finite and above 0. No unit.
- `q`: type `&[T]`; unit none; the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: type `&Interaction<'_, T>`; unit none; the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

- **Result:** `T` (`f32` or `f64`), no unit. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `r`, `q`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{Interaction, uniquac_gibbs_excess};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let tau = Interaction::new(2, &a, &[], &[], &[])?;
let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
let (r, q) = ([2.1, 0.92], [1.97, 1.4]); // dimensionless
let g = uniquac_gibbs_excess(&r, &q, &tau, t, &x)?;
println!("gE/(R T) = {g}");
```

It prints:

```text
gE/(R T) = 0.18016041467464783
```

- **Method:** Uniquac model (abrams and prausnitz): it sums these parts, weighted by the mole fractions.

### `unifac_work_len`

- **In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

- **Call:**

```rust,ignore
pub const fn unifac_work_len(n: usize, g: usize) -> usize
```

- **Inputs:**

- `n`: type `usize`; unit count; the number of components. none
- `g`: type `usize`; unit count; the number of subgroups. none

- **Result:** `usize`. The length `3 * g + n`, a whole number of f64 entries.

- **Errors:**

- None. This function does not give an error.

- **Example:**

```rust
use ricemath_activity::unifac_work_len;

let len = unifac_work_len(2, 3); // 2 components, 3 subgroups
println!("scratch entries = {len}");
```

It prints:

```text
scratch entries = 11
```

- **Method:** Original unifac model (fredenslund, jones and prausnitz): it computes `3 * g + n`.

### `unifac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

- **Call:**

```rust,ignore
pub fn unifac_ln_gamma<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `groups`: type `&Groups<'_, T>`; unit none; the groups of the mixture, from `Groups::new`. none
- `psi`: type `&Interaction<'_, T>`; unit none; the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: type `&mut [f64]`; unit f64 entries; spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.
- `out`: type `&mut [T]`; unit none; the place for the answers. It must have exactly one entry for each component.

- **Result:** `()`. The values go into `out`, and they have no unit. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{
    Groups, Interaction, unifac_ln_gamma, unifac_work_len,
};

let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let mut work = [0.0; unifac_work_len(2, 3)];
let mut out = [0.0; 2];
unifac_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out)?;
println!("ln gamma = {out:?}");
```

It prints:

```text
ln gamma = [0.008197591031707537, 0.010415051201020896]
```

- **Method:** Original unifac model (fredenslund, jones and prausnitz): it adds a part for the size and surface of the molecules and a part for the groups.

#### Type `Groups`

`Groups` describes each component as a set of groups. Its fields are private. You make it with `Groups::new(n, m, r, q, main, nu)`:

- `n` (`usize`): the number of components. It must be more than 0.
- `m` (`usize`): the number of subgroups. It must be more than 0.
- `r`, `q` (`&[T]`, no unit): the volume and the area of each subgroup, `m` entries each. Each must be more than 0.
- `main` (`&[usize]`): the main group index of each subgroup, `m` entries. The indices set the rows and columns of `psi`.
- `nu` (`&[T]`): how many times each subgroup is in each component, `n * m` entries, component by component. Each must be a whole number that is not negative. Each component must have at least one group.
- Methods `components()`, `subgroups()`, `main_groups()`, `r()`, `q()`, `main()` and `nu()` return what you gave.
- Error: `Error::InvalidInput` when a length, a value or an index breaks these rules.

### `unifac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

- **Call:**

```rust,ignore
pub fn unifac_gibbs_excess<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
) -> Result<T, Error>
```

- **Inputs:**

- `groups`: type `&Groups<'_, T>`; unit none; the groups of the mixture, from `Groups::new`. none
- `psi`: type `&Interaction<'_, T>`; unit none; the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: type `&mut [f64]`; unit f64 entries; spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.

- **Result:** `T` (`f32` or `f64`), no unit. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{
    Groups, Interaction, unifac_gibbs_excess, unifac_work_len,
};

let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let mut work = [0.0; unifac_work_len(2, 3)];
let g = unifac_gibbs_excess(&groups, &psi, t, &x, &mut work)?;
println!("gE/(R T) = {g}");
```

It prints:

```text
gE/(R T) = 0.009528067133295553
```

- **Method:** Original unifac model (fredenslund, jones and prausnitz): it sums the logarithms, weighted by the mole fractions.

### `unifac_dortmund_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

- **Call:**

```rust,ignore
pub fn unifac_dortmund_ln_gamma<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `groups`: type `&Groups<'_, T>`; unit none; the groups of the mixture, from `Groups::new`. none
- `psi`: type `&Interaction<'_, T>`; unit none; the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: type `&mut [f64]`; unit f64 entries; spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.
- `out`: type `&mut [T]`; unit none; the place for the answers. It must have exactly one entry for each component.

- **Result:** `()`. The values go into `out`, and they have no unit. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{
    Groups, Interaction, unifac_dortmund_ln_gamma, unifac_work_len,
};

let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let mut work = [0.0; unifac_work_len(2, 3)];
let mut out = [0.0; 2];
unifac_dortmund_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out)?;
println!("ln gamma = {out:?}");
```

It prints:

```text
ln gamma = [0.028190840030191962, 0.024913238709876294]
```

- **Method:** Dortmund unifac model (weidlich and gmehling): it adds the Dortmund part for the size of the molecules and a part for the groups.

### `unifac_dortmund_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

- **Call:**

```rust,ignore
pub fn unifac_dortmund_gibbs_excess<T: Float>(
    groups: &Groups<'_, T>,
    psi: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
) -> Result<T, Error>
```

- **Inputs:**

- `groups`: type `&Groups<'_, T>`; unit none; the groups of the mixture, from `Groups::new`. none
- `psi`: type `&Interaction<'_, T>`; unit none; the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: type `&mut [f64]`; unit f64 entries; spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.

- **Result:** `T` (`f32` or `f64`), no unit. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::{
    Groups, Interaction, unifac_dortmund_gibbs_excess, unifac_work_len,
};

let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let mut work = [0.0; unifac_work_len(2, 3)];
let g = unifac_dortmund_gibbs_excess(&groups, &psi, t, &x, &mut work)?;
println!("gE/(R T) = {g}");
```

It prints:

```text
gE/(R T) = 0.026224279238002562
```

- **Method:** Dortmund unifac model (weidlich and gmehling): it sums the logarithms, weighted by the mole fractions.

### `regular_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

- **Call:**

```rust,ignore
pub fn regular_ln_gamma<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `v`: type `&[T]`; unit m³/mol; the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: type `&[T]`; unit Pa½; the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: type `&mut [T]`; unit none; the place for the answers. It must have exactly one entry for each component.

- **Result:** `()`. The values go into `out`, and they have no unit. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::regular_ln_gamma;

let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let mut out = [0.0; 2];
regular_ln_gamma(&v, &delta, t, &x, &mut out)?;
println!("ln gamma = {out:?}");
```

It prints:

```text
ln gamma = [0.5637766642627783, 0.1252837031695063]
```

- **Method:** Regular solution model (scatchard and hildebrand): it uses the energy term alone.

### `regular_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

- **Call:**

```rust,ignore
pub fn regular_gibbs_excess<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `v`: type `&[T]`; unit m³/mol; the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: type `&[T]`; unit Pa½; the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

- **Result:** `T` (`f32` or `f64`), no unit. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::regular_gibbs_excess;

let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let g = regular_gibbs_excess(&v, &delta, t, &x)?;
println!("gE/(R T) = {g}");
```

It prints:

```text
gE/(R T) = 0.3006808876068151
```

- **Method:** Regular solution model (scatchard and hildebrand): it uses the energy term alone.

### `regular_flory_huggins_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

- **Call:**

```rust,ignore
pub fn regular_flory_huggins_ln_gamma<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `v`: type `&[T]`; unit m³/mol; the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: type `&[T]`; unit Pa½; the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: type `&mut [T]`; unit none; the place for the answers. It must have exactly one entry for each component.

- **Result:** `()`. The values go into `out`, and they have no unit. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::regular_flory_huggins_ln_gamma;

let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let mut out = [0.0; 2];
regular_flory_huggins_ln_gamma(&v, &delta, t, &x, &mut out)?;
println!("ln gamma = {out:?}");
```

It prints:

```text
ln gamma = [0.4687730350170427, 0.098427254483716]
```

- **Method:** Regular solution model with the flory-huggins term: it uses the energy term and the size term.

### `regular_flory_huggins_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

- **Call:**

```rust,ignore
pub fn regular_flory_huggins_gibbs_excess<T: Float>(
    v: &[T],
    delta: &[T],
    t: T,
    x: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `v`: type `&[T]`; unit m³/mol; the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: type `&[T]`; unit Pa½; the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: type `T`; unit K; the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

- **Result:** `T` (`f32` or `f64`), no unit. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:**

- Cause: An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::regular_flory_huggins_gibbs_excess;

let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let g = regular_flory_huggins_gibbs_excess(&v, &delta, t, &x)?;
println!("gE/(R T) = {g}");
```

It prints:

```text
gE/(R T) = 0.2465655666970467
```

- **Method:** Regular solution model with the flory-huggins term: it uses the energy term and the size term.

### `margules_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:**

```rust,ignore
pub fn margules_ln_gamma<T: Float>(
    a12: T,
    a21: T,
    x1: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `a12`: type `T`; unit none; the first parameter. It must be finite.
- `a21`: type `T`; unit none; the second parameter. It must be finite.
- `x1`: type `T`; unit none; the mole fraction of component 1. A finite number from 0 to 1, both included.

- **Result:** `[T; 2]` (`f32` or `f64`), no unit. An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

- **Errors:**

- Cause: `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::margules_ln_gamma;

let (a12, a21, x1) = (0.5_f64, 0.8, 0.4); // dimensionless
let out = margules_ln_gamma(a12, a21, x1)?;
println!("ln gamma = {out:?}");
```

It prints:

```text
ln gamma = [0.26639999999999997, 0.07040000000000002]
```

- **Method:** Two-parameter margules model: it evaluates the closed Margules equations for the two components.

### `margules_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

- **Call:**

```rust,ignore
pub fn margules_gibbs_excess<T: Float>(
    a12: T,
    a21: T,
    x1: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a12`: type `T`; unit none; the first parameter. It must be finite.
- `a21`: type `T`; unit none; the second parameter. It must be finite.
- `x1`: type `T`; unit none; the mole fraction of component 1. A finite number from 0 to 1, both included.

- **Result:** `T` (`f32` or `f64`), no unit. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:**

- Cause: `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::margules_gibbs_excess;

let (a12, a21, x1) = (0.5_f64, 0.8, 0.4); // dimensionless
let g = margules_gibbs_excess(a12, a21, x1)?;
println!("gE/(R T) = {g}");
```

It prints:

```text
gE/(R T) = 0.14880000000000002
```

- **Method:** Two-parameter margules model: it evaluates the closed Margules formula for the mixture.

### `van_laar_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:**

```rust,ignore
pub fn van_laar_ln_gamma<T: Float>(
    a12: T,
    a21: T,
    x1: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `a12`: type `T`; unit none; the first parameter. It must be finite.
- `a21`: type `T`; unit none; the second parameter. It must be finite.
- `x1`: type `T`; unit none; the mole fraction of component 1. A finite number from 0 to 1, both included.

- **Result:** `[T; 2]` (`f32` or `f64`), no unit. An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

- **Errors:**

- Cause: `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::van_laar_ln_gamma;

let (a12, a21, x1) = (0.5_f64, 0.8, 0.4); // dimensionless
let out = van_laar_ln_gamma(a12, a21, x1)?;
println!("ln gamma = {out:?}");
```

It prints:

```text
ln gamma = [0.24913494809688586, 0.06920415224913498]
```

- **Method:** Two-parameter van laar model: it evaluates the closed Van Laar equations for the two components.

### `van_laar_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

- **Call:**

```rust,ignore
pub fn van_laar_gibbs_excess<T: Float>(
    a12: T,
    a21: T,
    x1: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a12`: type `T`; unit none; the first parameter. It must be finite.
- `a21`: type `T`; unit none; the second parameter. It must be finite.
- `x1`: type `T`; unit none; the mole fraction of component 1. A finite number from 0 to 1, both included.

- **Result:** `T` (`f32` or `f64`), no unit. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:**

- Cause: `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `Error::NoValue` when the result is not finite or does not fit in the output type.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs.

- **Example:**

```rust
use ricemath_activity::van_laar_gibbs_excess;

let (a12, a21, x1) = (0.5_f64, 0.8, 0.4); // dimensionless
let g = van_laar_gibbs_excess(a12, a21, x1)?;
println!("gE/(R T) = {g}");
```

It prints:

```text
gE/(R T) = 0.14117647058823532
```

- **Method:** Two-parameter van laar model: it evaluates the closed Van Laar formula for the mixture.

### `bubble_pressure`

- **In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

- **Call:**

```rust,ignore
pub fn bubble_pressure<
    T: Float,
    F: FnMut(&[T], &mut [T]) -> Result<(), Error>,
>(
    psat: &[T],
    x: &[T],
    ln_gamma: F,
    y: &mut [T],
) -> Result<T, Error>
```

- **Inputs:**

- `psat`: type `&[T]`; unit one pressure unit; the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: type `F: FnMut(&[T], &mut [T]) -> Result<(), Error>`; unit none; a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `x`: type `&[T]`; unit mole amount, one unit; the amount of each component in the liquid. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `y`: type `&mut [T]`; unit none; the place for the vapour fractions. It must have exactly one entry for each component.

- **Result:** `T` (`f32` or `f64`), in the unit of `psat`. The bubble pressure, in the unit of `psat`. It also writes the vapour fractions into `y`.

- **Errors:**

- Cause: `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`Error::InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`Error::NoValue`); this happens with `f32` when the pressure is too big.
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs. Check the function that you pass as `ln_gamma`, because its errors pass through.

- **Example:**

```rust
use ricemath_activity::{
    Interaction, WILSON_WORK, bubble_pressure, wilson_ln_gamma,
};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let lambda = Interaction::new(2, &a, &[], &[], &[])?;
let t = 350.0; // K
let psat = [20.0, 80.0]; // one common pressure unit
let mut model_work = [0.0; WILSON_WORK * 2];
let activity = |x: &[f64], out: &mut [f64]| {
    wilson_ln_gamma(&lambda, t, x, &mut model_work, out)
};
let liquid = [0.25, 0.75]; // mole amounts
let mut vapor = [0.0; 2];
let p = bubble_pressure(&psat, &liquid, activity, &mut vapor)?;
println!("bubble pressure = {p}; vapor fractions = {vapor:?}");
```

It prints:

```text
bubble pressure = 65.52786754109472; vapor fractions = [0.0792445741441843, 0.9207554258558156]
```

- **Method:** Modified raoult law: it sums mole fraction times activity coefficient times saturation pressure over the components.

### `dew_pressure`

- **In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

- **Call:**

```rust,ignore
pub fn dew_pressure<
    T: Float,
    F: FnMut(&[T], &mut [T]) -> Result<(), Error>,
>(
    psat: &[T],
    y: &[T],
    ln_gamma: F,
    work: &mut [T],
    x: &mut [T],
) -> Result<T, Error>
```

- **Inputs:**

- `psat`: type `&[T]`; unit one pressure unit; the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: type `F: FnMut(&[T], &mut [T]) -> Result<(), Error>`; unit none; a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `y`: type `&[T]`; unit mole amount, one unit; the amount of each component in the vapour. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `work`: type `&mut [T]`; unit `T` entries; spare memory of the number type. It must be at least as long as `psat`.
- `x`: type `&mut [T]`; unit none; the place for the liquid fractions. It must have exactly one entry for each component.

- **Result:** `T` (`f32` or `f64`), in the unit of `psat`. The dew pressure, in the unit of `psat`. It also writes the liquid fractions into `x`.

- **Errors:**

- Cause: `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`Error::InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`Error::NoValue`). Or the search does not settle within `DEW_STEPS` (200) steps (`Error::NotConverged`).
- To correct it: read `name` in `Error::InvalidInput`, and change that input to meet its limits in the table above. For `Error::NoValue`, use less extreme inputs. Check the function that you pass as `ln_gamma`, because its errors pass through. For `Error::NotConverged`, check that `psat` and the activity function suit the mixture.

- **Example:**

```rust
use ricemath_activity::{
    Interaction, WILSON_WORK, dew_pressure, wilson_ln_gamma,
};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let lambda = Interaction::new(2, &a, &[], &[], &[])?;
let t = 350.0; // K
let psat = [20.0, 80.0]; // one common pressure unit
let mut model_work = [0.0; WILSON_WORK * 2];
let activity = |x: &[f64], out: &mut [f64]| {
    wilson_ln_gamma(&lambda, t, x, &mut model_work, out)
};
let vapor = [0.5, 0.5]; // mole amounts
let (mut work, mut liquid) = ([0.0; 2], [0.0; 2]);
let p = dew_pressure(&psat, &vapor, activity, &mut work, &mut liquid)?;
println!("dew pressure = {p}; liquid fractions = {liquid:?}");
```

It prints:

```text
dew pressure = 32.31640006498813; liquid fractions = [0.8064267075340943, 0.1935732924659058]
```

- **Method:** Modified raoult law: it starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

## Errors

The functions return `Result<_, Error>`. `Error` is non-exhaustive and implements `Display`.

- `Error::InvalidInput { name, reason }`: a wrong length, NaN, infinity, or an argument outside its rules. `name` is the argument name. The checks follow the order of the arguments. Constructors check their fields when they make the value.
- `Error::NoValue`: an intermediate value or a result is not a finite value, for example after an overflow.
- `Error::NotConverged { steps }`: `dew_pressure` did not converge in `DEW_STEPS` (200) steps.
- The bubble and dew functions return the errors of your activity function. After an error, the output slices hold unspecified values.

Rules for inputs:

- A temperature must be finite and more than 0 K.
- A composition slice must have the component count of the model. Its entries must be finite and not negative, and their sum must be finite and positive. A zero entry is allowed, which includes infinite dilution. A binary `x1` must be in [0, 1].
- All parameters must be finite. Regular solution volumes must be positive (m³/mol). Solubility parameters must not be negative (Pa½). NRTL `alpha` values must not be negative. UNIQUAC `r` and `q` must be positive.
- The two van Laar parameters must both be zero, or nonzero with the same sign.
- Saturation pressures must be positive. They must use one pressure unit, at the model temperature.
- `Interaction::new` takes row-major square tables with zero diagonals. An empty table means zero. `Groups::new` checks positive `r` and `q`, the main-group indices, and whole subgroup counts that are not negative.
- These checks do not show that a model is physically valid. You must choose parameters that suit the mixture and the temperature.

Scratch memory (the `work` slices; the crate allocates nothing):

- For `n` components, an output slice has exactly `n` entries.
- Wilson, NRTL and UNIQUAC need at least `WILSON_WORK * n`, `NRTL_WORK * n` or `UNIQUAC_WORK * n` `f64` entries.
- Both UNIFAC models need `unifac_work_len(n, g)` `f64` entries.
- `dew_pressure` needs `n` scratch entries of the input float type.

## Number types

Each plain function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds once at the end. The `name_u` form takes measured numbers, and `name_ratio` takes integers and exact ratios. A ratio result is exact when the listed formula uses only exact arithmetic. An integer that `f64` cannot hold exactly is an error instead of being rounded. The complete list is in `docs/number-forms.tsv`.

For example, `margules_gibbs_excess(1.0, 1.0, 0.5)` returns `0.25`; `margules_gibbs_excess_f32(1.0, 1.0, 0.5)` returns `0.25_f32`; `margules_gibbs_excess_u(1±0, 1±0, 0.5±0)` returns `0.25 ± 0`; and `margules_gibbs_excess_ratio(1, 2, (1, 3))` returns exactly `8/27`.

## Accuracy

The crate was tested on 20 numerical functions for both float types. The test cases are 2,651 for `f64` (292 of them check error results) and 2,643 for `f32` (296 of them check error results).

- Each result was compared with a value that was calculated again with 60 decimal digits (the mpmath library). The model equations were also checked for exact identities, such as the ideal limits, the scaling of the amounts and the order of the components.
- The error is in units of `eps * scale`. `eps` is the machine epsilon of the float type. For `ln gamma` and excess energy, `scale` is the larger of the absolute reference value and 1. For pressures and fractions, `scale` is the absolute reference value, and a zero must be exact.
- The largest error is 182.4 units of `eps * scale`, for `dew_pressure` with `f32`.
- These numbers are measured errors on the test cases. They are not bounds for all inputs.
- No independent activity coefficient library was used for a comparison.

The full list is in [the validation report](https://github.com/ricemath/ricemath-activity/blob/main/docs/validation-report.json).

## Numbers with an uncertainty

Everything above works with plain numbers. If an input is a measurement, each Margules, van Laar and electrolyte function has a form with the suffix `_u`. It takes a value and a standard deviation for each real input and gives the same value with a standard deviation:

```rust,no_run
let plain = margules_gibbs_excess(1.3_f64, 0.7, 0.35)?;
let m = |v, s| Measured::new(v, s).unwrap();
let r = margules_gibbs_excess_u(m(1.3, 0.01), m(0.7, 0.01), m(0.35, 0.005))?;
// r.value equals plain; r.std_dev is the standard deviation of the result.
```

The Rust type `Measured` is shared by the ricemath libraries (`ricemath-core`). The plain call does not change. [The guide](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md) has the details.

## Sources

The crate uses these published models. The author wrote the equations from memory. The author did not read the papers or the book for them, so this page gives no equation number or page.

- Wilson (1964), NRTL (Renon and Prausnitz, 1968) and UNIQUAC (Abrams and Prausnitz, 1975).
- Original UNIFAC (Fredenslund, Jones and Prausnitz, 1975) and Dortmund UNIFAC (Weidlich and Gmehling, 1987).
- Regular solution (Hildebrand and Scott), Flory-Huggins (Flory 1942, Huggins 1942), Margules (1895) and van Laar (1910).
- Modified Raoult law: a textbook relation for an ideal vapour and a liquid with activity coefficients.

The [bibliography](https://github.com/ricemath/ricemath-activity/blob/main/docs/bibliography/README.md) names the source of each function.

The crate has no table of published parameters. No code of another library was read or copied. For the citation table with the exact state of each source, see [PROVENANCE.md](https://github.com/ricemath/ricemath-activity/blob/main/PROVENANCE.d/_frame.md).

## Release notes

- **0.1.2** (2026-12-14): new pages and batch functions.
  - New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
  - New module `batch`: `margules_ln_gamma_batch`, `margules_gibbs_excess_batch`, `van_laar_ln_gamma_batch` and `van_laar_gibbs_excess_batch` compute many mixtures in one call. Each result has the same bits and the same error as one call of the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
  - No change to the other functions or their results.
- **0.1.1** (2026-12-08): published on crates.io. [CHANGELOG.md](https://github.com/ricemath/ricemath-activity/blob/main/CHANGELOG.d/_frame.md) has no separate list of changes for this version.
- **0.1.0** (2026-12-07): first release.
  - Shared types: `Float` for `f32` and `f64`, `Error`, `Interaction`, `Groups` and `GAS_CONSTANT`.
  - Wilson, NRTL, UNIQUAC, original UNIFAC and Dortmund UNIFAC, each with `ln_gamma` and `gibbs_excess` functions, and `unifac_work_len`.
  - Regular solution and Flory-Huggins, Margules and van Laar functions.
  - `bubble_pressure` and `dew_pressure` by the modified Raoult law.
  - The crate is `no_std`, allocates no memory and has `libm` as its only dependency. No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-activity/blob/main/CHANGELOG.d/_frame.md).

## Help

To report a problem or to ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-activity/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
