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
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. Install the module `ricemath.com/activity` (package `activity`) from the module proxy:

```sh
go get ricemath.com/activity@latest
```

See [go/README.md](../go/README.md) for the package guide.

Import with `import activity "ricemath.com/activity"`.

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
| `wilson_ln_gamma_dt` | `WilsonLnGammaDt` |
| `wilson_excess_enthalpy` | `WilsonExcessEnthalpy` |
| `wilson_ln_gamma_dn` | `WilsonLnGammaDn` |
| `nrtl_ln_gamma_dt` | `NrtlLnGammaDt` |
| `nrtl_excess_enthalpy` | `NrtlExcessEnthalpy` |
| `uniquac_ln_gamma_dt` | `UniquacLnGammaDt` |
| `uniquac_excess_enthalpy` | `UniquacExcessEnthalpy` |
| `unifac_ln_gamma_dt` | `UnifacLnGammaDt` |
| `unifac_excess_enthalpy` | `UnifacExcessEnthalpy` |
| `unifac_ln_gamma_dn` | `UnifacLnGammaDn` |
| `unifac_dortmund_ln_gamma_dt` | `UnifacDortmundLnGammaDt` |
| `unifac_dortmund_excess_enthalpy` | `UnifacDortmundExcessEnthalpy` |
| `unifac_dortmund_ln_gamma_dn` | `UnifacDortmundLnGammaDn` |
| `unifac_dt_work_len` | `UnifacDtWorkLen` |
| `unifac_dn_work_len` | `UnifacDnWorkLen` |

| Rust type, method, error variant or constant | Go name |
|---|---|
| `Float` | `Float` |
| `Interaction` | `Interaction[T]` |
| `Interaction::new` | `NewInteraction` |
| `Interaction::count` | `Interaction.Count` |
| `Groups` | `Groups[T]` |
| `Groups::new` | `NewGroups` |
| `Groups::components`, `Groups::subgroups`, `Groups::main_groups` | `Groups.Components`, `Groups.Subgroups`, `Groups.MainGroups` |
| `Groups::r`, `Groups::q`, `Groups::main`, `Groups::nu` | `Groups.R`, `Groups.Q`, `Groups.Main`, `Groups.Nu` |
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
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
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

## cgo package

Import `activitycgo "ricemath.com/activity/cgo"` to obtain
Rust model results through the C library. First build the static library from the
repository root:

```sh
cargo build --release -p ricemath-activity-capi
cd go
go test -race ./...
```

The optional package needs cgo and a C compiler. It binds the 18 C model functions
in `float64`, their `float32` forms with the `F32` suffix, and `UnifacWorkLen`.
Signatures follow the pure Go package with concrete float types. Reuse
`activity.Interaction` and `activity.Groups`; their accessors expose caller-owned
read-only tables for marshaling. Every C call has its own error detail record;
errors map to the pure Go error types, including the core input name and reason.
C null-pointer, panic and unknown-error statuses return errors naming the status.

C borrows numeric inputs only during a call. Keep input arrays, scratch buffers and
outputs disjoint, as required by the [C ownership rules](c-api.md#pointer-output-and-thread-rules).
Concurrent calls need separate mutable buffers. The linker flags target the host
static library under `target/release/`; build that library for the host first.
With `CGO_ENABLED=0`, only the package documentation is built. The package adds no
third-party Go dependency.

The C library has no closure-based pressure drivers or derivative functions.
Use pure Go for `BubblePressure`, `DewPressure`, `MargulesLnGammaDx`,
`MargulesStability`, `VanLaarLnGammaDx`, `VanLaarStability`, `NrtlLnGammaDn`,
`RegularLnGammaDn`, `RegularFloryHugginsLnGammaDn` and `UniquacLnGammaDn`.
The Go pressure drivers can take a cgo model callback, for example `WilsonLnGamma`.

Agreement tests replay all generated rows for the 18 models in both precisions,
including named errors, against the oracle tolerances. Successful rows with equal
bits in one run: 1,962/2,147 for `float64`, and 2,147/2,147 for `float32`.
The tests also check eight simultaneous callers and work-length agreement.

Choose pure Go by default for portable builds and to avoid C call overhead. Choose
cgo when the Rust model's exact results are required. The following measurements
use the first successful fixture row of each function. Bubble pressure uses the
pure Go driver in both cases; the cgo case uses a cgo Wilson callback.

One run on Intel(R) Xeon(R) CPU @ 2.80GHz:

```sh
go test -run '^$' -bench . -benchtime 100ms ./cgo/
```

| Benchmark | ns/op |
|---|---:|
| BubblePressureGo | 1163 |
| BubblePressureCgo | 1472 |
| MargulesLnGammaGo | 33.04 |
| MargulesLnGammaCgo | 629.7 |

These timings describe these inputs on this CPU; they do not establish a general
speed bound. The gate also runs all four benchmarks once with `-benchtime 1x`.


## Temperature and amount derivatives

The API table includes all temperature and amount derivatives and excess enthalpies.
See the [plain calls, inputs, units, errors and checked example outputs](../go/README.md#temperature-and-amount-derivatives).
`TestDerivativeDocumentationExamples` checks all 13 examples; `TestDerivativeReferences`
compares both float types with the Rust reference tolerances.

## Numbers with an uncertainty

The plain calls above do not change: same signature, same result bits, no new argument.

A function with the ending `U` takes one `Measured` (value and standard deviation) for each
input, in the order of the plain function. The value of the result has the bits of the plain
result. A standard deviation of 0 is an exact input. The ending `Propagate` takes slices and a
correlation matrix (`nil` is the identity) and also returns the gradient.

| Plain call | Uncertain call |
|---|---|
| `MargulesGibbsExcess(1.2, 0.8, 0.3)` | `MargulesGibbsExcessU(Measured{1.2, 0.05}, Measured{0.8, 0.05}, Exact(0.3))` |

```go
plain, _ := activity.MargulesGibbsExcess(1.2, 0.8, 0.3)
u, err := activity.MargulesGibbsExcessU(
	activity.Measured[float64]{Value: 1.2, StdDev: 0.05},
	activity.Measured[float64]{Value: 0.8, StdDev: 0.05},
	activity.Exact(0.3))
fmt.Println(plain, u.Value, u.StdDev, u.Warning, err)
```

The result is the plain value and `StdDev`. When a nominal value plus or minus 2 standard
deviations leaves the range of an input, `err` is nil and `Warning` names the input; `String`
shows it. An output with no correct standard deviation has NaN and the reason in `Err`; a
function with one output returns that reason as an error (`errors.As` reads `*UnavailableError`).
A negative, infinite or NaN standard deviation gives a `*BadStdDevError` that names the input.
`TestUncertainReferenceReplay` compares the results with `go/testdata/uncertain_reference.tsv`.
