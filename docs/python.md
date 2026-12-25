# Python binding

## Install

```sh
pip install pyrmathactivity
```

```python
import pyrmathactivity
```

You need Python 3.11 or newer.
There are wheels for Linux x86_64 and aarch64 (manylinux and musllinux).
There are also wheels for macOS x86_64 and arm64, and for Windows x64.

### Build from source

You need a checkout of the repository, a Rust toolchain and maturin.
Run these commands from the repository root on Linux:

```sh
cargo build --release --locked -p ricemath-activity-capi
mkdir -p python/pyrmathactivity/_lib
cp target/release/libricemath_activity_capi.so capi/include/ricemath_activity.h python/pyrmathactivity/_lib/
cd python
python3 -m maturin build --release --locked --out ../target/wheels
```

On macOS, copy `libricemath_activity_capi.dylib`. On Windows, copy `ricemath_activity_capi.dll`.
The wheel is in `target/wheels/`. Install it with `pip install`.

The gate step "Python: wheel build, install and replay" does this build offline.
It installs the wheel in a new virtual environment.
It checks that the compiled module `pyrmathactivity._native_pyo3` is in use.
Then it replays the fixtures through that module.
`.github/workflows/wheels.yml` builds the platform wheels with maturin-action.

## Status

`pyrmathactivity` is a Python 3.11+ package in `python/`. Its PyPI name is
`pyrmathactivity`. maturin builds one abi3 wheel per platform (`cp311-abi3-<platform>`). The wheel
uses the compiled pyo3 module `pyrmathactivity._native_pyo3`: `import pyrmathactivity` binds each
public function to it. The wheel also holds the ctypes layer, with the C library and its header
in `pyrmathactivity/_lib/`, as the fallback when the compiled module is not present (for example a
checkout with `PYTHONPATH=python`). It uses only the Python standard library at runtime.
All model and group parameters are caller inputs; no parameter database is included.

## Why ctypes

`ctypes` calls the same Rust core through the C library, keeping its numerical
results and stateless error details. No Python extension compiler or additional
runtime package is needed. The checkout supplies the generated C header and Python
signature file that the binding reads at import time; keep them with the package.
An installed wheel holds its own copy of the header.

## ctypes and pyo3 call overhead

Both bindings run the same Rust core and give equal bits. The difference is the cost of one
call. The ctypes layer converts each Python list into a C array, checks the status code and
reads the error detail in Python. The pyo3 module does this conversion in compiled code. For
small systems (2 to 3 components) the call overhead is most of the run time, so the pyo3
module is several times faster there; for large UNIFAC systems the model work dominates and the
two bindings are close. The measured numbers of the change that made the wheel switch are in its
commit message.

## Setup

From the repository root, build the C shared library offline:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-activity-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader tries, in order: `RICEMATH_ACTIVITY_LIB` (an explicit shared-library path,
used alone when set); the bundled `_lib/` copy next to `_native.py` in an installed wheel;
and the repository's `target/release/libricemath_activity_capi.so` on Linux,
`libricemath_activity_capi.dylib` on macOS, or `ricemath_activity_capi.dll` on Windows.
Set `PYTHONPATH=python` when running from the
repository root, or add that directory to your Python import path.
A load failure raises `LibraryNotFoundError`, with the explicit, bundled and repository paths.

## API

Unsuffixed numerical functions use f64 inputs and results. `_f32` functions narrow
inputs to f32, compute in f64 and round outputs to f32; Python represents both as
`float`. Signatures and argument order are in
[the type declarations](../python/pyrmathactivity/__init__.pyi).
Every function below maps to its listed C export; `_f32` uses the C `_f32` export,
except that both work-length helpers use the same integer C export.

Interaction tables are row-major, with zero diagonals; omitted `a`, `b`, `e`, `f`
arrays mean zero. `Interaction(n, a=(), b=(), e=(), f=())` describes
`((a + b/T) + e ln T) + f T`. `Groups(n, m, r, q, main, nu)` describes component
count, main-group count, subgroup volumes and areas, main-group indices and
component-major subgroup counts. Construction stores the inputs; native calls
validate them. See [the C guide](c-api.md) for units and input rules.

Numerical functions raise subclasses of `ActivityError`. Error instances carry
`status` (full C code), `kind` (`ErrorKind`), `kind_name`, `name` (core field),
`reason`, and `position` (zero-based C parameter position, or `None`). Optional
fields `expected`, `found`, `index`, `expected_value`, and `found_value` exist only
when the C detail flags mark them present. Error classes and all other public
exports are included in the table.

For functions with `out`, supply a mutable list of n entries, or n*n for `_dn`;
the return value is also a tuple of the output values. Binary logarithms and `_dx`
functions return two-element tuples. Scalars return `float`; work lengths return
`int`. Supply f64 scratch lists of at least n entries for Wilson and UNIQUAC,
2*n for NRTL, or `unifac_work_len(n, g)` for UNIFAC (g is the subgroup count).
UNIFAC Gibbs functions also need scratch. Scratch is per call.
Pressure functions return a scalar and update the caller's phase list (`y` for
bubble, `x` for dew); dew also takes an n-entry work list of the input precision.
The callback `ln_gamma(x, out)` writes all activity logarithms into `out` and
returns `None`. A callback exception is re-raised after the native call returns.

| Python name | C function or counterpart | Result / role |
|---|---|---|
| `Groups` | `rm_activity_groups` | Frozen group descriptor |
| `Interaction` | `rm_activity_interaction` | Frozen interaction descriptor |
| `LibraryNotFoundError` | `—` | OSError subclass for loading failures |
| `__version__` | `rm_activity_version` | Version string |
| `ActivityError` | `rm_activity_error_detail` | Base native exception |
| `ErrorKind` | `rm_activity_error_kind` | IntEnum of native error kinds |
| `InvalidInputError` | `invalid_input` | ActivityError and ValueError |
| `NoValueError` | `no_value` | ActivityError and ArithmeticError |
| `NotConvergedError` | `not_converged` | ActivityError and ArithmeticError |
| `NullPointerError` | `null_pointer` | ActivityError and ValueError |
| `PanicError` | `panic` | ActivityError |
| `UnknownError` | `unknown` | ActivityError |
| `BadStdDevError` | `bad_std_dev` | ActivityError and ValueError |
| `BadCorrelationError` | `bad_correlation` | ActivityError and ValueError |
| `UnavailableError` | `unavailable` | ActivityError and ArithmeticError |
| `NearLimitWarning` | `near_limit` | UserWarning |
| `UncertainResult` | `—` | Sequence of fields, with `unavailable` |
| `dhll_ln_gamma` | `rm_activity_dhll_ln_gamma` | float |
| `dhll_ln_gamma_f32` | `rm_activity_dhll_ln_gamma_f32` | float |
| `edh_ln_gamma` | `rm_activity_edh_ln_gamma` | float |
| `edh_ln_gamma_f32` | `rm_activity_edh_ln_gamma_f32` | float |
| `davies_ln_gamma` | `rm_activity_davies_ln_gamma` | float |
| `davies_ln_gamma_f32` | `rm_activity_davies_ln_gamma_f32` | float |
| `pitzer_ln_gamma` | `rm_activity_pitzer_ln_gamma` | float |
| `pitzer_ln_gamma_f32` | `rm_activity_pitzer_ln_gamma_f32` | float |
| `pitzer_osmotic_coefficient` | `rm_activity_pitzer_osmotic_coefficient` | float |
| `pitzer_osmotic_coefficient_f32` | `rm_activity_pitzer_osmotic_coefficient_f32` | float |
| `margules_ln_gamma` | `rm_activity_margules_ln_gamma` | tuple[float, ...] |
| `margules_ln_gamma_f32` | `rm_activity_margules_ln_gamma_f32` | tuple[float, ...] |
| `margules_gibbs_excess` | `rm_activity_margules_gibbs_excess` | float |
| `margules_gibbs_excess_f32` | `rm_activity_margules_gibbs_excess_f32` | float |
| `van_laar_ln_gamma` | `rm_activity_van_laar_ln_gamma` | tuple[float, ...] |
| `van_laar_ln_gamma_f32` | `rm_activity_van_laar_ln_gamma_f32` | tuple[float, ...] |
| `van_laar_gibbs_excess` | `rm_activity_van_laar_gibbs_excess` | float |
| `van_laar_gibbs_excess_f32` | `rm_activity_van_laar_gibbs_excess_f32` | float |
| `margules_ln_gamma_dx` | `rm_activity_margules_ln_gamma_dx` | tuple[float, ...] |
| `margules_ln_gamma_dx_f32` | `rm_activity_margules_ln_gamma_dx_f32` | tuple[float, ...] |
| `margules_stability` | `rm_activity_margules_stability` | float |
| `margules_stability_f32` | `rm_activity_margules_stability_f32` | float |
| `van_laar_ln_gamma_dx` | `rm_activity_van_laar_ln_gamma_dx` | tuple[float, ...] |
| `van_laar_ln_gamma_dx_f32` | `rm_activity_van_laar_ln_gamma_dx_f32` | tuple[float, ...] |
| `van_laar_stability` | `rm_activity_van_laar_stability` | float |
| `van_laar_stability_f32` | `rm_activity_van_laar_stability_f32` | float |
| `nrtl_ln_gamma_dn` | `rm_activity_nrtl_ln_gamma_dn` | tuple[float, ...] |
| `nrtl_ln_gamma_dn_f32` | `rm_activity_nrtl_ln_gamma_dn_f32` | tuple[float, ...] |
| `nrtl_ln_gamma` | `rm_activity_nrtl_ln_gamma` | tuple[float, ...] |
| `nrtl_ln_gamma_f32` | `rm_activity_nrtl_ln_gamma_f32` | tuple[float, ...] |
| `nrtl_gibbs_excess` | `rm_activity_nrtl_gibbs_excess` | float |
| `nrtl_gibbs_excess_f32` | `rm_activity_nrtl_gibbs_excess_f32` | float |
| `regular_ln_gamma` | `rm_activity_regular_ln_gamma` | tuple[float, ...] |
| `regular_ln_gamma_f32` | `rm_activity_regular_ln_gamma_f32` | tuple[float, ...] |
| `regular_gibbs_excess` | `rm_activity_regular_gibbs_excess` | float |
| `regular_gibbs_excess_f32` | `rm_activity_regular_gibbs_excess_f32` | float |
| `regular_flory_huggins_ln_gamma` | `rm_activity_regular_flory_huggins_ln_gamma` | tuple[float, ...] |
| `regular_flory_huggins_ln_gamma_f32` | `rm_activity_regular_flory_huggins_ln_gamma_f32` | tuple[float, ...] |
| `regular_flory_huggins_gibbs_excess` | `rm_activity_regular_flory_huggins_gibbs_excess` | float |
| `regular_flory_huggins_gibbs_excess_f32` | `rm_activity_regular_flory_huggins_gibbs_excess_f32` | float |
| `regular_ln_gamma_dn` | `rm_activity_regular_ln_gamma_dn` | tuple[float, ...] |
| `regular_ln_gamma_dn_f32` | `rm_activity_regular_ln_gamma_dn_f32` | tuple[float, ...] |
| `regular_flory_huggins_ln_gamma_dn` | `rm_activity_regular_flory_huggins_ln_gamma_dn` | tuple[float, ...] |
| `regular_flory_huggins_ln_gamma_dn_f32` | `rm_activity_regular_flory_huggins_ln_gamma_dn_f32` | tuple[float, ...] |
| `unifac_work_len` | `rm_activity_unifac_work_len` | int (scratch entry count) |
| `unifac_work_len_f32` | `rm_activity_unifac_work_len` | int (scratch entry count) |
| `unifac_ln_gamma` | `rm_activity_unifac_ln_gamma` | tuple[float, ...] |
| `unifac_ln_gamma_f32` | `rm_activity_unifac_ln_gamma_f32` | tuple[float, ...] |
| `unifac_gibbs_excess` | `rm_activity_unifac_gibbs_excess` | float |
| `unifac_gibbs_excess_f32` | `rm_activity_unifac_gibbs_excess_f32` | float |
| `unifac_ln_gamma_dt` | `rm_activity_unifac_ln_gamma_dt` | tuple[float, ...] |
| `unifac_ln_gamma_dt_f32` | `rm_activity_unifac_ln_gamma_dt_f32` | tuple[float, ...] |
| `unifac_ln_gamma_dn` | `rm_activity_unifac_ln_gamma_dn` | tuple[float, ...] |
| `unifac_ln_gamma_dn_f32` | `rm_activity_unifac_ln_gamma_dn_f32` | tuple[float, ...] |
| `unifac_excess_enthalpy` | `rm_activity_unifac_excess_enthalpy` | float |
| `unifac_excess_enthalpy_f32` | `rm_activity_unifac_excess_enthalpy_f32` | float |
| `unifac_dortmund_ln_gamma_dt` | `rm_activity_unifac_dortmund_ln_gamma_dt` | tuple[float, ...] |
| `unifac_dortmund_ln_gamma_dt_f32` | `rm_activity_unifac_dortmund_ln_gamma_dt_f32` | tuple[float, ...] |
| `unifac_dortmund_ln_gamma_dn` | `rm_activity_unifac_dortmund_ln_gamma_dn` | tuple[float, ...] |
| `unifac_dortmund_ln_gamma_dn_f32` | `rm_activity_unifac_dortmund_ln_gamma_dn_f32` | tuple[float, ...] |
| `unifac_dortmund_excess_enthalpy` | `rm_activity_unifac_dortmund_excess_enthalpy` | float |
| `unifac_dortmund_excess_enthalpy_f32` | `rm_activity_unifac_dortmund_excess_enthalpy_f32` | float |
| `unifac_dt_work_len` | `rm_activity_unifac_dt_work_len` | int (scratch entry count) |
| `unifac_dt_work_len_f32` | `rm_activity_unifac_dt_work_len` | int (scratch entry count) |
| `unifac_dn_work_len` | `rm_activity_unifac_dn_work_len` | int (scratch entry count) |
| `unifac_dn_work_len_f32` | `rm_activity_unifac_dn_work_len` | int (scratch entry count) |
| `unifac_dortmund_ln_gamma` | `rm_activity_unifac_dortmund_ln_gamma` | tuple[float, ...] |
| `unifac_dortmund_ln_gamma_f32` | `rm_activity_unifac_dortmund_ln_gamma_f32` | tuple[float, ...] |
| `unifac_dortmund_gibbs_excess` | `rm_activity_unifac_dortmund_gibbs_excess` | float |
| `unifac_dortmund_gibbs_excess_f32` | `rm_activity_unifac_dortmund_gibbs_excess_f32` | float |
| `uniquac_ln_gamma` | `rm_activity_uniquac_ln_gamma` | tuple[float, ...] |
| `uniquac_ln_gamma_f32` | `rm_activity_uniquac_ln_gamma_f32` | tuple[float, ...] |
| `uniquac_ln_gamma_dn` | `rm_activity_uniquac_ln_gamma_dn` | tuple[float, ...] |
| `uniquac_ln_gamma_dn_f32` | `rm_activity_uniquac_ln_gamma_dn_f32` | tuple[float, ...] |
| `uniquac_gibbs_excess` | `rm_activity_uniquac_gibbs_excess` | float |
| `uniquac_gibbs_excess_f32` | `rm_activity_uniquac_gibbs_excess_f32` | float |
| `bubble_pressure` | `rm_activity_bubble_pressure` | float |
| `bubble_pressure_f32` | `rm_activity_bubble_pressure_f32` | float |
| `dew_pressure` | `rm_activity_dew_pressure` | float |
| `dew_pressure_f32` | `rm_activity_dew_pressure_f32` | float |
| `wilson_ln_gamma` | `rm_activity_wilson_ln_gamma` | tuple[float, ...] |
| `wilson_ln_gamma_f32` | `rm_activity_wilson_ln_gamma_f32` | tuple[float, ...] |
| `wilson_gibbs_excess` | `rm_activity_wilson_gibbs_excess` | float |
| `wilson_gibbs_excess_f32` | `rm_activity_wilson_gibbs_excess_f32` | float |
| `wilson_ln_gamma_dn` | `rm_activity_wilson_ln_gamma_dn` | tuple[float, ...] |
| `wilson_ln_gamma_dn_f32` | `rm_activity_wilson_ln_gamma_dn_f32` | tuple[float, ...] |
| `wilson_ln_gamma_dt` | `rm_activity_wilson_ln_gamma_dt` | tuple[float, ...] |
| `wilson_ln_gamma_dt_f32` | `rm_activity_wilson_ln_gamma_dt_f32` | tuple[float, ...] |
| `wilson_excess_enthalpy` | `rm_activity_wilson_excess_enthalpy` | float |
| `wilson_excess_enthalpy_f32` | `rm_activity_wilson_excess_enthalpy_f32` | float |
| `nrtl_ln_gamma_dt` | `rm_activity_nrtl_ln_gamma_dt` | tuple[float, ...] |
| `nrtl_ln_gamma_dt_f32` | `rm_activity_nrtl_ln_gamma_dt_f32` | tuple[float, ...] |
| `nrtl_excess_enthalpy` | `rm_activity_nrtl_excess_enthalpy` | float |
| `nrtl_excess_enthalpy_f32` | `rm_activity_nrtl_excess_enthalpy_f32` | float |
| `uniquac_ln_gamma_dt` | `rm_activity_uniquac_ln_gamma_dt` | tuple[float, ...] |
| `uniquac_ln_gamma_dt_f32` | `rm_activity_uniquac_ln_gamma_dt_f32` | tuple[float, ...] |
| `uniquac_excess_enthalpy` | `rm_activity_uniquac_excess_enthalpy` | float |
| `uniquac_excess_enthalpy_f32` | `rm_activity_uniquac_excess_enthalpy_f32` | float |

## Threads

The C library has no state and stores no error between calls. Every Python call
creates its own native detail struct, coefficient storage and scratch buffers.
`ctypes.CDLL` releases the Python lock during native calls; Python callbacks
reacquire it. Independent calls can run from `ThreadPoolExecutor` workers.
Give each call its own mutable input, output and work lists; callbacks must also
manage any shared state themselves.

`python/tests/test_threads.py::test_threads_equal_serial_bits` uses eight workers
to run every R row from `RICEMATH_ACTIVITY_RESULTS` four times. It compares each
result and output buffer bit for bit with a serial run, and each error's class,
status and name. Both precisions, all functions and error cases are covered,
with a 20-second limit.

## Equal bits

The binding calls the C exports instead of reimplementing model equations.
`python/tests/test_replay.py` checks every native replay row against Rust result
bits, error kind and core field. f32 results widen exactly to Python float before
comparison; f32 arguments are narrowed before computation. This is equality with
the core on the same build, not a claim of exact mathematical answers for every
input. See [the validation routes](../PLAN.md#sources-and-validation-routes).

## Example

[python/examples/example.py](../python/examples/example.py) prints the same lines
and formats as [the C example](../capi/examples/example.c), using illustrative
caller parameters. `python/tests/test_example.py` runs it in a subprocess and
compares its output with this block and the block in [c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->
```text
wilson ln_gamma: 0.496196803656591 0.208491312550862
wilson gibbs_excess: 0.323573508993153
margules ln_gamma: 0.4704 0.1224
regular ln_gamma: 0.563776664262778 0.125283703169506
wilson gibbs_excess_f32: 0.323573
error: 513 kind=1 invalid_input position=1 field=t
```

## Uncertain numbers

Plain calls do not change: same signature, same result bits, no new dependency. A function of the
scalar groups (Margules, Van Laar, Debye-Hueckel forms, Davies, Pitzer) also takes a measured number
for any real input. A measured number is any object with the attributes `nominal` and `std_dev`
(for example `pyrmathuncertain.Uncertain`). The package does not import such a library.

```python
plain = activity.margules_ln_gamma(1.3, 0.7, 0.35)
measured = activity.margules_ln_gamma(Uncertain(1.3, 0.01), 0.7, 0.35)
```

The result is value + sum of g[i] * (x[i] - x[i].nominal), made with the operators of your objects, so
the correlation of inputs that you use in more than one call is kept. When the type has a
`covariance(other)` method, its correlation of two inputs is passed to the C function. A nominal value
within 2 standard deviations of a limit gives the result and a `NearLimitWarning` that names the input.
A field that is unavailable is `None`; the result has `unavailable`, which maps the field name to the
reason. A negative, infinite or NaN `std_dev` raises `BadStdDevError`. Integer-valued inputs (charges,
counts) take no uncertainty. Batch and array functions are not in scope.

## pyo3 module (python/pyo3)

`python/pyo3/` is a separate Cargo package (outside the root workspace, own `Cargo.lock`) that builds
the abi3 module `pyrmathactivity._native_pyo3` with a pinned pyo3, no unsafe code and no numpy. Its
exception classes equal those of `pyrmathactivity/_errors.py`; a crate error raises the class of the same
C status. The gate step "Python: pyo3 module build, clippy and tests" runs `python/pyo3/tests/`.

## Electrolyte models

`dhll_ln_gamma`, `edh_ln_gamma`, `davies_ln_gamma`, `pitzer_ln_gamma` and
`pitzer_osmotic_coefficient` are available in f64 and `_f32` forms in both bindings.
Like Wilson, the pyo3 module exposes these functions through its shared ctypes registration.
The activity logarithms and osmotic coefficient are scalar Python floats.
Ionic strength and molality are in mol/kg of solvent; logarithms are natural.
The Pitzer arguments are flattened in C order; no salt object is needed.
See the [Python function entries](../python/README.md#dhll_ln_gamma) for inputs,
units, limits, errors and checked examples for each function.
