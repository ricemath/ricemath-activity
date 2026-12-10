# activity

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/activity.svg)](https://pkg.go.dev/ricemath.com/activity)

This package calculates liquid-phase activity coefficients and excess Gibbs energies for float32 and float64. It is a port of the Rust crate of this repository. It uses the standard library only.

## Install

```sh
go get ricemath.com/activity@latest
```

Use Go 1.24 or later (the `go` line of go.mod). The package needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `MargulesLnGamma`, `MargulesGibbsExcess`, `MargulesLnGammaDx`, `MargulesStability` | Margules model |
| `VanLaarLnGamma`, `VanLaarGibbsExcess`, `VanLaarLnGammaDx`, `VanLaarStability` | van Laar model |
| `NrtlLnGamma`, `NrtlGibbsExcess`, `NrtlLnGammaDn` | NRTL model |
| `RegularLnGamma`, `RegularGibbsExcess`, `RegularLnGammaDn` | Regular solution model |
| `RegularFloryHugginsLnGamma`, `RegularFloryHugginsGibbsExcess`, `RegularFloryHugginsLnGammaDn` | Regular solution model with Flory-Huggins term |
| `UnifacLnGamma`, `UnifacGibbsExcess`, `UnifacWorkLen` | Original UNIFAC model and scratch size |
| `UnifacDortmundLnGamma`, `UnifacDortmundGibbsExcess` | Dortmund UNIFAC model |
| `UniquacLnGamma`, `UniquacGibbsExcess`, `UniquacLnGammaDn` | UNIQUAC model |
| `WilsonLnGamma`, `WilsonGibbsExcess` | Wilson model |
| `BubblePressure`, `DewPressure` | Bubble and dew pressure |
| `Float`, `Interaction`, `NewInteraction`, `Groups`, `NewGroups` | Types and constructors |
| `Version` | Version of the ported Rust crate |

## Errors

Fallible functions return `error`, nil on success. Use `errors.Is` with `ErrInvalidInput`, `ErrNoValue` or `ErrNotConverged`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NotConvergedError` for details.

## Accuracy

Go follows the Rust computation steps. Go `math` functions differ from the Rust `libm` algorithms. Results can differ in the last bits. They are not bit-identical. The tests hold every fixture result within the tolerance of its row. This is not a bound for all inputs.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/activity
- https://github.com/ricemath/ricemath-activity/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
