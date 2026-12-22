# X66: liquid-liquid flash, electrolyte models, Lyngby UNIFAC, PSRK, gamma-phi (non-ideal vapor), t^2 form

Search of `src/` on 2026-12-15 by name (`liquid.liquid`, `electrolyte`, `lyngby`, `psrk`, `gamma.phi`,
`virial`, `fugacity`, `flash`, `t2`). The only hit is a doc line in `src/lib.rs:16` that says liquid-liquid
equilibrium is not covered. No function exists for any of the six.

| Function | Result | Evidence |
|---|---|---|
| Liquid-liquid flash | missing, left out | no code in `src/`; `PLAN.md` scope cut 3 ("Not in 0.1") and "Later" list |
| Electrolyte models | missing at the search; built 2026-12-16 (row ...-RS-3), see below | `src/electrolyte.rs`, `tests/electrolyte.rs` |
| Lyngby UNIFAC | missing, left out (not in task step 2) | `PLAN.md` scope cut 3; also needs a parameter table, licence not checked (`AGENTS.md` 1.4) |
| PSRK | missing, left out (not in task step 2) | same as Lyngby UNIFAC |
| Gamma-phi with non-ideal vapor | missing, left out | `PLAN.md` scope cut 3 |
| t^2 interaction form | missing, left out | `PLAN.md` scope cut 4: "a form with `t^2` or `1/t^2` terms is later" |

## Why liquid-liquid flash, gamma-phi and the t^2 form are not built (row ...-RS-1)

1. Each needs a new public function exported from `src/lib.rs` and a new module; `AGENTS.md` section 3.1
   forbids a row to edit `src/lib.rs`, `src/interaction.rs`, `tests/common/` and `tools/`.
2. Tests need independent reference values from mpmath. `tools/oracle/formulas.py` has no definition for
   them, a row may not edit `tools/` or `tests/fixtures/`, and no value may be typed by hand
   (`AGENTS.md` section 2). This offline run has no mpmath.
3. The task scope lists `src/` and this doc only; the fixture and `tools/` changes are outside it.

Row ...-RS-1 added no public function.

## Next step for the owner

A seed row that adds oracle definitions (LLE flash, gamma-phi with a virial vapor, `t^2` term of the
interaction form), regenerates fixtures and MANIFEST, and exports the modules in `src/lib.rs`; then one
function row per item.

## Lyngby UNIFAC and PSRK (row ...-RS-2, 2026-12-16)

Not built. Both stay missing. Reasons:

- A public function needs a new module and an export in `src/lib.rs`, and a test needs an mpmath fixture from `tools/oracle` and a MANIFEST entry. A function row may edit none of these (`AGENTS.md` section 3.1, section 2).
- Both methods need a group-interaction parameter table (Lyngby: temperature-dependent a, b, c; PSRK: its own a, b, c and group volumes). No table with a clear licence is in the repository, and this run is offline. No table is added; a caller must supply the parameters.
- Owner decision: the owner adds a seed row (oracle definitions, fixtures, MANIFEST, `lib.rs` exports); a function row then builds them with caller-supplied parameters.

Planned names (carry the method abbreviation): `unifac_lyngby_gamma`, `unifac_psrk_gamma`. No signature exists yet.

## Electrolyte models (row ...-RS-3, 2026-12-16)

Module `ricemath_activity::electrolyte` (module path only, no root re-export). Generic over `f32` and `f64`, computed in `f64` with `libm`, `no_std`, no allocation. The C library (`capi/`, `docs/c-api.md`) has these functions (task ...-C). The Go module `go/` has them (task ...-GO; `go/electrolyte.go`, checked against `tests/data/electrolyte.tsv` with the Rust tolerance). The wasm/TypeScript package has them (see the MATLAB/Octave and Excel section); the other bindings are stated in their own sections. A C-to-Rust agreement test is not yet written.

```text
pub struct PitzerSalt<T: Float> { a_phi: T, beta0: T, beta1: T, c_phi: T, alpha: T, z_m: u32, z_x: u32, nu_m: u32, nu_x: u32 }  // all fields pub
pub fn dhll_ln_gamma<T: Float>(a: T, z_plus: u32, z_minus: u32, i: T) -> Result<T, Error>
pub fn edh_ln_gamma<T: Float>(a: T, ba: T, z_plus: u32, z_minus: u32, i: T) -> Result<T, Error>
pub fn davies_ln_gamma<T: Float>(a: T, z_plus: u32, z_minus: u32, i: T) -> Result<T, Error>
pub fn pitzer_ln_gamma<T: Float>(salt: &PitzerSalt<T>, molality: T) -> Result<T, Error>
pub fn pitzer_osmotic_coefficient<T: Float>(salt: &PitzerSalt<T>, molality: T) -> Result<T, Error>
```

Units: `ln` is natural; molality and ionic strength `i` in mol/kg; `a` and `a_phi` in (kg/mol)^(1/2); the Pitzer `b` is fixed at 1.2. Ranges and errors are in the item docs. An invalid input gives `Error::InvalidInput`; a result that is not finite gives `Error::NoValue`.
Reference values: `tests/data/electrolyte.tsv`, made by `tools/oracle/gen_electrolyte.py` with mpmath 1.3.0 at 50 digits (the version in `PROVENANCE.md` for the other fixtures is 1.4.1). The Pitzer values are numerical derivatives of the excess Gibbs energy, not the closed forms of the crate. The inputs are invented. No source text was read (`read: none`, `locator: missing`); the equations were recalled. No data table was added: every parameter is a caller input, so there is no table source or licence to state.
Left out: electrolyte NRTL (Chen) and extended UNIQUAC (they need species parameters and a source text that was not available offline); Pitzer salt mixtures, the `beta2` term for 2-2 salts, Bromley and Meissner (later tasks); a function for the slope `a` or `a_phi` (needs water property data). No `spec/electrolyte.yaml` and no `tests/fixtures/` entry: `tools/check_specs.py` accepts only its listed modules and the fixture set is a seed task, so `AGENTS.md` section 6.3 is not met for this module.

## Python support (row ...-PY, 2026-12-16)

Built: all five electrolyte functions are available in the Python ctypes and pyo3 modules, in f64 and f32. See `python/README.md`, `docs/python.md`, `python/tests/test_electrolyte.py` and `python/pyo3/tests/test_pyo3_parity.py`. The other five items still have no Rust implementation to bind.

## MATLAB/Octave and Excel support (row ...-MLXL, 2026-12-16)

The five electrolyte functions above are in MATLAB/Octave (`ricemath.activity`, `matlab/tests/test_electrolyte.m`) and in the XLL (`ACTIVITY.<ID>`, `excel-xll/tests/electrolyte.c`). Both are checked against `tests/data/electrolyte.tsv` with the Rust tolerance. The other five items do not exist in Rust, so there is nothing to bind. By the owner's answer, the five are also in the WebAssembly module and JavaScript wrapper (numbers 29 to 33) and in Office.js (`ACTIVITY.<ID>`, `excel/`). The native example `fixture_results -- electrolyte` checks the wire results against `tests/data/electrolyte.tsv`; the wasm and Office.js replays compare their bits with it.

## Ada and Perl support (row ...-ADAPL, 2026-12-16)

Ada now provides all five functions natively for `Float` and `Long_Float` in `ada/src/ricemath_activity-electrolyte.ads` and `.adb`. See `docs/ada.md` for calls, units and checked examples. `ada/tests/electrolyte_tests.adb` replays the reference values and checks errors. Perl is built too: see below. The other five expansion items do not exist in Rust.

Perl: built. The five electrolyte functions are in `perl/lib/Math/RiceMath/Activity.pm` (bound in `perl/lib/Math/RiceMath/Activity/FFI.pm`, each also with `_f32`), tested in `perl/t/04-electrolyte.t` and described in `docs/perl.md`.
