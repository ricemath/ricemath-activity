# Go library

The pure Go package `activity` ports every public Rust function using only the standard library. Callers supply all model and group parameters.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, float types, errors and fixture reader | Done |
| 2 | Interaction and groups | Done |
| 3 | Margules and van Laar, derivatives and stability | Done |
| 4 | NRTL and regular solution, including derivatives | Done |
| 5 | UNIQUAC, including derivatives | Done |
| 6 | Original and Dortmund UNIFAC | Done |
| 7 | Wilson and bubble/dew pressures | Done |
| 8 | User guide and checked examples | Done |
| 9 | cgo package | Planned |

## Use

Use Go 1.24 or newer. The module `github.com/ricemath/ricemath-activity-rust/go` (package `activity`) is not published.
Use a clone with this `go.mod` entry, replacing the path with your clone’s `go/` directory:

```gomod
require github.com/ricemath/ricemath-activity-rust/go v0.0.0

replace github.com/ricemath/ricemath-activity-rust/go => /path/to/ricemath-activity-rust/go
```

Import the package with its name explicit:

```go
import activity "github.com/ricemath/ricemath-activity-rust/go"
```

## API

The type set `Float` accepts `float32`, `float64` and their underlying types. Generic calls infer the type; otherwise supply `[float32]` or `[float64]`.

| Rust function | Go function |
|---|---|
| `margules_ln_gamma` | `MargulesLnGamma` |
| `margules_gibbs_excess` | `MargulesGibbsExcess` |
| `margules_ln_gamma_dx` | `MargulesLnGammaDx` |
| `margules_stability` | `MargulesStability` |
| `van_laar_ln_gamma` | `VanLaarLnGamma` |
| `van_laar_gibbs_excess` | `VanLaarGibbsExcess` |
| `van_laar_ln_gamma_dx` | `VanLaarLnGammaDx` |
| `van_laar_stability` | `VanLaarStability` |
| `nrtl_ln_gamma` | `NrtlLnGamma` |
| `nrtl_gibbs_excess` | `NrtlGibbsExcess` |
| `nrtl_ln_gamma_dn` | `NrtlLnGammaDn` |
| `regular_ln_gamma` | `RegularLnGamma` |
| `regular_gibbs_excess` | `RegularGibbsExcess` |
| `regular_ln_gamma_dn` | `RegularLnGammaDn` |
| `regular_flory_huggins_ln_gamma` | `RegularFloryHugginsLnGamma` |
| `regular_flory_huggins_gibbs_excess` | `RegularFloryHugginsGibbsExcess` |
| `regular_flory_huggins_ln_gamma_dn` | `RegularFloryHugginsLnGammaDn` |
| `unifac_ln_gamma` | `UnifacLnGamma` |
| `unifac_gibbs_excess` | `UnifacGibbsExcess` |
| `unifac_work_len` | `UnifacWorkLen` |
| `unifac_dortmund_ln_gamma` | `UnifacDortmundLnGamma` |
| `unifac_dortmund_gibbs_excess` | `UnifacDortmundGibbsExcess` |
| `uniquac_ln_gamma` | `UniquacLnGamma` |
| `uniquac_gibbs_excess` | `UniquacGibbsExcess` |
| `uniquac_ln_gamma_dn` | `UniquacLnGammaDn` |
| `bubble_pressure` | `BubblePressure` |
| `dew_pressure` | `DewPressure` |
| `wilson_ln_gamma` | `WilsonLnGamma` |
| `wilson_gibbs_excess` | `WilsonGibbsExcess` |

| Rust type, method, error variant or constant | Go name |
|---|---|
| `Float` | `Float` |
| `Interaction` | `Interaction[T]` |
| `Interaction::new` | `NewInteraction` |
| `Interaction::count` | `Interaction.Count` |
| `Groups` | `Groups[T]` |
| `Groups::new` | `NewGroups` |
| `Groups::components` | `Groups.Components` |
| `Groups::subgroups` | `Groups.Subgroups` |
| `Groups::main_groups` | `Groups.MainGroups` |
| `Groups::r`, `Groups::q` | `Groups.R`, `Groups.Q` |
| `Groups::main`, `Groups::nu` | `Groups.Main`, `Groups.Nu` |
| `Error` | `error` |
| `Error::InvalidInput { name, reason }` | `ErrInvalidInput`, `*InvalidInputError { Name, Reason }` |
| `Error::NoValue { reason }` | `ErrNoValue`, `*NoValueError { Reason }` |
| `Error::NotConverged { steps }` | `ErrNotConverged`, `*NotConvergedError { Steps }` |
| `WILSON_WORK` | `WilsonWork` (1) |
| `NRTL_WORK`, `UNIQUAC_WORK` | No exported constants; use 2 and 1 entries per component |
| `DEW_STEPS` | `DewSteps` (200) |
| `GAS_CONSTANT` | No exported constant; 8.31446261815324 J/(mol K) |
| Cargo package version | `Version` |

Temperature is positive in K; compositions are nonnegative mole amounts, normalized internally. Binary `x1` is a mole fraction in [0, 1].
Volumes are positive in m³/mol; solubility parameters are nonnegative in Pa^(1/2). Pressures use the caller’s saturation-pressure unit.
Activity logarithms, gE/(R t), stability and scaled derivatives are dimensionless; multiply excess energy by R t for J/mol.
`LnGammaDx` differentiates by binary mole fraction; `LnGammaDn` writes sum(x) times the mole-amount derivative at `out[i*n+k]`.

`NewInteraction` takes row-major square tables: empty means zero; otherwise n*n finite entries and zero diagonals.
Its form is `E = ((a + b/t) + e ln(t)) + f t`: a and e are dimensionless, b is in K, f is in 1/K.
E means ln Lambda for Wilson, tau for NRTL, ln tau for UNIQUAC and ln psi for UNIFAC. Constructors retain slices; do not modify them.
NRTL alpha is nonnegative; UNIQUAC r and q and group R and Q are positive. These parameters are dimensionless.
Group main indices are zero-based; nu contains nonnegative whole counts in component-major order, with a positive sum per component.

Supply separate scratch and output slices. Wilson, NRTL and UNIQUAC need n, 2*n and n `float64` scratch entries respectively.
Both UNIFAC variants need `UnifacWorkLen(n, g)` entries (3*g+n), including for excess energy. Dew pressure needs n result-type scratch entries.
Coefficient output has n entries; `LnGammaDn` has n*n; binary functions return two entries. Outputs are unspecified on error.

## Errors

Fallible functions return `error`, nil on success. Use `errors.Is` with `ErrInvalidInput`, `ErrNoValue` or `ErrNotConverged`, including wrapped errors.
Use `errors.As` for `*InvalidInputError` (Name, Reason), `*NoValueError` (Reason) or `*NotConvergedError` (Steps).
Typed errors have Rust’s `Display` text:

| Kind | Text |
|---|---|
| Invalid input | `invalid input {name}: {reason}` |
| No finite result or intermediate value | `no value: {reason}` |
| Iteration limit | `not converged after {steps} steps` |

Sentinels alone say `invalid input`, `no value` or `not converged`; use typed errors for details.

## Results and bits

Go follows the Rust computation steps, but Go’s `math` transcendental functions differ from the Rust `libm` algorithms.
Both compute `float32` functions in `float64`, then round. Results can differ in the last bits; they are not bit-identical.
Go tests hold every fixture result within its row’s tolerance, with the same bounds as Rust tests; this is not a bound for all inputs.
Products feeding a sum use `T(x*y) + z` (T is the computation type), forcing product rounding so no architecture fuses an FMA.

## Tests

Tests replay `tests/fixtures/{cases,values,values_f32}.tsv` and `tests/data/{binary_dx,nrtl_dn,regular_dn,uniquac_dn}.tsv`,
plus each `tests/data/` file’s `_f32.tsv` counterpart. Values and tolerances come from the repository generators.
Run `nice -n 10 tools/gate.sh` from the root. Its Go commands below run from `go/`; optional lint tools run when installed.
`golangci-lint` reads `go/.golangci.yml`. No third-party modules or go.sum are used.

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Check the guide with `cd go && go test -race -run 'Example|Docs' -v ./...`. The s390x check builds and vets; it does not run.
Without a C compiler, the gate tests without the race detector.

## Example

The marked bodies of [go/example_test.go](../go/example_test.go) need the import above and `fmt`; the error example also needs `errors`.
All examples use invented inputs: the first successful model row of `values.tsv` (also for NRTL derivatives and UNIFAC sizing),
and the first Wilson NoValue row for errors. The other examples show NRTL derivatives, UNIFAC scratch sizing and UNIQUAC.

```go
// First successful Margules row: case 501.
gamma, err := activity.MargulesLnGamma(1.2000000476837158, 0.800000011920929, 0.0)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("margules ln_gamma: %.10g %.10g\n", gamma[0], gamma[1])
```

```go
// First Wilson NoValue row: case 6.
lambda, err := activity.NewInteraction(2, []float64{0.0, 800.0, 0.0, 0.0}, nil, nil, nil)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
x := []float64{0.5, 0.5}
work := make([]float64, activity.WilsonWork*len(x))
out := make([]float64, len(x))
err = activity.WilsonLnGamma(&lambda, 300.0, x, work, out)
fmt.Printf("no value: %t\n", errors.Is(err, activity.ErrNoValue))
var detail *activity.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
margules ln_gamma: 1.200000048 0
no value: true
reason: result is not finite
```
