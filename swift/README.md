# Swift activity models

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

This library calculates activity coefficients for liquid mixtures, excess Gibbs energies,
composition derivatives and bubble and dew pressures. It also provides electrolyte models.
You supply the chemical parameters. The library contains no parameter tables.
The Swift package calls the C library of this project. It does no calculation.
It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6 or later on Linux, `cargo`, and the source of this project.
This package is not on a package index. Use a path dependency on the `swift/` folder.
Build the C library first:

```sh
cargo build --release --offline --locked -p ricemath-activity-capi
```

In the `Package.swift` of your program, add the dependency and the product:

```swift
dependencies: [.package(path: "../ricemath-activity/swift")],
targets: [
    .executableTarget(
        name: "App",
        dependencies: [.product(name: "RiceMathActivity", package: "swift")]
    ),
]
```

Tell the linker where the C library is. Use the same folder for `-rpath`, so that the program finds
`libricemath_activity_capi.so` when it runs:

```sh
swift build -Xlinker -L../ricemath-activity/target/release -Xlinker -rpath -Xlinker "$PWD/../ricemath-activity/target/release"
```

To run the tests of the package, use `bash swift/gate.sh` from the root of the source folder.

## Example

Save this complete program as `main.swift`:

```swift
import RiceMathActivity

print(try margulesLnGamma(1.0, 1.0, 0.5))
print(try margulesGibbsExcess(1.0, 1.0, 0.5))
let result = try margulesGibbsExcess(Measured(1.0, stdDev: 0.01), Measured(1.0), Measured(0.5))
print("value=\(result.value) available=\(result.isAvailable)")
do {
    _ = try margulesGibbsExcess(1.0, 1.0, -0.1)
} catch let error as ActivityError {
    print("\(error.kind.name) field=\(error.field)")
}
```

Output:

```text
[0.25, 0.25]
0.25
value=0.25 available=true
invalid_input field=x1
```

## Errors

Every rejected call throws `ActivityError`. Read `error.kind` (an `ErrorKind`: `invalidInput`,
`noValue`, `notConverged`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation`
or `unavailable`), `error.field` (the name of the input) and `error.reason` (the text).
`error.position` is the zero-based position of the argument in the C parameter list, or `nil`.
`error.kind.name` gives the name of the kind as text. No call returns a status code.
`ErrorKind(code:)` decodes a C status code that you already have.

## Numbers with a standard deviation

Give each input as `Measured(value, stdDev: sigma)`. Use `Measured(x)` for an exact input.
The call has the same name as the plain call. It returns a `MeasuredResult`
(an array of them for the calls that give two results).
Read `value`, `stdDev` and `note`. The note is 0 when there is nothing to report.
`isNearLimit` is true when an input is within 2 standard deviations of its limit.
The result is then complete. `noteDescription` gives the text of the note.
When the output has a jump, `isAvailable` is false and `value` and `stdDev` are NaN.
A negative, infinite or NaN `stdDev` throws `ActivityError` of kind `badStdDev`.
The functions with the ending `Propagate` take arrays of values and standard deviations,
and an optional correlation matrix (default `nil`). They also fill `gradient`:
the partial derivatives of the value for each input.

## Functions

All temperatures are in K. Compositions are mole amounts. Logarithms and `gE/(R T)` have no unit.
Each function has a `Double` form and a `Float` form. The forms with `Measured` inputs
use the same name. A model is a struct: `Interaction`, `Nrtl`, `Uniquac`, `Regular`, `Groups`
and `Unifac`, with the type `Double` or `Float` in angle brackets, for example `Interaction<Double>`.
A bubble or dew pressure call takes a closure that gives the activity logarithms for a composition.
The functions `bubblePressure` and `dewPressure` return a `Pressure` with the pressure and the
fractions of the other phase. The call `version()` gives the version of the C library.
The calls that need a work area make it for you. The C function `rm_activity_note_text` is read
inside the calls with a standard deviation, and `noteDescription` gives its text.

<!-- swift-table:begin -->
| Function | Inputs, with units | Result, with unit | Forms |
| --- | --- | --- | --- |
| `version` | none | `String`, text | Double |
| `margulesLnGamma` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `[Double]` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `margulesGibbsExcess` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `Double` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `vanLaarLnGamma` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `[Double]` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `vanLaarGibbsExcess` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `Double` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `wilsonLnGamma` | `lambda: Interaction<Double>` (table, see below), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `wilsonGibbsExcess` | `lambda: Interaction<Double>` (table, see below), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, no unit | Double, Float |
| `nrtlLnGamma` | `model: Nrtl<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `nrtlGibbsExcess` | `model: Nrtl<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, no unit | Double, Float |
| `uniquacLnGamma` | `model: Uniquac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `uniquacGibbsExcess` | `model: Uniquac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, no unit | Double, Float |
| `regularLnGamma` | `model: Regular<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `regularGibbsExcess` | `model: Regular<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, no unit | Double, Float |
| `regularFloryHugginsLnGamma` | `model: Regular<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `regularFloryHugginsGibbsExcess` | `model: Regular<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, no unit | Double, Float |
| `unifacLnGamma` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `unifacGibbsExcess` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, no unit | Double, Float |
| `unifacDortmundLnGamma` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `unifacDortmundGibbsExcess` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, no unit | Double, Float |
| `unifacWorkLen` | `n: Int` (count), `g: Int` (count) | `Int`, count | Double |
| `margulesLnGammaDx` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `[Double]` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `margulesStability` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `Double` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `vanLaarLnGammaDx` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `[Double]` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `vanLaarStability` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `Double` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `nrtlLnGammaDn` | `model: Nrtl<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `regularLnGammaDn` | `model: Regular<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `regularFloryHugginsLnGammaDn` | `model: Regular<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `uniquacLnGammaDn` | `model: Uniquac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `bubblePressure` | `psat: [Double]` (one pressure unit, for example Pa), `x: [Double]` (mol (amounts)), `lnGamma: @escaping ([Double]) -> [Double]` (closure, no unit) | `Pressure<Double>`, input pressure unit, and fractions with no unit | Double, Float |
| `dewPressure` | `psat: [Double]` (one pressure unit, for example Pa), `y: [Double]` (mol (amounts)), `lnGamma: @escaping ([Double]) -> [Double]` (closure, no unit) | `Pressure<Double>`, input pressure unit, and fractions with no unit | Double, Float |
| `dhllLnGamma` | `a: Double` ((kg/mol)^1/2), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `ionicStrength: Double` (mol/kg) | `Double` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `edhLnGamma` | `a: Double` ((kg/mol)^1/2), `ba: Double` ((kg/mol)^1/2), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `ionicStrength: Double` (mol/kg) | `Double` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `daviesLnGamma` | `a: Double` ((kg/mol)^1/2), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `ionicStrength: Double` (mol/kg) | `Double` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `pitzerLnGamma` | `aPhi: Double` ((kg/mol)^1/2), `beta0: Double` (kg/mol), `beta1: Double` (kg/mol), `cPhi: Double` ((kg/mol)^2), `alpha: Double` ((kg/mol)^1/2), `zM: Double` (no unit), `zX: Double` (no unit), `nuM: Double` (no unit), `nuX: Double` (no unit), `molality: Double` (mol/kg) | `Double` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `pitzerOsmoticCoefficient` | `aPhi: Double` ((kg/mol)^1/2), `beta0: Double` (kg/mol), `beta1: Double` (kg/mol), `cPhi: Double` ((kg/mol)^2), `alpha: Double` ((kg/mol)^1/2), `zM: Double` (no unit), `zX: Double` (no unit), `nuM: Double` (no unit), `nuX: Double` (no unit), `molality: Double` (mol/kg) | `Double` or `MeasuredResult` (same unit), no unit | Double, Float, Measured |
| `wilsonLnGammaDt` | `lambda: Interaction<Double>` (table, see below), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, 1/K | Double, Float |
| `wilsonExcessEnthalpy` | `lambda: Interaction<Double>` (table, see below), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, J/mol | Double, Float |
| `wilsonLnGammaDn` | `lambda: Interaction<Double>` (table, see below), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `nrtlLnGammaDt` | `model: Nrtl<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)), `alphaDt: [Double]` (1/K) | `[Double]`, 1/K | Double, Float |
| `nrtlExcessEnthalpy` | `model: Nrtl<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)), `alphaDt: [Double]` (1/K) | `Double`, J/mol | Double, Float |
| `uniquacLnGammaDt` | `model: Uniquac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, 1/K | Double, Float |
| `uniquacExcessEnthalpy` | `model: Uniquac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, J/mol | Double, Float |
| `unifacLnGammaDt` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, 1/K | Double, Float |
| `unifacExcessEnthalpy` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, J/mol | Double, Float |
| `unifacLnGammaDn` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `unifacDortmundLnGammaDt` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, 1/K | Double, Float |
| `unifacDortmundExcessEnthalpy` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `Double`, J/mol | Double, Float |
| `unifacDortmundLnGammaDn` | `model: Unifac<Double>` (model value), `t: Double` (K), `x: [Double]` (mol (amounts)) | `[Double]`, no unit | Double, Float |
| `unifacDtWorkLen` | `g: Int` (count) | `Int`, count | Double |
| `unifacDnWorkLen` | `g: Int` (count) | `Int`, count | Double |
| `margulesLnGammaPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `correlation: [[Double]]? = nil` (no unit, optional) | `[MeasuredResult<Double>]`, no unit | Double, Float |
| `margulesGibbsExcessPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `correlation: [[Double]]? = nil` (no unit, optional) | `MeasuredResult<Double>`, no unit | Double, Float |
| `margulesLnGammaDxPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `correlation: [[Double]]? = nil` (no unit, optional) | `[MeasuredResult<Double>]`, no unit | Double, Float |
| `margulesStabilityPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `correlation: [[Double]]? = nil` (no unit, optional) | `MeasuredResult<Double>`, no unit | Double, Float |
| `vanLaarLnGammaPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `correlation: [[Double]]? = nil` (no unit, optional) | `[MeasuredResult<Double>]`, no unit | Double, Float |
| `vanLaarGibbsExcessPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `correlation: [[Double]]? = nil` (no unit, optional) | `MeasuredResult<Double>`, no unit | Double, Float |
| `vanLaarLnGammaDxPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `correlation: [[Double]]? = nil` (no unit, optional) | `[MeasuredResult<Double>]`, no unit | Double, Float |
| `vanLaarStabilityPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `correlation: [[Double]]? = nil` (no unit, optional) | `MeasuredResult<Double>`, no unit | Double, Float |
| `dhllLnGammaPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `correlation: [[Double]]? = nil` (no unit, optional) | `MeasuredResult<Double>`, no unit | Double, Float |
| `daviesLnGammaPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `correlation: [[Double]]? = nil` (no unit, optional) | `MeasuredResult<Double>`, no unit | Double, Float |
| `edhLnGammaPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `correlation: [[Double]]? = nil` (no unit, optional) | `MeasuredResult<Double>`, no unit | Double, Float |
| `pitzerLnGammaPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `zM: Double` (no unit), `zX: Double` (no unit), `nuM: Double` (no unit), `nuX: Double` (no unit), `correlation: [[Double]]? = nil` (no unit, optional) | `MeasuredResult<Double>`, no unit | Double, Float |
| `pitzerOsmoticCoefficientPropagate` | `value: [Double]` (units of the plain inputs), `stdDev: [Double]` (units of the plain inputs), `zM: Double` (no unit), `zX: Double` (no unit), `nuM: Double` (no unit), `nuX: Double` (no unit), `correlation: [[Double]]? = nil` (no unit, optional) | `MeasuredResult<Double>`, no unit | Double, Float |
<!-- swift-table:end -->

## Function details

<!-- swift-sections:begin -->
### margulesLnGamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

`func margulesLnGamma(_ a12: Double, _ a21: Double, _ x1: Double) throws -> [Double]`

`func margulesLnGamma(_ a12: Float, _ a21: Float, _ x1: Float) throws -> [Float]`

`func margulesLnGamma(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> [MeasuredResult<Double>]`

`func margulesLnGamma(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> [MeasuredResult<Float>]`

### margulesGibbsExcess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

`func margulesGibbsExcess(_ a12: Double, _ a21: Double, _ x1: Double) throws -> Double`

`func margulesGibbsExcess(_ a12: Float, _ a21: Float, _ x1: Float) throws -> Float`

`func margulesGibbsExcess(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> MeasuredResult<Double>`

`func margulesGibbsExcess(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> MeasuredResult<Float>`

### vanLaarLnGamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

`func vanLaarLnGamma(_ a12: Double, _ a21: Double, _ x1: Double) throws -> [Double]`

`func vanLaarLnGamma(_ a12: Float, _ a21: Float, _ x1: Float) throws -> [Float]`

`func vanLaarLnGamma(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> [MeasuredResult<Double>]`

`func vanLaarLnGamma(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> [MeasuredResult<Float>]`

### vanLaarGibbsExcess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

`func vanLaarGibbsExcess(_ a12: Double, _ a21: Double, _ x1: Double) throws -> Double`

`func vanLaarGibbsExcess(_ a12: Float, _ a21: Float, _ x1: Float) throws -> Float`

`func vanLaarGibbsExcess(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> MeasuredResult<Double>`

`func vanLaarGibbsExcess(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> MeasuredResult<Float>`

### wilsonLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

`func wilsonLnGamma(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func wilsonLnGamma(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### wilsonGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

`func wilsonGibbsExcess(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> Double`

`func wilsonGibbsExcess(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> Float`

### nrtlLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

`func nrtlLnGamma(_ model: Nrtl<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func nrtlLnGamma(_ model: Nrtl<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### nrtlGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

`func nrtlGibbsExcess(_ model: Nrtl<Double>, _ t: Double, _ x: [Double]) throws -> Double`

`func nrtlGibbsExcess(_ model: Nrtl<Float>, _ t: Float, _ x: [Float]) throws -> Float`

### uniquacLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

`func uniquacLnGamma(_ model: Uniquac<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func uniquacLnGamma(_ model: Uniquac<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### uniquacGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

`func uniquacGibbsExcess(_ model: Uniquac<Double>, _ t: Double, _ x: [Double]) throws -> Double`

`func uniquacGibbsExcess(_ model: Uniquac<Float>, _ t: Float, _ x: [Float]) throws -> Float`

### regularLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

`func regularLnGamma(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func regularLnGamma(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### regularGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

`func regularGibbsExcess(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> Double`

`func regularGibbsExcess(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> Float`

### regularFloryHugginsLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

`func regularFloryHugginsLnGamma(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func regularFloryHugginsLnGamma(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### regularFloryHugginsGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

`func regularFloryHugginsGibbsExcess(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> Double`

`func regularFloryHugginsGibbsExcess(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> Float`

### unifacLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

`func unifacLnGamma(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func unifacLnGamma(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### unifacGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

`func unifacGibbsExcess(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> Double`

`func unifacGibbsExcess(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> Float`

### unifacDortmundLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

`func unifacDortmundLnGamma(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func unifacDortmundLnGamma(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### unifacDortmundGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

`func unifacDortmundGibbsExcess(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> Double`

`func unifacDortmundGibbsExcess(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> Float`

### unifacWorkLen

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

`func unifacWorkLen(_ n: Int, _ g: Int) throws -> Int`

### bubblePressure

**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

`func bubblePressure(_ psat: [Double], _ x: [Double], _ lnGamma: @escaping ([Double]) -> [Double]) throws -> Pressure<Double>`

`func bubblePressure(_ psat: [Float], _ x: [Float], _ lnGamma: @escaping ([Float]) -> [Float]) throws -> Pressure<Float>`

### dewPressure

**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

`func dewPressure(_ psat: [Double], _ y: [Double], _ lnGamma: @escaping ([Double]) -> [Double]) throws -> Pressure<Double>`

`func dewPressure(_ psat: [Float], _ y: [Float], _ lnGamma: @escaping ([Float]) -> [Float]) throws -> Pressure<Float>`

### wilsonLnGammaDt

**In plain words:** Compute temperature derivatives of activity logarithms.

`func wilsonLnGammaDt(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func wilsonLnGammaDt(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### wilsonExcessEnthalpy

**In plain words:** Compute molar excess enthalpy.

`func wilsonExcessEnthalpy(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> Double`

`func wilsonExcessEnthalpy(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> Float`

### wilsonLnGammaDn

**In plain words:** Compute the composition derivative matrix.

`func wilsonLnGammaDn(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func wilsonLnGammaDn(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### nrtlLnGammaDt

**In plain words:** Compute temperature derivatives of activity logarithms.

`func nrtlLnGammaDt(_ model: Nrtl<Double>, _ t: Double, _ x: [Double], _ alphaDt: [Double]) throws -> [Double]`

`func nrtlLnGammaDt(_ model: Nrtl<Float>, _ t: Float, _ x: [Float], _ alphaDt: [Float]) throws -> [Float]`

### nrtlExcessEnthalpy

**In plain words:** Compute molar excess enthalpy.

`func nrtlExcessEnthalpy(_ model: Nrtl<Double>, _ t: Double, _ x: [Double], _ alphaDt: [Double]) throws -> Double`

`func nrtlExcessEnthalpy(_ model: Nrtl<Float>, _ t: Float, _ x: [Float], _ alphaDt: [Float]) throws -> Float`

### uniquacLnGammaDt

**In plain words:** Compute temperature derivatives of activity logarithms.

`func uniquacLnGammaDt(_ model: Uniquac<Double>, _ t: Double, _ x: [Double]) throws -> [Double]`

`func uniquacLnGammaDt(_ model: Uniquac<Float>, _ t: Float, _ x: [Float]) throws -> [Float]`

### uniquacExcessEnthalpy

**In plain words:** Compute molar excess enthalpy.

`func uniquacExcessEnthalpy(_ model: Uniquac<Double>, _ t: Double, _ x: [Double]) throws -> Double`

`func uniquacExcessEnthalpy(_ model: Uniquac<Float>, _ t: Float, _ x: [Float]) throws -> Float`

<!-- swift-sections:end -->

## Release notes

Version 0.1.0: first release of the Swift package, for Swift 6 on Linux.
The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
