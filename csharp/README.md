# C# and .NET activity models

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

This library calculates activity coefficients for liquid mixtures, excess Gibbs energies,
composition derivatives and bubble and dew pressures. It also provides electrolyte models.
You supply the chemical parameters. The library contains no parameter tables.

The source is at [https://github.com/ricemath/ricemath-activity/tree/main/csharp](https://github.com/ricemath/ricemath-activity/tree/main/csharp).

## Install

Use .NET 10 or newer on a 64-bit system. Until the package is on NuGet, build it from the source.

### Build from the source

Run these steps in a copy of the repository. The assembly is `RiceMath.Activity`. It calls the C
library `ricemath_activity_capi`, which must match your operating system and architecture.

```sh
cargo build --release -p ricemath-activity-capi
dotnet build csharp/src/RiceMath.Activity.csproj -c Release
dotnet add reference csharp/src/RiceMath.Activity.csproj
export RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so"
```

Run `dotnet add reference` in the folder of your own project, with the path of the project file
adjusted. The environment variable `RICEMATH_ACTIVITY_LIB` names the C library file. On macOS the
file is `libricemath_activity_capi.dylib`. On Windows it is `ricemath_activity_capi.dll`.

### Install the package

When the package is on NuGet, this command installs it. The package holds the C library, so you
install no other library:

```sh
dotnet add package RiceMath.Activity
```

The package has no package dependency. It holds the C library in `runtimes/<rid>/native/` for these
platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`. The platform
`win-arm64` is not built, so the package has no library for it. On `win-arm64`, build the C library
from the source tree and set `RICEMATH_ACTIVITY_LIB`.

The loader tries, in order, the file named by the environment variable `RICEMATH_ACTIVITY_LIB`,
the library that ships next to the package, and the system library search.
The file name is `libricemath_activity_capi.so` on Linux, `libricemath_activity_capi.dylib` on macOS
and `ricemath_activity_capi.dll` on Windows. When no library loads, the error names the
variable and the expected file name.

## Example

This complete program prints the activity logarithms of a Margules mixture, the excess
Gibbs energy, and the error of a bad mole fraction:

```csharp
using System;
using RiceMath.Activity;

double[] ln = ActivityApi.MargulesLnGamma(1.0, 1.0, 0.5);
Console.WriteLine($"[{ln[0]}, {ln[1]}]");
Console.WriteLine(ActivityApi.MargulesGibbsExcess(1.0, 1.0, 0.5));
try
{
    ActivityApi.MargulesGibbsExcess(1.0, 1.0, -0.1);
}
catch (ActivityException error)
{
    Console.WriteLine($"{error.Kind} field={error.Field}");
}
```

Run it with the library path set:

```sh
RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" dotnet run
```

Output:

```text
[0.25, 0.25]
0.25
InvalidInput field=x1
```

### F#

```fsharp
open RiceMath.Activity

let ln = ActivityApi.MargulesLnGamma(1.0, 1.0, 0.5)
printfn "%A" ln
printfn "%f" (ActivityApi.MargulesGibbsExcess(1.0, 1.0, 0.5))
```

Output:

```text
[|0.25; 0.25|]
0.250000
```

### Visual Basic

```vb
Imports RiceMath.Activity

Module Example
    Sub Main()
        Dim ln As Double() = ActivityApi.MargulesLnGamma(1.0, 1.0, 0.5)
        Console.WriteLine(ln(0) & " " & ln(1))
        Console.WriteLine(ActivityApi.MargulesGibbsExcess(1.0, 1.0, 0.5))
    End Sub
End Module
```

Output:

```text
0.25 0.25
0.25
```

## Errors and memory

Every rejected C call throws `ActivityException`. Its `Kind` is an `ErrorKind`:
`InvalidInput`, `NoValue`, `NotConverged`, `NullPointer`, `Panic` or `UnknownError`.
`Field` and `Reason` name the input and the cause. `Position` is the zero-based argument
position, or -1 when absent. `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`
are set only when the library reports them. The message lists all the fields that are set.
No status code is ever returned as a number.

Each call copies nothing that you keep: inputs are read during the call and results are new
arrays. Calls are safe on several threads when you do not change your inputs during a call.
A callback runs on the calling thread and must fill every logarithm in its output span.
If a callback throws, the solve stops and the same exception comes out of the method.
The exception never crosses the C call.

## Parameters and results

Methods are static on `ActivityApi`. Use `double` and `ReadOnlySpan<double>` for the f64 form.
Use `float` and `ReadOnlySpan<float>` for the f32 overload. Lengths are inferred.
Every function of the C header has a method, except one that is listed here:
`rm_activity_error_kind` has no method, because the library never gives a status code to
the caller; each failure is an `ActivityException`.

- `Interaction<T>(N, A, B, E, F)` holds a row-major n by n table. Its value is
  `a + b/t + e ln(t) + f t`. `a` and `e` have no unit, `b` is in K, and `f` is in 1/K.
  Coefficients must be finite and diagonal values zero.
- `Nrtl<T>(Tau, Alpha)` adds a dimensionless row-major n by n non-randomness table.
- `Uniquac<T>(Tau, R, Q)` adds dimensionless molecular volumes and surfaces, each length n.
- `Regular<T>(V, Delta)` takes molar volumes in m³/mol and solubility parameters in Pa½.
- `Groups<T>(N, M, R, Q, Main, Nu)` takes dimensionless subgroup volumes and surfaces,
  zero-based main group indices, and n by subgroup-count nonnegative whole counts.
- `Unifac<T>(Groups, Psi)` combines groups with the m by m main-group interaction table.
- `PhaseResult<T>(Pressure, Fractions)` returns pressure in the input pressure unit and
  mole fractions of the opposite phase.

All temperatures are in K and must be positive. Compositions are finite nonnegative mole
amounts with a positive sum. Logarithms and `gE/(R T)` have no unit. Derivative matrices
are row-major. Work and output lengths are managed by the binding.

### margulesLnGamma


**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `ErrorKind.InvalidInput`). Or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules equations for the two components.

`double[] MargulesLnGamma(double a12, double a21, double x1)`

`float[] MargulesLnGamma(float a12, float a21, float x1)`

### margulesGibbsExcess


**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns one dimensionless number.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `ErrorKind.InvalidInput`). Or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules formula for the mixture.

`double MargulesGibbsExcess(double a12, double a21, double x1)`

`float MargulesGibbsExcess(float a12, float a21, float x1)`

### vanLaarLnGamma


**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `ErrorKind.InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar equations for the two components.

`double[] VanLaarLnGamma(double a12, double a21, double x1)`

`float[] VanLaarLnGamma(float a12, float a21, float x1)`

### vanLaarGibbsExcess


**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns one dimensionless number.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `ErrorKind.InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar formula for the mixture.

`double VanLaarGibbsExcess(double a12, double a21, double x1)`

`float VanLaarGibbsExcess(float a12, float a21, float x1)`

### wilsonLnGamma


**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `t`, `x`, `work`, `out`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the interaction terms of each component and takes the logarithm.

`double[] WilsonLnGamma(Interaction<double> lambda, double t, ReadOnlySpan<double> x)`

`float[] WilsonLnGamma(Interaction<float> lambda, float t, ReadOnlySpan<float> x)`

### wilsonGibbsExcess


**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `t`, `x`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms of these terms, weighted by the mole fractions.

`double WilsonGibbsExcess(Interaction<double> lambda, double t, ReadOnlySpan<double> x)`

`float WilsonGibbsExcess(Interaction<float> lambda, float t, ReadOnlySpan<float> x)`

### nrtlLnGamma


**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

**Inputs:**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.

`double[] NrtlLnGamma(Nrtl<double> model, double t, ReadOnlySpan<double> x)`

`float[] NrtlLnGamma(Nrtl<float> model, float t, ReadOnlySpan<float> x)`

### nrtlGibbsExcess


**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

**Inputs:**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `alpha`, `t`, `x`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the NRTL logarithms, weighted by the mole fractions.

`double NrtlGibbsExcess(Nrtl<double> model, double t, ReadOnlySpan<double> x)`

`float NrtlGibbsExcess(Nrtl<float> model, float t, ReadOnlySpan<float> x)`

### uniquacLnGamma


**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

**Inputs:**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It adds a part for the size of the molecules and a part for how the molecules touch.

`double[] UniquacLnGamma(Uniquac<double> model, double t, ReadOnlySpan<double> x)`

`float[] UniquacLnGamma(Uniquac<float> model, float t, ReadOnlySpan<float> x)`

### uniquacGibbsExcess


**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

**Inputs:**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `r`, `q`, `t`, `x`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums these parts, weighted by the mole fractions.

`double UniquacGibbsExcess(Uniquac<double> model, double t, ReadOnlySpan<double> x)`

`float UniquacGibbsExcess(Uniquac<float> model, float t, ReadOnlySpan<float> x)`

### regularLnGamma


**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term alone.

`double[] RegularLnGamma(Regular<double> model, double t, ReadOnlySpan<double> x)`

`float[] RegularLnGamma(Regular<float> model, float t, ReadOnlySpan<float> x)`

### regularGibbsExcess


**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term alone.

`double RegularGibbsExcess(Regular<double> model, double t, ReadOnlySpan<double> x)`

`float RegularGibbsExcess(Regular<float> model, float t, ReadOnlySpan<float> x)`

### regularFloryHugginsLnGamma


**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term and the size term.

`double[] RegularFloryHugginsLnGamma(Regular<double> model, double t, ReadOnlySpan<double> x)`

`float[] RegularFloryHugginsLnGamma(Regular<float> model, float t, ReadOnlySpan<float> x)`

### regularFloryHugginsGibbsExcess


**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term and the size term.

`double RegularFloryHugginsGibbsExcess(Regular<double> model, double t, ReadOnlySpan<double> x)`

`float RegularFloryHugginsGibbsExcess(Regular<float> model, float t, ReadOnlySpan<float> x)`

### unifacLnGamma


**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It adds a part for the size and surface of the molecules and a part for the groups.

`double[] UnifacLnGamma(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float[] UnifacLnGamma(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### unifacGibbsExcess


**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms, weighted by the mole fractions.

`double UnifacGibbsExcess(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float UnifacGibbsExcess(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### unifacDortmundLnGamma


**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.

`double[] UnifacDortmundLnGamma(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float[] UnifacDortmundLnGamma(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### unifacDortmundGibbsExcess


**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms, weighted by the mole fractions.

`double UnifacDortmundGibbsExcess(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float UnifacDortmundGibbsExcess(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### unifacWorkLen


**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

**Inputs:**

- `n`: the number of components.
- `g`: the number of subgroups.

**Result:** Returns the required scratch length as a `long`.

**It fails when:** It does not fail.

**Method:** It computes `3 * g + n`.

`nuint UnifacWorkLen(nuint n, nuint g)`

### unifacDtWorkLen

**In plain words:** Tells you how long the work slice must be for the UNIFAC temperature derivative functions.

**Inputs:**

- `g`: the number of subgroups.

**Result:** Returns the required scratch length as a `nuint`.

**It fails when:** It does not fail.

**Method:** It computes `7 * g`.

`nuint UnifacDtWorkLen(nuint g)`

### unifacDnWorkLen

**In plain words:** Tells you how long the work slice must be for the UNIFAC composition derivative functions.

**Inputs:**

- `g`: the number of subgroups.

**Result:** Returns the required scratch length as a `nuint`.

**It fails when:** It does not fail.

**Method:** It computes `6 * g`.

`nuint UnifacDnWorkLen(nuint g)`

### unifacLnGammaDt

Calculates the temperature derivatives of the activity logarithms with the UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in 1/K: n entries.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDtWorkLen(g)`.

`double[] UnifacLnGammaDt(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float[] UnifacLnGammaDt(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### unifacExcessEnthalpy

Calculates the molar excess enthalpy with the UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in J/mol: one value.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDtWorkLen(g)`.

`double UnifacExcessEnthalpy(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float UnifacExcessEnthalpy(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### unifacLnGammaDn

Calculates the composition derivative matrix of the activity logarithms with the UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in no unit: n by n entries, row by row.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDnWorkLen(g)`.

`double[] UnifacLnGammaDn(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float[] UnifacLnGammaDn(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### unifacDortmundLnGammaDt

Calculates the temperature derivatives of the activity logarithms with the Dortmund UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in 1/K: n entries.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDtWorkLen(g)`.

`double[] UnifacDortmundLnGammaDt(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float[] UnifacDortmundLnGammaDt(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### unifacDortmundExcessEnthalpy

Calculates the molar excess enthalpy with the Dortmund UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in J/mol: one value.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDtWorkLen(g)`.

`double UnifacDortmundExcessEnthalpy(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float UnifacDortmundExcessEnthalpy(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### unifacDortmundLnGammaDn

Calculates the composition derivative matrix of the activity logarithms with the Dortmund UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in no unit: n by n entries, row by row.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDnWorkLen(g)`.

`double[] UnifacDortmundLnGammaDn(Unifac<double> model, double t, ReadOnlySpan<double> x)`

`float[] UnifacDortmundLnGammaDn(Unifac<float> model, float t, ReadOnlySpan<float> x)`

### margulesLnGammaDx


Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns two derivatives d(ln gamma_i)/dx1, with no unit.

`double[] MargulesLnGammaDx(double a12, double a21, double x1)`

`float[] MargulesLnGammaDx(float a12, float a21, float x1)`

### margulesStability


Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns the dimensionless binary stability value. Positive means locally stable.

`double MargulesStability(double a12, double a21, double x1)`

`float MargulesStability(float a12, float a21, float x1)`

### vanLaarLnGammaDx


Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns two derivatives d(ln gamma_i)/dx1, with no unit.

`double[] VanLaarLnGammaDx(double a12, double a21, double x1)`

`float[] VanLaarLnGammaDx(float a12, float a21, float x1)`

### vanLaarStability


Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns the dimensionless binary stability value. Positive means locally stable.

`double VanLaarStability(double a12, double a21, double x1)`

`float VanLaarStability(float a12, float a21, float x1)`

### nrtlLnGammaDn


Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`double[] NrtlLnGammaDn(Nrtl<double> model, double t, ReadOnlySpan<double> x)`

`float[] NrtlLnGammaDn(Nrtl<float> model, float t, ReadOnlySpan<float> x)`

### regularLnGammaDn


Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`double[] RegularLnGammaDn(Regular<double> model, double t, ReadOnlySpan<double> x)`

`float[] RegularLnGammaDn(Regular<float> model, float t, ReadOnlySpan<float> x)`

### regularFloryHugginsLnGammaDn


Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`double[] RegularFloryHugginsLnGammaDn(Regular<double> model, double t, ReadOnlySpan<double> x)`

`float[] RegularFloryHugginsLnGammaDn(Regular<float> model, float t, ReadOnlySpan<float> x)`

### uniquacLnGammaDn


Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`double[] UniquacLnGammaDn(Uniquac<double> model, double t, ReadOnlySpan<double> x)`

`float[] UniquacLnGammaDn(Uniquac<float> model, float t, ReadOnlySpan<float> x)`

### bubblePressure


**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `x`: the amount of each component in the liquid. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.

**Result:** Returns a `PhaseResult` record: pressure and opposite-phase fractions.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`ActivityException` with `ErrorKind.InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`ErrorKind.NoValue`); this happens with `f32` when the pressure is too big.

**Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

`PhaseResult<double> BubblePressure(ReadOnlySpan<double> psat, ReadOnlySpan<double> x, ActivityCallback lnGamma)`

`PhaseResult<float> BubblePressure(ReadOnlySpan<float> psat, ReadOnlySpan<float> x, ActivityCallbackF32 lnGamma)`

### dewPressure


**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `y`: the amount of each component in the vapour. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.

**Result:** Returns a `PhaseResult` record: pressure and opposite-phase fractions.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`ActivityException` with `ErrorKind.InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`ErrorKind.NoValue`). Or the search does not settle within `200` (200) steps (`ErrorKind.NotConverged`).

**Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

`PhaseResult<double> DewPressure(ReadOnlySpan<double> psat, ReadOnlySpan<double> y, ActivityCallback lnGamma)`

`PhaseResult<float> DewPressure(ReadOnlySpan<float> psat, ReadOnlySpan<float> y, ActivityCallbackF32 lnGamma)`

### dhllLnGamma


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`double DhllLnGamma(double a, double zPlus, double zMinus, double ionicStrength)`

`float DhllLnGamma(float a, float zPlus, float zMinus, float ionicStrength)`

### edhLnGamma


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
`ba` is the size factor in (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`double EdhLnGamma(double a, double ba, double zPlus, double zMinus, double ionicStrength)`

`float EdhLnGamma(float a, float ba, float zPlus, float zMinus, float ionicStrength)`

### daviesLnGamma


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`double DaviesLnGamma(double a, double zPlus, double zMinus, double ionicStrength)`

`float DaviesLnGamma(float a, float zPlus, float zMinus, float ionicStrength)`

### pitzerLnGamma


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
`aPhi` and `alpha` are in (kg/mol)½, `beta0` and `beta1` in kg/mol,
and `cPhi` in (kg/mol)².
`zM`, `zX` are positive charge magnitudes and `nuM`, `nuX` are whole stoichiometric counts.
The Pitzer b convention is fixed at 1.2 (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`double PitzerLnGamma(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality)`

`float PitzerLnGamma(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality)`

### pitzerOsmoticCoefficient


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
`aPhi` and `alpha` are in (kg/mol)½, `beta0` and `beta1` in kg/mol,
and `cPhi` in (kg/mol)².
`zM`, `zX` are positive charge magnitudes and `nuM`, `nuX` are whole stoichiometric counts.
The Pitzer b convention is fixed at 1.2 (kg/mol)½.
Returns an osmotic coefficient.

`double PitzerOsmoticCoefficient(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality)`

`float PitzerOsmoticCoefficient(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality)`

### version

`string Version()` returns the C library version. It has no inputs.

### errorKindName

`string ErrorKindName(ErrorKind kind)` returns the native spelling of an error kind.

## Temperature and amount derivatives

### wilsonLnGammaDt


Inputs are an `Interaction` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is 1/K, n entries.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`double[] WilsonLnGammaDt(Interaction<double> lambda, double t, ReadOnlySpan<double> x)`

`float[] WilsonLnGammaDt(Interaction<float> lambda, float t, ReadOnlySpan<float> x)`

### wilsonExcessEnthalpy


Inputs are an `Interaction` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is J/mol.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`double WilsonExcessEnthalpy(Interaction<double> lambda, double t, ReadOnlySpan<double> x)`

`float WilsonExcessEnthalpy(Interaction<float> lambda, float t, ReadOnlySpan<float> x)`

### wilsonLnGammaDn


Inputs are an `Interaction` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is dimensionless, n by n row-major.
Matrix entry (i,j) is sum(amounts) times d ln(gamma_i)/dN_j.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`double[] WilsonLnGammaDn(Interaction<double> lambda, double t, ReadOnlySpan<double> x)`

`float[] WilsonLnGammaDn(Interaction<float> lambda, float t, ReadOnlySpan<float> x)`

### nrtlLnGammaDt


Inputs are a `Nrtl` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is 1/K, n entries.
Supply alpha in the model at the given temperature and `alphaDt`, an n by n row-major array in 1/K.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`double[] NrtlLnGammaDt(Nrtl<double> model, double t, ReadOnlySpan<double> x, ReadOnlySpan<double> alphaDt)`

`float[] NrtlLnGammaDt(Nrtl<float> model, float t, ReadOnlySpan<float> x, ReadOnlySpan<float> alphaDt)`

### nrtlExcessEnthalpy


Inputs are a `Nrtl` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is J/mol.
Supply alpha in the model at the given temperature and `alphaDt`, an n by n row-major array in 1/K.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`double NrtlExcessEnthalpy(Nrtl<double> model, double t, ReadOnlySpan<double> x, ReadOnlySpan<double> alphaDt)`

`float NrtlExcessEnthalpy(Nrtl<float> model, float t, ReadOnlySpan<float> x, ReadOnlySpan<float> alphaDt)`

### uniquacLnGammaDt


Inputs are a `Uniquac<T>` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is 1/K, n entries.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`double[] UniquacLnGammaDt(Uniquac<double> model, double t, ReadOnlySpan<double> x)`

`float[] UniquacLnGammaDt(Uniquac<float> model, float t, ReadOnlySpan<float> x)`

### uniquacExcessEnthalpy


Inputs are a `Uniquac<T>` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is J/mol.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

This ideal example prints `0.0`; the addition makes either signed zero print alike.

```text
0.0
```

`double UniquacExcessEnthalpy(Uniquac<double> model, double t, ReadOnlySpan<double> x)`

`float UniquacExcessEnthalpy(Uniquac<float> model, float t, ReadOnlySpan<float> x)`

## Numbers with an uncertainty

Plain calls do not change. The signatures, the results and the error messages above stay as they
are, and the new overloads add no required argument and no package.

Each function that takes real numbers has an overload with the same name. Give one
`Measured(value, stdDev)` for each real input, in the order of the plain function
(`Measured.Exact(x)` is an exact input). Charges and counts stay plain numbers. The result is an
`UncertainResult` for each output, with `Value` (the same bits as the plain result), `StdDev`,
`Gradient`, `Warnings`, `IsAvailable` and a `ToString`. The method with the ending `Propagate`
takes spans and an optional correlation matrix.

```csharp
double[] plain = ActivityApi.MargulesLnGamma(1.3, 0.7, 0.35);
UncertainResult[] uncertain = ActivityApi.MargulesLnGamma(
    new Measured(1.3, 0.01), new Measured(0.7, 0.01), new Measured(0.35, 0.01));
UncertainResult[] edge = ActivityApi.MargulesLnGamma(
    new Measured(1.3, 0.01), new Measured(0.7, 0.01), new Measured(0.995, 0.005));
Console.WriteLine("plain: " + plain[0]);
Console.WriteLine("uncertain: " + uncertain[0]);
Console.WriteLine("near limit: " + edge[0]);
```

Output:

```text
plain: 0.3718
uncertain: 0.3718 +/- 0.0168
near limit: 2.65E-06 +/- 5.48E-06 [near_limit: x1 is within 2 standard deviations of its limit]
```

A warning (`near_limit`) is not a failure: the result is complete, and the warning names the input.
A bad `stdDev` (negative, infinite or NaN) throws an `ActivityException` of kind `BadStdDev`. To
read `Value` of an output that is unavailable throws an `ActivityException` of kind `Unavailable`
with the reason; test `IsAvailable` first.

## Release notes

The first release of the C# binding. It targets .NET 10 with source-generated P/Invoke and
has no third-party package. It includes both precisions, model derivatives, electrolyte
models, phase-pressure callbacks and detailed exceptions. It requires a matching 64-bit C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
