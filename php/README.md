# PHP activity models

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

This package calculates activity coefficients for liquid mixtures, excess Gibbs energies,
composition derivatives and bubble and dew pressures. It also has electrolyte models.
You give the chemical parameters. The package has no table of parameters.
It is a thin layer over the C library of this project. It uses the FFI extension of PHP.

## Install

You need PHP 8.2 or later with the `ffi` extension, and a 64-bit system. The C library must
match the operating system and the processor of PHP. The package has no other dependency.

1. Copy the `php/` folder of the source tree into your project.
2. Build the C library with cargo, in the source tree:

```sh
cargo build --release --offline --locked -p ricemath-activity-capi
```

3. Tell the package where the library is. The loader tries, in this order: the file named in the
   variable `RICEMATH_ACTIVITY_LIB`, the folder `php/lib/` (copy the library there), then the
   system search path. If all fail, the exception lists each place that it tried.
   The file name is `libricemath_activity_capi.so` on Linux, `libricemath_activity_capi.dylib`
   on macOS and `ricemath_activity_capi.dll` on Windows.
4. To use Composer, add the copied folder as a path repository in the `composer.json` of your
   project, with `{"type": "path", "url": "php"}`, and require the package `ricemath/activity`.
   Without Composer, use `require 'php/src/autoload.php';`.

### The ffi.enable setting

PHP blocks FFI in a web server unless you allow it. In the command line, the default value
`ffi.enable=preload` works. In a web server, use one of these two ways:

- Set `ffi.enable=1` in `php.ini`. All scripts can then use FFI.
- Keep `ffi.enable=preload`, and load the package in a preload script (`opcache.preload`) with
  `FFI::load` or with the autoloader. Only the preloaded code can then use FFI.

The package calls `new`, `cast` and `type` on the FFI object. It runs on PHP 8.2 to 8.5 with
`error_reporting(E_ALL)` and gives no message.

## Example

Save this complete program as `example.php` in the folder that has the `php/` folder:

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\Activity\Activity;
use RiceMath\Activity\ActivityException;

echo implode(' ', Activity::margulesLnGamma(1.0, 1.0, 0.5)), "\n";
echo Activity::margulesGibbsExcess(1.0, 1.0, 0.5), "\n";
try {
    Activity::margulesGibbsExcess(1.0, 1.0, -0.1);
} catch (ActivityException $error) {
    echo $error->kind->name, ' field=', $error->field, "\n";
}
```

Run it on Linux:

```sh
RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" php -d ffi.enable=1 example.php
```

Output:

```text
0.25 0.25
0.25
InvalidInput field=x1
```

## Errors

A call that the library rejects throws `ActivityException`. This is the only exception class.
Read these fields:

- `kind`: an `ErrorKind` value: `InvalidInput`, `NoValue`, `NotConverged`, `NullPointer`,
  `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation` or `Unavailable`. `LoadFailed` means
  that the C library did not load.
- `field` and `reason`: the input that is wrong, and why. They can be empty strings.
- `position`: the zero-based place of the wrong argument in the C parameter list, or -1.
- `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`: the numbers of the
  error detail. The bits of `set` show which numbers are present: 1 `expected`, 2 `found`,
  4 `index`, 8 `expectedValue`, 16 `foundValue`.

A PHP function that you give to `bubblePressure` or `dewPressure` can throw. The package stops
the solver, then throws the same exception again after the C call ends.

## Parameters and results

All methods are static methods of `Activity`. A PHP `float` is a C `double`. The methods with
the ending `F32` use the C `float` type; they take and give the same PHP types.
A list of numbers is a PHP array. The package finds each length from the arrays.

- `new Interaction($n, $a, $b, $e, $f)`: a table of n by n numbers, row-major. Each entry is
  `a + b/t + e ln(t) + f t`. `a` and `e` have no unit, `b` is in K and `f` is in 1/K.
  An empty array means no coefficient.
- `new Nrtl($tau, $alpha)`: adds a table `alpha` of n by n numbers (no unit).
- `new Uniquac($tau, $r, $q)`: adds volumes and surfaces (no unit), n numbers each.
- `new Regular($v, $delta)`: molar volumes in m^3/mol and solubility parameters in Pa^(1/2).
- `new Groups($n, $m, $r, $q, $main, $nu)` and `new Unifac($groups, $psi)`: the UNIFAC models.
- `Pressure`: a pressure in the unit of the input and the mole fractions of the other phase.

Temperatures are in K. Amounts are finite and not negative, and their sum is above 0.
Logarithms and `gE/(R t)` have no unit. The package makes the scratch space and the outputs.

## Numbers with an uncertainty

Methods with the ending `U` take a `Measured` for each input, in the order of the plain method.
`Measured::exact($x)` is a number with no uncertainty. Use it for each count, such as a charge.

```php
$g = Activity::margulesGibbsExcess(1.3, 0.7, 0.35);            // plain call
$r = Activity::margulesGibbsExcessU(                            // uncertain call
    new Measured(1.3, 0.01), new Measured(0.7, 0.01), new Measured(0.35, 0.01));
$r->value;     // the same bits as $g
$r->stdDev;    // the standard deviation of the result
$r->note;      // 0, or a code that you can read with Activity::noteText($r->note)
```

A method with two results (for example `margulesLnGammaU`) gives a list of two `MeasuredResult`.
The note is 0 when there is nothing to report. When an input is within 2 standard deviations
of its limit, the note kind is 1 (`isNearLimit()`): the result is valid. When an output has a
jump, the note kind is 2 (`isAvailable()` is false): the value and the standard deviation are
NaN. A negative, infinite or NaN standard deviation throws an `ActivityException` of kind
`BadStdDev`. The methods with the ending `Propagate` take arrays of values and of standard
deviations, and an optional correlation matrix. They give a `PropagateResult` with the
gradient of each output for each input. See the
[guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Functions

Each line of the table is one function. The `F32`, `U` and `Propagate` forms share the line of
the plain function. Units: temperature in K, no unit when none is shown. A call with a name
that has `bulk` or `batch` would have its own line; the C library has no such call now.


<!-- php-functions:begin -->

| Call | Inputs | Result | Other forms |
| --- | --- | --- | --- |
| `Activity::errorKind(int $code)` | `code` (no unit) | whole number | none |
| `Activity::errorKindName(int $kind)` | `kind` (no unit) | text | none |
| `Activity::version()` | none | text | none |
| `Activity::margulesLnGamma(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | list of numbers (no unit) | `margulesLnGammaF32`, `margulesLnGammaU`, `margulesLnGammaPropagate`, `margulesLnGammaF32U`, `margulesLnGammaF32Propagate` |
| `Activity::margulesGibbsExcess(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (no unit) | `margulesGibbsExcessF32`, `margulesGibbsExcessU`, `margulesGibbsExcessPropagate`, `margulesGibbsExcessF32U`, `margulesGibbsExcessF32Propagate` |
| `Activity::vanLaarLnGamma(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | list of numbers (no unit) | `vanLaarLnGammaF32`, `vanLaarLnGammaU`, `vanLaarLnGammaPropagate`, `vanLaarLnGammaF32U`, `vanLaarLnGammaF32Propagate` |
| `Activity::vanLaarGibbsExcess(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (no unit) | `vanLaarGibbsExcessF32`, `vanLaarGibbsExcessU`, `vanLaarGibbsExcessPropagate`, `vanLaarGibbsExcessF32U`, `vanLaarGibbsExcessF32Propagate` |
| `Activity::wilsonLnGamma(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `wilsonLnGammaF32` |
| `Activity::wilsonGibbsExcess(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `wilsonGibbsExcessF32` |
| `Activity::nrtlLnGamma(Nrtl $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `nrtlLnGammaF32` |
| `Activity::nrtlGibbsExcess(Nrtl $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `nrtlGibbsExcessF32` |
| `Activity::uniquacLnGamma(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `uniquacLnGammaF32` |
| `Activity::uniquacGibbsExcess(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `uniquacGibbsExcessF32` |
| `Activity::regularLnGamma(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `regularLnGammaF32` |
| `Activity::regularGibbsExcess(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `regularGibbsExcessF32` |
| `Activity::regularFloryHugginsLnGamma(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `regularFloryHugginsLnGammaF32` |
| `Activity::regularFloryHugginsGibbsExcess(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `regularFloryHugginsGibbsExcessF32` |
| `Activity::unifacLnGamma(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `unifacLnGammaF32` |
| `Activity::unifacGibbsExcess(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `unifacGibbsExcessF32` |
| `Activity::unifacDortmundLnGamma(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `unifacDortmundLnGammaF32` |
| `Activity::unifacDortmundGibbsExcess(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `unifacDortmundGibbsExcessF32` |
| `Activity::unifacWorkLen(int $n, int $g)` | `n` (no unit), `g` (no unit) | whole number | none |
| `Activity::margulesLnGammaDx(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | list of numbers (dimensionless) | `margulesLnGammaDxF32`, `margulesLnGammaDxU`, `margulesLnGammaDxPropagate`, `margulesLnGammaDxF32U`, `margulesLnGammaDxF32Propagate` |
| `Activity::margulesStability(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (dimensionless) | `margulesStabilityF32`, `margulesStabilityU`, `margulesStabilityPropagate`, `margulesStabilityF32U`, `margulesStabilityF32Propagate` |
| `Activity::vanLaarLnGammaDx(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | list of numbers (dimensionless) | `vanLaarLnGammaDxF32`, `vanLaarLnGammaDxU`, `vanLaarLnGammaDxPropagate`, `vanLaarLnGammaDxF32U`, `vanLaarLnGammaDxF32Propagate` |
| `Activity::vanLaarStability(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (dimensionless) | `vanLaarStabilityF32`, `vanLaarStabilityU`, `vanLaarStabilityPropagate`, `vanLaarStabilityF32U`, `vanLaarStabilityF32Propagate` |
| `Activity::nrtlLnGammaDn(Nrtl $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `nrtlLnGammaDnF32` |
| `Activity::regularLnGammaDn(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `regularLnGammaDnF32` |
| `Activity::regularFloryHugginsLnGammaDn(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `regularFloryHugginsLnGammaDnF32` |
| `Activity::uniquacLnGammaDn(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (no unit) | `uniquacLnGammaDnF32` |
| `Activity::bubblePressure(array $psat, array $x, callable $lnGamma)` | `psat` (pressure unit of the caller), `x` (mole amounts, no unit), `lnGamma` (PHP function: list of x, list of ln gamma) | `Pressure`: the pressure in the unit of `psat`, and the fractions of the other phase | `bubblePressureF32` |
| `Activity::dewPressure(array $psat, array $y, callable $lnGamma)` | `psat` (pressure unit of the caller), `y` (mole amounts, no unit), `lnGamma` (PHP function: list of x, list of ln gamma) | `Pressure`: the pressure in the unit of `psat`, and the fractions of the other phase | `dewPressureF32` |
| `Activity::dhllLnGamma(float $a, float $zPlus, float $zMinus, float $ionicStrength)` | `a` (no unit), `zPlus` (no unit), `zMinus` (no unit), `ionicStrength` (mol/kg) | number (no unit) | `dhllLnGammaF32`, `dhllLnGammaU`, `dhllLnGammaPropagate`, `dhllLnGammaF32U`, `dhllLnGammaF32Propagate` |
| `Activity::edhLnGamma(float $a, float $ba, float $zPlus, float $zMinus, float $ionicStrength)` | `a` (no unit), `ba` (no unit), `zPlus` (no unit), `zMinus` (no unit), `ionicStrength` (mol/kg) | number (no unit) | `edhLnGammaF32`, `edhLnGammaU`, `edhLnGammaPropagate`, `edhLnGammaF32U`, `edhLnGammaF32Propagate` |
| `Activity::daviesLnGamma(float $a, float $zPlus, float $zMinus, float $ionicStrength)` | `a` (no unit), `zPlus` (no unit), `zMinus` (no unit), `ionicStrength` (mol/kg) | number (no unit) | `daviesLnGammaF32`, `daviesLnGammaU`, `daviesLnGammaPropagate`, `daviesLnGammaF32U`, `daviesLnGammaF32Propagate` |
| `Activity::pitzerLnGamma(float $aPhi, float $beta0, float $beta1, float $cPhi, float $alpha, float $zM, float $zX, float $nuM, float $nuX, float $molality)` | `aPhi` (no unit), `beta0` (no unit), `beta1` (no unit), `cPhi` (no unit), `alpha` (no unit), `zM` (no unit), `zX` (no unit), `nuM` (no unit), `nuX` (no unit), `molality` (mol/kg) | number (no unit) | `pitzerLnGammaF32`, `pitzerLnGammaU`, `pitzerLnGammaPropagate`, `pitzerLnGammaF32U`, `pitzerLnGammaF32Propagate` |
| `Activity::pitzerOsmoticCoefficient(float $aPhi, float $beta0, float $beta1, float $cPhi, float $alpha, float $zM, float $zX, float $nuM, float $nuX, float $molality)` | `aPhi` (no unit), `beta0` (no unit), `beta1` (no unit), `cPhi` (no unit), `alpha` (no unit), `zM` (no unit), `zX` (no unit), `nuM` (no unit), `nuX` (no unit), `molality` (mol/kg) | number (no unit) | `pitzerOsmoticCoefficientF32`, `pitzerOsmoticCoefficientU`, `pitzerOsmoticCoefficientPropagate`, `pitzerOsmoticCoefficientF32U`, `pitzerOsmoticCoefficientF32Propagate` |
| `Activity::wilsonLnGammaDt(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (1/K) | `wilsonLnGammaDtF32` |
| `Activity::wilsonExcessEnthalpy(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (J/mol) | `wilsonExcessEnthalpyF32` |
| `Activity::wilsonLnGammaDn(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (dimensionless) | `wilsonLnGammaDnF32` |
| `Activity::nrtlLnGammaDt(Nrtl $model, float $t, array $x, array $alphaDt)` | `t` (K), `x` (mole amounts, no unit), `alphaDt` (1/K) | list of numbers (1/K) | `nrtlLnGammaDtF32` |
| `Activity::nrtlExcessEnthalpy(Nrtl $model, float $t, array $x, array $alphaDt)` | `t` (K), `x` (mole amounts, no unit), `alphaDt` (1/K) | number (J/mol) | `nrtlExcessEnthalpyF32` |
| `Activity::uniquacLnGammaDt(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (1/K) | `uniquacLnGammaDtF32` |
| `Activity::uniquacExcessEnthalpy(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (J/mol) | `uniquacExcessEnthalpyF32` |
| `Activity::unifacLnGammaDt(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (1/K) | `unifacLnGammaDtF32` |
| `Activity::unifacExcessEnthalpy(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (J/mol) | `unifacExcessEnthalpyF32` |
| `Activity::unifacLnGammaDn(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (dimensionless) | `unifacLnGammaDnF32` |
| `Activity::unifacDortmundLnGammaDt(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (1/K) | `unifacDortmundLnGammaDtF32` |
| `Activity::unifacDortmundExcessEnthalpy(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (J/mol) | `unifacDortmundExcessEnthalpyF32` |
| `Activity::unifacDortmundLnGammaDn(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | list of numbers (dimensionless) | `unifacDortmundLnGammaDnF32` |
| `Activity::unifacDtWorkLen(int $g)` | `g` (no unit) | whole number | none |
| `Activity::unifacDnWorkLen(int $g)` | `g` (no unit) | whole number | none |
| `Activity::noteText(int $note)` | `note` (no unit) | text | none |

### margulesLnGamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

**Call:** `Activity::margulesLnGamma(float $a12, float $a21, float $x1)`

### margulesGibbsExcess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

**Call:** `Activity::margulesGibbsExcess(float $a12, float $a21, float $x1)`

### vanLaarLnGamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

**Call:** `Activity::vanLaarLnGamma(float $a12, float $a21, float $x1)`

### vanLaarGibbsExcess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

**Call:** `Activity::vanLaarGibbsExcess(float $a12, float $a21, float $x1)`

### wilsonLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

**Call:** `Activity::wilsonLnGamma(Interaction $lambda, float $t, array $x)`

### wilsonGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

**Call:** `Activity::wilsonGibbsExcess(Interaction $lambda, float $t, array $x)`

### nrtlLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

**Call:** `Activity::nrtlLnGamma(Nrtl $model, float $t, array $x)`

### nrtlGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

**Call:** `Activity::nrtlGibbsExcess(Nrtl $model, float $t, array $x)`

### uniquacLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

**Call:** `Activity::uniquacLnGamma(Uniquac $model, float $t, array $x)`

### uniquacGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

**Call:** `Activity::uniquacGibbsExcess(Uniquac $model, float $t, array $x)`

### regularLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

**Call:** `Activity::regularLnGamma(Regular $model, float $t, array $x)`

### regularGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

**Call:** `Activity::regularGibbsExcess(Regular $model, float $t, array $x)`

### regularFloryHugginsLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

**Call:** `Activity::regularFloryHugginsLnGamma(Regular $model, float $t, array $x)`

### regularFloryHugginsGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

**Call:** `Activity::regularFloryHugginsGibbsExcess(Regular $model, float $t, array $x)`

### unifacLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

**Call:** `Activity::unifacLnGamma(Unifac $model, float $t, array $x)`

### unifacGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

**Call:** `Activity::unifacGibbsExcess(Unifac $model, float $t, array $x)`

### unifacDortmundLnGamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

**Call:** `Activity::unifacDortmundLnGamma(Unifac $model, float $t, array $x)`

### unifacDortmundGibbsExcess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

**Call:** `Activity::unifacDortmundGibbsExcess(Unifac $model, float $t, array $x)`

### unifacWorkLen

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

**Call:** `Activity::unifacWorkLen(int $n, int $g)`

### bubblePressure

**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

**Call:** `Activity::bubblePressure(array $psat, array $x, callable $lnGamma)`

### dewPressure

**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

**Call:** `Activity::dewPressure(array $psat, array $y, callable $lnGamma)`

### wilsonLnGammaDt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Call:** `Activity::wilsonLnGammaDt(Interaction $lambda, float $t, array $x)`

### wilsonExcessEnthalpy

**In plain words:** Compute molar excess enthalpy.

**Call:** `Activity::wilsonExcessEnthalpy(Interaction $lambda, float $t, array $x)`

### wilsonLnGammaDn

**In plain words:** Compute the composition derivative matrix.

**Call:** `Activity::wilsonLnGammaDn(Interaction $lambda, float $t, array $x)`

### nrtlLnGammaDt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Call:** `Activity::nrtlLnGammaDt(Nrtl $model, float $t, array $x, array $alphaDt)`

### nrtlExcessEnthalpy

**In plain words:** Compute molar excess enthalpy.

**Call:** `Activity::nrtlExcessEnthalpy(Nrtl $model, float $t, array $x, array $alphaDt)`

### uniquacLnGammaDt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Call:** `Activity::uniquacLnGammaDt(Uniquac $model, float $t, array $x)`

### uniquacExcessEnthalpy

**In plain words:** Compute molar excess enthalpy.

**Call:** `Activity::uniquacExcessEnthalpy(Uniquac $model, float $t, array $x)`

<!-- php-functions:end -->

## Release notes

The first PHP package. It covers each function of the C library, in the `double` form, in the
`float` form (`F32`) and with an uncertainty (`U` and `Propagate`).
There is no release on a package index yet. Install it from the source tree.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
