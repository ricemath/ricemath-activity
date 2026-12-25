# Java activity models

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

This library calculates activity coefficients for liquid mixtures, excess Gibbs energies,
composition derivatives and bubble and dew pressures. It also provides electrolyte models.
You supply the chemical parameters. The library contains no parameter tables.

## Install

Use JDK 22 or newer and a 64-bit JVM. The C library must match the JVM's operating system
and architecture. There is no JNI code and no third-party Java dependency.
Get the [Java source](https://github.com/ricemath/ricemath-activity/tree/main/java)
and the C library built from the same release. From the source tree, run:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-activity-capi
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/activity/*.java
jar --create --file target/java/ricemath-activity.jar -C target/java/classes .
```

Add this jar to your class path. Enable native access for the application.
The loader tries, in order, the file in the system property `ricemath.activity.lib`,
the file in `RICEMATH_ACTIVITY_LIB`, a jar resource at
`/com/ricemath/activity/native/` followed by the platform library name, and the system library path.
The platform name is `libricemath_activity_capi.so` on Linux,
`libricemath_activity_capi.dylib` on macOS, or `ricemath_activity_capi.dll` on Windows.
The source jar command above does not pack a native library. Set the property to an absolute path.
A missing-library error names this property and the expected file name.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.activity.Activity;
import com.ricemath.activity.ActivityException;
import java.util.Arrays;

public class Example {
    public static void main(String[] args) {
        System.out.println(Arrays.toString(Activity.margulesLnGamma(1.0, 1.0, 0.5)));
        System.out.println(Activity.margulesGibbsExcess(1.0, 1.0, 0.5));
        try {
            Activity.margulesGibbsExcess(1.0, 1.0, -0.1);
        } catch (ActivityException error) {
            System.out.println(error.kind + " field=" + error.field);
        }
    }
}
```

Compile and run it on Linux:

```sh
javac --release 22 -cp target/java/ricemath-activity.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.activity.lib="$PWD/target/release/libricemath_activity_capi.so" -cp target/java/ricemath-activity.jar:. Example
```

Output:

```text
[0.25, 0.25]
0.25
INVALID_INPUT field=x1
```

## Errors and memory

Every rejected C call throws the unchecked `ActivityException`.
Its `kind` is an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NOT_CONVERGED`,
`NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `OK` represents success when decoding a C code.
Read `field` and `reason` for the core input and explanation. `position` is the zero-based
C argument position, or -1 when absent. `set` marks the numeric fields that are present:
1 for `expected`, 2 for `found`, 4 for `index`, 8 for `expectedValue`, 16 for `foundValue`.
Unsigned integer fields use Java `long` bits; use `Long.toUnsignedString` for display.
The exception message includes all these fields. No numerical status is returned by a calculation.
Java rejects null arrays with `NullPointerException` before calling C.

Each call copies arrays into a confined arena, then closes that arena before returning.
Returned arrays belong to Java. Calls are safe on several threads when caller inputs are
not changed during a call. Scratch space and native error details are private to each call.
Callbacks run synchronously and must fill all logarithms in `out`. Throwing a runtime
exception or an error stops the solve and rethrows the same object after C returns.
A checked exception thrown indirectly is wrapped in `IllegalStateException`.
Callbacks must not retain native memory; they receive only Java arrays.

## Parameters and results

Methods are static on `Activity`. Use `double` inputs and `double[]` slices for the f64 form.
Use `float`, `float[]` and model records whose names end in `F32` for the f32 overload.
Array lengths are inferred. Empty interaction coefficient arrays mean zero coefficients.
No function of the C header is excluded. The `errorKind` helper decodes a status that you
already have; calculation methods always throw on failure.

- `Interaction(n, a, b, e, f)` holds a row-major n by n table. Its value is
  `a + b/t + e ln(t) + f t`. `a` and `e` have no unit, `b` is in K, and `f` is in 1/K.
  Coefficients must be finite and diagonal values zero.
- `Nrtl(tau, alpha)` adds a dimensionless row-major n by n non-randomness table.
- `Uniquac(tau, r, q)` adds dimensionless molecular volumes and surfaces, each length n.
- `Regular(v, delta)` takes molar volumes in m³/mol and solubility parameters in Pa½.
- `Groups(n, m, r, q, main, nu)` takes dimensionless subgroup volumes and surfaces,
  zero-based main group indices as `long[]`, and n by subgroup-count nonnegative whole counts.
- `Unifac(groups, psi)` combines groups with the m by m main-group interaction table.
- `Pressure(pressure, fractions)` and `PressureF32` return pressure in the input pressure
  unit and mole fractions of the opposite phase.

All temperatures are in K and must be positive. Compositions are finite nonnegative mole
amounts with a positive sum. Logarithms and `gE/(R T)` have no unit. Derivative matrices
are row-major. Work and output lengths are managed by the binding.

### margulesLnGamma

`margulesLnGamma`

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns a new array of dimensionless activity logarithms.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `INVALID_INPUT`). Or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules equations for the two components.

`double[] margulesLnGamma(double a12, double a21, double x1)`

`float[] margulesLnGamma(float a12, float a21, float x1)`

### margulesGibbsExcess

`margulesGibbsExcess`

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns one dimensionless number.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `INVALID_INPUT`). Or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules formula for the mixture.

`double margulesGibbsExcess(double a12, double a21, double x1)`

`float margulesGibbsExcess(float a12, float a21, float x1)`

### vanLaarLnGamma

`vanLaarLnGamma`

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns a new array of dimensionless activity logarithms.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `INVALID_INPUT`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar equations for the two components.

`double[] vanLaarLnGamma(double a12, double a21, double x1)`

`float[] vanLaarLnGamma(float a12, float a21, float x1)`

### vanLaarGibbsExcess

`vanLaarGibbsExcess`

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** Returns one dimensionless number.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`ActivityException` with `INVALID_INPUT`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar formula for the mixture.

`double vanLaarGibbsExcess(double a12, double a21, double x1)`

`float vanLaarGibbsExcess(float a12, float a21, float x1)`

### wilsonLnGamma

`wilsonLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns a new array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `t`, `x`, `work`, `out`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It sums the interaction terms of each component and takes the logarithm.

`double[] wilsonLnGamma(Interaction lambda, double t, double[] x)`

`float[] wilsonLnGamma(InteractionF32 lambda, float t, float[] x)`

### wilsonGibbsExcess

`wilsonGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `t`, `x`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms of these terms, weighted by the mole fractions.

`double wilsonGibbsExcess(Interaction lambda, double t, double[] x)`

`float wilsonGibbsExcess(InteractionF32 lambda, float t, float[] x)`

### nrtlLnGamma

`nrtlLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

**Inputs:**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns a new array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.

`double[] nrtlLnGamma(Nrtl model, double t, double[] x)`

`float[] nrtlLnGamma(NrtlF32 model, float t, float[] x)`

### nrtlGibbsExcess

`nrtlGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

**Inputs:**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `alpha`, `t`, `x`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It sums the NRTL logarithms, weighted by the mole fractions.

`double nrtlGibbsExcess(Nrtl model, double t, double[] x)`

`float nrtlGibbsExcess(NrtlF32 model, float t, float[] x)`

### uniquacLnGamma

`uniquacLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

**Inputs:**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns a new array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It adds a part for the size of the molecules and a part for how the molecules touch.

`double[] uniquacLnGamma(Uniquac model, double t, double[] x)`

`float[] uniquacLnGamma(UniquacF32 model, float t, float[] x)`

### uniquacGibbsExcess

`uniquacGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

**Inputs:**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `r`, `q`, `t`, `x`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It sums these parts, weighted by the mole fractions.

`double uniquacGibbsExcess(Uniquac model, double t, double[] x)`

`float uniquacGibbsExcess(UniquacF32 model, float t, float[] x)`

### regularLnGamma

`regularLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns a new array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term alone.

`double[] regularLnGamma(Regular model, double t, double[] x)`

`float[] regularLnGamma(RegularF32 model, float t, float[] x)`

### regularGibbsExcess

`regularGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `v`, `delta`, `t`, `x`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term alone.

`double regularGibbsExcess(Regular model, double t, double[] x)`

`float regularGibbsExcess(RegularF32 model, float t, float[] x)`

### regularFloryHugginsLnGamma

`regularFloryHugginsLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns a new array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term and the size term.

`double[] regularFloryHugginsLnGamma(Regular model, double t, double[] x)`

`float[] regularFloryHugginsLnGamma(RegularF32 model, float t, float[] x)`

### regularFloryHugginsGibbsExcess

`regularFloryHugginsGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `v`, `delta`, `t`, `x`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term and the size term.

`double regularFloryHugginsGibbsExcess(Regular model, double t, double[] x)`

`float regularFloryHugginsGibbsExcess(RegularF32 model, float t, float[] x)`

### unifacLnGamma

`unifacLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns a new array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It adds a part for the size and surface of the molecules and a part for the groups.

`double[] unifacLnGamma(Unifac model, double t, double[] x)`

`float[] unifacLnGamma(UnifacF32 model, float t, float[] x)`

### unifacGibbsExcess

`unifacGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `psi`, `t`, `x`, `work`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms, weighted by the mole fractions.

`double unifacGibbsExcess(Unifac model, double t, double[] x)`

`float unifacGibbsExcess(UnifacF32 model, float t, float[] x)`

### unifacDortmundLnGamma

`unifacDortmundLnGamma`

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns a new array of dimensionless activity logarithms.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.

`double[] unifacDortmundLnGamma(Unifac model, double t, double[] x)`

`float[] unifacDortmundLnGamma(UnifacF32 model, float t, float[] x)`

### unifacDortmundGibbsExcess

`unifacDortmundGibbsExcess`

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** Returns one dimensionless number.

**It fails when:** An input check fails (`ActivityException` with `INVALID_INPUT` names the input; the order is `psi`, `t`, `x`, `work`), or `NO_VALUE` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms, weighted by the mole fractions.

`double unifacDortmundGibbsExcess(Unifac model, double t, double[] x)`

`float unifacDortmundGibbsExcess(UnifacF32 model, float t, float[] x)`

### unifacWorkLen

`unifacWorkLen`

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

**Inputs:**

- `n`: the number of components.
- `g`: the number of subgroups.

**Result:** Returns the required scratch length as a `long`.

**It fails when:** It does not fail.

**Method:** It computes `3 * g + n`.

`long unifacWorkLen(long n, long g)`

### unifacDtWorkLen

`unifacDtWorkLen`

**In plain words:** Tells you how long the work slice must be for the UNIFAC temperature derivative functions.

**Inputs:**

- `g`: the number of subgroups.

**Result:** Returns the required scratch length as a `long`.

**It fails when:** It does not fail.

**Method:** It computes `7 * g`.

`long unifacDtWorkLen(long g)`

### unifacDnWorkLen

`unifacDnWorkLen`

**In plain words:** Tells you how long the work slice must be for the UNIFAC composition derivative functions.

**Inputs:**

- `g`: the number of subgroups.

**Result:** Returns the required scratch length as a `long`.

**It fails when:** It does not fail.

**Method:** It computes `6 * g`.

`long unifacDnWorkLen(long g)`

### unifacLnGammaDt

`unifacLnGammaDt`

```java
double[] result = Activity.unifacLnGammaDt(model, 330.0, amounts);
```

Calculates the temperature derivatives of the activity logarithms with the UNIFAC model. Inputs are an `Unifac` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in 1/K: n entries.
The float overload uses `UnifacF32`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `unifacDtWorkLen(g)`.

### unifacExcessEnthalpy

`unifacExcessEnthalpy`

```java
double result = Activity.unifacExcessEnthalpy(model, 330.0, amounts);
```

Calculates the molar excess enthalpy with the UNIFAC model. Inputs are an `Unifac` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in J/mol: one value.
The float overload uses `UnifacF32`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `unifacDtWorkLen(g)`.

### unifacLnGammaDn

`unifacLnGammaDn`

```java
double[] result = Activity.unifacLnGammaDn(model, 330.0, amounts);
```

Calculates the composition derivative matrix of the activity logarithms with the UNIFAC model. Inputs are an `Unifac` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in no unit: n by n entries, row by row.
The float overload uses `UnifacF32`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `unifacDnWorkLen(g)`.

### unifacDortmundLnGammaDt

`unifacDortmundLnGammaDt`

```java
double[] result = Activity.unifacDortmundLnGammaDt(model, 330.0, amounts);
```

Calculates the temperature derivatives of the activity logarithms with the Dortmund UNIFAC model. Inputs are an `Unifac` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in 1/K: n entries.
The float overload uses `UnifacF32`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `unifacDtWorkLen(g)`.

### unifacDortmundExcessEnthalpy

`unifacDortmundExcessEnthalpy`

```java
double result = Activity.unifacDortmundExcessEnthalpy(model, 330.0, amounts);
```

Calculates the molar excess enthalpy with the Dortmund UNIFAC model. Inputs are an `Unifac` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in J/mol: one value.
The float overload uses `UnifacF32`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `unifacDtWorkLen(g)`.

### unifacDortmundLnGammaDn

`unifacDortmundLnGammaDn`

```java
double[] result = Activity.unifacDortmundLnGammaDn(model, 330.0, amounts);
```

Calculates the composition derivative matrix of the activity logarithms with the Dortmund UNIFAC model. Inputs are an `Unifac` model, positive temperature in K,
and nonnegative mole amounts with a positive finite sum. The result is in no unit: n by n entries, row by row.
The float overload uses `UnifacF32`, a float temperature and float arrays.
Invalid model values, temperature or amounts raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call; its length is `unifacDnWorkLen(g)`.

### margulesLnGammaDx

`margulesLnGammaDx`

Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns two derivatives d(ln gamma_i)/dx1, with no unit.

`double[] margulesLnGammaDx(double a12, double a21, double x1)`

`float[] margulesLnGammaDx(float a12, float a21, float x1)`

### margulesStability

`margulesStability`

Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns the dimensionless binary stability value. Positive means locally stable.

`double margulesStability(double a12, double a21, double x1)`

`float margulesStability(float a12, float a21, float x1)`

### vanLaarLnGammaDx

`vanLaarLnGammaDx`

Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns two derivatives d(ln gamma_i)/dx1, with no unit.

`double[] vanLaarLnGammaDx(double a12, double a21, double x1)`

`float[] vanLaarLnGammaDx(float a12, float a21, float x1)`

### vanLaarStability

`vanLaarStability`

Inputs `a12`, `a21` and `x1` have no unit. The mole fraction `x1` lies in [0, 1].
Returns the dimensionless binary stability value. Positive means locally stable.

`double vanLaarStability(double a12, double a21, double x1)`

`float vanLaarStability(float a12, float a21, float x1)`

### nrtlLnGammaDn

`nrtlLnGammaDn`

Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`double[] nrtlLnGammaDn(Nrtl model, double t, double[] x)`

`float[] nrtlLnGammaDn(NrtlF32 model, float t, float[] x)`

### regularLnGammaDn

`regularLnGammaDn`

Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`double[] regularLnGammaDn(Regular model, double t, double[] x)`

`float[] regularLnGammaDn(RegularF32 model, float t, float[] x)`

### regularFloryHugginsLnGammaDn

`regularFloryHugginsLnGammaDn`

Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`double[] regularFloryHugginsLnGammaDn(Regular model, double t, double[] x)`

`float[] regularFloryHugginsLnGammaDn(RegularF32 model, float t, float[] x)`

### uniquacLnGammaDn

`uniquacLnGammaDn`

Returns the row-major composition derivative matrix of the activity logarithms.
Inputs are the model, temperature in K and mole amounts. Each entry is n_total times
the derivative of ln gamma_i with respect to amount j. The result has no unit.

`double[] uniquacLnGammaDn(Uniquac model, double t, double[] x)`

`float[] uniquacLnGammaDn(UniquacF32 model, float t, float[] x)`

### bubblePressure

`bubblePressure`

**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `x`: the amount of each component in the liquid. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.

**Result:** Returns a `Pressure` record: pressure and opposite-phase fractions.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`ActivityException` with `INVALID_INPUT`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`NO_VALUE`); this happens with `f32` when the pressure is too big.

**Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

`Pressure bubblePressure(double[] psat, double[] x, ActivityCallback lnGamma)`

`PressureF32 bubblePressure(float[] psat, float[] x, ActivityCallbackF32 lnGamma)`

### dewPressure

`dewPressure`

**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `y`: the amount of each component in the vapour. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.

**Result:** Returns a `Pressure` record: pressure and opposite-phase fractions.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`ActivityException` with `INVALID_INPUT`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`NO_VALUE`). Or the search does not settle within `DEW_STEPS` (200) steps (`NOT_CONVERGED`).

**Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.



`Pressure dewPressure(double[] psat, double[] y, ActivityCallback lnGamma)`

`PressureF32 dewPressure(float[] psat, float[] y, ActivityCallbackF32 lnGamma)`

### dhllLnGamma

`dhllLnGamma`

The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`double dhllLnGamma(double a, double zPlus, double zMinus, double ionicStrength)`

`float dhllLnGamma(float a, float zPlus, float zMinus, float ionicStrength)`

### edhLnGamma

`edhLnGamma`

The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
`ba` is the size factor in (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`double edhLnGamma(double a, double ba, double zPlus, double zMinus, double ionicStrength)`

`float edhLnGamma(float a, float ba, float zPlus, float zMinus, float ionicStrength)`

### daviesLnGamma

`daviesLnGamma`

The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`double daviesLnGamma(double a, double zPlus, double zMinus, double ionicStrength)`

`float daviesLnGamma(float a, float zPlus, float zMinus, float ionicStrength)`

### pitzerLnGamma

`pitzerLnGamma`

The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
`aPhi` and `alpha` are in (kg/mol)½, `beta0` and `beta1` in kg/mol,
and `cPhi` in (kg/mol)².
`zM`, `zX` are positive charge magnitudes and `nuM`, `nuX` are whole stoichiometric counts.
The Pitzer b convention is fixed at 1.2 (kg/mol)½.
Returns the natural logarithm of the activity coefficient.

`double pitzerLnGamma(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality)`

`float pitzerLnGamma(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality)`

### pitzerOsmoticCoefficient

`pitzerOsmoticCoefficient`

The result has no unit. Molality and ionic strength are in mol/kg of solvent.
Charge inputs are positive integer magnitudes, with no unit.
The Debye-Hueckel coefficient `a` has units (kg/mol)½.
`aPhi` and `alpha` are in (kg/mol)½, `beta0` and `beta1` in kg/mol,
and `cPhi` in (kg/mol)².
`zM`, `zX` are positive charge magnitudes and `nuM`, `nuX` are whole stoichiometric counts.
The Pitzer b convention is fixed at 1.2 (kg/mol)½.
Returns an osmotic coefficient.

`double pitzerOsmoticCoefficient(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality)`

`float pitzerOsmoticCoefficient(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality)`

### version

`version` returns the C library version as a `String`. It has no inputs.

### errorKind

`errorKind`

`errorKind(int code)` returns the error enum for a C status code.

### errorKindName

`errorKindName`

`errorKindName(ErrorKind kind)` returns the native spelling as a `String`.


## Temperature and amount derivatives

### wilsonLnGammaDt

`wilsonLnGammaDt`

```java
double[] result = Activity.wilsonLnGammaDt(model, 320.0, amounts);
```

Inputs are a `Interaction` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is 1/K, n entries.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

Ideal example:

```java
var table = new Activity.Interaction(1, new double[0], new double[0], new double[0], new double[0]);
System.out.println(Activity.wilsonLnGammaDt(table, 320.0, new double[] {1})[0] + 0.0);
```

```text
0.0
```

### wilsonExcessEnthalpy

`wilsonExcessEnthalpy`

```java
double result = Activity.wilsonExcessEnthalpy(model, 320.0, amounts);
```

Inputs are a `Interaction` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is J/mol.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

Ideal example:

```java
var table = new Activity.Interaction(1, new double[0], new double[0], new double[0], new double[0]);
System.out.println(Activity.wilsonExcessEnthalpy(table, 320.0, new double[] {1}) + 0.0);
```

```text
0.0
```

### wilsonLnGammaDn

`wilsonLnGammaDn`

```java
double[] result = Activity.wilsonLnGammaDn(model, 320.0, amounts);
```

Inputs are a `Interaction` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is dimensionless, n by n row-major.
Matrix entry (i,j) is sum(amounts) times d ln(gamma_i)/dN_j.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

Ideal example:

```java
var table = new Activity.Interaction(1, new double[0], new double[0], new double[0], new double[0]);
System.out.println(Activity.wilsonLnGammaDn(table, 320.0, new double[] {1})[0] + 0.0);
```

```text
0.0
```

### nrtlLnGammaDt

`nrtlLnGammaDt`

```java
double[] result = Activity.nrtlLnGammaDt(model, 320.0, amounts, alphaDt);
```

Inputs are a `Nrtl` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is 1/K, n entries.
Supply alpha in the model at the given temperature and `alphaDt`, an n by n row-major array in 1/K.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

Ideal example:

```java
var table = new Activity.Interaction(1, new double[0], new double[0], new double[0], new double[0]);
var ideal = new Activity.Nrtl(table, new double[] {0});
System.out.println(Activity.nrtlLnGammaDt(ideal, 320.0, new double[] {1}, new double[] {0})[0] + 0.0);
```

```text
0.0
```

### nrtlExcessEnthalpy

`nrtlExcessEnthalpy`

```java
double result = Activity.nrtlExcessEnthalpy(model, 320.0, amounts, alphaDt);
```

Inputs are a `Nrtl` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is J/mol.
Supply alpha in the model at the given temperature and `alphaDt`, an n by n row-major array in 1/K.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

Ideal example:

```java
var table = new Activity.Interaction(1, new double[0], new double[0], new double[0], new double[0]);
var ideal = new Activity.Nrtl(table, new double[] {0});
System.out.println(Activity.nrtlExcessEnthalpy(ideal, 320.0, new double[] {1}, new double[] {0}) + 0.0);
```

```text
0.0
```

### uniquacLnGammaDt

`uniquacLnGammaDt`

```java
double[] result = Activity.uniquacLnGammaDt(model, 320.0, amounts);
```

Inputs are a `Uniquac` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is 1/K, n entries.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

Ideal example:

```java
var table = new Activity.Interaction(1, new double[0], new double[0], new double[0], new double[0]);
var ideal = new Activity.Uniquac(table, new double[] {1}, new double[] {1});
System.out.println(Activity.uniquacLnGammaDt(ideal, 320.0, new double[] {1})[0] + 0.0);
```

```text
0.0
```

### uniquacExcessEnthalpy

`uniquacExcessEnthalpy`

```java
double result = Activity.uniquacExcessEnthalpy(model, 320.0, amounts);
```

Inputs are a `Uniquac` model, positive temperature in K, and nonnegative mole amounts
with a positive finite sum. The result is J/mol.
The float overload uses the corresponding F32 model, float temperature and float arrays.
Invalid model values, temperature, amounts or array lengths raise `ActivityException`.
Nonfinite calculations report no value. Scratch storage belongs to each call.

This ideal example prints `0.0`; the addition makes either signed zero print alike.

```java
var model = new Activity.Interaction(1, new double[0], new double[0], new double[0], new double[0]);
System.out.println(Activity.wilsonLnGammaDt(model, 320.0, new double[] {1})[0] + 0.0);
```

```text
0.0
```

Ideal example:

```java
var table = new Activity.Interaction(1, new double[0], new double[0], new double[0], new double[0]);
var ideal = new Activity.Uniquac(table, new double[] {1}, new double[] {1});
System.out.println(Activity.uniquacExcessEnthalpy(ideal, 320.0, new double[] {1}) + 0.0);
```

```text
0.0
```

## Release notes

The Java API uses the final Foreign Function and Memory API of Java 22.
It includes both precisions, model derivatives, electrolyte models, phase-pressure
callbacks and detailed exceptions. It requires a matching 64-bit C library.

---
## Numbers with an uncertainty

Plain calls do not change: same signature, same result bits, no new argument and no new dependency.

To add an uncertainty, pass one `Measured(value, stdDev)` for each input, in the order of the plain method.
Use `Measured.exact(x)` for an exact input, and for every integer count (a charge or an ion count).

```java
// plain call
double g = Activity.margulesGibbsExcess(1.3, 0.7, 0.35);

// uncertain call: the same name, one Measured for each input
MeasuredResult r = Activity.margulesGibbsExcess(
    new Measured(1.3, 0.01), new Measured(0.7, 0.01), new Measured(0.35, 0.01));
r.value();     // the same bits as g
r.stdDev();    // output standard deviation
r.gradient();  // partial derivatives, in the order of the inputs
```

A method with two outputs returns a `MeasuredResult[]`. When an input is within 2 standard deviations of its
limit, the result is complete and `warnings()` names the input; the library also writes one `System.Logger`
WARNING. An output that has a jump is unavailable: `isAvailable()` is false and reading it throws an
`ActivityException` with the reason. A negative, infinite or NaN `stdDev` throws an `ActivityException` of kind
`BAD_STD_DEV`. The methods with the ending `Propagate` take arrays and an optional correlation matrix.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md).

