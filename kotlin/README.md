# Kotlin activity models

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

This library calculates activity coefficients for liquid mixtures, excess Gibbs energies,
composition derivatives and bubble and dew pressures. It also provides electrolyte models.
You supply the chemical parameters. The library contains no parameter tables.
The Kotlin package is a thin layer over the Java package. It adds named and default arguments.
It does no calculation. The C library does all the work.

## Install

Use a desktop or server JVM with Java 22 or later, and a 64-bit JVM. This package does not run on Android.
You need `javac`, `kotlinc` and the C library built from the same release.
Get the [source](https://github.com/ricemath/ricemath-activity/tree/main/kotlin) and build from the source folder:

```sh
cargo build --release --offline --locked -p ricemath-activity-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/activity/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/activity/kotlin/*.kt
```

Put `target/kotlin/java` and `target/kotlin/classes` on the class path, with `kotlin-stdlib.jar`.
Enable native access for the application. Set the system property `ricemath.activity.lib` to the
absolute path of `libricemath_activity_capi.so` (Linux), `libricemath_activity_capi.dylib` (macOS)
or `ricemath_activity_capi.dll` (Windows). The Java loader reads this property.

## Example

Save this complete program as `Example.kt`:

```kotlin
import com.ricemath.activity.ActivityException
import com.ricemath.activity.kotlin.margulesGibbsExcess
import com.ricemath.activity.kotlin.margulesLnGamma
import com.ricemath.activity.kotlin.measured

fun main() {
    println(margulesLnGamma(a12 = 1.0, a21 = 1.0, x1 = 0.5).toList())
    println(margulesGibbsExcess(1.0, 1.0, 0.5))
    val result = margulesGibbsExcess(measured(1.0, 0.01), measured(1.0), measured(0.5))
    println("value=${result.value()} available=${result.isAvailable}")
    try {
        margulesGibbsExcess(1.0, 1.0, -0.1)
    } catch (error: ActivityException) {
        println("${error.kind} field=${error.field}")
    }
}
```

Compile and run it on Linux:

```sh
kotlinc -jvm-target 22 -cp target/kotlin/java:target/kotlin/classes -d target/kotlin/example Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.activity.lib="$PWD/target/release/libricemath_activity_capi.so" -cp "target/kotlin/java:target/kotlin/classes:target/kotlin/example:$KOTLIN_STDLIB" ExampleKt
```

Set `KOTLIN_STDLIB` to the path of `kotlin-stdlib.jar`. Output:

```text
[0.25, 0.25]
0.25
value=0.25 available=true
INVALID_INPUT field=x1
```

## Errors

Every rejected call throws `ActivityException`. Read `error.kind` (`INVALID_INPUT`, `NO_VALUE`,
`NOT_CONVERGED`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`), `error.field` (the name of the input),
and `error.reason` (the text). `error.position` is the zero-based position of the argument, or -1.
No calculation returns a status code. The helper `errorKind(code)` decodes a C status code that you already have.

## Numbers with a standard deviation

Give each input as `measured(value, stdDev)`. Use `measured(x)` for an exact input and for each count.
The call has the same name as the plain call and returns a `MeasuredResult`
(or an array of them, one for each output).
Read `value()`, `stdDev()` and `gradient()` (the partial derivatives, in the order of the inputs).
When an input is within 2 standard deviations of its limit, the result is complete
and `warnings()` names the input. This is the note of the result.
When the output has a jump, `isAvailable` is false and `unavailableReason` gives the note;
reading `value()` then throws `ActivityException`.
A negative, infinite or NaN `stdDev` throws `ActivityException` of kind `BAD_STD_DEV`.
The functions with the ending `Propagate` take arrays, and an optional correlation matrix (default `null`).

## Functions

All temperatures are in K. Compositions are mole amounts. Logarithms and `gE/(R T)` have no unit.
Each function has a `Double` form, a `Float` form, and a form with `Measured` inputs, when the Forms column lists them.
A parameter record has the same name as in the Java package: `Interaction`, `Nrtl`, `Uniquac`,
`Regular`, `Groups` and `Unifac`, with `F32` at the end for the `Float` form.

The C function `note_text` is not in this package. The text of a note is in `warnings()` and `unavailableReason`.

The following C functions are excluded from this package for the stated reasons.
The forms of this language come with its own task.

<!-- kotlin-exclusions:begin -->
| C function | Reason |
| --- | --- |
| `note_text` | The Java package reads the note text inside the uncertain calls and shows it in warnings and unavailableReason; it has no public function. |
| `margules_ln_gamma_ratio` | the forms of this language come with its own task |
| `margules_ln_gamma_i64` | the forms of this language come with its own task |
| `margules_gibbs_excess_ratio` | the forms of this language come with its own task |
| `margules_gibbs_excess_i64` | the forms of this language come with its own task |
| `van_laar_ln_gamma_ratio` | the forms of this language come with its own task |
| `van_laar_ln_gamma_i64` | the forms of this language come with its own task |
| `van_laar_gibbs_excess_ratio` | the forms of this language come with its own task |
| `van_laar_gibbs_excess_i64` | the forms of this language come with its own task |
| `margules_ln_gamma_dx_ratio` | the forms of this language come with its own task |
| `margules_ln_gamma_dx_i64` | the forms of this language come with its own task |
| `margules_stability_ratio` | the forms of this language come with its own task |
| `margules_stability_i64` | the forms of this language come with its own task |
| `van_laar_ln_gamma_dx_ratio` | the forms of this language come with its own task |
| `van_laar_ln_gamma_dx_i64` | the forms of this language come with its own task |
| `van_laar_stability_ratio` | the forms of this language come with its own task |
| `van_laar_stability_i64` | the forms of this language come with its own task |
| `dhll_ln_gamma_ratio` | the forms of this language come with its own task |
| `dhll_ln_gamma_i64` | the forms of this language come with its own task |
| `edh_ln_gamma_ratio` | the forms of this language come with its own task |
| `edh_ln_gamma_i64` | the forms of this language come with its own task |
| `davies_ln_gamma_ratio` | the forms of this language come with its own task |
| `davies_ln_gamma_i64` | the forms of this language come with its own task |
| `pitzer_ln_gamma_ratio` | the forms of this language come with its own task |
| `pitzer_ln_gamma_i64` | the forms of this language come with its own task |
| `pitzer_osmotic_coefficient_ratio` | the forms of this language come with its own task |
| `pitzer_osmotic_coefficient_i64` | the forms of this language come with its own task |
<!-- kotlin-exclusions:end -->

<!-- kotlin-table:begin -->
| Function | Inputs, with units | Result, with unit | Forms |
| --- | --- | --- | --- |
| `version` | none | `String`, text or kind | Double |
| `errorKind` | `code: Int` (no unit) | `ErrorKind`, text or kind | Double |
| `errorKindName` | `kind: ErrorKind` (error kind) | `String`, text or kind | Double |
| `margulesLnGamma` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `DoubleArray`, no unit | Double, Float, Measured |
| `margulesGibbsExcess` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `Double`, no unit | Double, Float, Measured |
| `vanLaarLnGamma` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `DoubleArray`, no unit | Double, Float, Measured |
| `vanLaarGibbsExcess` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `Double`, no unit | Double, Float, Measured |
| `wilsonLnGamma` | `lambda: Interaction` (table, see below), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `wilsonGibbsExcess` | `lambda: Interaction` (table, see below), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, no unit | Double, Float |
| `nrtlLnGamma` | `model: Nrtl` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `nrtlGibbsExcess` | `model: Nrtl` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, no unit | Double, Float |
| `uniquacLnGamma` | `model: Uniquac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `uniquacGibbsExcess` | `model: Uniquac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, no unit | Double, Float |
| `regularLnGamma` | `model: Regular` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `regularGibbsExcess` | `model: Regular` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, no unit | Double, Float |
| `regularFloryHugginsLnGamma` | `model: Regular` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `regularFloryHugginsGibbsExcess` | `model: Regular` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, no unit | Double, Float |
| `unifacLnGamma` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `unifacGibbsExcess` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, no unit | Double, Float |
| `unifacDortmundLnGamma` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `unifacDortmundGibbsExcess` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, no unit | Double, Float |
| `unifacWorkLen` | `n: Long` (count), `g: Long` (count) | `Long`, count | Double |
| `unifacDtWorkLen` | `g: Long` (count) | `Long`, count | Double |
| `unifacDnWorkLen` | `g: Long` (count) | `Long`, count | Double |
| `margulesLnGammaDx` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `DoubleArray`, no unit | Double, Float, Measured |
| `margulesStability` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `Double`, no unit | Double, Float, Measured |
| `vanLaarLnGammaDx` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `DoubleArray`, no unit | Double, Float, Measured |
| `vanLaarStability` | `a12: Double` (no unit), `a21: Double` (no unit), `x1: Double` (mole fraction, no unit) | `Double`, no unit | Double, Float, Measured |
| `nrtlLnGammaDn` | `model: Nrtl` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `regularLnGammaDn` | `model: Regular` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `regularFloryHugginsLnGammaDn` | `model: Regular` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `uniquacLnGammaDn` | `model: Uniquac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `bubblePressure` | `psat: DoubleArray` (one pressure unit, for example Pa), `x: DoubleArray` (mol (amounts)), `lnGamma: ActivityCallback` (callback, no unit) | `Pressure`, input pressure unit, and fractions with no unit | Double, Float |
| `dewPressure` | `psat: DoubleArray` (one pressure unit, for example Pa), `y: DoubleArray` (mol (amounts)), `lnGamma: ActivityCallback` (callback, no unit) | `Pressure`, input pressure unit, and fractions with no unit | Double, Float |
| `dhllLnGamma` | `a: Double` ((kg/mol)^1/2), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `ionicStrength: Double` (mol/kg) | `Double`, no unit | Double, Float, Measured |
| `edhLnGamma` | `a: Double` ((kg/mol)^1/2), `ba: Double` ((kg/mol)^1/2), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `ionicStrength: Double` (mol/kg) | `Double`, no unit | Double, Float, Measured |
| `daviesLnGamma` | `a: Double` ((kg/mol)^1/2), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `ionicStrength: Double` (mol/kg) | `Double`, no unit | Double, Float, Measured |
| `pitzerLnGamma` | `aPhi: Double` ((kg/mol)^1/2), `beta0: Double` (kg/mol), `beta1: Double` (kg/mol), `cPhi: Double` ((kg/mol)^2), `alpha: Double` ((kg/mol)^1/2), `zM: Double` (no unit), `zX: Double` (no unit), `nuM: Double` (no unit), `nuX: Double` (no unit), `molality: Double` (mol/kg) | `Double`, no unit | Double, Float, Measured |
| `pitzerOsmoticCoefficient` | `aPhi: Double` ((kg/mol)^1/2), `beta0: Double` (kg/mol), `beta1: Double` (kg/mol), `cPhi: Double` ((kg/mol)^2), `alpha: Double` ((kg/mol)^1/2), `zM: Double` (no unit), `zX: Double` (no unit), `nuM: Double` (no unit), `nuX: Double` (no unit), `molality: Double` (mol/kg) | `Double`, no unit | Double, Float, Measured |
| `wilsonLnGammaDt` | `model: Interaction` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, 1/K | Double, Float |
| `wilsonExcessEnthalpy` | `model: Interaction` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, J/mol | Double, Float |
| `wilsonLnGammaDn` | `model: Interaction` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `nrtlLnGammaDt` | `model: Nrtl` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)), `alphaDt: DoubleArray` (1/K) | `DoubleArray`, 1/K | Double, Float |
| `nrtlExcessEnthalpy` | `model: Nrtl` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)), `alphaDt: DoubleArray` (1/K) | `Double`, J/mol | Double, Float |
| `uniquacLnGammaDt` | `model: Uniquac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, 1/K | Double, Float |
| `uniquacExcessEnthalpy` | `model: Uniquac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, J/mol | Double, Float |
| `unifacLnGammaDt` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, 1/K | Double, Float |
| `unifacLnGammaDn` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `unifacExcessEnthalpy` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, J/mol | Double, Float |
| `unifacDortmundLnGammaDt` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, 1/K | Double, Float |
| `unifacDortmundLnGammaDn` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `DoubleArray`, no unit | Double, Float |
| `unifacDortmundExcessEnthalpy` | `model: Unifac` (model record), `t: Double` (K), `x: DoubleArray` (mol (amounts)) | `Double`, J/mol | Double, Float |
| `margulesLnGammaPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `margulesGibbsExcessPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `margulesLnGammaDxPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `margulesStabilityPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `vanLaarLnGammaPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `vanLaarGibbsExcessPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `vanLaarLnGammaDxPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `vanLaarStabilityPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `dhllLnGammaPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `edhLnGammaPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `daviesLnGammaPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `zPlus: Double` (no unit), `zMinus: Double` (no unit), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `pitzerLnGammaPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `zM: Double` (no unit), `zX: Double` (no unit), `nuM: Double` (no unit), `nuX: Double` (no unit), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
| `pitzerOsmoticCoefficientPropagate` | `value: DoubleArray` (units of the plain inputs), `stdDev: DoubleArray` (units of the plain inputs), `zM: Double` (no unit), `zX: Double` (no unit), `nuM: Double` (no unit), `nuX: Double` (no unit), `correlation: Array<DoubleArray>` (no unit) | `Array<MeasuredResult>`, no unit | Measured |
<!-- kotlin-table:end -->

## Function details

<!-- kotlin-sections:begin -->
### margulesLnGamma

`margulesLnGamma`

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

`fun margulesLnGamma(a12: Double, a21: Double, x1: Double): DoubleArray`

`fun margulesLnGamma(a12: Float, a21: Float, x1: Float): FloatArray`

`fun margulesLnGamma(a12: Measured, a21: Measured, x1: Measured): Array<MeasuredResult>`

### margulesGibbsExcess

`margulesGibbsExcess`

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

`fun margulesGibbsExcess(a12: Double, a21: Double, x1: Double): Double`

`fun margulesGibbsExcess(a12: Float, a21: Float, x1: Float): Float`

`fun margulesGibbsExcess(a12: Measured, a21: Measured, x1: Measured): MeasuredResult`

### vanLaarLnGamma

`vanLaarLnGamma`

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

`fun vanLaarLnGamma(a12: Double, a21: Double, x1: Double): DoubleArray`

`fun vanLaarLnGamma(a12: Float, a21: Float, x1: Float): FloatArray`

`fun vanLaarLnGamma(a12: Measured, a21: Measured, x1: Measured): Array<MeasuredResult>`

### vanLaarGibbsExcess

`vanLaarGibbsExcess`

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

`fun vanLaarGibbsExcess(a12: Double, a21: Double, x1: Double): Double`

`fun vanLaarGibbsExcess(a12: Float, a21: Float, x1: Float): Float`

`fun vanLaarGibbsExcess(a12: Measured, a21: Measured, x1: Measured): MeasuredResult`

### wilsonLnGamma

`wilsonLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

`fun wilsonLnGamma(lambda: Interaction, t: Double, x: DoubleArray): DoubleArray`

`fun wilsonLnGamma(lambda: InteractionF32, t: Float, x: FloatArray): FloatArray`

### wilsonGibbsExcess

`wilsonGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

`fun wilsonGibbsExcess(lambda: Interaction, t: Double, x: DoubleArray): Double`

`fun wilsonGibbsExcess(lambda: InteractionF32, t: Float, x: FloatArray): Float`

### nrtlLnGamma

`nrtlLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

`fun nrtlLnGamma(model: Nrtl, t: Double, x: DoubleArray): DoubleArray`

`fun nrtlLnGamma(model: NrtlF32, t: Float, x: FloatArray): FloatArray`

### nrtlGibbsExcess

`nrtlGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

`fun nrtlGibbsExcess(model: Nrtl, t: Double, x: DoubleArray): Double`

`fun nrtlGibbsExcess(model: NrtlF32, t: Float, x: FloatArray): Float`

### uniquacLnGamma

`uniquacLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

`fun uniquacLnGamma(model: Uniquac, t: Double, x: DoubleArray): DoubleArray`

`fun uniquacLnGamma(model: UniquacF32, t: Float, x: FloatArray): FloatArray`

### uniquacGibbsExcess

`uniquacGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

`fun uniquacGibbsExcess(model: Uniquac, t: Double, x: DoubleArray): Double`

`fun uniquacGibbsExcess(model: UniquacF32, t: Float, x: FloatArray): Float`

### regularLnGamma

`regularLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

`fun regularLnGamma(model: Regular, t: Double, x: DoubleArray): DoubleArray`

`fun regularLnGamma(model: RegularF32, t: Float, x: FloatArray): FloatArray`

### regularGibbsExcess

`regularGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

`fun regularGibbsExcess(model: Regular, t: Double, x: DoubleArray): Double`

`fun regularGibbsExcess(model: RegularF32, t: Float, x: FloatArray): Float`

### regularFloryHugginsLnGamma

`regularFloryHugginsLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

`fun regularFloryHugginsLnGamma(model: Regular, t: Double, x: DoubleArray): DoubleArray`

`fun regularFloryHugginsLnGamma(model: RegularF32, t: Float, x: FloatArray): FloatArray`

### regularFloryHugginsGibbsExcess

`regularFloryHugginsGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

`fun regularFloryHugginsGibbsExcess(model: Regular, t: Double, x: DoubleArray): Double`

`fun regularFloryHugginsGibbsExcess(model: RegularF32, t: Float, x: FloatArray): Float`

### unifacLnGamma

`unifacLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

`fun unifacLnGamma(model: Unifac, t: Double, x: DoubleArray): DoubleArray`

`fun unifacLnGamma(model: UnifacF32, t: Float, x: FloatArray): FloatArray`

### unifacGibbsExcess

`unifacGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

`fun unifacGibbsExcess(model: Unifac, t: Double, x: DoubleArray): Double`

`fun unifacGibbsExcess(model: UnifacF32, t: Float, x: FloatArray): Float`

### unifacDortmundLnGamma

`unifacDortmundLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

`fun unifacDortmundLnGamma(model: Unifac, t: Double, x: DoubleArray): DoubleArray`

`fun unifacDortmundLnGamma(model: UnifacF32, t: Float, x: FloatArray): FloatArray`

### unifacDortmundGibbsExcess

`unifacDortmundGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

`fun unifacDortmundGibbsExcess(model: Unifac, t: Double, x: DoubleArray): Double`

`fun unifacDortmundGibbsExcess(model: UnifacF32, t: Float, x: FloatArray): Float`

### unifacWorkLen

`unifacWorkLen`

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

`fun unifacWorkLen(n: Long, g: Long): Long`

### bubblePressure

`bubblePressure`

**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

`fun bubblePressure(psat: DoubleArray, x: DoubleArray, lnGamma: ActivityCallback): Pressure`

`fun bubblePressure(psat: FloatArray, x: FloatArray, lnGamma: ActivityCallbackF32): PressureF32`

### dewPressure

`dewPressure`

**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

`fun dewPressure(psat: DoubleArray, y: DoubleArray, lnGamma: ActivityCallback): Pressure`

`fun dewPressure(psat: FloatArray, y: FloatArray, lnGamma: ActivityCallbackF32): PressureF32`

### wilsonLnGammaDt

`wilsonLnGammaDt`

**In plain words:** Compute temperature derivatives of activity logarithms.

`fun wilsonLnGammaDt(model: Interaction, t: Double, x: DoubleArray): DoubleArray`

`fun wilsonLnGammaDt(model: InteractionF32, t: Float, x: FloatArray): FloatArray`

### wilsonExcessEnthalpy

`wilsonExcessEnthalpy`

**In plain words:** Compute molar excess enthalpy.

`fun wilsonExcessEnthalpy(model: Interaction, t: Double, x: DoubleArray): Double`

`fun wilsonExcessEnthalpy(model: InteractionF32, t: Float, x: FloatArray): Float`

### wilsonLnGammaDn

`wilsonLnGammaDn`

**In plain words:** Compute the composition derivative matrix.

`fun wilsonLnGammaDn(model: Interaction, t: Double, x: DoubleArray): DoubleArray`

`fun wilsonLnGammaDn(model: InteractionF32, t: Float, x: FloatArray): FloatArray`

### nrtlLnGammaDt

`nrtlLnGammaDt`

**In plain words:** Compute temperature derivatives of activity logarithms.

`fun nrtlLnGammaDt(model: Nrtl, t: Double, x: DoubleArray, alphaDt: DoubleArray): DoubleArray`

`fun nrtlLnGammaDt(model: NrtlF32, t: Float, x: FloatArray, alphaDt: FloatArray): FloatArray`

### nrtlExcessEnthalpy

`nrtlExcessEnthalpy`

**In plain words:** Compute molar excess enthalpy.

`fun nrtlExcessEnthalpy(model: Nrtl, t: Double, x: DoubleArray, alphaDt: DoubleArray): Double`

`fun nrtlExcessEnthalpy(model: NrtlF32, t: Float, x: FloatArray, alphaDt: FloatArray): Float`

### uniquacLnGammaDt

`uniquacLnGammaDt`

**In plain words:** Compute temperature derivatives of activity logarithms.

`fun uniquacLnGammaDt(model: Uniquac, t: Double, x: DoubleArray): DoubleArray`

`fun uniquacLnGammaDt(model: UniquacF32, t: Float, x: FloatArray): FloatArray`

### uniquacExcessEnthalpy

`uniquacExcessEnthalpy`

**In plain words:** Compute molar excess enthalpy.

`fun uniquacExcessEnthalpy(model: Uniquac, t: Double, x: DoubleArray): Double`

`fun uniquacExcessEnthalpy(model: UniquacF32, t: Float, x: FloatArray): Float`

<!-- kotlin-sections:end -->

## Release notes

Version 0.1 of the Kotlin package: the first release. It covers each function of the Java package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
