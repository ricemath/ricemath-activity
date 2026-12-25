# activity, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

Real liquid mixtures do not behave like simple blends. Alcohol and water, for example, pull on each other, and this changes how easily each one turns to vapour. This library gives you numbers that describe this effect. The numbers are called activity coefficients. Chemical engineers use them to design stills, to plan solvent mixes and to check lab results. You give the library a mixture and a temperature, and it tells you how far each liquid is from ideal behaviour. For example, you can ask about a mix of 30 parts ethanol and 70 parts water at 330 K. The library gives you one number for each liquid, and from these you can find the pressure at which the mix starts to boil. The library holds no chemical data. You bring your own parameters.

This page is for the Go package `activity` (module `ricemath.com/activity`). It has the same functions as the Rust crate `ricemath-activity`. It uses the standard library only.

## Install

Install the module from the Go module proxy: `go get ricemath.com/activity@v0.1.2` (or `go get ricemath.com/activity@latest`).

To build from a checkout of the repository instead, run:

```sh
git clone https://github.com/ricemath/ricemath-activity.git
cd ricemath-activity/go
go build ./...
go test ./...
```

To use the package in your own module, point your module at the checkout:

```sh
go mod edit -require=ricemath.com/activity@v0.1.2 -replace=ricemath.com/activity=../ricemath-activity/go
```

- Go 1.24 or later is needed.
- The package needs no cgo and no other module. It builds on every platform that Go supports.
- Import line: `import activity "ricemath.com/activity"`

## Quick start

This program gets a result:

```go
package main

import (
	"fmt"

	activity "ricemath.com/activity"
)

func main() {
	// First successful Margules row: case 501.
	gamma, err := activity.MargulesLnGamma(1.2000000476837158, 0.800000011920929, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("margules ln_gamma: %.10g %.10g\n", gamma[0], gamma[1])
}
```

```text
margules ln_gamma: 1.200000048 0
```

This program shows an error:

```go
package main

import (
	"errors"
	"fmt"

	activity "ricemath.com/activity"
)

func main() {
	// x = 2.0 is outside 0 to 1.
	_, err := activity.MargulesLnGamma(1.0, 1.5, 2.0)
	fmt.Println("is invalid input:", errors.Is(err, activity.ErrInvalidInput))
	var bad *activity.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println("input:", bad.Name)
		fmt.Println("reason:", bad.Reason)
	}
}
```

```text
is invalid input: true
input: x1
reason: must be between 0 and 1 inclusive
```

## Functions

Every function is generic over `T`, which is `float32` or `float64`. The index lists each function. Each name links to its section.

| Function | Use |
|---|---|
| [`NewInteraction`](#newinteraction) | Makes a table of interaction numbers between the components of a mixture |
| [`NewGroups`](#newgroups) | Describes the molecules of a mixture as sets of groups |
| [`WilsonLnGamma`](#wilsonlngamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model |
| [`WilsonGibbsExcess`](#wilsongibbsexcess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model |
| [`NrtlLnGamma`](#nrtllngamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model |
| [`NrtlLnGammaDn`](#nrtllngammadn) | Tells you how the activity numbers change when you add more of one component, with the NRTL model |
| [`NrtlGibbsExcess`](#nrtlgibbsexcess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model |
| [`UniquacLnGamma`](#uniquaclngamma) | Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape |
| [`UniquacLnGammaDn`](#uniquaclngammadn) | Tells you how the activity numbers change when you add more of one component, with the UNIQUAC model |
| [`UniquacGibbsExcess`](#uniquacgibbsexcess) | Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC |
| [`UnifacWorkLen`](#unifacworklen) | Tells you how long the work slice must be for the original UNIFAC functions |
| [`UnifacLnGamma`](#unifaclngamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model |
| [`UnifacGibbsExcess`](#unifacgibbsexcess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model |
| [`UnifacDortmundLnGamma`](#unifacdortmundlngamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model |
| [`UnifacDortmundGibbsExcess`](#unifacdortmundgibbsexcess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model |
| [`RegularLnGamma`](#regularlngamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model |
| [`RegularLnGammaDn`](#regularlngammadn) | Tells you how the activity numbers change when you add more of one component, with the regular solution model |
| [`RegularGibbsExcess`](#regulargibbsexcess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model |
| [`RegularFloryHugginsLnGamma`](#regularfloryhugginslngamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term |
| [`RegularFloryHugginsLnGammaDn`](#regularfloryhugginslngammadn) | Tells you how the activity numbers change when you add more of one component, with the regular solution model and the Flory-Huggins term |
| [`RegularFloryHugginsGibbsExcess`](#regularfloryhugginsgibbsexcess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term |
| [`MargulesLnGamma`](#marguleslngamma) | Tells you how far each of two liquids is from ideal behaviour, with the Margules equation |
| [`MargulesLnGammaDx`](#marguleslngammadx) | Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Margules equation |
| [`MargulesGibbsExcess`](#margulesgibbsexcess) | Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation |
| [`MargulesStability`](#margulesstability) | Tells you if a two-component mixture is stable, with the Margules equation |
| [`VanLaarLnGamma`](#vanlaarlngamma) | Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation |
| [`VanLaarLnGammaDx`](#vanlaarlngammadx) | Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Van Laar equation |
| [`VanLaarGibbsExcess`](#vanlaargibbsexcess) | Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation |
| [`VanLaarStability`](#vanlaarstability) | Tells you if a two-component mixture is stable, with the Van Laar equation |
| [`BubblePressure`](#bubblepressure) | Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds |
| [`DewPressure`](#dewpressure) | Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds |

### `NewInteraction`

- **In plain words:** Makes a table of interaction numbers between the components of a mixture. You need it for Wilson, NRTL, UNIQUAC and UNIFAC. The numbers can change with temperature.

- **Call:** `func NewInteraction[T Float](n int, a, b, e, f []T) (Interaction[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number of rows and columns. | A whole number above 0. |
| `a` | `[]T` | none | Four tables of `n * n` numbers each, row by row. | A table can be empty, and then all its numbers are 0. The model uses `a + b/t + e ln t + f t`. `a` and `e` have no unit, `b` is in K and `f` is in 1/K. Each number must be finite. The numbers on the diagonal must be 0. |
| `b` | `[]T` | none | Four tables of `n * n` numbers each, row by row. | A table can be empty, and then all its numbers are 0. The model uses `a + b/t + e ln t + f t`. `a` and `e` have no unit, `b` is in K and `f` is in 1/K. Each number must be finite. The numbers on the diagonal must be 0. |
| `e` | `[]T` | none | Four tables of `n * n` numbers each, row by row. | A table can be empty, and then all its numbers are 0. The model uses `a + b/t + e ln t + f t`. `a` and `e` have no unit, `b` is in K and `f` is in 1/K. Each number must be finite. The numbers on the diagonal must be 0. |
| `f` | `[]T` | none | Four tables of `n * n` numbers each, row by row. | A table can be empty, and then all its numbers are 0. The model uses `a + b/t + e ln t + f t`. `a` and `e` have no unit, `b` is in K and `f` is in 1/K. Each number must be finite. The numbers on the diagonal must be 0. |

- **Result:** A checked table that you pass to the model functions. It returns the value and an `error`.

- **Errors:** `n` is 0 (error name `n`). Or a table has a length other than 0 or `n * n`, has a number that is not finite, or has a non-zero number on its diagonal (error name `a`, `b`, `e` or `f`).

- **Example:**

```go
lambda, err := activity.NewInteraction(2, []float64{0, 0.4, -0.2, 0}, nil, nil, nil)
if err != nil {
	panic(err)
}
fmt.Println(lambda.Count())
```

```text
2
```

- **Method:** It checks the lengths and the numbers, and it keeps the slices.

- **Single precision:** pass `float32` slices, and the type is `Interaction[float32]` or `Groups[float32]`.

### `NewGroups`

- **In plain words:** Describes the molecules of a mixture as sets of groups. You need it before you call a UNIFAC function.

- **Call:** `func NewGroups[T Float](n, m int, r, q []T, main []int, nu []T) (Groups[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number of components. | A whole number above 0. |
| `m` | `int` | none | The number of main groups. | A whole number above 0. |
| `r` | `[]T` | none | The size number of each subgroup. | At least one entry. Each must be finite and above 0. No unit. |
| `q` | `[]T` | none | The surface number of each subgroup. | The same length as `r`. Each must be finite and above 0. No unit. |
| `main` | `[]int` | none | The main group of each subgroup, as an index. | The same length as `r`. Each index must be below `m`. |
| `nu` | `[]T` | none | How many times each subgroup is in each component. | It has `n` times (the length of `r`) entries, one component after the other. Each must be a finite whole number, 0 or more. Each component needs at least one group. |

- **Result:** A checked set of groups that you pass to the UNIFAC functions. It returns the value and an `error`.

- **Errors:** `n` or `m` is 0, or `r` is empty or has an entry that is not above 0, or `q`, `main` or `nu` has the wrong length or a bad entry, or an index in `main` is `m` or more, or `nu` has a negative or fractional number, or a component has no group (`*InvalidInputError`).

- **Example:**

```go
groups, err := activity.NewGroups(2, 2, []float64{1.0, 0.8, 0.6}, []float64{1.1, 0.9, 0.7}, []int{0, 0, 1}, []float64{1, 1, 0, 0, 1, 2})
if err != nil {
	panic(err)
}
fmt.Println(groups.Subgroups())
```

```text
3
```

- **Method:** It checks the sizes and the numbers, and it keeps the slices.

- **Single precision:** pass `float32` slices, and the type is `Interaction[float32]` or `Groups[float32]`.

### `WilsonLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

- **Call:** `func WilsonLnGamma[T Float](lambda *Interaction[T], t T, x []T, work []float64, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `*Interaction[T]` | none | The interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | `[]float64` | count of float64 entries | Spare memory of float64 numbers. | It needs at least `n` entries. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns `error` and writes the numbers into `out`. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `t`, `x`, `work`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
lambda, err := activity.NewInteraction(2, []float64{0, 0.4, -0.2, 0}, nil, nil, nil)
if err != nil {
	panic(err)
}
x := []float64{0.3, 0.7}
out := make([]float64, 2)
err = activity.WilsonLnGamma(&lambda, 330, x, make([]float64, 2), out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[-0.125095 -0.017268]
```

- **Method:** It sums the interaction terms of each component and takes the logarithm.

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### `WilsonGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

- **Call:** `func WilsonGibbsExcess[T Float](lambda *Interaction[T], t T, x []T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `*Interaction[T]` | none | The interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns `(T, error)`. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `t`, `x`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
lambda, err := activity.NewInteraction(2, []float64{0, 0.4, -0.2, 0}, nil, nil, nil)
if err != nil {
	panic(err)
}
x := []float64{0.3, 0.7}
gx, err := activity.WilsonGibbsExcess(&lambda, 330, x)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", gx)
```

```text
-0.049616
```

- **Method:** It sums the logarithms of these terms, weighted by the mole fractions.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `NrtlLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

- **Call:** `func NrtlLnGamma[T Float](tau *Interaction[T], alpha []T, t T, x []T, work []float64, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `*Interaction[T]` | none | The interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | `[]T` | none | The non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | `[]float64` | count of float64 entries | Spare memory of float64 numbers. | It needs at least `2 * n` entries. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns `error` and writes the numbers into `out`. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
if err != nil {
	panic(err)
}
alpha := []float64{0, 0.3, 0.3, 0}
x := []float64{0.3, 0.7}
out := make([]float64, 2)
err = activity.NrtlLnGamma(&tau, alpha, 330, x, make([]float64, 4), out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[-1.024794 -0.175343]
```

- **Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### `NrtlLnGammaDn`

- **In plain words:** Tells you how the activity numbers change when you add more of one component, with the NRTL model. You need it to test if a mixture is stable.

- **Call:** `func NrtlLnGammaDn[T Float](tau *Interaction[T], alpha []T, t T, x []T, work []float64, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `*Interaction[T]` | none | The interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | `[]T` | none | The non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | `[]float64` | count of float64 entries | Spare memory of float64 numbers. | It needs at least `2 * n` entries. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly `n * n` entries. |

- **Result:** It returns `error` and writes the numbers into `out`. `n * n` numbers in `out`, row by row. Entry `i * n + k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`. They have no unit.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
if err != nil {
	panic(err)
}
alpha := []float64{0, 0.3, 0.3, 0}
x := []float64{0.3, 0.7}
out := make([]float64, 4)
err = activity.NrtlLnGammaDn(&tau, alpha, 330, x, make([]float64, 4), out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[1.919653 -0.822708 -0.822708 0.352589]
```

- **Method:** It differentiates the closed form of the model at fixed temperature.

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### `NrtlGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

- **Call:** `func NrtlGibbsExcess[T Float](tau *Interaction[T], alpha []T, t T, x []T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `*Interaction[T]` | none | The interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | `[]T` | none | The non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns `(T, error)`. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `alpha`, `t`, `x`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
if err != nil {
	panic(err)
}
alpha := []float64{0, 0.3, 0.3, 0}
x := []float64{0.3, 0.7}
gx, err := activity.NrtlGibbsExcess(&tau, alpha, 330, x)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", gx)
```

```text
-0.430179
```

- **Method:** It sums the NRTL logarithms, weighted by the mole fractions.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `UniquacLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

- **Call:** `func UniquacLnGamma[T Float](r, q []T, tau *Interaction[T], t T, x []T, work []float64, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `[]T` | none | The size number of each component. | Each must be finite and above 0. No unit. |
| `q` | `[]T` | none | The surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | `*Interaction[T]` | none | The interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | `[]float64` | count of float64 entries | Spare memory of float64 numbers. | It needs at least `n` entries. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns `error` and writes the numbers into `out`. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
if err != nil {
	panic(err)
}
r := []float64{1.2, 0.9}
q := []float64{1.1, 0.8}
x := []float64{0.3, 0.7}
out := make([]float64, 2)
err = activity.UniquacLnGamma(r, q, &tau, 330, x, make([]float64, 2), out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.568116 0.171242]
```

- **Method:** It adds a part for the size of the molecules and a part for how the molecules touch.

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### `UniquacLnGammaDn`

- **In plain words:** Tells you how the activity numbers change when you add more of one component, with the UNIQUAC model. You need it to test if a mixture is stable.

- **Call:** `func UniquacLnGammaDn[T Float](r, q []T, tau *Interaction[T], t T, x []T, work []float64, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `[]T` | none | The size number of each component. | Each must be finite and above 0. No unit. |
| `q` | `[]T` | none | The surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | `*Interaction[T]` | none | The interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | `[]float64` | count of float64 entries | Spare memory of float64 numbers. | It needs at least `n` entries. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly `n * n` entries. |

- **Result:** It returns `error` and writes the numbers into `out`. `n * n` numbers in `out`, row by row. Entry `i * n + k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`. They have no unit.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
if err != nil {
	panic(err)
}
r := []float64{1.2, 0.9}
q := []float64{1.1, 0.8}
x := []float64{0.3, 0.7}
out := make([]float64, 4)
err = activity.UniquacLnGammaDn(r, q, &tau, 330, x, make([]float64, 2), out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[-1.477095 0.633041 0.633041 -0.271303]
```

- **Method:** It differentiates the closed form of the model at fixed temperature.

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### `UniquacGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

- **Call:** `func UniquacGibbsExcess[T Float](r, q []T, tau *Interaction[T], t T, x []T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `[]T` | none | The size number of each component. | Each must be finite and above 0. No unit. |
| `q` | `[]T` | none | The surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | `*Interaction[T]` | none | The interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns `(T, error)`. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `r`, `q`, `t`, `x`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
if err != nil {
	panic(err)
}
r := []float64{1.2, 0.9}
q := []float64{1.1, 0.8}
x := []float64{0.3, 0.7}
gx, err := activity.UniquacGibbsExcess(r, q, &tau, 330, x)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", gx)
```

```text
0.290304
```

- **Method:** It sums these parts, weighted by the mole fractions.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `UnifacWorkLen`

- **In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

- **Call:** `func UnifacWorkLen(n, g int) int`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number of components. | none |
| `g` | `int` | none | The number of subgroups. | none |

- **Result:** It returns `int`. The length `3 * g + n`, a whole number of float64 entries.

- **Errors:** It does not fail.

- **Example:**

```go
fmt.Println(activity.UnifacWorkLen(2, 3))
```

```text
11
```

- **Method:** It computes `3 * g + n`.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `UnifacLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `func UnifacLnGamma[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `*Groups[T]` | none | The groups of the mixture, from `NewGroups`. | none |
| `psi` | `*Interaction[T]` | none | The interaction table over the main groups. | Its size must equal `groups.MainGroups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | `[]float64` | count of float64 entries | Spare memory of float64 numbers. | It needs at least `UnifacWorkLen(n, groups.Subgroups())` entries. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns `error` and writes the numbers into `out`. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
groups, err := activity.NewGroups(2, 2, []float64{1.0, 0.8, 0.6}, []float64{1.1, 0.9, 0.7}, []int{0, 0, 1}, []float64{1, 1, 0, 0, 1, 2})
if err != nil {
	panic(err)
}
psi, err := activity.NewInteraction(2, []float64{0, -0.2, 0.3, 0}, nil, nil, nil)
if err != nil {
	panic(err)
}
x := []float64{0.3, 0.7}
work := make([]float64, activity.UnifacWorkLen(2, 3))
out := make([]float64, 2)
err = activity.UnifacLnGamma(&groups, &psi, 330, x, work, out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[-0.059258 -0.008168]
```

- **Method:** It adds a part for the size and surface of the molecules and a part for the groups.

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### `UnifacGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

- **Call:** `func UnifacGibbsExcess[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `*Groups[T]` | none | The groups of the mixture, from `NewGroups`. | none |
| `psi` | `*Interaction[T]` | none | The interaction table over the main groups. | Its size must equal `groups.MainGroups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | `[]float64` | count of float64 entries | Spare memory of float64 numbers. | It needs at least `UnifacWorkLen(n, groups.Subgroups())` entries. |

- **Result:** It returns `(T, error)`. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `psi`, `t`, `x`, `work`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
groups, err := activity.NewGroups(2, 2, []float64{1.0, 0.8, 0.6}, []float64{1.1, 0.9, 0.7}, []int{0, 0, 1}, []float64{1, 1, 0, 0, 1, 2})
if err != nil {
	panic(err)
}
psi, err := activity.NewInteraction(2, []float64{0, -0.2, 0.3, 0}, nil, nil, nil)
if err != nil {
	panic(err)
}
x := []float64{0.3, 0.7}
work := make([]float64, activity.UnifacWorkLen(2, 3))
gx, err := activity.UnifacGibbsExcess(&groups, &psi, 330, x, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", gx)
```

```text
-0.023495
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### `UnifacDortmundLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `func UnifacDortmundLnGamma[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `*Groups[T]` | none | The groups of the mixture, from `NewGroups`. | none |
| `psi` | `*Interaction[T]` | none | The interaction table over the main groups. | Its size must equal `groups.MainGroups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | `[]float64` | count of float64 entries | Spare memory of float64 numbers. | It needs at least `UnifacWorkLen(n, groups.Subgroups())` entries. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns `error` and writes the numbers into `out`. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
groups, err := activity.NewGroups(2, 2, []float64{1.0, 0.8, 0.6}, []float64{1.1, 0.9, 0.7}, []int{0, 0, 1}, []float64{1, 1, 0, 0, 1, 2})
if err != nil {
	panic(err)
}
psi, err := activity.NewInteraction(2, []float64{0, -0.2, 0.3, 0}, nil, nil, nil)
if err != nil {
	panic(err)
}
x := []float64{0.3, 0.7}
work := make([]float64, activity.UnifacWorkLen(2, 3))
out := make([]float64, 2)
err = activity.UnifacDortmundLnGamma(&groups, &psi, 330, x, work, out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[-0.058059 -0.007967]
```

- **Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### `UnifacDortmundGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

- **Call:** `func UnifacDortmundGibbsExcess[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | `*Groups[T]` | none | The groups of the mixture, from `NewGroups`. | none |
| `psi` | `*Interaction[T]` | none | The interaction table over the main groups. | Its size must equal `groups.MainGroups()`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | `[]float64` | count of float64 entries | Spare memory of float64 numbers. | It needs at least `UnifacWorkLen(n, groups.Subgroups())` entries. |

- **Result:** It returns `(T, error)`. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `psi`, `t`, `x`, `work`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
groups, err := activity.NewGroups(2, 2, []float64{1.0, 0.8, 0.6}, []float64{1.1, 0.9, 0.7}, []int{0, 0, 1}, []float64{1, 1, 0, 0, 1, 2})
if err != nil {
	panic(err)
}
psi, err := activity.NewInteraction(2, []float64{0, -0.2, 0.3, 0}, nil, nil, nil)
if err != nil {
	panic(err)
}
x := []float64{0.3, 0.7}
work := make([]float64, activity.UnifacWorkLen(2, 3))
gx, err := activity.UnifacDortmundGibbsExcess(&groups, &psi, 330, x, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", gx)
```

```text
-0.022995
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### `RegularLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

- **Call:** `func RegularLnGamma[T Float](v, delta []T, t T, x, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]T` | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | `[]T` | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns `error` and writes the numbers into `out`. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v := []float64{5.8e-5, 1.8e-5}
delta := []float64{1.5e4, 2.3e4}
x := []float64{0.3, 0.7}
out := make([]float64, 2)
err := activity.RegularLnGamma(v, delta, 300, x, out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.262513 0.155365]
```

- **Method:** It uses the energy term alone.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `RegularLnGammaDn`

- **In plain words:** Tells you how the activity numbers change when you add more of one component, with the regular solution model. You need it to test if a mixture is stable.

- **Call:** `func RegularLnGammaDn[T Float](v, delta []T, t T, x, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]T` | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | `[]T` | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly `n * n` entries. |

- **Result:** It returns `error` and writes the numbers into `out`. `n * n` numbers in `out`, row by row. Entry `i * n + k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`. They have no unit.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v := []float64{5.8e-5, 1.8e-5}
delta := []float64{1.5e4, 2.3e4}
x := []float64{0.3, 0.7}
out := make([]float64, 4)
err := activity.RegularLnGammaDn(v, delta, 300, x, out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[-1.015051 0.435022 0.435022 -0.186438]
```

- **Method:** It differentiates the closed form of the model at fixed temperature.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `RegularGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

- **Call:** `func RegularGibbsExcess[T Float](v, delta []T, t T, x []T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]T` | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | `[]T` | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns `(T, error)`. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `v`, `delta`, `t`, `x`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v := []float64{5.8e-5, 1.8e-5}
delta := []float64{1.5e4, 2.3e4}
x := []float64{0.3, 0.7}
gx, err := activity.RegularGibbsExcess(v, delta, 300, x)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", gx)
```

```text
0.187509
```

- **Method:** It uses the energy term alone.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `RegularFloryHugginsLnGamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

- **Call:** `func RegularFloryHugginsLnGamma[T Float](v, delta []T, t T, x, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]T` | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | `[]T` | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns `error` and writes the numbers into `out`. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v := []float64{5.8e-5, 1.8e-5}
delta := []float64{1.5e4, 2.3e4}
x := []float64{0.3, 0.7}
out := make([]float64, 2)
err := activity.RegularFloryHugginsLnGamma(v, delta, 300, x, out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[-0.011575 0.044539]
```

- **Method:** It uses the energy term and the size term.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `RegularFloryHugginsLnGammaDn`

- **In plain words:** Tells you how the activity numbers change when you add more of one component, with the regular solution model and the Flory-Huggins term. You need it to test if a mixture is stable.

- **Call:** `func RegularFloryHugginsLnGammaDn[T Float](v, delta []T, t T, x, out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]T` | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | `[]T` | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `out` | `[]T` | none | The place for the answers. | It must have exactly `n * n` entries. |

- **Result:** It returns `error` and writes the numbers into `out`. `n * n` numbers in `out`, row by row. Entry `i * n + k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`. They have no unit.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v := []float64{5.8e-5, 1.8e-5}
delta := []float64{1.5e4, 2.3e4}
x := []float64{0.3, 0.7}
out := make([]float64, 4)
err := activity.RegularFloryHugginsLnGammaDn(v, delta, 300, x, out)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[-0.143940 0.061689 0.061689 -0.026438]
```

- **Method:** It differentiates the closed form of the model at fixed temperature.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `RegularFloryHugginsGibbsExcess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

- **Call:** `func RegularFloryHugginsGibbsExcess[T Float](v, delta []T, t T, x []T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]T` | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | `[]T` | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | `T` | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns `(T, error)`. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`*InvalidInputError` names the input; the order is `v`, `delta`, `t`, `x`), or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v := []float64{5.8e-5, 1.8e-5}
delta := []float64{1.5e4, 2.3e4}
x := []float64{0.3, 0.7}
gx, err := activity.RegularFloryHugginsGibbsExcess(v, delta, 300, x)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", gx)
```

```text
0.027705
```

- **Method:** It uses the energy term and the size term.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `MargulesLnGamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `func MargulesLnGamma[T Float](a, b, x T) ([2]T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | none | The first parameter. | It must be finite. |
| `b` | `T` | none | The second parameter. | It must be finite. |
| `x` | `T` | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns `([2]T, error)`. An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

- **Errors:** `a`, `b` or `x` is not finite, or `x` is outside 0 to 1 (`*InvalidInputError`). Or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v, err := activity.MargulesLnGamma(1.0, 1.5, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
[0.504000 0.144000]
```

- **Method:** It evaluates the closed Margules equations for the two components.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `MargulesLnGammaDx`

- **In plain words:** Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Margules equation. You need it to find where a mixture splits in two liquids.

- **Call:** `func MargulesLnGammaDx[T Float](a, b, x T) ([2]T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | none | The first parameter. | It must be finite. |
| `b` | `T` | none | The second parameter. | It must be finite. |
| `x` | `T` | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns `([2]T, error)`. Two numbers: the change of `ln gamma` of component 1 and of component 2 when the share of component 1 changes. They have no unit.

- **Errors:** `a`, `b` or `x` is not finite, or `x` is outside 0 to 1 (`*InvalidInputError`). Or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v, err := activity.MargulesLnGammaDx(1.0, 1.5, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
[-1.320000 0.880000]
```

- **Method:** It differentiates the closed equations along the line where share 2 is 1 minus share 1.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `MargulesGibbsExcess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

- **Call:** `func MargulesGibbsExcess[T Float](a, b, x T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | none | The first parameter. | It must be finite. |
| `b` | `T` | none | The second parameter. | It must be finite. |
| `x` | `T` | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns `(T, error)`. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** `a`, `b` or `x` is not finite, or `x` is outside 0 to 1 (`*InvalidInputError`). Or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v, err := activity.MargulesGibbsExcess(1.0, 1.5, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
0.288000
```

- **Method:** It evaluates the closed Margules formula for the mixture.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `MargulesStability`

- **In plain words:** Tells you if a two-component mixture is stable, with the Margules equation. You need it to find where a mixture splits in two liquids.

- **Call:** `func MargulesStability[T Float](a, b, x T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | none | The first parameter. | It must be finite. |
| `b` | `T` | none | The second parameter. | It must be finite. |
| `x` | `T` | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns `(T, error)`. One number `D`, with no unit. `D = 1 + x1 * d(ln gamma 1)/d(x1)`. A value below 0 means that the mixture is not stable (it is inside the spinodal).

- **Errors:** `a`, `b` or `x` is not finite, or `x` is outside 0 to 1 (`*InvalidInputError`). Or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v, err := activity.MargulesStability(1.0, 1.5, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
0.472000
```

- **Method:** It adds 1 to the share of component 1 times the change of `ln gamma 1`.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `VanLaarLnGamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `func VanLaarLnGamma[T Float](a, b, x T) ([2]T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | none | The first parameter. | It must be finite. |
| `b` | `T` | none | The second parameter. | It must be finite. |
| `x` | `T` | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns `([2]T, error)`. An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

- **Errors:** `a`, `b` or `x` is not finite, or `x` is outside 0 to 1 (`*InvalidInputError`). Van Laar also needs `a` and `b` to be both 0, or both above 0, or both below 0. Or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v, err := activity.VanLaarLnGamma(1.0, 1.5, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
[0.479290 0.142012]
```

- **Method:** It evaluates the closed Van Laar equations for the two components.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `VanLaarLnGammaDx`

- **In plain words:** Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Van Laar equation. You need it to find where a mixture splits in two liquids.

- **Call:** `func VanLaarLnGammaDx[T Float](a, b, x T) ([2]T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | none | The first parameter. | It must be finite. |
| `b` | `T` | none | The second parameter. | It must be finite. |
| `x` | `T` | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns `([2]T, error)`. Two numbers: the change of `ln gamma` of component 1 and of component 2 when the share of component 1 changes. They have no unit.

- **Errors:** `a`, `b` or `x` is not finite, or `x` is outside 0 to 1 (`*InvalidInputError`). Van Laar also needs `a` and `b` to be both 0, or both above 0, or both below 0. Or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v, err := activity.VanLaarLnGammaDx(1.0, 1.5, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
[-1.228949 0.819299]
```

- **Method:** It differentiates the closed equations along the line where share 2 is 1 minus share 1.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `VanLaarGibbsExcess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

- **Call:** `func VanLaarGibbsExcess[T Float](a, b, x T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | none | The first parameter. | It must be finite. |
| `b` | `T` | none | The second parameter. | It must be finite. |
| `x` | `T` | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns `(T, error)`. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** `a`, `b` or `x` is not finite, or `x` is outside 0 to 1 (`*InvalidInputError`). Van Laar also needs `a` and `b` to be both 0, or both above 0, or both below 0. Or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v, err := activity.VanLaarGibbsExcess(1.0, 1.5, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
0.276923
```

- **Method:** It evaluates the closed Van Laar formula for the mixture.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `VanLaarStability`

- **In plain words:** Tells you if a two-component mixture is stable, with the Van Laar equation. You need it to find where a mixture splits in two liquids.

- **Call:** `func VanLaarStability[T Float](a, b, x T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | none | The first parameter. | It must be finite. |
| `b` | `T` | none | The second parameter. | It must be finite. |
| `x` | `T` | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns `(T, error)`. One number `D`, with no unit. `D = 1 + x1 * d(ln gamma 1)/d(x1)`. A value below 0 means that the mixture is not stable (it is inside the spinodal).

- **Errors:** `a`, `b` or `x` is not finite, or `x` is outside 0 to 1 (`*InvalidInputError`). Van Laar also needs `a` and `b` to be both 0, or both above 0, or both below 0. Or `*NoValueError` when the result is not finite or does not fit in the output type.

- **Example:**

```go
v, err := activity.VanLaarStability(1.0, 1.5, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
0.508421
```

- **Method:** It adds 1 to the share of component 1 times the change of `ln gamma 1`.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `BubblePressure`

- **In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

- **Call:** `func BubblePressure[T Float](psat, x []T, lnGamma func([]T, []T) error, y []T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | `[]T` | one pressure unit (for example Pa) | The saturation pressure of each pure component at the temperature of the model. | At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit. |
| `lnGamma` | `func([]T, []T) error` | as the model | A function of yours. | It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `WilsonLnGamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not. |
| `x` | `[]T` | one amount unit (for example mol) | The amount of each component in the liquid. | The same length as `psat`. Each must be finite and at least 0. The sum must be above 0. |
| `y` | `[]T` | one amount unit | The place for the vapour fractions. | It must have exactly one entry for each component. |

- **Result:** It returns `error, y []T) (T, error)`. The bubble pressure, in the unit of `psat`. It also writes the vapour fractions into `y`.

- **Errors:** `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`*InvalidInputError`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`*NoValueError`); this happens with `f32` when the pressure is too big.

- **Example:**

```go
psat := []float64{8.0e4, 3.0e4}
x := []float64{0.3, 0.7}
y := make([]float64, 2)
lnGamma := func(x, out []float64) error {
	g, err := activity.MargulesLnGamma(1.0, 1.5, x[0])
	if err != nil {
		return err
	}
	out[0], out[1] = g[0], g[1]
	return nil
}
p, err := activity.BubblePressure(psat, x, lnGamma, y)
if err != nil {
	panic(err)
}
fmt.Printf("%.2f %.6f\n", p, y)
```

```text
67946.96 [0.667862 0.332138]
```

- **Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

- **Single precision:** pass `float32` values, and the function uses `T = float32`.

### `DewPressure`

- **In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

- **Call:** `func DewPressure[T Float](psat, y []T, lnGamma func([]T, []T) error, work, x []T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | `[]T` | one pressure unit (for example Pa) | The saturation pressure of each pure component at the temperature of the model. | At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit. |
| `lnGamma` | `func([]T, []T) error` | as the model | A function of yours. | It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `WilsonLnGamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not. |
| `y` | `[]T` | one amount unit | The amount of each component in the vapour. | The same length as `psat`. Each must be finite and at least 0. The sum must be above 0. |
| `work` | `[]float64` | count of float64 entries | Spare memory of the number type. | It must be at least as long as `psat`. |
| `x` | `[]T` | one amount unit (for example mol) | The place for the liquid fractions. | It must have exactly one entry for each component. |

- **Result:** It returns `error, work, x []T) (T, error)`. The dew pressure, in the unit of `psat`. It also writes the liquid fractions into `x`.

- **Errors:** `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`*InvalidInputError`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`*NoValueError`). Or the search does not settle within `DewSteps` (200) steps (`*NotConvergedError`).

- **Example:**

```go
psat := []float64{8.0e4, 3.0e4}
y := []float64{0.3, 0.7}
x := make([]float64, 2)
lnGamma := func(x, out []float64) error {
	g, err := activity.MargulesLnGamma(1.0, 1.5, x[0])
	if err != nil {
		return err
	}
	out[0], out[1] = g[0], g[1]
	return nil
}
p, err := activity.DewPressure(psat, y, lnGamma, make([]float64, 2), x)
if err != nil {
	panic(err)
}
fmt.Printf("%.2f %.6f\n", p, x)
```

```text
40393.98 [0.059328 0.940672]
```

- **Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

- **Single precision:** pass `float32` values, and the function uses `T = float32`. The scratch slice `work` stays `[]float64`.

### Electrolyte models

`DhllLnGamma`, `EdhLnGamma`, `DaviesLnGamma`, `PitzerLnGamma` and `PitzerOsmoticCoefficient` port the Rust module `electrolyte`. Molality and ionic strength are in mol/kg. The caller gives all parameters; the values below are invented.

```go
salt := activity.PitzerSalt[float64]{APhi: 0.39, Beta0: 0.1, Beta1: 0.2, Alpha: 2, ZM: 1, ZX: 1, NuM: 1, NuX: 1}
limiting, err := activity.DhllLnGamma(1.0, 1, 1, 0.25)
fmt.Println(limiting, err)
extended, err := activity.EdhLnGamma(1.0, 2.0, 1, 1, 0.25)
fmt.Println(extended, err)
davies, err := activity.DaviesLnGamma(1.0, 1, 1, 0.0)
fmt.Println(davies == 0, err)
lnGamma, err := activity.PitzerLnGamma(salt, 0.0)
fmt.Println(lnGamma, err)
phi, err := activity.PitzerOsmoticCoefficient(salt, 0.0)
fmt.Println(phi, err)
```

```text
-0.5 <nil>
-0.25 <nil>
true <nil>
0 <nil>
1 <nil>
```

## Errors

Each function that can fail returns an `error`. It is `nil` on success. Three error types exist:

| Type | Sentinel for `errors.Is` | Fields | Meaning |
|---|---|---|---|
| `*InvalidInputError` | `ErrInvalidInput` | `Name`, `Reason` | An input is wrong. `Name` is the input. `Reason` says why. |
| `*NoValueError` | `ErrNoValue` | `Reason` | The result is not finite, or it does not fit in the float type. |
| `*NotConvergedError` | `ErrNotConverged` | `Steps` | The dew pressure search did not settle in `Steps` steps. |

Test the kind with `errors.Is(err, activity.ErrInvalidInput)`. Get the details with `errors.As(err, &bad)` where `bad` is a `*activity.InvalidInputError`. The second program in Quick start shows both.

## Number types

`Float` is the constraint `~float32 | ~float64`. Pass `float64` for the usual case. Pass `float32` to use single precision: the function takes `float32` and gives `float32`. The scratch slice `work` is always `[]float64`. The functions compute in `float64` for both types.

## Accuracy

The Rust code was compared with a reference calculation with 60 digits (mpmath) on many test cases, for both float types. The largest error was 168 times `eps * scale` for `f64` and 182 times `eps * scale` for `f32`. `eps` is the size of the last digit of the float type. `scale` is the larger of the reference value and 1 for `ln gamma` and excess energy, and the reference value for pressures. These numbers come from the test cases. They are not a bound for all inputs. Go follows the same computation steps as Rust. The Go `math` functions differ from the Rust `libm` code, so the last digits can differ. The results are not bit-for-bit equal to the Rust results.

## Release notes

- **0.1.2:** the Go package holds the Margules, van Laar, NRTL, regular solution, Flory-Huggins, UNIQUAC, UNIFAC, Dortmund UNIFAC and Wilson models, and the bubble and dew pressure functions. The Rust crate of the same version was released on crates.io on 2026-12-14.
- **0.1.0:** the Rust crate (crates.io, 2026-12-07) that this package ports.

The Go module `ricemath.com/activity` is on the Go module proxy as v0.1.2. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-activity/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-activity/issues).


## Temperature and amount derivatives

Call the functions directly as below. `p` is a checked `Interaction` with
`E = a + b/T + e ln(T) + f T`. Temperature is positive and finite in K.
`x` contains n finite nonnegative mole amounts with a positive finite sum.
For UNIQUAC, `r` and `q` are n positive finite dimensionless sizes held fixed.
For NRTL, `alpha` has n*n finite nonnegative entries at T, and `alphaDt`
has n*n finite derivatives in 1/K. Negative derivatives are allowed.
For UNIFAC, `groups` is checked caller-owned group data and `p` is the
main-group interaction. No published parameters are supplied.

The examples use a single ideal component: `x = []float64{1}`, n=1,
`p, _ := activity.NewInteraction[float64](1, nil, nil, nil, nil)`,
`r = q = []float64{1}`, and `alpha = alphaDt = []float64{0}`.
Construct `groups` with `activity.NewGroups(1, 1, []float64{1},
[]float64{1}, []int{0}, []float64{1})`. Use `work := make([]float64, 7)`
and `out := make([]float64, 1)`. Each call below succeeds; its output is
checked by `TestDerivativeDocumentationExamples`.

| Function | Plain call | Example result |
|---|---|---|
| `WilsonLnGammaDt` | `err := activity.WilsonLnGammaDt(&p, 300.0, x, work, out)` | `out = [0]` 1/K |
| `WilsonExcessEnthalpy` | `h, err := activity.WilsonExcessEnthalpy(&p, 300.0, x, work)` | `h = 0` J/mol |
| `WilsonLnGammaDn` | `err := activity.WilsonLnGammaDn(&p, 300.0, x, work, out)` | `out = [0]` (dimensionless) |
| `NrtlLnGammaDt` | `err := activity.NrtlLnGammaDt(&p, alpha, alphaDt, 300.0, x, work, out)` | `out = [0]` 1/K |
| `NrtlExcessEnthalpy` | `h, err := activity.NrtlExcessEnthalpy(&p, alpha, alphaDt, 300.0, x, work)` | `h = 0` J/mol |
| `UniquacLnGammaDt` | `err := activity.UniquacLnGammaDt(r, q, &p, 300.0, x, work, out)` | `out = [0]` 1/K |
| `UniquacExcessEnthalpy` | `h, err := activity.UniquacExcessEnthalpy(r, q, &p, 300.0, x, work)` | `h = 0` J/mol |
| `UnifacLnGammaDt` | `err := activity.UnifacLnGammaDt(&groups, &p, 300.0, x, work, out)` | `out = [0]` 1/K |
| `UnifacExcessEnthalpy` | `h, err := activity.UnifacExcessEnthalpy(&groups, &p, 300.0, x, work)` | `h = 0` J/mol |
| `UnifacLnGammaDn` | `err := activity.UnifacLnGammaDn(&groups, &p, 300.0, x, work, out)` | `out = [0]` (dimensionless) |
| `UnifacDortmundLnGammaDt` | `err := activity.UnifacDortmundLnGammaDt(&groups, &p, 300.0, x, work, out)` | `out = [0]` 1/K |
| `UnifacDortmundExcessEnthalpy` | `h, err := activity.UnifacDortmundExcessEnthalpy(&groups, &p, 300.0, x, work)` | `h = 0` J/mol |
| `UnifacDortmundLnGammaDn` | `err := activity.UnifacDortmundLnGammaDn(&groups, &p, 300.0, x, work, out)` | `out = [0]` (dimensionless) |

Temperature calls write n derivatives in 1/K. Enthalpy calls return molar
excess enthalpy in J/mol. Amount calls write n*n dimensionless entries,
row-major: `out[i*n+j] = sum(x) * d ln gamma_i/dN_j`.
Divide by sum(x) for unscaled derivatives. Zero amounts are supported.
All calls compute in float64 and round once to the chosen Float type.

Allocate scratch after choosing the model: Wilson needs 2*n entries for
temperature or enthalpy and n for amounts; NRTL needs 4*n; UNIQUAC needs
2*n. UNIFAC and Dortmund need `activity.UnifacDtWorkLen(g)` (7*g) for
temperature or enthalpy and `activity.UnifacDnWorkLen(g)` (6*g) for amounts.
For g=1 these helpers return 7 and 6, checked by the example test.

`InvalidInputError` names the first invalid parameter: structural data or
alpha, then temperature, amounts, work and output. `alphaDt` is checked
after alpha. Group calls check the main-group count first. `ErrNoValue`
reports nonfinite calculations or rounding overflow. Output is unspecified
on error. Enthalpy checks every derivative, including zero-amount components.

## Technical notes

- The Go package follows the Rust computation steps. Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- The Go tests replay the test cases of the repository within the tolerance of each case. The guide [docs/go.md](https://github.com/ricemath/ricemath-activity/blob/main/docs/go.md) has the test commands and the platform checks.
- The package `go/cgo` is a second package over the C library.
- Documentation of the code: https://pkg.go.dev/ricemath.com/activity

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
