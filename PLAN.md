# PLAN: ricemath-activity

Status: all rows of release 0.1 are done. The owner publishes; nothing is published yet.
The crate keeps `publish = false`; see `docs/release-checklist-0.1.md` for the owner steps.

Plan row: THERMO-7 (`ricemathplan/domains/thermo-thermo-chem.md`), crate `ricemath-activity`. Its scope:
"NRTL, UNIQUAC, UNIFAC (incl. Dortmund), Wilson, regular solution; parameter tables where license allows".
Its source note: "`thermo` (MIT); UNIFAC parameter licensing check". The shelf risk: "thermo property data
provenance".

## Why build it (the overlap and the data risk)

1. The Python package `thermo` (MIT) has these models; Rust has no activity coefficient crate known to the
   seed author (not checked: nothing may be downloaded). `feos` covers SAFT, not these models.
2. This crate is `no_std`, allocates nothing and takes `f32` and `f64` through one API: a microcontroller
   build is a gate step, and the same core can carry the C, WebAssembly, Go and Python bindings later.
3. Every value is checked by fixtures: an mpmath oracle at 60 digits and a second route at 250 digits (the
   derivative of `N gE/(R t)`), with a sha256 MANIFEST in the gate.
4. The data risk is cut out: 0.1 holds no parameter table; all parameters are caller inputs (scope cut 1).
5. Provenance is written down: equations from the literature (`read: none`), no ported code.

## Scope of release 0.1

Activity coefficients `ln gamma_i` and the excess Gibbs energy `gE / (R t)` (no unit) of liquid mixtures,
for `f32` and `f64`, `no_std`, no allocation, no unsafe code. Temperature `t` in K; compositions `x` are
mole amounts (a function uses `x_i / sum(x)`); volumes in m^3/mol; solubility parameters in Pa^(1/2);
pressures in the unit of the caller's `psat`.

| Module | Functions | Row |
|---|---|---|
| `wilson` | `wilson_ln_gamma`, `wilson_gibbs_excess`, `WILSON_WORK` | seed |
| `nrtl` | `nrtl_ln_gamma`, `nrtl_gibbs_excess`, `NRTL_WORK` | NRTL |
| `uniquac` | `uniquac_ln_gamma`, `uniquac_gibbs_excess`, `UNIQUAC_WORK` (z = 10) | UNIQUAC |
| `unifac` | `unifac_ln_gamma`, `unifac_gibbs_excess`, `unifac_work_len`, crate-internal `residual` | UNIFAC-ORIGINAL |
| `unifac_dortmund` | `unifac_dortmund_ln_gamma`, `unifac_dortmund_gibbs_excess` | UNIFAC-DORTMUND |
| `regular` | `regular_ln_gamma`, `regular_gibbs_excess`, `regular_flory_huggins_ln_gamma`, `regular_flory_huggins_gibbs_excess` | REGULAR-SOLUTION |
| `binary` | `margules_ln_gamma`, `margules_gibbs_excess`, `van_laar_ln_gamma`, `van_laar_gibbs_excess` | BINARY-MARGULES-VAN-LAAR |
| `vle` | `bubble_pressure`, `dew_pressure`, `DEW_STEPS` | VLE-BUBBLE-DEW-MODIFIED-RAOULT |

Shared API (seed, complete): `Float`, `Error`, `Interaction`, `Groups`, `GAS_CONSTANT`, and the
crate-internal checks of `src/error.rs`.

## Scope cuts and additions (decisions the owner can change)

1. No parameter table in 0.1 (the plan row says "parameter tables where license allows"). The licence terms
   of the published UNIFAC and Dortmund UNIFAC tables, and of NRTL/UNIQUAC parameter collections, were not
   checked (plan risk R4-8); the seed read no table. A table is a later row after a licence record in
   `PROVENANCE.md`. The fixture cases use invented test parameters.
2. Added to the plan row: the two-parameter Margules and van Laar models (small, common in teaching and
   in fits) and the modified-Raoult bubble and dew pressure (the first use of the models). Each is one row;
   the owner can drop them.
3. Not in 0.1: excess enthalpy and the temperature derivatives of `ln gamma`, the composition derivatives
   (stability test), liquid-liquid flash, electrolyte models, the Lyngby UNIFAC and PSRK variants, the
   gamma-phi method with a non-ideal vapor (the cubic EOS crate covers phi-phi).
4. The temperature form of the interaction parameters is one shared form
   `E = a + b/t + e ln t + f t` (design point G5). Other published forms map to it (module doc of
   `src/interaction.rs`); a form with `t^2` or `1/t^2` terms is later.

## Design points

- G1. Errors: `Error::InvalidInput { name, reason }` (a wrong slice length, NaN, infinite, or a value
  outside the rule of the argument), `Error::NoValue` (a result or an intermediate value is not finite: for
  example `exp(E)` above the largest `f64`), `Error::NotConverged { steps }` (the dew iteration). One
  `#[non_exhaustive]` enum. The first bad argument in the order of the signature; a parameter type checks
  its fields when it is made (`Interaction::new`, `Groups::new`).
- G2. Float: the sealed trait `Float` for `f32` and `f64`. Every function converts its arguments to `f64`
  (exact), computes in `f64` and rounds each result to the type at the end. The `f32` result is the
  rounded `f64` result (a test checks the bits). On a microcontroller without a double-precision unit this
  is software `f64`: correct, slower.
- G3. `no_std` without the default feature `std`, no allocation, `#![forbid(unsafe_code)]`, only `libm`.
  A function that needs scratch space takes a caller `work: &mut [f64]` slice of a stated length
  (`WILSON_WORK * n`, `NRTL_WORK * n`, `UNIQUAC_WORK * n`, `unifac_work_len(n, g)`); `dew_pressure` takes a
  `work: &mut [T]` of `n`.
- G4. Composition: a slice of `n` mole amounts, each finite and at least 0, with a finite sum greater than
  0; the function uses `x_i / sum(x)`. Amounts `x` and `2 x` give the same bits. A component with
  `x_i = 0` gets its value at infinite dilution: every form avoids `0 / 0` (UNIQUAC and UNIFAC use the
  ratios `Phi_i / x_i` and `theta_i / x_i`).
- G5. `Interaction`: one checked `n x n` table `E_ij(t) = ((a + b/t) + e ln t) + f t` (each of `a`, `b`,
  `e`, `f` empty or `n * n` finite values, diagonal 0). Wilson `ln Lambda = E`, NRTL `tau = E`, UNIQUAC
  `ln tau = E`, UNIFAC `ln psi = E` over the main groups.
- G6. `Groups`: the caller UNIFAC groups: `R_k`, `Q_k`, the main group of each subgroup, and the whole
  counts `nu_ik` (each component has a group). Original and Dortmund UNIFAC share the residual part
  (`crate::unifac::residual`); the Dortmund row depends on the UNIFAC row.
- G7. Operation order: each module doc states the order of every sum (index order, from 0) and of every
  term. The float mirror of the generator follows it, and the tolerance factors are measured for it.
- G8. `dew_pressure` is successive substitution with at most `DEW_STEPS = 200` steps; it stops when the
  pressure and every liquid fraction change by at most `16 eps` (relative for `p`, absolute for `x`). The
  test of `x` is needed: near the solution `p` changes with the square of the error of `x`.

## Sources and validation routes

- Route O: the formulas of `tools/oracle/formulas.py` in mpmath at 60 digits, rounded to f64.
- Route S (generator, 250 digits; the generator stops when O and S differ): `ln gamma_i` is the central
  difference (step 1e-150) of `N gE/(R t)` by `N_i`, from the closed form of `gE` (UNIFAC: the group form
  of `gE`, which does not use `ln Gamma_k`), within `1e-40 * scale`; `gE` is `sum x_i ln gamma_i` of the
  closed forms of `ln gamma`; `bubble_pressure` then `dew_pressure` gives back `p` and `x` (and the other
  way), within `1e-30 * scale`.
- Route X: none. No independent activity coefficient library is in the oracle environment (fluids, ht, gsw,
  acoustics, miepython and scipy have none), and nothing may be downloaded. `thermo` (MIT) is a candidate
  for a later route X after the owner installs it.
- Route P: the property tests of each test file: `sum x_i ln gamma_i = gE/(R t)`, the Gibbs-Duhem relation
  by central differences, the scale of the amounts, a permutation of the components, the ideal limits, and
  `f32` = rounded `f64`.
- The bound of each row: `|y - o| <= k eps scale`; `scale = max(|o|, 1)` for `ln gamma` and `gE` (an
  absolute floor: `ln gamma` near 0 is an error in `gamma` relative to 1), and `scale = |o|` for the
  pressures and the vapor and liquid fractions (a 0 must be exact). `k` is the smallest power of two at
  least 4 times the largest error of the float mirror over the rows of the key, and at least 16.

## Hard cases in the fixtures

Infinite dilution (`x_i = 0`, and `x_i = 1e-30`) and the pure component in every model; amounts that do
not sum to 1 (3 and 7; 1e-20; 1e20); one component; six components (Wilson, NRTL, UNIQUAC; four in UNIFAC);
two liquid phases in NRTL (`tau = 4, 6`), `alpha = 0`; strong negative deviation in Wilson
(`ln Lambda = -6, -4`); an overflow of `exp(E)` (`NoValue`; also `0 * inf` at `x_i = 0`); UNIQUAC with
`r = 20` against 1; UNIFAC with one main group only (residual 0) and with a subgroup that no component has;
all four temperature terms; the regular solution with equal `delta`; van Laar with both parameters 0 and
both negative; an azeotrope in the bubble and dew pressure; a pressure above the `f32` range (`NoValue` in
the f32 file only). The error rows test each argument name of each function.

## Accuracy table

Errors below are the largest route O `|y - o| / (eps * scale)` from
`docs/validation-report.json`, measured over successful fixture values, not error cases.
`eps` is the result type's machine epsilon. For ln gamma and gE/(R T),
`scale = max(|o|, 1)`; for pressure and phase fractions, `scale = |o|`
(zero must be exact). Pressure rows include both pressure and composition outputs.
These are measured fixture errors, not a bound over all valid inputs.

| Function | f64 error | f32 error |
|---|---|---|
| `wilson_ln_gamma` | 2.000e0 | 3.576e-1 |
| `wilson_gibbs_excess` | 5.000e-1 | 2.497e-1 |
| `nrtl_ln_gamma` | 1.747e0 | 4.645e-1 |
| `nrtl_gibbs_excess` | 8.368e-1 | 3.810e-1 |
| `uniquac_ln_gamma` | 4.650e1 | 4.469e-1 |
| `uniquac_gibbs_excess` | 2.983e1 | 3.986e-1 |
| `unifac_ln_gamma` | 1.131e1 | 4.882e-1 |
| `unifac_gibbs_excess` | 4.250e0 | 1.946e-1 |
| `unifac_dortmund_ln_gamma` | 1.107e1 | 4.623e-1 |
| `unifac_dortmund_gibbs_excess` | 4.000e0 | 2.453e-1 |
| `regular_ln_gamma` | 7.403e0 | 3.760e-1 |
| `regular_gibbs_excess` | 2.500e-1 | 1.089e-1 |
| `regular_flory_huggins_ln_gamma` | 8.528e0 | 3.835e-1 |
| `regular_flory_huggins_gibbs_excess` | 7.500e-1 | 1.203e-1 |
| `margules_ln_gamma` | 8.356e-1 | 1.888e-1 |
| `margules_gibbs_excess` | 1.953e-3 | 6.250e-2 |
| `van_laar_ln_gamma` | 8.358e-1 | 2.322e-1 |
| `van_laar_gibbs_excess` | 1.953e-3 | 3.926e-2 |
| `bubble_pressure` | 1.768e0 | 6.781e-1 |
| `dew_pressure` | 1.681e2 | 1.824e2 |

The fixture tolerance factors
(f64): Wilson 16, NRTL 16, UNIQUAC 256 and 128, UNIFAC 64 and 32, Dortmund 64 and 16, regular 32 and 16,
Flory-Huggins 64 and 16, Margules 16, van Laar 16, bubble 16, dew 1024 (f32: 16, dew 1024).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances come from a float
mirror of the stated method in the generator, not from the code of the row. If a row cannot meet a tolerance
with a correct method, the author does not change the fixture and writes in the commit message: the
function, the fixture rows (case, t, x, i), the largest measured error in units of the fixture bound, and
the method used. The owner then decides on a new generator run.

## Rows

Key prefix `ACTIVITY-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, Wilson, oracle, fixtures, stubs, specs, gate | - |
| NRTL | `nrtl` | - |
| UNIQUAC | `uniquac` | - |
| UNIFAC-ORIGINAL | `unifac` (with the crate-internal `residual`) | - |
| REGULAR-SOLUTION | `regular` | - |
| BINARY-MARGULES-VAN-LAAR | `binary` | - |
| VLE-BUBBLE-DEW-MODIFIED-RAOULT | `vle` (tests use the Wilson model of the seed) | - |
| UNIFAC-DORTMUND | `unifac_dortmund` | UNIFAC-ORIGINAL |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: 18 model functions in f64 and f32 and `unifac_work_len`, stateless codes, error details, generated header, `no_std` static library, smoke, replay and thread tests, `docs/c-api.md` | RELEASE-0-1-DRY-RUN |
| ACTIVITY-WASM-1 to -4 | WebAssembly `wasm/`: 29 numbered module calls in f64 and f32, JavaScript wrapper and types, gate build and fixture replay, `docs/wasm.md` and example | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python ctypes binding, typed API, equal-bit fixture replay and thread tests, checked example and `docs/python.md` (not published; no wheel) | C-LIBRARY-1 to -7 |

The six rows without a dependency edit disjoint files (their own module, test and spec file) and run in
parallel. Only the seed and the report row edit `src/lib.rs` and `tools/gate.sh`; only the seed and the
release row edit `Cargo.toml`, `README.md`, `PLAN.md` and `CHANGELOG.md`.

## Later, not in 0.1

Parameter tables after a licence record (scope cut 1); the stability test; liquid-liquid equilibrium; other UNIFAC variants; electrolyte
models; route X from `thermo` (MIT) when the owner installs it; C functions for `bubble_pressure` and `dew_pressure`, WebAssembly, Go and Python bindings;
calculator pages; units.

## Not measured or not done in the seed

- No paper or book was read: every citation is `read: none` with locator `missing`.
- The tolerances of the stub functions are not yet met by crate code; the seed tests prove that the oracle
  values meet them and that broken values fail (`tests/replay_guard.rs`). The mirror uses numpy's `exp`,
  `log` and `power`; the crate uses `libm`; the factor 4 covers the difference (the Wilson rows pass at
  `k = 16`).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.

## Rust derivative expansion

Wilson, NRTL and UNIQUAC temperature derivatives and molar excess enthalpy, plus Wilson
composition derivatives, are implemented in derivatives_t and derivatives_n. The remaining
UNIFAC and Dortmund functions are listed with continuation requirements in
docs/expansion/x65-excess-enthalpy-t-derivative.md. The release 0.1 scope cuts above are historical.
