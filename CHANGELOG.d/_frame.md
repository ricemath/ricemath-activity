- C library: the shared library names itself (`libricemath_activity_capi.so` on Linux, `@rpath/libricemath_activity_capi.dylib` on macOS), so a program finds it where it is installed, not in the build folder. The release checks the name and runs the library from a folder with no build folder.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation; the Languages line links to them, and `tools/gate.sh` has a step for each language.
- Build: the crate builds with the minimum Rust version of Cargo.toml (1.85): `batch/kernel.rs` no longer uses a let chain; the gate runs `cargo check --lib` with that toolchain (a missing toolchain is reported as not run, and is a fault when CI=true).
# Changelog
- Performance: the batch functions write each result in place (no 64-result staging array) and test for SIMD once per call; the scalar kernel is about 1.2 times the plain loop instead of 2 times. The AVX2 kernels were slower than the scalar kernel and are removed (`batch_kernel` returns `scalar` on x86-64); the NEON kernels stay. Public functions and bits are unchanged.
- Licence: `NOTICE` has the licence text of each crate that a compiled package (wheel, npm package, C archive) contains, written by `tools/third_party_notices.py --write` and checked by the gate with `--check`; `libm` is MIT only in `NOTICE`. The wheel carries `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` (`license-files`); the npm package and the C archive carry the same `NOTICE`.
- Gate and CI: the gate and `release-ci.yml` test the unpacked crate package (no python3, node or git); the package leaves out the tests of the repository: ada_unifac_coverage, benchmarks_doc, bibliography, guide_uncertainty_doc, readme_for_users, uncertain_ada_cobol, uncertain_reference_go, validation_report_coverage (and sverif and its data); they still run in tools/gate.sh.
- Rust API change (for release 0.2.0; the package version is not changed): `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` of `ricemath_activity::uncertain` are now the shared types of ricemath-core (`ricemath_core::measured`), which all ricemath libraries share; `Fraction` is exported there too, for `Measured::from_fraction`. `Measured::new` returns the shared `UncertainError`, which converts with `?` into the local `UncertainError` with the same text. `Measured` has no public fields (use `value()` and `std_dev()`). The local `Float` trait has `MeasuredFloat` as a supertrait. No result, warning or error text of any function changed.
- Build: Fortran module files (`fortran/**/*.mod`, `*.smod`) are no longer tracked; the gate's scratch-or-build check refuses them, and `.gitignore` ignores them. `fpm` writes them under `fortran/build/`. `go/go.mod` still passes.
- Gate: the Ada AUnit step adds the `gpr` folders to `GPR_PROJECT_PATH`, builds in a clean folder, fails and names the missing tool (gprbuild or AUnit) instead of printing SKIPPED, keeps the exit status of the runner and prints the count of tests that ran; no Ada library result changed.
- Tests: `interaction_new_rejects_a_dimension_whose_square_overflows` in `tests/sverif.rs` builds the 2^32 + 1 case with a checked `usize::try_from`, so the test compiles and runs on 32-bit computers (the case is left out there, the `usize::MAX` case stays).

- Fix: `Interaction::new` (Rust, C, Go, Ada and the other bindings) returns InvalidInput named `n` when `n * n` overflows, instead of panicking or accepting a table of the wrong size; closes sverif finding F4.
- C library, Python, Java and C#: `unifac_ln_gamma_dt`, `unifac_ln_gamma_dn`, `unifac_excess_enthalpy` and the three Dortmund forms, each in f64 and f32, with `unifac_dt_work_len` and `unifac_dn_work_len`, tested against `tests/data/unifac_derivatives.tsv`. Perl, MATLAB, R, Fortran, COBOL and the Excel add-in are open.
- Go, Ada, JavaScript (wasm) and the Excel add-in: the same six UNIFAC derivative and excess enthalpy functions, tested against `tests/data/unifac_derivatives.tsv`; Excel offers them over the JavaScript package.
- Ada: `Unifac_Coverage_Tests` reads `capi/include/ricemath_activity.h` and fails, naming the function, when a UNIFAC function is missing from `Ricemath_Activity.Unifac`.
- Ada: add `Unifac_Ln_Gamma`, `Unifac_Gibbs_Excess`, `Dortmund_Ln_Gamma` and `Dortmund_Gibbs_Excess` in `Ricemath_Activity.Unifac`; a test in `ada/tests/unifac_coverage_tests.adb` fails when a UNIFAC function of the C header has no Ada function.
- Python: `wheels.yml` builds a source package that needs no built C library (the pyo3 module holds the C functions) and wheels for free-threaded Python 3.14t; both are uploaded as `extra-` artifacts and are not published.
- Excel add-in and Excel XLL: `bubble_pressure` and `dew_pressure` need a callback and have no cell form; both user pages name them with the reason, and a test checks the pages and that no custom function or UDF exists for them.
- C archives: add Windows on ARM64 and x86-64-v3 and x86-64-v4 archives for Linux and Windows, built without fused multiply-add and replayed against the baseline results.
- Ada and COBOL: `Measured` overloads in `Ricemath_Activity.Uncertain` and `-U` copybook entries for the in-scope functions, calling the C `_propagate` functions; a test replays `tests/data/uncertain_reference.tsv` and fails when a function has no uncertain form.
- C archives: include `ricemath_activity_uncertain.h` next to `ricemath_activity.h`, so C users of the release archive can call the uncertainty functions.
- Python, Perl and R: add Wilson, NRTL and UNIQUAC temperature derivatives and excess enthalpy, and the Wilson composition derivative, with tests against the reference files and user pages.
- C#: `Measured` and `UncertainResult` and overloads of the same name for the in-scope functions, calling the C `_propagate` functions; error kinds `BadStdDev`, `BadCorrelation` and `Unavailable`.
- Excel XLL: add ACTIVITY.WILSON_LN_GAMMA_DN, WILSON_LN_GAMMA_DT, WILSON_EXCESS_ENTHALPY, NRTL_LN_GAMMA_DT, NRTL_EXCESS_ENTHALPY, UNIQUAC_LN_GAMMA_DT and UNIQUAC_EXCESS_ENTHALPY, with a harness check against tests/data.
- Java: `Measured` and `MeasuredResult` records and overloads of the same name for the in-scope functions, calling the C `_propagate` functions.

- Add C, Java and MATLAB/Octave bindings for Wilson, NRTL and UNIQUAC temperature derivatives and excess enthalpy, and Wilson composition derivatives.


- Rust: add Wilson/NRTL/UNIQUAC temperature derivatives and excess enthalpy, plus Wilson composition derivatives; group-model continuation documented.

- Python and R: the scalar functions accept numbers with an uncertainty (`nominal`, `std_dev`) under the same name; plain calls are unchanged.

## Unreleased

<!-- parts -->
- CI: the `gate` workflow runs on push only to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches no longer start a GitHub gate run per push.

- C#: NuGet package `RiceMath.Activity` built and tested by `csharp/pack.sh` (the C library in `runtimes/<rid>/native/` for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64; win-arm64 is not built). `.github/workflows/nuget.yml` builds and tests it and uploads the artifact `nuget-package`; it publishes nothing, the repository ricemath/ricemath-publish uploads. The gate runs `bash csharp/pack.sh`.

- Perl and MATLAB: the Margules, van Laar and electrolyte functions accept a record `{ value, std_dev }` for a measured input (Perl hash, MATLAB scalar struct); plain calls do not change. The MEX gateway has new `_u` entries made by `tools/matlab/gen_mex.py`.

- Tests and docs for uncertain numbers (no library change): `tests/plain_api_unchanged.rs` pins the plain signatures, the C header functions and result bits; `docs/uncertainty-scope.md` lists the functions, limits and seams; `benches/plain_calls.rs` times single calls.

- Go: native temperature derivatives, excess enthalpy and missing Wilson/UNIFAC/Dortmund amount derivatives, with independent reference replay and checked examples.

- Perl module: `dhll_ln_gamma`, `edh_ln_gamma`, `davies_ln_gamma`, `pitzer_ln_gamma` and `pitzer_osmotic_coefficient`, each in f64 and f32, with `perl/t/04-electrolyte.t` against `tests/data/electrolyte.tsv` and a section in `docs/perl.md`.
- Native Ada electrolyte package: Debye-Hueckel limiting and extended laws, Davies, and one-salt Pitzer activity and osmotic coefficients for Float and Long_Float, with checked examples.
- Python ctypes and pyo3: add `dhll_ln_gamma`, `edh_ln_gamma`, `davies_ln_gamma`, `pitzer_ln_gamma` and `pitzer_osmotic_coefficient`, each in f64 and f32, with checked examples and reference-data tests.
- Cargo feature `simd` (off by default): AVX2 kernels of the four batch functions with a run-time processor check, bit-identical to the scalar kernels; `batch::force_scalar_kernel` test hook.
- Cargo feature `simd`: NEON kernels (ARM64, 2 lanes of f64, no fused multiply-add), bit-identical to the scalar kernels; gate step runs clippy and the batch tests under qemu-aarch64, or prints one SKIPPED line.
- pyo3 package `python/pyo3/` (module `pyrmathactivity._native_pyo3`, abi3-py311, pinned pyo3, exception classes equal to `_errors.py`, gate build and tests, not published).
- Python package `python/` (ctypes, equal-bit fixture replay and thread tests, checked example, `docs/python.md`, not published; no wheel).
- C library `capi/` (18 model functions in f64 and f32, with the bits of the Rust result, and unifac_work_len, stateless error codes with optional caller-owned error details, generated header `capi/include/ricemath_activity.h`, `no_std` static library, not published).
- WebAssembly module and JavaScript wrapper `wasm/` (29 functions in f64 and f32, types, fixture replay and example run by the gate, `docs/wasm.md`, not published).
- WebAssembly, JavaScript and the Excel add-in: `nrtl_excess_enthalpy`, `nrtl_ln_gamma_dt`, `uniquac_excess_enthalpy`, `uniquac_ln_gamma_dt`, `wilson_excess_enthalpy`, `wilson_ln_gamma_dn` and `wilson_ln_gamma_dt` (docs/excel.md has the pages).

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch`: `margules_ln_gamma_batch`, `margules_gibbs_excess_batch`, `van_laar_ln_gamma_batch` and `van_laar_gibbs_excess_batch` compute many mixtures in one call. Each result has the same bits and the same error as one call of the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
- No change to the other functions or their results.
- Python package `pyrmathactivity` 0.1.2: no change to the functions or their results.

## 0.1.0 (not yet published)

- Shared API: `Float` for f32 and f64 (computation in f64), `Error`, `Interaction`, `Groups`,
  `GAS_CONSTANT`; no_std, no allocation, no unsafe code, libm as the only dependency.
- Wilson: `wilson_ln_gamma`, `wilson_gibbs_excess`.
- NRTL: `nrtl_ln_gamma`, `nrtl_gibbs_excess`.
- UNIQUAC: `uniquac_ln_gamma`, `uniquac_gibbs_excess`.
- Original UNIFAC: `unifac_ln_gamma`, `unifac_gibbs_excess`, scratch helper `unifac_work_len`.
- Dortmund UNIFAC: `unifac_dortmund_ln_gamma`, `unifac_dortmund_gibbs_excess`.
- Regular solution: `regular_ln_gamma`, `regular_gibbs_excess`,
  `regular_flory_huggins_ln_gamma`, `regular_flory_huggins_gibbs_excess`.
- Binary models: `margules_ln_gamma`, `margules_gibbs_excess`, `van_laar_ln_gamma`,
  `van_laar_gibbs_excess`.
- Modified Raoult law: `bubble_pressure`, `dew_pressure`.
- Root re-exports, specs and route O/S/P validation for all 20 model functions and both float types.
  The gate compares `docs/validation-report.json` against the measured report; README and PLAN
  show its largest normalized route O errors.
- Owner release checklist; version 0.1.0 with `publish = false` retained. No parameter tables.

- Go: `U` functions (one `Measured` per input) and `Propagate` functions (slices, correlation matrix, gradient) for the Margules, van Laar, Debye-Hueckel and Pitzer functions in scope, replaying `tests/data/uncertain_reference.tsv`; the plain calls do not change.
