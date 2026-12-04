# MATLAB and Octave functions

## Status

The `ricemath.activity` functions are not published. They call the Rust core through
one MEX gateway and the C library. Model and group parameters are caller inputs;
no parameter database is included. The Octave binary package requires Octave 8 or
newer and a compatible host architecture and Octave MEX ABI.

## Build with Octave

From the repository root, use the gate's Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-activity-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_activity_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_activity_mex.mex
```

In Octave, add absolute paths so running a script from another folder also works:

```octave
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'pkg'));
run(fullfile(root, 'matlab', 'examples', 'example.m'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target', 'matlab', 'ricemath_activity_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-activity');
ricemath.activity.version()
```

`build_pkg(out_dir, mex_file)` returns the absolute archive path. Choose an output
folder outside the checkout. It stages the runtime `.m` files from `matlab/src`,
the generated `+ricemath` namespace, and the compiled gateway in `inst/`. It copies
`DESCRIPTION` and both licence files, supplies the mandatory `COPYING` from the MIT
licence, and writes `INDEX` from `python3 -I tools/matlab/gen_mex.py --list` plus
`version`. Staging is removed on exit. Only the tarball remains in `out_dir`;
package construction never writes into the checkout. Python 3 is needed to build
the archive, but is not needed to use the installed package. Rebuild the gateway
and archive for a different host or incompatible Octave ABI.

## Build with MATLAB

Build the C static library with the cargo command above. On Linux, from MATLAB at
the repository root, use:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_activity_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_activity_mex');
addpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
        fullfile(pwd(), 'target', 'matlab'));
```

MATLAB and its compiler setup require the owner's MATLAB licence. The gate has no
MATLAB licence and does not run this command. Under decision D54, MATLAB `checkcode`
is an owner step; the gate uses miss_hit and Octave. The Octave package builder
uses Octave functions; MATLAB users use the source paths and their MATLAB MEX.

## API

Prefix every MATLAB call below with `ricemath.activity.`. C names have the prefix
`rm_activity_`. Every numerical function except `unifac_work_len` has both the
listed double C export and its `_f32` export. MATLAB selects the latter when any
numeric input, including a nested model field, is `single`; otherwise it uses
double. Work lengths are returned as double. Integer model sizes/counts are
whole numeric values. Sparse and complex inputs are rejected.

Binary scalar arguments accept arrays with scalar broadcasting; nonscalar shapes
must agree, and outputs keep that shape. Model compositions are real vectors;
activity vectors and flattened derivative matrices are column vectors. The MEX
allocates output and scratch buffers, so callers do not pass C pointers, lengths
or work arrays. Derivative matrices retain C row-major order: element `(i,j)` is
at `(i-1)*n+j` in the output vector.

| Function | C export | MATLAB call arguments | Result fields / outputs |
|---|---|---|---|
| `bubble_pressure` | `rm_activity_bubble_pressure` | `bubble_pressure(psat, x, ln_gamma)` | pressure, phase fractions (`y` for bubble; `x` for dew) |
| `dew_pressure` | `rm_activity_dew_pressure` | `dew_pressure(psat, y, ln_gamma)` | pressure, phase fractions (`y` for bubble; `x` for dew) |
| `margules_gibbs_excess` | `rm_activity_margules_gibbs_excess` | `margules_gibbs_excess(a12, a21, x1)` | dimensionless gE/(RT) |
| `margules_ln_gamma` | `rm_activity_margules_ln_gamma` | `margules_ln_gamma(a12, a21, x1)` | component 1, component 2 (separate arrays) |
| `margules_ln_gamma_dx` | `rm_activity_margules_ln_gamma_dx` | `margules_ln_gamma_dx(a12, a21, x1)` | component 1, component 2 (separate arrays) |
| `margules_stability` | `rm_activity_margules_stability` | `margules_stability(a12, a21, x1)` | dimensionless stability D |
| `nrtl_gibbs_excess` | `rm_activity_nrtl_gibbs_excess` | `nrtl_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `nrtl_ln_gamma` | `rm_activity_nrtl_ln_gamma` | `nrtl_ln_gamma(model, t, x)` | n activity logarithms |
| `nrtl_ln_gamma_dn` | `rm_activity_nrtl_ln_gamma_dn` | `nrtl_ln_gamma_dn(model, t, x)` | n*n derivatives, row-major vector |
| `regular_flory_huggins_gibbs_excess` | `rm_activity_regular_flory_huggins_gibbs_excess` | `regular_flory_huggins_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `regular_flory_huggins_ln_gamma` | `rm_activity_regular_flory_huggins_ln_gamma` | `regular_flory_huggins_ln_gamma(model, t, x)` | n activity logarithms |
| `regular_flory_huggins_ln_gamma_dn` | `rm_activity_regular_flory_huggins_ln_gamma_dn` | `regular_flory_huggins_ln_gamma_dn(model, t, x)` | n*n derivatives, row-major vector |
| `regular_gibbs_excess` | `rm_activity_regular_gibbs_excess` | `regular_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `regular_ln_gamma` | `rm_activity_regular_ln_gamma` | `regular_ln_gamma(model, t, x)` | n activity logarithms |
| `regular_ln_gamma_dn` | `rm_activity_regular_ln_gamma_dn` | `regular_ln_gamma_dn(model, t, x)` | n*n derivatives, row-major vector |
| `unifac_dortmund_gibbs_excess` | `rm_activity_unifac_dortmund_gibbs_excess` | `unifac_dortmund_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `unifac_dortmund_ln_gamma` | `rm_activity_unifac_dortmund_ln_gamma` | `unifac_dortmund_ln_gamma(model, t, x)` | n activity logarithms |
| `unifac_gibbs_excess` | `rm_activity_unifac_gibbs_excess` | `unifac_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `unifac_ln_gamma` | `rm_activity_unifac_ln_gamma` | `unifac_ln_gamma(model, t, x)` | n activity logarithms |
| `unifac_work_len` | `rm_activity_unifac_work_len` | `unifac_work_len(n, g)` | scratch entry count |
| `uniquac_gibbs_excess` | `rm_activity_uniquac_gibbs_excess` | `uniquac_gibbs_excess(model, t, x)` | dimensionless gE/(RT) |
| `uniquac_ln_gamma` | `rm_activity_uniquac_ln_gamma` | `uniquac_ln_gamma(model, t, x)` | n activity logarithms |
| `uniquac_ln_gamma_dn` | `rm_activity_uniquac_ln_gamma_dn` | `uniquac_ln_gamma_dn(model, t, x)` | n*n derivatives, row-major vector |
| `van_laar_gibbs_excess` | `rm_activity_van_laar_gibbs_excess` | `van_laar_gibbs_excess(a12, a21, x1)` | dimensionless gE/(RT) |
| `van_laar_ln_gamma` | `rm_activity_van_laar_ln_gamma` | `van_laar_ln_gamma(a12, a21, x1)` | component 1, component 2 (separate arrays) |
| `van_laar_ln_gamma_dx` | `rm_activity_van_laar_ln_gamma_dx` | `van_laar_ln_gamma_dx(a12, a21, x1)` | component 1, component 2 (separate arrays) |
| `van_laar_stability` | `rm_activity_van_laar_stability` | `van_laar_stability(a12, a21, x1)` | dimensionless stability D |
| `version` | `rm_activity_version` | `version()` | character vector |
| `wilson_gibbs_excess` | `rm_activity_wilson_gibbs_excess` | `wilson_gibbs_excess(lambda, t, x)` | dimensionless gE/(RT) |
| `wilson_ln_gamma` | `rm_activity_wilson_ln_gamma` | `wilson_ln_gamma(lambda, t, x)` | n activity logarithms |

Interactions are scalar structs with fields `n`, `a`, `b`, `e`, `f`; tables are
row-major vectors of length n*n, or empty to mean zero, with zero diagonals.
`lambda` is a Wilson interaction. NRTL `model` contains `tau` (interaction) and
`alpha`; UNIQUAC contains `tau`, `r`, `q`; regular solution contains `v`, `delta`.
UNIFAC contains `groups`, `psi` (interaction over main groups). `groups` contains
`n`, `m`, `r`, `q`, `main`, `nu`, where `main` uses zero-based group indices and
`nu` is component-major. See [the C API](c-api.md) for field lengths, units and
validation. In particular, t is in K, x and y are nonnegative mole amounts with a
positive finite sum, binary x1 is in [0,1], and psat uses one common pressure unit.
Pressure callbacks accept a composition column vector and return one real activity
logarithm per component; their original exceptions are rethrown after C returns.

Ordinary outputs throw on a C error. Request one extra final output to obtain an
error struct instead: `[value, err] = ricemath.activity.wilson_gibbs_excess(...)`.
For functions with two normal outputs use `[first, second, err]`, for example
binary activity logarithms or pressure and fractions. On success `err` is empty;
on failure every numerical output is empty. `version()` has no error output.
Shape/type validation and callback exceptions still throw in either form.

An error has `status` (full C code), `kind_name`, `field` (core field), `reason`
and `message`. Optional fields `expected`, `found`, `index` are uint64;
`expected_value`, `found_value` are double. A field exists only when its C detail
bit is set. `status = kind + 256*(position+1)` when a zero-based C parameter
position applies; otherwise it is just the kind. Exceptions use identifiers
`ricemath:activity:invalid_input`, `ricemath:activity:no_value`,
`ricemath:activity:not_converged`, `ricemath:activity:null_pointer`,
`ricemath:activity:panic`, `ricemath:activity:unknown_error`; callback validation
uses `ricemath:activity:callback`. Details are per call, with no saved error state.

## Bits

Both precisions compute in f64 inside the Rust core, using libm, and round at the
end. Single inputs are first narrowed to f32. The gateway returns the C export's
bits; it does not implement separate model equations. The fixture replay compares
hexadecimal results, error codes and detail fields against Rust export results
for both precisions, including bubble/dew callbacks. No published parameters are
shipped. Example numbers below are illustrative caller inputs.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout. Its MATLAB steps check generated
files with `python3 -I tools/matlab/gen_mex.py --check`, run `mh_style matlab`,
`mh_lint matlab`, `mh_metric --ci matlab`, lint the C gateway, build the MEX, and
run every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`. Missing optional
tools print SKIPPED. The replay reads generated fixtures and the Rust export
results produced by the gate. Existing shape, callback and error tests also run.
A lint exception must use `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`.

`test_docs.m` checks that the following MATLAB block equals the example script,
runs it with `evalc`, compares output line by line, and checks API coverage. It
also changes a documented output line in memory to test the line diagnostic.
`test_pkg.m` builds, installs locally, loads, calls and uninstalls the binary
package in a separate Octave process with a temporary prefix and package list.
It removes temporary folders with `onCleanup` and verifies that the loaded MEX
comes from the temporary installation. These tests require no network access.

## Example

Run [matlab/examples/example.m](../matlab/examples/example.m) after setup:

```matlab
% EXAMPLE Caller-supplied illustrative parameters; no parameter database.
% Copyright (c) 2026 Kevin J. Rice
lambda = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
lg = ricemath.activity.wilson_ln_gamma(lambda, 350, [0.4 0.6]);
fprintf('Wilson ln gamma: %.12g %.12g\n', lg(1), lg(2));
ge = ricemath.activity.margules_gibbs_excess(1.2, 0.8, 0.4);
fprintf('Margules gE/(RT): %.12g\n', ge);
regular = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
ge = ricemath.activity.regular_gibbs_excess(regular, 350, [0.4 0.6]);
fprintf('Regular gE/(RT): %.12g\n', ge);
[p, y] = ricemath.activity.bubble_pressure([2 3], [0.4 0.6], @(x) zeros(size(x)));
fprintf('Bubble pressure: %.12g; vapor: %.12g %.12g\n', p, y(1), y(2));
[value, err] = ricemath.activity.wilson_gibbs_excess(lambda, 0, [0.4 0.6]);
fprintf('Error: %.12g %s (%s); empty result: %.12g\n', ...
        err.status, err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
Wilson ln gamma: 0.0221426408085 0.0130623574013
Margules gE/(RT): 0.2496
Regular gE/(RT): 0.0685155921474
Bubble pressure: 2.6; vapor: 0.307692307692 0.692307692308
Error: 513 invalid_input (t); empty result: 1
```
