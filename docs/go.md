# Go library

The pure Go package `activity` ports every public function of the Rust crate.
It uses only the Go standard library. The package is not published. Callers supply
all model and group parameters; no published parameter database is included.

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

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-activity-rust/go`; its package name is `activity`.
Until publication, use a local clone. Add these lines to your application's
`go.mod`, replacing `/path/to/ricemath-activity-rust/go` with the clone's `go/`
directory:

```gomod
require github.com/ricemath/ricemath-activity-rust/go v0.0.0

replace github.com/ricemath/ricemath-activity-rust/go => /path/to/ricemath-activity-rust/go
```

Import the package with its name explicit:

```go
import activity "github.com/ricemath/ricemath-activity-rust/go"
```

No C compiler or Rust installation is needed to use this package.

## API

The type set `Float` accepts `float32`, `float64`, and types with either underlying
type. Generic functions infer the type from arguments; use `[float32]` or `[float64]`
when it cannot be inferred. Computation uses `float64`, with results rounded to the
requested type at the end.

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

Temperature `t` is finite, positive and in K. Composition `x` is a slice of finite,
nonnegative mole amounts with a finite positive sum; functions normalize it.
Binary `x1` is a mole fraction in [0, 1]. Binary interaction parameters are
dimensionless. Volumes are positive, in m³/mol; solubility parameters `delta` are
nonnegative, in Pa^(1/2). Pressures use the caller's saturation-pressure unit.
`LnGamma`, `GibbsExcess`, stability and scaled composition derivatives are
dimensionless. Excess energy is gE/(R t); multiply by R t for J/mol.
`LnGammaDx` differentiates with respect to the binary mole fraction;
`LnGammaDn` writes sum(x) times the mole-amount derivative in row-major order
at `out[i*n+k]`.

`NewInteraction` checks row-major square tables. Each table is empty (zero) or
has n*n finite entries and zero diagonals. Its temperature form is
`E = ((a + b/t) + e ln(t)) + f t`: `a` and `e` are dimensionless, `b` is in K,
and `f` is in 1/K. Wilson uses ln Lambda, NRTL tau, UNIQUAC ln tau and UNIFAC
ln psi for E. NRTL alpha is dimensionless and nonnegative. UNIQUAC r and q
are dimensionless and positive. Group R and Q are positive and dimensionless;
main-group indices are zero-based, and nu holds nonnegative whole counts in
component-major order. Each component needs a positive count sum.
Constructors retain caller-owned slices; do not modify those slices afterward.
Check constructor errors before passing parameter pointers to a model.

Callers supply scratch and output slices. Wilson, NRTL and UNIQUAC need at least
n, 2*n and n `float64` scratch entries respectively, for either result type.
Both UNIFAC variants need `UnifacWorkLen(n, g)` entries (3*g+n), including for
excess energy. `DewPressure` needs n scratch entries of the result type and takes
a callback like `BubblePressure`. Ordinary coefficient output has exactly n
entries; `LnGammaDn` output has n*n entries. Binary functions return a two-entry
array. Output is unspecified after an error. Keep mutable work and outputs
disjoint from inputs and each other. Concurrent calls need separate mutable buffers.

## Errors

Every fallible function returns an `error`; nil means success. The three sentinels
are `ErrInvalidInput`, `ErrNoValue` and `ErrNotConverged`. Use `errors.Is` to test
an error kind, including through wrapping with `%w`. Use `errors.As` to recover
`*InvalidInputError` (Name and Reason), `*NoValueError` (Reason), or
`*NotConvergedError` (Steps). Validation reports the first invalid argument in
signature order; constructors check parameter fields before model calls.

The typed errors use the same text templates as Rust's `Display`:

| Kind | Text |
|---|---|
| Invalid input | `invalid input {name}: {reason}` |
| No finite result or intermediate value | `no value: {reason}` |
| Iteration limit | `not converged after {steps} steps` |

Sentinel text alone is `invalid input`, `no value` or `not converged`; use the typed
error for details. The checked error example below shows both inspection methods.

## Results and bits

The Go functions take the steps of the Rust code in the same order. Go's `math`
transcendental functions do not use the Rust `libm` algorithms. Go also computes
the `float32` functions in `float64`, then rounds the output, as Rust does.
A Go result can differ from Rust in the last bits: results are not bit-identical.
The Go tests hold every fixture result within its row's tolerance, with the same
bounds as the Rust tests. These fixture checks are not an error bound for all inputs.

Products that feed a sum are written `T(x*y) + z`, where T is the computation
type (`float64` inside the models), so no architecture fuses them into an FMA.
Explicit conversion forces the product's rounding before addition.

## Tests

Tests replay `tests/fixtures/cases.tsv`, `values.tsv` and `values_f32.tsv` (the
latter two are also under `tests/fixtures/`), plus `tests/data/binary_dx.tsv`,
`binary_dx_f32.tsv`, `nrtl_dn.tsv`, `nrtl_dn_f32.tsv`, `regular_dn.tsv`,
`regular_dn_f32.tsv`, `uniquac_dn.tsv` and `uniquac_dn_f32.tsv` (all under
`tests/data/`). Fixtures come from the repository generators; tests do not change
their values or tolerances. Property tests cover model identities and edge cases.

Run the full repository gate from the root with `nice -n 10 tools/gate.sh`.
Its Go steps run these commands from `go/`; optional lint tools are used when
installed. `golangci-lint` reads `go/.golangci.yml` from that working directory.
The module has no third-party dependencies and no go.sum.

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

The big-endian linux/s390x check is a build and vet check, not a runtime test.
If no C compiler is installed, the gate runs tests without the race detector.
To check just this guide and its five executable examples, run from the root:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

## Example

These blocks are the marked bodies of `ExampleMargulesLnGamma` and `Example_errors`
in [go/example_test.go](../go/example_test.go). Put either body inside a function
with the `activity` import above and `fmt`; the error example also needs `errors`.
The other executable examples show NRTL derivatives, UNIFAC scratch sizing and
UNIQUAC coefficients. The examples use the first successful `values.tsv` row of
their model; derivative and scratch sizing use the corresponding NRTL and UNIFAC
value rows because `values.tsv` has no derivative or scratch-length rows. The error
example uses the first Wilson NoValue row. These are invented test inputs.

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

The combined output of the two marked examples is checked against this block.

<!-- expected output of go/example_test.go -->
```text
margules ln_gamma: 1.200000048 0
no value: true
reason: result is not finite
```
