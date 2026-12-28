# Visual Basic activity models

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

This library calculates activity coefficients for liquid mixtures, excess Gibbs energies,
composition derivatives and bubble and dew pressures. It also provides electrolyte models.
You supply the chemical parameters. The library contains no parameter tables.

Visual Basic calls the .NET assembly `RiceMath.Activity` of this library. That assembly calls the C library
`ricemath_activity_capi`. There is no second wrapper. This page is for VB.NET on .NET 10 or newer.
VBA in Office is not covered. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md).
The assembly has the same functions as the page [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md).

The source is at [https://github.com/ricemath/ricemath-activity/tree/main/vb](https://github.com/ricemath/ricemath-activity/tree/main/vb).

## Install

Use .NET 10 or newer on a 64-bit system. The package is not on a package index. Build it from the source.
Run these steps in a copy of the repository:

```sh
cargo build --release -p ricemath-activity-capi
export RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so"
```

Then add a project reference to the C# project in your own `.vbproj` file. Change the path to fit your folders:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.Activity.csproj" />
</ItemGroup>
```

The environment variable `RICEMATH_ACTIVITY_LIB` names the C library file. On macOS the file is
`libricemath_activity_capi.dylib`. On Windows it is `ricemath_activity_capi.dll`.

## Example

This complete program prints the activity logarithms of a Margules mixture, the excess Gibbs energy,
a result with a standard deviation, and the error of a bad mole fraction:

```vb
Imports System
Imports RiceMath.Activity

Module Example
    Sub Main()
        Dim ln As Double() = ActivityApi.MargulesLnGamma(1.0, 1.0, 0.5)
        Console.WriteLine("[" & ln(0).ToString() & ", " & ln(1).ToString() & "]")
        Console.WriteLine(ActivityApi.MargulesGibbsExcess(1.0, 1.0, 0.5).ToString())

        Dim measured As UncertainResult = ActivityApi.MargulesGibbsExcess(
            New Measured(1.0, 0.01), New Measured(1.0, 0.01), New Measured(0.5, 0.01))
        Console.WriteLine("value=" & measured.Value.ToString() & " available=" & measured.IsAvailable.ToString())

        Try
            ActivityApi.MargulesGibbsExcess(1.0, 1.0, -0.1)
        Catch failure As ActivityException
            Console.WriteLine(failure.Kind.ToString() & " field=" & failure.Field)
        End Try
    End Sub
End Module
```

Build it with `dotnet build` and run it with the library path set:

```sh
RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" dotnet run
```

Output:

```text
[0.25, 0.25]
0.25
value=0.25 available=True
InvalidInput field=x1
```

## Errors

Every rejected call throws `ActivityException`. Read `Kind`, which is an `ErrorKind`:
`InvalidInput`, `NoValue`, `NotConverged`, `NullPointer`, `Panic` or `UnknownError`.
`Field` is the name of the input and `Reason` is the cause. `Position` is the zero-based position of the argument,
or -1. No call returns a status code. Use `Try ... Catch failure As ActivityException` to read them.
The C function `rm_activity_error_kind` has no method, because the library never gives a status code to the caller.

## Numbers with a standard deviation

Give each real input as `New Measured(value, stdDev)`. Use `Measured.Exact(x)` for an exact input.
Charges and counts stay plain numbers. The call has the same name as the plain call and returns an
`UncertainResult` for each output. Read `Value`, `StdDev` and `Gradient` (the partial derivatives, in the order of the inputs).
`Warnings` is the note of the result. When an input is within 2 standard deviations of its limit,
the result is complete and the note `near_limit` names the input. When the output has a jump,
`IsAvailable` is `False` and reading `Value` throws an `ActivityException` of kind `Unavailable`.
A negative, infinite or NaN `stdDev` throws an `ActivityException` of kind `BadStdDev`.
The methods with the ending `Propagate` take arrays and an optional correlation matrix.

## Functions

All temperatures are in K. Compositions are mole amounts. Logarithms and `gE/(R T)` have no unit.
Each method is `Shared` on `ActivityApi`. The `Double` form and the `Single` form have the same name.
A parameter record has the same name as in C#: `Interaction`, `Nrtl`, `Uniquac`, `Regular`, `Groups`
and `Unifac`, with the type argument `Double` or `Single`. Arrays go in where the table shows `()`.
`bubblePressure` and `dewPressure` take a function of yours for the activity logarithms.

| Function | Inputs | Result |
| --- | --- | --- |
| `MargulesLnGamma` | a12 As Double, a21 As Double, x1 As Double | `Double()` |
| `MargulesGibbsExcess` | a12 As Double, a21 As Double, x1 As Double | `Double` |
| `VanLaarLnGamma` | a12 As Double, a21 As Double, x1 As Double | `Double()` |
| `VanLaarGibbsExcess` | a12 As Double, a21 As Double, x1 As Double | `Double` |
| `WilsonLnGamma` | lambda As Interaction(Of Double), t As Double, x As Double() | `Double()` |
| `WilsonGibbsExcess` | lambda As Interaction(Of Double), t As Double, x As Double() | `Double` |
| `NrtlLnGamma` | model As Nrtl(Of Double), t As Double, x As Double() | `Double()` |
| `NrtlGibbsExcess` | model As Nrtl(Of Double), t As Double, x As Double() | `Double` |
| `UniquacLnGamma` | model As Uniquac(Of Double), t As Double, x As Double() | `Double()` |
| `UniquacGibbsExcess` | model As Uniquac(Of Double), t As Double, x As Double() | `Double` |
| `RegularLnGamma` | model As Regular(Of Double), t As Double, x As Double() | `Double()` |
| `RegularGibbsExcess` | model As Regular(Of Double), t As Double, x As Double() | `Double` |
| `RegularFloryHugginsLnGamma` | model As Regular(Of Double), t As Double, x As Double() | `Double()` |
| `RegularFloryHugginsGibbsExcess` | model As Regular(Of Double), t As Double, x As Double() | `Double` |
| `UnifacLnGamma` | model As Unifac(Of Double), t As Double, x As Double() | `Double()` |
| `UnifacGibbsExcess` | model As Unifac(Of Double), t As Double, x As Double() | `Double` |
| `UnifacDortmundLnGamma` | model As Unifac(Of Double), t As Double, x As Double() | `Double()` |
| `UnifacDortmundGibbsExcess` | model As Unifac(Of Double), t As Double, x As Double() | `Double` |
| `UnifacWorkLen` | n As UIntPtr, g As UIntPtr | `UIntPtr` |
| `UnifacDtWorkLen` | g As UIntPtr | `UIntPtr` |
| `UnifacDnWorkLen` | g As UIntPtr | `UIntPtr` |
| `UnifacLnGammaDt` | model As Unifac(Of Double), t As Double, x As Double() | `Double()` |
| `UnifacExcessEnthalpy` | model As Unifac(Of Double), t As Double, x As Double() | `Double` |
| `UnifacLnGammaDn` | model As Unifac(Of Double), t As Double, x As Double() | `Double()` |
| `UnifacDortmundLnGammaDt` | model As Unifac(Of Double), t As Double, x As Double() | `Double()` |
| `UnifacDortmundExcessEnthalpy` | model As Unifac(Of Double), t As Double, x As Double() | `Double` |
| `UnifacDortmundLnGammaDn` | model As Unifac(Of Double), t As Double, x As Double() | `Double()` |
| `MargulesLnGammaDx` | a12 As Double, a21 As Double, x1 As Double | `Double()` |
| `MargulesStability` | a12 As Double, a21 As Double, x1 As Double | `Double` |
| `VanLaarLnGammaDx` | a12 As Double, a21 As Double, x1 As Double | `Double()` |
| `VanLaarStability` | a12 As Double, a21 As Double, x1 As Double | `Double` |
| `NrtlLnGammaDn` | model As Nrtl(Of Double), t As Double, x As Double() | `Double()` |
| `RegularLnGammaDn` | model As Regular(Of Double), t As Double, x As Double() | `Double()` |
| `RegularFloryHugginsLnGammaDn` | model As Regular(Of Double), t As Double, x As Double() | `Double()` |
| `UniquacLnGammaDn` | model As Uniquac(Of Double), t As Double, x As Double() | `Double()` |
| `BubblePressure` | psat As Double(), x As Double(), lnGamma As ActivityCallback | `PhaseResult(Of Double)` |
| `DewPressure` | psat As Double(), y As Double(), lnGamma As ActivityCallback | `PhaseResult(Of Double)` |
| `DhllLnGamma` | a As Double, zPlus As Double, zMinus As Double, ionicStrength As Double | `Double` |
| `EdhLnGamma` | a As Double, ba As Double, zPlus As Double, zMinus As Double, ionicStrength As Double | `Double` |
| `DaviesLnGamma` | a As Double, zPlus As Double, zMinus As Double, ionicStrength As Double | `Double` |
| `PitzerLnGamma` | aPhi As Double, beta0 As Double, beta1 As Double, cPhi As Double, alpha As Double, zM As Double, zX As Double, nuM As Double, nuX As Double, molality As Double | `Double` |
| `PitzerOsmoticCoefficient` | aPhi As Double, beta0 As Double, beta1 As Double, cPhi As Double, alpha As Double, zM As Double, zX As Double, nuM As Double, nuX As Double, molality As Double | `Double` |
| `Version` | none | `String` |
| `ErrorKindName` | kind As ErrorKind | `String` |
| `WilsonLnGammaDt` | lambda As Interaction(Of Double), t As Double, x As Double() | `Double()` |
| `WilsonExcessEnthalpy` | lambda As Interaction(Of Double), t As Double, x As Double() | `Double` |
| `WilsonLnGammaDn` | lambda As Interaction(Of Double), t As Double, x As Double() | `Double()` |
| `NrtlLnGammaDt` | model As Nrtl(Of Double), t As Double, x As Double(), alphaDt As Double() | `Double()` |
| `NrtlExcessEnthalpy` | model As Nrtl(Of Double), t As Double, x As Double(), alphaDt As Double() | `Double` |
| `UniquacLnGammaDt` | model As Uniquac(Of Double), t As Double, x As Double() | `Double()` |
| `UniquacExcessEnthalpy` | model As Uniquac(Of Double), t As Double, x As Double() | `Double` |

## Function details

### margulesLnGamma


**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `ErrorKind.InvalidInput`). Or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules equations for the two components.

`Function MargulesLnGamma(a12 As Double, a21 As Double, x1 As Double) As Double()`

`Function MargulesLnGamma(a12 As Single, a21 As Single, x1 As Single) As Single()`

### margulesGibbsExcess


**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns one dimensionless number.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `ErrorKind.InvalidInput`). Or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules formula for the mixture.

`Function MargulesGibbsExcess(a12 As Double, a21 As Double, x1 As Double) As Double`

`Function MargulesGibbsExcess(a12 As Single, a21 As Single, x1 As Single) As Single`

### vanLaarLnGamma


**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `ErrorKind.InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar equations for the two components.

`Function VanLaarLnGamma(a12 As Double, a21 As Double, x1 As Double) As Double()`

`Function VanLaarLnGamma(a12 As Single, a21 As Single, x1 As Single) As Single()`

### vanLaarGibbsExcess


**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns one dimensionless number.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `ErrorKind.InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar formula for the mixture.

`Function VanLaarGibbsExcess(a12 As Double, a21 As Double, x1 As Double) As Double`

`Function VanLaarGibbsExcess(a12 As Single, a21 As Single, x1 As Single) As Single`

### wilsonLnGamma


**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns an array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `t`, `x`, `work`, `out`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the interaction terms of each component and takes the logarithm.

`Function WilsonLnGamma(lambda As Interaction(Of Double), t As Double, x As Double()) As Double()`

`Function WilsonLnGamma(lambda As Interaction(Of Single), t As Single, x As Single()) As Single()`

### wilsonGibbsExcess


**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `ErrorKind.InvalidInput` names the input; the order is `t`, `x`), or `ErrorKind.NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms of these terms, weighted by the mole fractions.

`Function WilsonGibbsExcess(lambda As Interaction(Of Double), t As Double, x As Double()) As Double`

`Function WilsonGibbsExcess(lambda As Interaction(Of Single), t As Single, x As Single()) As Single`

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

`Function NrtlLnGamma(model As Nrtl(Of Double), t As Double, x As Double()) As Double()`

`Function NrtlLnGamma(model As Nrtl(Of Single), t As Single, x As Single()) As Single()`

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

`Function NrtlGibbsExcess(model As Nrtl(Of Double), t As Double, x As Double()) As Double`

`Function NrtlGibbsExcess(model As Nrtl(Of Single), t As Single, x As Single()) As Single`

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

`Function UniquacLnGamma(model As Uniquac(Of Double), t As Double, x As Double()) As Double()`

`Function UniquacLnGamma(model As Uniquac(Of Single), t As Single, x As Single()) As Single()`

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

`Function UniquacGibbsExcess(model As Uniquac(Of Double), t As Double, x As Double()) As Double`

`Function UniquacGibbsExcess(model As Uniquac(Of Single), t As Single, x As Single()) As Single`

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

`Function RegularLnGamma(model As Regular(Of Double), t As Double, x As Double()) As Double()`

`Function RegularLnGamma(model As Regular(Of Single), t As Single, x As Single()) As Single()`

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

`Function RegularGibbsExcess(model As Regular(Of Double), t As Double, x As Double()) As Double`

`Function RegularGibbsExcess(model As Regular(Of Single), t As Single, x As Single()) As Single`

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

`Function RegularFloryHugginsLnGamma(model As Regular(Of Double), t As Double, x As Double()) As Double()`

`Function RegularFloryHugginsLnGamma(model As Regular(Of Single), t As Single, x As Single()) As Single()`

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

`Function RegularFloryHugginsGibbsExcess(model As Regular(Of Double), t As Double, x As Double()) As Double`

`Function RegularFloryHugginsGibbsExcess(model As Regular(Of Single), t As Single, x As Single()) As Single`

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

`Function UnifacLnGamma(model As Unifac(Of Double), t As Double, x As Double()) As Double()`

`Function UnifacLnGamma(model As Unifac(Of Single), t As Single, x As Single()) As Single()`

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

`Function UnifacGibbsExcess(model As Unifac(Of Double), t As Double, x As Double()) As Double`

`Function UnifacGibbsExcess(model As Unifac(Of Single), t As Single, x As Single()) As Single`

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

`Function UnifacDortmundLnGamma(model As Unifac(Of Double), t As Double, x As Double()) As Double()`

`Function UnifacDortmundLnGamma(model As Unifac(Of Single), t As Single, x As Single()) As Single()`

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

`Function UnifacDortmundGibbsExcess(model As Unifac(Of Double), t As Double, x As Double()) As Double`

`Function UnifacDortmundGibbsExcess(model As Unifac(Of Single), t As Single, x As Single()) As Single`

### unifacWorkLen


**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

**Inputs:**

- `n`: the number of components.
- `g`: the number of subgroups.

**Result:** Returns the required scratch length as a `long`.

**It fails when:** It does not fail.

**Method:** It computes `3 * g + n`.

`Function UnifacWorkLen(n As UIntPtr, g As UIntPtr) As UIntPtr`

### unifacDtWorkLen

**In plain words:** Tells you how long the work slice must be for the UNIFAC temperature derivative functions.

**Inputs:**

- `g`: the number of subgroups.

**Result:** Returns the required scratch length as a `nuint`.

**It fails when:** It does not fail.

**Method:** It computes `7 * g`.

`Function UnifacDtWorkLen(g As UIntPtr) As UIntPtr`

### unifacDnWorkLen

**In plain words:** Tells you how long the work slice must be for the UNIFAC composition derivative functions.

**Inputs:**

- `g`: the number of subgroups.

**Result:** Returns the required scratch length as a `nuint`.

**It fails when:** It does not fail.

**Method:** It computes `6 * g`.

`Function UnifacDnWorkLen(g As UIntPtr) As UIntPtr`

### unifacLnGammaDt

Calculates the temperature derivatives of the activity logarithms with the UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in 1/K: n entries.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDtWorkLen(g)`.

`Function UnifacLnGammaDt(model As Unifac(Of Double), t As Double, x As Double()) As Double()`

`Function UnifacLnGammaDt(model As Unifac(Of Single), t As Single, x As Single()) As Single()`

### unifacExcessEnthalpy

Calculates the molar excess enthalpy with the UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in J/mol: one value.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDtWorkLen(g)`.

`Function UnifacExcessEnthalpy(model As Unifac(Of Double), t As Double, x As Double()) As Double`

`Function UnifacExcessEnthalpy(model As Unifac(Of Single), t As Single, x As Single()) As Single`

### unifacLnGammaDn

Calculates the composition derivative matrix of the activity logarithms with the UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in no unit: n by n entries, row by row.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDnWorkLen(g)`.

`Function UnifacLnGammaDn(model As Unifac(Of Double), t As Double, x As Double()) As Double()`

`Function UnifacLnGammaDn(model As Unifac(Of Single), t As Single, x As Single()) As Single()`

### unifacDortmundLnGammaDt

Calculates the temperature derivatives of the activity logarithms with the Dortmund UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in 1/K: n entries.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDtWorkLen(g)`.

`Function UnifacDortmundLnGammaDt(model As Unifac(Of Double), t As Double, x As Double()) As Double()`

`Function UnifacDortmundLnGammaDt(model As Unifac(Of Single), t As Single, x As Single()) As Single()`

### unifacDortmundExcessEnthalpy

Calculates the molar excess enthalpy with the Dortmund UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in J/mol: one value.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDtWorkLen(g)`.

`Function UnifacDortmundExcessEnthalpy(model As Unifac(Of Double), t As Double, x As Double()) As Double`

`Function UnifacDortmundExcessEnthalpy(model As Unifac(Of Single), t As Single, x As Single()) As Single`

### unifacDortmundLnGammaDn

Calculates the composition derivative matrix of the activity logarithms with the Dortmund UNIFAC model. Inputs are a `Unifac<T>` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in no unit: n by n entries, row by row.
The float overload uses `Unifac<float>`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `UnifacDnWorkLen(g)`.

`Function UnifacDortmundLnGammaDn(model As Unifac(Of Double), t As Double, x As Double()) As Double()`

`Function UnifacDortmundLnGammaDn(model As Unifac(Of Single), t As Single, x As Single()) As Single()`

### margulesLnGammaDx


Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns two derivatives d(ln gamma_i)/dx1, with no unit.

`Function MargulesLnGammaDx(a12 As Double, a21 As Double, x1 As Double) As Double()`

`Function MargulesLnGammaDx(a12 As Single, a21 As Single, x1 As Single) As Single()`

### margulesStability


Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns the dimensionless binary stability value. Positive means locally stable.

`Function MargulesStability(a12 As Double, a21 As Double, x1 As Double) As Double`

`Function MargulesStability(a12 As Single, a21 As Single, x1 As Single) As Single`

### vanLaarLnGammaDx


Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns two derivatives d(ln gamma_i)/dx1, with no unit.

`Function VanLaarLnGammaDx(a12 As Double, a21 As Double, x1 As Double) As Double()`

`Function VanLaarLnGammaDx(a12 As Single, a21 As Single, x1 As Single) As Single()`

### vanLaarStability


Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns the dimensionless binary stability value. Positive means locally stable.

`Function VanLaarStability(a12 As Double, a21 As Double, x1 As Double) As Double`

`Function VanLaarStability(a12 As Single, a21 As Single, x1 As Single) As Single`

### nrtlLnGammaDn


Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`Function NrtlLnGammaDn(model As Nrtl(Of Double), t As Double, x As Double()) As Double()`

`Function NrtlLnGammaDn(model As Nrtl(Of Single), t As Single, x As Single()) As Single()`

### regularLnGammaDn


Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`Function RegularLnGammaDn(model As Regular(Of Double), t As Double, x As Double()) As Double()`

`Function RegularLnGammaDn(model As Regular(Of Single), t As Single, x As Single()) As Single()`

### regularFloryHugginsLnGammaDn


Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`Function RegularFloryHugginsLnGammaDn(model As Regular(Of Double), t As Double, x As Double()) As Double()`

`Function RegularFloryHugginsLnGammaDn(model As Regular(Of Single), t As Single, x As Single()) As Single()`

### uniquacLnGammaDn


Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`Function UniquacLnGammaDn(model As Uniquac(Of Double), t As Double, x As Double()) As Double()`

`Function UniquacLnGammaDn(model As Uniquac(Of Single), t As Single, x As Single()) As Single()`

### bubblePressure


**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `x`: the amount of each component in the liquid. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.

**Result:** Returns a `PhaseResult` record: pressure and opposite-phase fractions.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`ActivityException` with `ErrorKind.InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`ErrorKind.NoValue`); this happens with `f32` when the pressure is too big.

**Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

`Function BubblePressure(psat As Double(), x As Double(), lnGamma As ActivityCallback) As PhaseResult(Of Double)`

`Function BubblePressure(psat As Single(), x As Single(), lnGamma As ActivityCallbackF32) As PhaseResult(Of Single)`

### dewPressure


**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `y`: the amount of each component in the vapour. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.

**Result:** Returns a `PhaseResult` record: pressure and opposite-phase fractions.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`ActivityException` with `ErrorKind.InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`ErrorKind.NoValue`). Or the search does not settle within `200` (200) steps (`ErrorKind.NotConverged`).

**Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

`Function DewPressure(psat As Double(), y As Double(), lnGamma As ActivityCallback) As PhaseResult(Of Double)`

`Function DewPressure(psat As Single(), y As Single(), lnGamma As ActivityCallbackF32) As PhaseResult(Of Single)`

### dhllLnGamma


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`Function DhllLnGamma(a As Double, zPlus As Double, zMinus As Double, ionicStrength As Double) As Double`

`Function DhllLnGamma(a As Single, zPlus As Single, zMinus As Single, ionicStrength As Single) As Single`

### edhLnGamma


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
`ba` is the size factor in (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`Function EdhLnGamma(a As Double, ba As Double, zPlus As Double, zMinus As Double, ionicStrength As Double) As Double`

`Function EdhLnGamma(a As Single, ba As Single, zPlus As Single, zMinus As Single, ionicStrength As Single) As Single`

### daviesLnGamma


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`Function DaviesLnGamma(a As Double, zPlus As Double, zMinus As Double, ionicStrength As Double) As Double`

`Function DaviesLnGamma(a As Single, zPlus As Single, zMinus As Single, ionicStrength As Single) As Single`

### pitzerLnGamma


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
`aPhi` and `alpha` are in (kg/mol)½, `beta0` and `beta1` in kg/mol,
and `cPhi` in (kg/mol)².
`zM`, `zX` are positive charge magnitudes and `nuM`, `nuX` are whole stoichiometric counts.
The Pitzer b convention is fixed at 1.2 (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`Function PitzerLnGamma(aPhi As Double, beta0 As Double, beta1 As Double, cPhi As Double, alpha As Double, zM As Double, zX As Double, nuM As Double, nuX As Double, molality As Double) As Double`

`Function PitzerLnGamma(aPhi As Single, beta0 As Single, beta1 As Single, cPhi As Single, alpha As Single, zM As Single, zX As Single, nuM As Single, nuX As Single, molality As Single) As Single`

### pitzerOsmoticCoefficient


The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
`aPhi` and `alpha` are in (kg/mol)½, `beta0` and `beta1` in kg/mol,
and `cPhi` in (kg/mol)².
`zM`, `zX` are positive charge magnitudes and `nuM`, `nuX` are whole stoichiometric counts.
The Pitzer b convention is fixed at 1.2 (kg/mol)½.
Returns an osmotic coefficient.

`Function PitzerOsmoticCoefficient(aPhi As Double, beta0 As Double, beta1 As Double, cPhi As Double, alpha As Double, zM As Double, zX As Double, nuM As Double, nuX As Double, molality As Double) As Double`

`Function PitzerOsmoticCoefficient(aPhi As Single, beta0 As Single, beta1 As Single, cPhi As Single, alpha As Single, zM As Single, zX As Single, nuM As Single, nuX As Single, molality As Single) As Single`

### version

`Function Version() As String` returns the C library version. It has no inputs.

### errorKindName

`Function ErrorKindName(kind As ErrorKind) As String` returns the native spelling of an error kind.

## Temperature and amount derivatives

### wilsonLnGammaDt


Inputs are an `Interaction` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is 1/K, n entries.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`Function WilsonLnGammaDt(lambda As Interaction(Of Double), t As Double, x As Double()) As Double()`

`Function WilsonLnGammaDt(lambda As Interaction(Of Single), t As Single, x As Single()) As Single()`

### wilsonExcessEnthalpy


Inputs are an `Interaction` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is J/mol.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`Function WilsonExcessEnthalpy(lambda As Interaction(Of Double), t As Double, x As Double()) As Double`

`Function WilsonExcessEnthalpy(lambda As Interaction(Of Single), t As Single, x As Single()) As Single`

### wilsonLnGammaDn


Inputs are an `Interaction` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is dimensionless, n by n row-major.
Matrix entry (i,j) is sum(amounts) times d ln(gamma_i)/dN_j.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`Function WilsonLnGammaDn(lambda As Interaction(Of Double), t As Double, x As Double()) As Double()`

`Function WilsonLnGammaDn(lambda As Interaction(Of Single), t As Single, x As Single()) As Single()`

### nrtlLnGammaDt


Inputs are a `Nrtl` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is 1/K, n entries.
Supply alpha in the model at the given temperature and `alphaDt`, an n by n row-major array in 1/K.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`Function NrtlLnGammaDt(model As Nrtl(Of Double), t As Double, x As Double(), alphaDt As Double()) As Double()`

`Function NrtlLnGammaDt(model As Nrtl(Of Single), t As Single, x As Single(), alphaDt As Single()) As Single()`

### nrtlExcessEnthalpy


Inputs are a `Nrtl` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is J/mol.
Supply alpha in the model at the given temperature and `alphaDt`, an n by n row-major array in 1/K.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`Function NrtlExcessEnthalpy(model As Nrtl(Of Double), t As Double, x As Double(), alphaDt As Double()) As Double`

`Function NrtlExcessEnthalpy(model As Nrtl(Of Single), t As Single, x As Single(), alphaDt As Single()) As Single`

### uniquacLnGammaDt


Inputs are a `Uniquac<T>` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is 1/K, n entries.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

`Function UniquacLnGammaDt(model As Uniquac(Of Double), t As Double, x As Double()) As Double()`

`Function UniquacLnGammaDt(model As Uniquac(Of Single), t As Single, x As Single()) As Single()`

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

`Function UniquacExcessEnthalpy(model As Uniquac(Of Double), t As Double, x As Double()) As Double`

`Function UniquacExcessEnthalpy(model As Uniquac(Of Single), t As Single, x As Single()) As Single`

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
