# PHP activity models

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

## Functions

<!-- php-functions:begin -->

| Call | Inputs | Result | Other forms |
| --- | --- | --- | --- |
| `Activity::errorKind(int $code)` | `code` (no unit) | result (no unit) | none |
| `Activity::errorKindName(int $kind)` | `kind` (no unit) | text | none |
| `Activity::version()` | none | text | none |
| `Activity::margulesLnGamma(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (no unit) | `margulesLnGammaF32`, `margulesLnGammaU`, `margulesLnGammaPropagate`, `margulesLnGammaF32U`, `margulesLnGammaF32Propagate` |
| `Activity::margulesGibbsExcess(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (R t) | `margulesGibbsExcessF32`, `margulesGibbsExcessU`, `margulesGibbsExcessPropagate`, `margulesGibbsExcessF32U`, `margulesGibbsExcessF32Propagate` |
| `Activity::vanLaarLnGamma(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (no unit) | `vanLaarLnGammaF32`, `vanLaarLnGammaU`, `vanLaarLnGammaPropagate`, `vanLaarLnGammaF32U`, `vanLaarLnGammaF32Propagate` |
| `Activity::vanLaarGibbsExcess(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (R t) | `vanLaarGibbsExcessF32`, `vanLaarGibbsExcessU`, `vanLaarGibbsExcessPropagate`, `vanLaarGibbsExcessF32U`, `vanLaarGibbsExcessF32Propagate` |
| `Activity::wilsonLnGamma(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `wilsonLnGammaF32` |
| `Activity::wilsonGibbsExcess(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (R t) | `wilsonGibbsExcessF32` |
| `Activity::nrtlLnGamma(Nrtl $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `nrtlLnGammaF32` |
| `Activity::nrtlGibbsExcess(Nrtl $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (R t) | `nrtlGibbsExcessF32` |
| `Activity::uniquacLnGamma(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `uniquacLnGammaF32` |
| `Activity::uniquacGibbsExcess(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (R t) | `uniquacGibbsExcessF32` |
| `Activity::regularLnGamma(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `regularLnGammaF32` |
| `Activity::regularGibbsExcess(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (R t) | `regularGibbsExcessF32` |
| `Activity::regularFloryHugginsLnGamma(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `regularFloryHugginsLnGammaF32` |
| `Activity::regularFloryHugginsGibbsExcess(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (R t) | `regularFloryHugginsGibbsExcessF32` |
| `Activity::unifacLnGamma(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `unifacLnGammaF32` |
| `Activity::unifacGibbsExcess(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (R t) | `unifacGibbsExcessF32` |
| `Activity::unifacDortmundLnGamma(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `unifacDortmundLnGammaF32` |
| `Activity::unifacDortmundGibbsExcess(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (R t) | `unifacDortmundGibbsExcessF32` |
| `Activity::unifacWorkLen(int $n, int $g)` | `n` (no unit), `g` (no unit) | number (no unit) | none |
| `Activity::margulesLnGammaDx(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (dimensionless) | `margulesLnGammaDxF32`, `margulesLnGammaDxU`, `margulesLnGammaDxPropagate`, `margulesLnGammaDxF32U`, `margulesLnGammaDxF32Propagate` |
| `Activity::margulesStability(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (dimensionless) | `margulesStabilityF32`, `margulesStabilityU`, `margulesStabilityPropagate`, `margulesStabilityF32U`, `margulesStabilityF32Propagate` |
| `Activity::vanLaarLnGammaDx(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (dimensionless) | `vanLaarLnGammaDxF32`, `vanLaarLnGammaDxU`, `vanLaarLnGammaDxPropagate`, `vanLaarLnGammaDxF32U`, `vanLaarLnGammaDxF32Propagate` |
| `Activity::vanLaarStability(float $a12, float $a21, float $x1)` | `a12` (no unit), `a21` (no unit), `x1` (mole fraction, no unit) | number (dimensionless) | `vanLaarStabilityF32`, `vanLaarStabilityU`, `vanLaarStabilityPropagate`, `vanLaarStabilityF32U`, `vanLaarStabilityF32Propagate` |
| `Activity::nrtlLnGammaDn(Nrtl $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `nrtlLnGammaDnF32` |
| `Activity::regularLnGammaDn(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `regularLnGammaDnF32` |
| `Activity::regularFloryHugginsLnGammaDn(Regular $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `regularFloryHugginsLnGammaDnF32` |
| `Activity::uniquacLnGammaDn(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (no unit) | `uniquacLnGammaDnF32` |
| `Activity::bubblePressure(array $psat, array $x, callable $lnGamma)` | `psat` (pressure unit of the caller), `x` (mole amounts, no unit), `lnGamma` (no unit) | pressure in the unit of psat, with the fractions of the other phase | `bubblePressureF32` |
| `Activity::dewPressure(array $psat, array $y, callable $lnGamma)` | `psat` (pressure unit of the caller), `y` (mole amounts, no unit), `lnGamma` (no unit) | pressure in the unit of psat, with the fractions of the other phase | `dewPressureF32` |
| `Activity::dhllLnGamma(float $a, float $zPlus, float $zMinus, float $ionicStrength)` | `a` (no unit), `zPlus` (no unit), `zMinus` (no unit), `ionicStrength` (mol/kg) | number (no unit) | `dhllLnGammaF32`, `dhllLnGammaU`, `dhllLnGammaPropagate`, `dhllLnGammaF32U`, `dhllLnGammaF32Propagate` |
| `Activity::edhLnGamma(float $a, float $ba, float $zPlus, float $zMinus, float $ionicStrength)` | `a` (no unit), `ba` (no unit), `zPlus` (no unit), `zMinus` (no unit), `ionicStrength` (mol/kg) | number (no unit) | `edhLnGammaF32`, `edhLnGammaU`, `edhLnGammaPropagate`, `edhLnGammaF32U`, `edhLnGammaF32Propagate` |
| `Activity::daviesLnGamma(float $a, float $zPlus, float $zMinus, float $ionicStrength)` | `a` (no unit), `zPlus` (no unit), `zMinus` (no unit), `ionicStrength` (mol/kg) | number (no unit) | `daviesLnGammaF32`, `daviesLnGammaU`, `daviesLnGammaPropagate`, `daviesLnGammaF32U`, `daviesLnGammaF32Propagate` |
| `Activity::pitzerLnGamma(float $aPhi, float $beta0, float $beta1, float $cPhi, float $alpha, float $zM, float $zX, float $nuM, float $nuX, float $molality)` | `aPhi` (no unit), `beta0` (no unit), `beta1` (no unit), `cPhi` (no unit), `alpha` (no unit), `zM` (no unit), `zX` (no unit), `nuM` (no unit), `nuX` (no unit), `molality` (mol/kg) | number (no unit) | `pitzerLnGammaF32`, `pitzerLnGammaU`, `pitzerLnGammaPropagate`, `pitzerLnGammaF32U`, `pitzerLnGammaF32Propagate` |
| `Activity::pitzerOsmoticCoefficient(float $aPhi, float $beta0, float $beta1, float $cPhi, float $alpha, float $zM, float $zX, float $nuM, float $nuX, float $molality)` | `aPhi` (no unit), `beta0` (no unit), `beta1` (no unit), `cPhi` (no unit), `alpha` (no unit), `zM` (no unit), `zX` (no unit), `nuM` (no unit), `nuX` (no unit), `molality` (mol/kg) | number (no unit) | `pitzerOsmoticCoefficientF32`, `pitzerOsmoticCoefficientU`, `pitzerOsmoticCoefficientPropagate`, `pitzerOsmoticCoefficientF32U`, `pitzerOsmoticCoefficientF32Propagate` |
| `Activity::wilsonLnGammaDt(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (1/K) | `wilsonLnGammaDtF32` |
| `Activity::wilsonExcessEnthalpy(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (J/mol) | `wilsonExcessEnthalpyF32` |
| `Activity::wilsonLnGammaDn(Interaction $lambda, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (dimensionless) | `wilsonLnGammaDnF32` |
| `Activity::nrtlLnGammaDt(Nrtl $model, float $t, array $x, array $alphaDt)` | `t` (K), `x` (mole amounts, no unit), `alphaDt` (1/K) | number (1/K) | `nrtlLnGammaDtF32` |
| `Activity::nrtlExcessEnthalpy(Nrtl $model, float $t, array $x, array $alphaDt)` | `t` (K), `x` (mole amounts, no unit), `alphaDt` (1/K) | number (J/mol) | `nrtlExcessEnthalpyF32` |
| `Activity::uniquacLnGammaDt(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (1/K) | `uniquacLnGammaDtF32` |
| `Activity::uniquacExcessEnthalpy(Uniquac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (J/mol) | `uniquacExcessEnthalpyF32` |
| `Activity::unifacLnGammaDt(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (1/K) | `unifacLnGammaDtF32` |
| `Activity::unifacExcessEnthalpy(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (J/mol) | `unifacExcessEnthalpyF32` |
| `Activity::unifacLnGammaDn(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (dimensionless) | `unifacLnGammaDnF32` |
| `Activity::unifacDortmundLnGammaDt(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (1/K) | `unifacDortmundLnGammaDtF32` |
| `Activity::unifacDortmundExcessEnthalpy(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (J/mol) | `unifacDortmundExcessEnthalpyF32` |
| `Activity::unifacDortmundLnGammaDn(Unifac $model, float $t, array $x)` | `t` (K), `x` (mole amounts, no unit) | number (dimensionless) | `unifacDortmundLnGammaDnF32` |
| `Activity::unifacDtWorkLen(int $g)` | `g` (no unit) | number (no unit) | none |
| `Activity::unifacDnWorkLen(int $g)` | `g` (no unit) | number (no unit) | none |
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

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
