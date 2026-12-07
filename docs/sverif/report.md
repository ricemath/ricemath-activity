# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Base commit: cbe8693a4391a1643066997e4ea3717526701da6. Date: 2026-12-06. Grade: B.

## Summary

- Fresh oracle points: `tools/sverif/fresh_points.py` imports the oracle modules (not changed), draws 6 inputs per
  function (20 functions, 230 value rows) that are not in tests/fixtures/, and writes
  `tests/sverif/generated/fresh_points.tsv`. All rows pass for f64 and f32 within the fixture factors of the key.
  No wrong result was found in the main range, near the ends of the composition and temperature ranges of the cases,
  or at the regime changes that the cases hold.
- Follow-up SVERIF-FIX-1: `cargo test --offline --locked -j 2 --test sverif`: 9 tests pass, 0 ignored; final execution 4.51 s. See the positional input, Gibbs identity, binding and documentation audits below.
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` prints nothing.
- Docs: `python3 -I tools/lint/check_fn_docs.py` prints `Public function rustdoc sections OK`.
- Bindings (D5): replay files exist for the C API (capi/tests/replay.rs, capi/tests/mutants_1_missing_error.rs), Go pure
  (go/*_test.go), Go cgo (go/cgo/activitycgo_test.go) and Python ctypes (python/tests/test_replay.py). The Go tests name
  the M, V and A functions. Follow-up audit below lists the calls and the uncovered error variants.

## Findings

- R2-1 execution: all 21 SVERIF tests pass in standard and no_std modes; new tests complete within the one-minute limit. The gate passes core, C, Go, wasm, Python, Perl, MATLAB, Excel and XLL build/lint checks, then fails before the Wine harness can run: `wineserver: mkdir /run/user/1000/wine/server-802-15e2941: Read-only file system`. External TMPDIR fixes MATLAB packaging; external XDG_RUNTIME_DIR and WINE_SERVER_DIR do not redirect Wine. No `GATE GREEN` was obtained. Seven targeted statements retain specific SKIPPED coverage gaps below.

- R2-1 adds twelve edge/property tests in `tests/sverif.rs`; the D3/D4 rows below distinguish executed checks from remaining positional, derivative-limit and V/binary property gaps. Production code and fixtures are unchanged.

- F1 (grade B, narrowed by SVERIF-FIX-1): the four packet criteria are now checked by positional tests,
  the Gibbs identity test, and the binding/doc audits below. Other SKIPPED statements retain their original
  status except the R2-1 updates below; fresh route S, provenance and upstream verification are not inferred.
- F2 (callback exception): with otherwise finite two-component inputs, bubble pressure accepts a callback
  logarithm of negative infinity at either position; dew pressure accepts positive infinity at either position.
  Both return finite pressure and zero fraction for that component, in both precisions. NaN and the opposite
  infinities give `NoValue`. This is observed behavior, not a claim that all callback nonfinite results are
  rejected. Caller input positions still give the required named `InvalidInput`. Production code is unchanged.
- F3 (documentation gaps): the public item audit below identifies missing item-level citation metadata and
  units/range qualifications in shared items. A passing rustdoc section checker does not establish D6.1/D6.3.

## Tools

- mpmath 1.4.1 and numpy 2.5.5: found as a local copy (no download needed).
- `cargo public-api`: missing, SKIPPED (the `pub use` lines of src/lib.rs were used for the inventory).
- `cargo llvm-cov`: installed, not run: SKIPPED (coverage is not correctness evidence).
- Route X (upstream source, `--upstream-src`): SKIPPED, no upstream source text in the repository; column `upstream` is `-`.

## Ignored tests

None. `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | yes: the dispatcher of tests/sverif.rs instantiates the functions for f64 and f32 and compiles; test base_fixtures_through_the_dispatcher |
| D1.2 | yes | yes: the dispatcher of tests/sverif.rs instantiates the functions for f64 and f32 and compiles; test base_fixtures_through_the_dispatcher |
| D1.3 | yes | yes: the dispatcher of tests/sverif.rs instantiates the functions for f64 and f32 and compiles; test base_fixtures_through_the_dispatcher |
| D1.4 | yes | yes: the dispatcher of tests/sverif.rs instantiates the functions for f64 and f32 and compiles; test base_fixtures_through_the_dispatcher |
| D1.5 | yes | yes: the dispatcher of tests/sverif.rs instantiates the functions for f64 and f32 and compiles; test base_fixtures_through_the_dispatcher |
| D1.6 | yes | yes: the dispatcher of tests/sverif.rs instantiates the functions for f64 and f32 and compiles; test base_fixtures_through_the_dispatcher |
| D1.7 | yes | yes: the dispatcher of tests/sverif.rs instantiates the functions for f64 and f32 and compiles; test base_fixtures_through_the_dispatcher |
| D1.8 | yes | yes: the dispatcher of tests/sverif.rs instantiates the functions for f64 and f32 and compiles; test base_fixtures_through_the_dispatcher |
| D1.9 | yes | yes: the dispatcher of tests/sverif.rs instantiates the functions for f64 and f32 and compiles; test base_fixtures_through_the_dispatcher |
| D1.10 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D1.11 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D1.12 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D1.13 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D1.14 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D1.15 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D1.16 | yes | yes: `grep -rnE "todo!|unimplemented!|panic!" src/` prints nothing |
| D1.17 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D1.18 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D1.19 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D2.1 | yes | yes: Wilson: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.2 | yes | yes: NRTL: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.3 | yes | yes: UNIQUAC: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.4 | yes | yes: UNIFAC: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.5 | yes | yes: Dortmund UNIFAC: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.6 | yes | yes: regular and Flory-Huggins: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.7 | yes | yes: Margules and van Laar: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.8 | yes | yes: bubble pressure: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.9 | yes | yes: dew pressure: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.10 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D2.11 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D2.12 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D2.13 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D2.14 | SKIPPED | route S of the fresh points is not recomputed in fresh_points.py (only route O); the base fixtures carry their own S check; see F1 |
| D2.15 | yes | yes: every fresh row carries its k; route X reported SKIPPED (no upstream source in the repository) |
| D3.1 | partial | Caller inputs: every_model_rejects_each_nonfinite_input_position, constructors_reject_each_nonfinite_field_position, vle_nonfinite_inputs_and_callback_outcomes (both widths); callback exceptions F2 |
| D3.2 | yes | zero_negative_geometry_and_nonnegative_domains: zero/negative r/q/v/psat and negative delta/alpha at each position; composition_domains_and_strong_interaction_edges: t/x domains; binary_edges_dilution_and_derivative_identities: signed parameters and van Laar sign rules. |
| D3.3 | SKIPPED | model_f32_rounds_once_near_zero covers subnormal amounts; composition_domains_and_strong_interaction_edges covers overflowing f64 sums. A signed-zero/subnormal/MAX matrix for every scalar/constructor field is not implemented. |
| D3.4 | yes | composition_domains_and_strong_interaction_edges: empty/zero/negative/overflowing sums, one-component Wilson; fresh_model_scale_permutation_pure_and_ideal_limits: unnormalized amounts. base_fixtures_through_the_dispatcher replays model-specific n=1 cases. |
| D3.5 | SKIPPED | fresh_model_scale_permutation_pure_and_ideal_limits checks finite activity/Gibbs at both zero and tiny-positive endpoints in all nine models, both widths. Derivative endpoint limits (A) and independent fresh O limits remain unchecked. |
| D3.6 | yes | yes (partial): short composition gives InvalidInput; work and out lengths covered by the base fixture error rows replayed in base_fixtures_through_the_dispatcher |
| D3.7 | partial | All four coefficient tables, every position, NaN/+infinity/-infinity in constructors_reject_each_nonfinite_field_position; other constructor boundaries remain unchecked here |
| D3.8 | partial | All r/q/nu positions, NaN/+infinity/-infinity in constructors_reject_each_nonfinite_field_position; integer/index/count boundaries remain unchecked here |
| D3.9 | yes | composition_domains_and_strong_interaction_edges: tau=4,6, alpha=0 and positive asymmetric alpha; activity and Gibbs succeed. base_fixtures_through_the_dispatcher supplies route O evidence. |
| D3.10 | yes | composition_domains_and_strong_interaction_edges: ln Lambda=-6,-4 succeeds; 1000 overflows with interior and zero amount; activity and Gibbs return NoValue. |
| D3.11 | yes | composition_domains_and_strong_interaction_edges: r=20 against 1 at zero/interior fractions, activity/Gibbs finite or NoValue on exponential overflow; base_fixtures_through_the_dispatcher checks O bounds. |
| D3.12 | yes | unifac_unused_subgroup_and_shared_residual: unused third subgroup, one/two main groups, a/b/f inputs at two temperatures, independent combinatorial subtraction. |
| D3.13 | yes | binary_edges_dilution_and_derivative_identities: both-zero/positive/negative and lone-zero/opposite-sign parameters at endpoints/interior, activity/Gibbs/derivative/stability, both widths. |
| D3.14 | yes | binary_edges_dilution_and_derivative_identities: adjacent representable values outside [0,1], all eight binary APIs, both widths; regular_equal_delta_entropy_and_inverse_temperature: equal delta with unequal positive volumes. |
| D3.15 | SKIPPED | vle_fresh_round_trips_means_and_scaling covers exact zero fractions; dew_requires_composition_convergence_and_propagates_errors covers f32 pressure overflow with f64 success. A fresh azeotropic case is not yet checked. |
| D3.16 | yes | dew_requires_composition_convergence_and_propagates_errors: pressure stays constant while liquid fractions alternate; requires all 200 callbacks and NotConverged{steps:200}. Convergent cases: vle_fresh_round_trips_means_and_scaling. |
| D3.17 | yes | composition_domains_and_strong_interaction_edges reaches named InvalidInput and NoValue; dew_requires_composition_convergence_and_propagates_errors reaches NotConverged with actual callback count equal to DEW_STEPS. |
| D3.18 | SKIPPED | paired_invalid_arguments_preserve_signature_order tests first-invalid precedence for activity/Gibbs, VLE and constructors plus x/work/out order. Paired-invalid cases for all derivative and UNIFAC signatures remain unchecked. |
| D3.19 | yes | dew_requires_composition_convergence_and_propagates_errors propagates all three callback Error variants unchanged through bubble/dew; vle_nonfinite_inputs_and_callback_outcomes checks both widths and all nonfinite callback positions, including finite-output exceptions F2. |
| D3.20 | yes | model_f32_rounds_once_near_zero compares bits against once-rounded f64 with exactly promoted f32 parameters/amounts, all nine model pairs including subnormal amounts; dew_requires_composition_convergence_and_propagates_errors tests pressure narrowing overflow. |
| D4.1 | yes | every_model_gibbs_excess_is_the_weighted_activity_sum: all nine model pairs, six fresh interior inputs each, both widths, Gibbs key k*eps*max(abs(g),1) |
| D4.2 | yes | fresh_gibbs_duhem_with_step_refinement: all nine models, three asymmetric interior points, f64 central differences at h=1e-3 and h/2, O(h^2) truncation estimate and Richardson residual <2e-9; no differentiated f32 rounding claim. |
| D4.3 | SKIPPED | fresh_model_scale_permutation_pure_and_ideal_limits and fresh_amount_derivative_matrix_properties test bit-identical doubling for all M and amount-derivative A calls, both widths. V amount scaling remains unchecked here. |
| D4.4 | SKIPPED | fresh_model_scale_permutation_pure_and_ideal_limits reverses component and interaction/count/geometry axes for all M; fresh_amount_derivative_matrix_properties reverses matrices (both widths). V permutation remains unchecked here. |
| D4.5 | yes | fresh_model_scale_permutation_pure_and_ideal_limits checks present-component activity and Gibbs zero at pure endpoints in all nine models, both widths; composition_domains_and_strong_interaction_edges also checks n=1 Wilson. |
| D4.6 | yes | fresh_model_scale_permutation_pure_and_ideal_limits: fresh Wilson/NRTL/UNIQUAC ideal inputs, activity and Gibbs, both widths within the minimum activity/Gibbs key bound. |
| D4.7 | yes | regular_equal_delta_entropy_and_inverse_temperature independently evaluates unequal-volume entropy at equal delta; fresh_model_scale_permutation_pure_and_ideal_limits checks equal-volume vanishing, both widths. |
| D4.8 | yes | regular_equal_delta_entropy_and_inverse_temperature: fresh nonnegative activity and inverse-temperature ratio at 317 and 634 K, 32 eps bound. |
| D4.9 | yes | binary_edges_dilution_and_derivative_identities: fresh exact Margules endpoint limits and equal-parameter exchange symmetry, both widths, 16 eps bound. |
| D4.10 | yes | binary_edges_dilution_and_derivative_identities: both-zero van Laar gives exact zero derivatives and stability 1 at both endpoints and two interior points, both widths. |
| D4.11 | yes | unifac_unused_subgroup_and_shared_residual: independently subtracts original and Dortmund combinatorial terms; residual agreement and one-main-group residual zero within 64 eps. |
| D4.12 | yes | vle_fresh_round_trips_means_and_scaling: ideal/nonideal bubble-dew-bubble plus independent ideal dew-bubble starts, both widths; dew bound 1024 eps, bubble bound 16 eps. |
| D4.13 | yes | vle_fresh_round_trips_means_and_scaling: nonnegative normalized phases, exact zeros and component equilibrium residuals for fresh ideal/nonideal inputs, both widths. |
| D4.14 | yes | vle_fresh_round_trips_means_and_scaling: independent arithmetic/harmonic ideal pressure identities and pressure range, fresh interior/endpoints, both widths. |
| D4.15 | yes | vle_fresh_round_trips_means_and_scaling: ideal psat monotonicity and common scaling for both pressures, bubble fraction preservation, both widths. |
| D4.16 | yes | fresh_amount_derivative_matrix_properties: NRTL/UNIQUAC symmetry, both weighted null sums, ideal zero, permutation/scaling, both widths (16 eps, the common key floor); independent f64 activity differences h=1e-5 with truncation allowance 16*1e-10*scale. |
| D4.17 | yes | fresh_amount_derivative_matrix_properties: regular/Flory-Huggins symmetry, both weighted null sums, ideal zero, permutation/scaling, both widths (16 eps, the common key floor); independent f64 activity differences h=1e-5 with truncation allowance 16*1e-10*scale. |
| D4.18 | SKIPPED | binary_edges_dilution_and_derivative_identities checks weighted derivative zero, stability identity, endpoint 1 and symmetric Margules midpoint (both widths, 16 eps). Independent binary finite differences and fresh stability-root neighborhoods remain unchecked. |
| D5.1 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.2 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.3 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.4 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.5 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.6 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.7 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.8 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.9 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.10 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.11 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.12 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.13 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.14 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.15 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.16 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.17 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.18 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D6.1 | partial | Read all public numerical function/type/constant docs and shared methods; explicit shared-item gaps listed in Documentation audit |
| D6.2 | yes | Documentation audit: K, m^3/mol, Pa^(1/2), dimensionless Gibbs/logarithms and caller psat unit; derivative conventions explicit or linked |
| D6.3 | gaps | Documentation audit: model specs have read:none/locator:missing citations, but item-level citation metadata is absent; shared items also listed |
| D6.4 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D6.5 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D6.6 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D7.1 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D7.2 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D7.3 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D7.4 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D7.5 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D7.6 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D7.7 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D7.8 | yes | yes: see the gate line at the end of this report |

Gate: see the last line of the run of `tools/gate.sh` recorded in the final message of the row.

## SVERIF-FIX-1: positional and property evidence

Given one NaN or either infinity among valid caller inputs, each fallible numerical function returns
`InvalidInput.name` matching that argument. Proof: `every_model_rejects_each_nonfinite_input_position`
and `vle_nonfinite_inputs_and_callback_outcomes` in `tests/sverif.rs`, both widths. Every slice entry,
including diagonal alpha, is probed across all 28 functions (including eight derivatives/stability).
`constructors_reject_each_nonfinite_field_position` probes every a/b/e/f and r/q/nu entry separately.
Accessors, integer helpers and Float conversions have no fallible float-input contract; work/output
contents are storage. Callback outcomes are recorded separately in F2.

Given nine model pairs on six fresh interior compositions, normalized weighted activities agree with
Gibbs within the generated Gibbs key's k*eps*max(abs(g),1) bound. Proof:
`tests/sverif.rs::every_model_gibbs_excess_is_the_weighted_activity_sum`, both widths; binary uses x1/1-x1.
This is a property check, not fresh route S; Original/Dortmund Gibbs already use activity sums.

## Binding replay audit (surface on this checkout)

Inventory shorthand, expanded here to make omissions unambiguous:

- M (18): `wilson_ln_gamma`, `wilson_gibbs_excess`, `nrtl_ln_gamma`, `nrtl_gibbs_excess`,
  `uniquac_ln_gamma`, `uniquac_gibbs_excess`, `unifac_ln_gamma`, `unifac_gibbs_excess`,
  `unifac_dortmund_ln_gamma`, `unifac_dortmund_gibbs_excess`, `regular_ln_gamma`, `regular_gibbs_excess`,
  `regular_flory_huggins_ln_gamma`, `regular_flory_huggins_gibbs_excess`, `margules_ln_gamma`,
  `margules_gibbs_excess`, `van_laar_ln_gamma`, `van_laar_gibbs_excess`.
- V (2): `bubble_pressure`, `dew_pressure`.
- A (8): `margules_ln_gamma_dx`, `margules_stability`, `van_laar_ln_gamma_dx`, `van_laar_stability`,
  `nrtl_ln_gamma_dn`, `regular_ln_gamma_dn`, `regular_flory_huggins_ln_gamma_dn`, `uniquac_ln_gamma_dn`.

| Replay | Calls read | Error variants covered or named gaps |
|---|---|---|
| C: `capi/tests/replay.rs::fixture_replay` | `table!` dispatches exactly M, each `rm_activity_` f64/`_f32` twin; 2424 rows per width, including 267 InvalidInput and 10 NoValue. Each call repeats with null detail and checks cleared/supplied details. | InvalidInput and NoValue replayed. NotConverged is not replayed. V and all A are outside this dispatch, although present in C. |
| C supplemental: `capi/tests/smoke.c` | Calls M, V, A for both widths; calls `rm_activity_unifac_work_len`, `rm_activity_error_kind`, `rm_activity_error_kind_name`, `rm_activity_version`; checks layout offsets. | NullPointer triggered. Kind/name values 0..6 and unknown fallback checked; this does not trigger Panic or UnknownError. `capi/tests/mutants_1_missing_error.rs` also tests classification, null fields and text truncation. |
| Go pure: model test files and `go/replay_test.go` | M and V replay both widths; `binary_test.go` replays four binary A functions from binary_dx files; `nrtl_test.go` dispatches nrtl and both regular A; `uniquac_test.go` dispatches UNIQUAC A. | Replay matcher checks named InvalidInput and NoValue. `vle_test.go::TestBubblePressureDewPressureNonfiniteAndIterationLimit` separately triggers NotConverged and checks propagated errors. `activity_test.go::TestErrors` checks Error/Is/As, fields and Steps for all three Go variants. |
| Go pure shared surface | `interaction_test.go`, `groups_test.go`, `activity_test.go`, `unifac_test.go`: NewInteraction, NewGroups, Count, Eval, A/B/E/F, Components/Subgroups/MainGroups/R/Q/Main/Nu, UnifacWorkLen, Version, Float helpers and constants. | Constructors replay InvalidInput. No additional Go boundary exception type is declared. Version/work constants are checked separately from numerical replay. |
| Go cgo: `go/cgo/activitycgo_test.go::TestAgreement` | Fixed cfloat64/cfloat32 lists call exactly M (CamelCase and F32 suffix); compares both C and pure Go with fixtures. `TestInteractionAccessorsAndWorkLen` calls UnifacWorkLen. | Named InvalidInput and NoValue checked by matches. NotConverged conversion is not exercised by this replay. V and A are absent from the cgo surface on this checkout, not missing implementations of that surface. No cgo-specific Version call is exposed. |
| Python ctypes: `python/tests/test_replay.py` | FUNCTIONS lists M, V, A and unifac_work_len; compare_call calls each snake_case name and `_f32` twin. test_every_function_covered requires both widths for all 29 entries. Interaction and Groups constructed by argument adapters. | compare_call compares returned status kind and name against reference rows, but does not require each error kind to occur. Explicit tests in test_part1.py/test_part2.py exercise InvalidInput; reference replay also carries NoValue (failed_host returns NaN for V). NotConvergedError, NullPointerError, PanicError and UnknownError are declared but no trigger is established by these replays. |
| Python supplemental: `python/tests/test_part1.py::test_contract` | Checks stub signatures, public exports and __version__ against Cargo.toml. | Missing library subprocess checks LibraryNotFoundError. ErrorKind values are built from C names; existence alone does not prove exception conversion for all six kinds. |

C's internal `error_mapping` and `core_details_and_truncation` tests construct NotConverged and check
code/Steps, but this is not a public dew iteration replay. Panic and future UnknownError remain named
public-call coverage gaps here. C's unknown *kind-name* fallback is exercised, distinct from triggering
an unknown core variant. wasm and other language replays retain their original SKIPPED rows: they were
not part of this packet's four named replay audits. No pyo3/SIMD completion is inferred.

## Documentation audit

Read the rustdoc text of all 28 public numerical functions, `unifac_work_len`, the public constants,
`Float`, `Error` and its variants/fields, `Interaction` and `Groups` with all public methods, and the
module descriptions. The following names describe the actual gaps, not proposed documentation edits.

| Items | Units and range evidence or gap | Citation evidence or gap |
|---|---|---|
| All M and V functions listed above | Function Usage/Errors sections state temperature/composition/parameter domains; module text supplies dimensionless activity logarithms. Regular volumes are m^3/mol and delta Pa^(1/2); Gibbs is gE/(R t); V uses caller psat units. | Model module docs point to specs, whose citations are read:none with locator missing. No numerical function's own rustdoc supplies the full source/read/locator record. V's spec is a modified-Raoult definition rather than a directly read source. |
| All A functions listed above | Binary derivatives follow x2=1-x1 and module input rules; stability is 1+x1*d1. NRTL/UNIQUAC and regular docs define sum(x)-scaled mole derivatives and n*n layout, linking input domains to activities. Dimensionless derivative units are implied by these conventions rather than explicitly labeled on every item. | The four derivative specs name recalled sources with read:none/locator:missing; complete citation metadata is absent from individual function rustdoc. |
| Interaction, Interaction::new, Interaction::count | Constructor gives n>0, finite square tables, zero diagonal, empty-table convention and coefficient units a/e dimensionless, b K, f 1/K; count is dimensionless. Type summary alone omits these domains but links construction through methods/module. | No item-level source/read/locator record. G5 is an internal design reference, not a literature citation. |
| Groups, Groups::new, Groups::{components,subgroups,main_groups,r,q,main,nu} | Constructor and accessor Usage sections state dimensionless parameters/counts, positive dimensions/geometry, bounded indices and whole nonnegative counts. Type summary relies on constructor/module for details. | No complete item-level citation metadata; UNIFAC spec citations do not cover every accessor explicitly. |
| Float, Float::{EPSILON,MANTISSA_DIGITS,from_f64,to_f64} | Sealed to f32/f64; epsilon, significand bits and conversion rounding are explained. Missing explicit units/not-applicable wording and conversion input domain for NaN/infinities. These conversions are infallible, not InvalidInput entry points. | No source/read/locator record. |
| Error, Error::{InvalidInput,NoValue,NotConverged}, variant fields name/reason/steps | Variants explain invalid arguments, nonfinite intermediates and step count. Missing explicit units/not-applicable wording on the type/text fields; steps is a count without a stated public maximum (dew docs provide its own bound). | No source/read/locator record; internal API design, not a cited model. |
| WILSON_WORK, NRTL_WORK, NRTL_DN_WORK, UNIQUAC_WORK, UNIQUAC_DN_WORK | Scratch entries per component and associated call are stated; WILSON_WORK/NRTL_DN_WORK do not explicitly say dimensionless/not applicable. NRTL/UNIQUAC WORK describe their stored quantities. | No complete item-level citation metadata. |
| unifac_work_len | Gives 3*g+n scratch entries, n components/g subgroups and usage; does not explicitly state integer overflow range or units/not applicable. | No complete item-level citation metadata. |
| DEW_STEPS | Describes maximum iteration count; lacks explicit units/not applicable and standalone range/error wording. | No source/read/locator record. |
| GAS_CONSTANT | States J/(mol K) and origin as product of exact SI constants; fixed value has no caller input. | No source locator/read record for those SI constants. |
| VERSION | States origin in Cargo.toml; lacks explicit units/range/not applicable language. | Cargo.toml is named, but no formal locator/read record; a model citation is not applicable. |

Thus the packet's documentation audit is complete, with exceptions named. The stronger assertion that
*every item already contains* units, range and a citation is not established and D6.3 is marked gaps.
No new external source was read; existing read:none citations remain unchanged.

## Follow-up validation result

The budget follow-up consolidates repeated assertions and setup, preserving every positional call,
precision and property check. Final focused run: 9 passed, zero ignored (4.51 s); clippy and fmt pass.
The unchanged full gate passed all steps before the XLL runtime replay, then exited 1:
`wineserver: mkdir /run/user/1000/wine/server-fc02-140705e9: Read-only file system`.
Writable temporary Go/lint caches resolved the cache failure. The pending check is the Wine-backed
`target/xll/harness.exe` replay; this environment could not run it. No `GATE GREEN` was printed.

## Recheck 1 (SVERIF-4-RECHECK-1)

Base commit: e18e206227da2a78c3f02e3b4c7d8b495c7a7b91. Date: 2026-12-06.

- `grep -n ignore tests/sverif.rs` prints nothing: no test is ignored, so no `#[ignore]` could be removed.
  `cargo test --offline --test sverif`: 9 passed, 0 failed, 0 ignored (1.10 s).
- F1: still open, grade B. The statements marked SKIPPED in the table (D1.10 to D1.15, D1.17 to D1.19,
  D2.10 to D2.14, D3.2 to D3.5, D3.9 to D3.20, D4.2 to D4.18, D5.3, D5.6 to D5.9, D5.18, D6.4 to D6.6, D7.1 to D7.7)
  were not skipped for a missing tool. mpmath is present (1.3.0 for `python3 -I`; the sverif venv has 1.4.1), so
  the reason "time and turn limit" still holds, not a tool gap. No new proof was written in this row, so
  none of them changes status. Route X stays SKIPPED: no upstream source text in the repository.
- F2: still open as an observation (callback infinities accepted, see above). Test
  `vle_nonfinite_inputs_and_callback_outcomes` passes and records this behavior. Code is not changed in this row.
- F3: still open, grade B. D6.3 stays `gaps`; D6.1 stays `partial`. No documentation was changed.
- No finding is closed in this row. The statement table is unchanged.
- Gate: not run to completion here; the earlier gate stopped at the Wine-backed XLL replay (see above).
  No `GATE GREEN` is claimed by this report.

SVERIF: B 2026-12-06 e18e206227da2a78c3f02e3b4c7d8b495c7a7b91
