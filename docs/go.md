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
