# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Historical initial assessment: base 4810cf4511854d6f910bc6c23a1bc17eb369760e, 2026-12-07, grade C (F4). Current grade: B (Recheck 5).

Current disposition: Recheck 5 and the statement tables give the current independent assessment, grade B. Earlier narrative, run counts, dispositions and gate outcomes are historical. Current open work is in docs/sverif/followups.md.

## Summary

- Fresh oracle points: `tools/sverif/fresh_points.py` imports the oracle modules (not changed), draws 6 inputs per
  function (20 functions, 230 value rows) that are not in tests/fixtures/, and writes
  `tests/sverif/generated/fresh_points.tsv`. All rows pass for f64 and f32 within the fixture factors of the key.
  Follow-up R2-2 also computes and checks independent route S (see below).
  No wrong result was found in the main range, near the ends of the composition and temperature ranges of the cases,
  or at the regime changes that the cases hold.
- Follow-up SVERIF-FIX-1: `cargo test --offline --locked -j 2 --test sverif`: 9 tests pass, 0 ignored; final execution 4.51 s. See the positional input, Gibbs identity, binding and documentation audits below.
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` prints nothing.
- Docs: `python3 -I tools/lint/check_fn_docs.py` prints `Public function rustdoc sections OK`.
- Bindings (D5): replay files exist for the C API (capi/tests/replay.rs, capi/tests/mutants_1_missing_error.rs), Go pure
  (go/*_test.go), Go cgo (go/cgo/activitycgo_test.go) and Python ctypes (python/tests/test_replay.py). The Go tests name
  the M, V and A functions. Follow-up audit below lists the calls and the uncovered error variants.

## Findings

- R2-1 execution: 18 SVERIF tests pass in standard and no_std modes (final-source gate executions: 4.63 s and 2.61 s). The test addition is 401 lines shorter than the rejected attempt. The full gate passes all checks before the Wine-backed XLL replay, then exits 1: wineserver cannot create its directory under read-only /run/user/1000. Writable temporary cache/runtime directories and a short checkout alias do not resolve this Wine restriction. No GATE GREEN is claimed; repository gate configuration is unchanged.

- R2-1 now adds nine compact edge/property tests using the existing dispatcher. To meet the 400-line budget, duplicate setup and several broader checks were removed; their table rows explicitly remain SKIPPED. Production code, fixtures and gate configuration are unchanged.

- F1 (open, grade B): the four packet criteria are now checked by positional tests,
  the Gibbs identity test, and the binding/doc audits below. Other SKIPPED statements retain their original
  status except where the R2-1 and R2-2 evidence below supersedes it. Broader edge/property or upstream verification is not inferred.
- F2 (closed, callback observation verified): with otherwise finite two-component inputs, bubble pressure accepts a callback
  logarithm of negative infinity at either position; dew pressure accepts positive infinity at either position.
  Both return finite pressure and zero fraction for that component, in both precisions. NaN and the opposite
  infinities give `NoValue`. This is observed behavior, not a claim that all callback nonfinite results are
  rejected. Caller input positions still give the required named `InvalidInput`. Production code is unchanged.
  Classification: a callback log of -inf (bubble) or +inf (dew) means a zero-contribution component, which is a
  finite and mathematically consistent limit; it is recorded as a documented limitation, not a confirmed defect.
  Test `vle_nonfinite_inputs_and_callback_outcomes` in `tests/sverif.rs` pins it (not ignored). The passing callback test closes the behavior check; the missing public explanation remains in F3.
- F3 (open, grade B): the public item audit below identifies missing item-level citation metadata and
  units/range qualifications in shared items. A passing rustdoc section checker does not establish D6.1/D6.3.
  Recheck 3: R3-5 closes D6.4 and D6.6; D6.1, D6.3 and D6.5 stay partial (see table).
- F4 (closed, grade A): `Interaction::new` now checks `n * n` with `checked_mul` and returns
  `InvalidInput` named `n`. Recheck 5 reran `interaction_new_rejects_a_dimension_whose_square_overflows`
  and `added::interaction_dimension_overflow_two_more_inputs`: both pass without ignore.
  The original panic and its grade C are historical observations retained in Recheck 3.


## Tools

Current Recheck 5: system isolated Python imports mpmath; actual versions and byte-identical
regeneration checks are recorded below. `cargo --list` confirms public-api is unavailable;
llvm-cov is present but coverage is deferred by the session rules. Route X is SKIPPED
because another activity-library implementation is prohibited by AGENTS.md. No upstream
code or unapproved source was read.

## Ignored tests

Current: zero ignored runtime tests. `every_ignored_test_names_an_open_finding` passes; the F4 overflow test runs and passes normally. The synthetic ignored source string belongs to the parser regression. Earlier ignored-test failures below are historical.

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
| D1.10 | yes | `tests/sverif.rs::shared_api_constants_and_version` compiles the root constants and work helper; dispatcher and constructor tests use Float/Error/Interaction/Groups in both widths. Source audit: `src/unifac.rs` declares residual `pub(crate)` and `src/lib.rs` does not re-export it. |
| D1.11 | yes | `tests/sverif.rs::derivative_api_and_slice_contracts` calls all four module-qualified binary derivative/stability functions with typed [T; 2]/T results for both widths, including endpoints and zero parameters. |
| D1.12 | yes | `tests/sverif.rs::derivative_api_and_slice_contracts`: NRTL matrix has exactly four entries for n=2; three/five fail as out, minimum work succeeds and one less fails as work, both widths and zero/interior amounts. |
| D1.13 | yes | `tests/sverif.rs::derivative_api_and_slice_contracts`: both regular matrices accept n*n=4 and reject three/five output entries, both widths, zero/interior amounts; equal geometry/delta gives the ideal matrix within rounding error. |
| D1.14 | yes | `tests/sverif.rs::derivative_api_and_slice_contracts`: UNIQUAC matrix has exactly n*n entries, short/long out rejected, minimum work succeeds and one less fails, both widths and zero/interior amounts. |
| D1.15 | partial | `shared_api_constants_and_version` and C `version_equals_core_and_package_version` pass. Runtime equality for all independently installed bindings remains unverified; Rust/C equality does not prove Perl, Excel, MATLAB or ctypes package equality. |
| D1.16 | yes | yes: `grep -rnE "todo!|unimplemented!|panic!" src/` prints nothing |
| D1.17 | audited | Distribution source/data inventory and `PROVENANCE.md` reviewed: core parameters enter through Interaction::new, Groups::new and numeric slices; fixtures/data are generated invented cases. No published parameter database identified; this is a source audit, not independent authentication of invented parameters. |
| D1.18 | audited | Upstream coverage remains unavailable: PROVENANCE.md authorizes no upstream activity-library code. Exclusions remain excess enthalpy/temperature derivatives, liquid-liquid flash, electrolytes, Lyngby UNIFAC, PSRK, gamma-phi, and t^2/1/t^2 interaction terms. Composition derivatives are later implemented additions (D1.11-D1.14), rather than a continuing API exclusion. |
| D1.19 | yes | `cargo check --offline --locked --no-default-features -j 2` passes. Source audit: src/lib.rs forbids unsafe and selects no_std without std; Cargo.toml core dependency is libm only, no dev dependencies; src/ has no allocation APIs (std string use is inside an error unit test). |
| D2.1 | yes | yes: Wilson: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.2 | yes | yes: NRTL: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.3 | yes | yes: UNIQUAC: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.4 | yes | yes: UNIFAC: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.5 | yes | yes: Dortmund UNIFAC: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.6 | yes | yes: regular and Flory-Huggins: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.7 | yes | yes: Margules and van Laar: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.8 | yes | yes: bubble pressure: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.9 | yes | yes: dew pressure: fresh_points_f64 and fresh_points_f32 pass within the fixture factors of the key (6 fresh inputs per function, mpmath 1.4.1 at 60 digits) |
| D2.10 | SKIPPED | Reason: `interaction_terms_separately_and_together` passes in both widths against independent closed-form Wilson arithmetic; source order in src/interaction.rs matches G5. Fresh high-precision O/S rows for each isolated a/b/e/f term remain absent; repair rows use combined terms. |
| D2.11 | yes | Recheck 5: byte-identical O/S regeneration of 98 repair values; `repairs::fresh_derivatives_f64`, `repairs::fresh_derivatives_f32`, `repairs::fresh_derivatives_round_once` pass for binary derivatives/stability, including zero fractions. |
| D2.12 | yes | Recheck 5: the same regenerated repair rows and three replay/rounding tests check every NRTL/UNIQUAC matrix entry in both widths at interior and zero-amount inputs. |
| D2.13 | yes | Recheck 5: the same regenerated repair rows and three replay/rounding tests check both regular matrices in both widths at interior and zero-amount inputs. |
| D2.14 | yes | `tools/sverif/fresh_points.py::checked_route_s` recomputes independent S at 250 digits for all 120 fresh inputs and rejects O/S discrepancies before rounding: 1e-40*scale for M, 1e-30*scale for V inverse round trips. `tests/sverif.rs::fresh_route_s_f64` and `fresh_route_s_f32` replay all 230 S values; see follow-up below. |
| D2.15 | yes | yes: every fresh row carries its k; route X reported SKIPPED (no upstream source in the repository) |
| D3.1 | yes | Both-width positional caller tests and vle_nonfinite_inputs_and_callback_outcomes pass. D3.1 covers caller nonfinites; D3.19 covers callback nonfinite outputs. Accepted infinite callback limits in F2 return finite outputs and do not violate D3.19. |
| D3.2 | yes | R3-1 binary_sign_rules_and_pure_endpoints_both_widths: van Laar zero, opposite-sign and -0.0 parameters give InvalidInput a21 before the x1 check; Margules accepts every sign; both widths. Multicomponent domains: zero_negative_geometry_and_nonnegative_domains. |
| D3.3 | partial | `repairs::signed_zero_subnormal_max_both_widths` and constructor/domain tests pass. Representative fields are covered; an exhaustive cross-model positional signed-zero/subnormal/MAX matrix with independent finite reference comparisons is still absent. |
| D3.4 | yes | composition_domains_and_strong_interaction_edges: empty/zero/negative/overflowing sums and n=1 Wilson; fresh_model_scale_and_pure_limits: unnormalized amounts in seven multicomponent models, both widths. |
| D3.5 | partial | Fresh derivative repair rows include exact zero-amount references, checked by `repairs::fresh_derivatives_f64`/`_f32`; activity fresh rows cover near endpoints. `fresh_model_scale_and_pure_limits` and binary endpoint tests pass. Exact independent activity endpoint rows across M remain absent. |
| D3.6 | yes | yes (partial): short composition gives InvalidInput; work and out lengths covered by the base fixture error rows replayed in base_fixtures_through_the_dispatcher |
| D3.7 | yes | Recheck 5: `interaction_new_rejects_a_dimension_whose_square_overflows`, `added::interaction_dimension_overflow_two_more_inputs`, constructor dimension/nonfinite tests pass without ignore. src/interaction.rs uses checked_mul and names n on overflow. F4 is closed. |
| D3.8 | yes | constructors_reject_each_nonfinite_field_position and R3-1 constructor_dimensions_indices_and_counts_both_widths: Groups n=0, m=0, empty/zero/-0.0 r and q, main index out of range or missing, missing/zero/negative/non-whole nu counts are named; subnormal r, absent subgroup and whole counts accepted; both widths. |
| D3.9 | yes | composition_domains_and_strong_interaction_edges: tau=4,6, alpha=0 and positive asymmetric alpha; activity and Gibbs succeed. base_fixtures_through_the_dispatcher supplies route O evidence. |
| D3.10 | yes | composition_domains_and_strong_interaction_edges: ln Lambda=-6,-4 succeeds; 1000 overflows with interior and zero amount; activity and Gibbs return NoValue. |
| D3.11 | yes | composition_domains_and_strong_interaction_edges: r=20 against 1 at zero/interior fractions, activity/Gibbs finite or NoValue on exponential overflow; base_fixtures_through_the_dispatcher checks O bounds. |
| D3.12 | yes | unifac_unused_subgroup_and_shared_residual: unused third subgroup, one/two main groups, a/b/f inputs at two temperatures, independent combinatorial subtraction. |
| D3.13 | yes | R3-1 binary_sign_rules_and_pure_endpoints_both_widths: van Laar sign rule boundaries (0 against 1, 1 against -1, -0.0 against 0) and their precedence over x1, both widths. |
| D3.14 | yes | R3-1 binary_sign_rules_and_pure_endpoints_both_widths: next representable values outside [0, 1] in the type under test give InvalidInput x1 for Margules and van Laar activity and Gibbs; the smallest subnormal and 1 - eps succeed; both widths. |
| D3.15 | yes | fresh_azeotrope_closure_and_residuals: symmetric Margules azeotrope at x1 = 0.5 (bubble y = x, dew = bubble), both widths, exact zeros at a pure end. |
| D3.16 | yes | dew_requires_composition_convergence_and_propagates_errors: pressure stays constant while liquid fractions alternate; requires all 200 callbacks and NotConverged{steps:200}. Convergent cases: vle_fresh_round_trips_means_and_scaling. |
| D3.17 | yes | composition_domains_and_strong_interaction_edges reaches named InvalidInput and NoValue; dew_requires_composition_convergence_and_propagates_errors reaches NotConverged with actual callback count equal to DEW_STEPS. |
| D3.18 | yes | paired_invalid_arguments_preserve_signature_order (activity/Gibbs, VLE, constructors, x/work/out) and R3-1 paired_invalid_derivative_and_unifac_precedence (derivative and UNIFAC signatures) name the first invalid argument in signature order. |
| D3.19 | yes | dew_requires_composition_convergence_and_propagates_errors propagates all three callback Error variants unchanged through bubble/dew; vle_nonfinite_inputs_and_callback_outcomes checks both widths and all nonfinite callback positions, including finite-output exceptions F2. |
| D3.20 | partial | `f32_outputs_round_once_from_promoted_f64` passes for binary activity/Gibbs; `repairs::fresh_derivatives_round_once` passes for 21 derivative/stability/enthalpy keys. Narrowing overflow tests pass. VLE bitwise promoted-f32 equivalence remains untested. |
| D4.1 | yes | every_model_gibbs_excess_is_the_weighted_activity_sum: all nine model pairs, six fresh interior inputs each, both widths, Gibbs key k*eps*max(abs(g),1) |
| D4.2 | yes | fresh_gibbs_duhem_with_step_refinement: fresh asymmetric binary compositions dispatched with existing generated parameter cases; central differences at h=1e-3 and h/2, O(h^2) estimate and Richardson residual <2e-7. Only f64 activity differences are taken. |
| D4.3 | yes | fresh_doubling_and_component_permutation_all_models, fresh_unifac_doubling_and_group_permutation, fresh_vle_doubling_and_permutation: doubling of every amount-based Wilson/NRTL/UNIQUAC/regular/Flory-Huggins/UNIFAC/Dortmund activity, gE and derivative-matrix call and of bubble/dew calls, both widths, 32 eps (1024 eps for VLE). Binary models take a fraction, not amounts. |
| D4.4 | yes | same three tests: asymmetric component permutations (cycle and swaps) on every table axis, UNIFAC component, subgroup and main-group relabelling, VLE component order; scalars preserved, vectors and matrices transformed within 64 eps (1024 eps for VLE), both widths. |
| D4.5 | yes | fresh_binary_endpoints_exchange_and_zero_parameter_identities: Margules and van Laar at x1=0 give [a12, 0] and at x1=1 give [0, a21], gE zero at both, three asymmetric parameter pairs, both widths, 4 eps. Multicomponent pure limits stay in fresh_model_scale_and_pure_limits. |
| D4.6 | yes | fresh_ideal_wilson_nrtl_uniquac_and_equal_volume_flory_huggins: Wilson Lambda=1, NRTL tau=0 and UNIQUAC tau=0 with r=q=1 give zero activity logs and zero gE (and a zero NRTL derivative matrix) at fresh amounts including zero amounts, both widths, 8 eps. |
| D4.7 | yes | fresh_ideal_wilson_nrtl_uniquac_and_equal_volume_flory_huggins: equal volumes make Flory-Huggins equal the regular solution; equal volumes and equal delta make activity logs and gE vanish, both widths, 16 eps. |
| D4.8 | yes | regular_equal_delta_entropy_and_inverse_temperature: fresh nonnegative activity and inverse-temperature ratio at 317 and 634 K, 32 eps bound. |
| D4.9 | yes | fresh_binary_endpoints_exchange_and_zero_parameter_identities: Margules dilution at both ends and exchange (swapping parameters and fraction swaps ln gamma and keeps gE), same test for van Laar, both widths, 16 eps. |
| D4.10 | yes | fresh_binary_endpoints_exchange_and_zero_parameter_identities: zero-parameter Margules and van Laar give zero activity logs and derivatives and stability exactly 1 at six fresh fractions; equal-parameter stability equals 1-2 a x1 x2, both widths. |
| D4.11 | yes | unifac_unused_subgroup_and_shared_residual: independently subtracts original and Dortmund combinatorial terms; residual agreement and one-main-group residual zero within 64 eps. |
| D4.12 | yes | vle_fresh_round_trips_means_and_scaling: ideal/nonideal bubble-dew and independent ideal dew-bubble starts at interior and endpoint compositions, both widths; 1024 eps pressure/composition bound. |
| D4.13 | yes | fresh_azeotrope_closure_and_residuals: closure sum y = 1 and component residuals y_i P - x_i gamma_i psat_i from in-test arithmetic, both widths. |
| D4.14 | yes | vle_fresh_round_trips_means_and_scaling: independent arithmetic/harmonic ideal pressure identities and pressure range, fresh interior/endpoints, both widths. |
| D4.15 | yes | vle_fresh_round_trips_means_and_scaling: ideal psat monotonicity and common scaling for both pressures, bubble fraction preservation, both widths. |
| D4.16 | yes | fresh_dn_matrices_satisfy_identities: NRTL and UNIQUAC derivative matrices, fresh ternary amounts, symmetry, weighted null sums and f64 central finite differences (matrix scaled by total amount). |
| D4.17 | yes | fresh_dn_matrices_satisfy_identities: regular and Flory-Huggins matrices, same identities, both widths. |
| D4.18 | yes | fresh_binary_derivative_identities: Margules finite difference, Gibbs-Duhem for both binary models, zero-parameter stability 1, endpoints, both widths. |
| D5.1 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.2 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.3 | yes | Recheck 5: freshly built C static library, strict C99 compile and execution of capi/tests/smoke.c pass; C binding_contracts passes all seven tests. Compile-time struct/layout probes and runtime callbacks cover both precisions. |
| D5.4 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.5 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.6 | yes | node wasm/tests/check-types.mjs target/wasm/activity.wasm: types check: 3 exports, 29 members; node wasm/tests/replay.mjs: wasm replay: 5700 fixture rows with equal bits (f64 and f32) |
| D5.7 | yes | same two commands as D5.6: 29 members checked against activity.d.ts, 5700 fixture rows equal in bits |
| D5.8 | yes | Recheck 5: freshly built wasm; check-types.mjs reports 3 exports, 47 members; named-generic.mjs reports 50 input pairs agree in results and errors; replay.mjs checks named derivative/VLE fixture dispatch and callbacks. Commands and counts below. |
| D5.9 | partial | Fresh wasm type/named-generic/replay checks pass; malformed calls and numerical errors retain their fields. C binding_contracts verifies reachable null outputs. No public wasm trigger is known for boundary codes 4/5/6 or numerical NotConverged; source mapping is audited, runtime coverage is not claimed. |
| D5.10 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.11 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.12 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.13 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.14 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.15 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.16 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.17 | audited | Binding replay audit below lists the present function calls, error coverage and explicit gaps; this is not a claim of complete runtime coverage |
| D5.18 | absent | grep -i pyo3 over the repository finds only docs/sverif files: no pyo3 surface is present; recorded without a defect grade |
| D6.1 | partial | Public function section checker and fn_docs tests pass; repaired constants now state units/domain/errors/precision. Direct audit: Interaction type has only a summary, and PitzerSaltU type lacks complete item-level units/domain/error metadata. Exhaustive item/generated-form coverage remains unproved. |
| D6.2 | yes | Documentation audit: K, m^3/mol, Pa^(1/2), dimensionless Gibbs/logarithms and caller psat unit; derivative conventions explicit or linked |
| D6.3 | partial | `python3 -I tools/bibliography.py --check` passes: 68 functions, 27 complete, 41 in the gap list. Shared constants have honest read:none / locator:missing lines. Interaction type and PitzerSaltU type still lack complete item-level citation explanations. No unavailable text is presented as read. |
| D6.4 | yes | R3-5: src/lib.rs states f64 computation and one final rounding for the formulas and not-applicable for shared types and constants; Error and Float docs state Precision: not applicable. |
| D6.5 | partial | Core doctests pass, including GAS_CONSTANT, VERSION and NRTL_WORK; `repairs::shared_constant_examples_are_present` passes. The three concrete missing examples are repaired; no exhaustive association of every public item/generated form with an executed example has been established. |
| D6.6 | yes | R3-5: src/lib.rs names root re-exports, module-only derivative functions, the unpublished bindings and the exclusions; README C summary states no bubble/dew and no derivative functions in C. |
| D7.1 | yes | tests/fixtures/cases.tsv header names tools/oracle/gen_fixtures.py 1.0, date 2026-12-01, the rules and float32-exact values |
| D7.2 | yes | python3 tools/check_fixtures.py: check_fixtures: 5 files match tests/fixtures/MANIFEST |
| D7.3 | yes | R3-6: tests/sverif.rs reference_routes_never_call_the_crate reads all 7 Python files of tools/oracle and tools/sverif: imports only the standard library, mpmath, numpy, formulas and gen_fixtures; no crate, ctypes, cffi, subprocess, cargo or target path (0.01 s). Mutants route_audit_rejects_a_crate_call and route_audit_rejects_a_foreign_import fail as required |
| D7.4 | yes | R3-6: tests/sverif.rs every_spec_has_an_executed_o_s_p_map_for_both_widths maps all 12 specs (ROUTE_MAP) to named, non-ignored #[test] functions for O and P, checks each spec's O/S/P lines name that file, that O runs f64 and f32, and that 28 functions have O rows in both widths plus fresh S rows (fixture keys) or an O/S generator header and replay of both data files (derivative specs) (0.46 s) |
| D7.5 | partial | Recheck 5: replay_guard passes all 10 tests, including beyond-bound/zero-fraction/wrong-error/swapped-output rejection in both widths. SVERIF property rejection probes pass. Private derivative replay loops still lack equivalent mutation sweeps; no bound was relaxed. |
| D7.6 | yes | grep for #[ignore] in tests, src, capi, wasm/src: 0 matches; cargo test --test sverif and capi: 0 ignored. Route X and cargo public-api stay reported SKIPPED above |
| D7.7 | yes | R3-6: each new test timed alone (see Follow-up R3-6 below): all under 5 s, largest 2.30 s; each has a matching wrong-behavior mutant that fails |
| D7.8 | yes | Recheck 3: `bash tools/gate.sh` exits 0 with last line GATE GREEN (TMPDIR outside the checkout; see Recheck 3 for the in-checkout TMPDIR Octave limit). |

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

Historical recheck 1 grade: B (base e18e206227da2a78c3f02e3b4c7d8b495c7a7b91).

## Follow-up R2-2: fresh S points and D1/D2 evidence

Given fresh inputs, when `checked_route_s` runs, then every TSV row carries an S value
and both `tests/sverif.rs::fresh_route_s_f64` and `fresh_route_s_f32` compare it within
the applicable key bound. O uses 60 digits; S uses 250 digits and step 1e-150 for
Gibbs derivatives. Gibbs S uses weighted activity logarithms; UNIFAC S differentiates
the independent closed group Gibbs formula. The generator stops on a high-precision
mismatch, missing S outputs or fewer than six inputs per key; it writes only after all
keys succeed. All 120 inputs (230 scalar rows) are fresh against the base fixtures.

For VLE, S means the inverse round trip: pressure plus the reconstructed normalized
input phase, not the forward output phase. Rust runs the forward function and its
inverse before comparing S. The round-trip bound uses the dew key factor read from
the generated file (1024 for both widths), because every round trip includes dew
iteration; the separate forward O comparison keeps each function's original key.
No fixture factor or base fixture is changed. Route X remains SKIPPED because no
authorized upstream implementation is available.

Regeneration: `nice -n 10 python3 -I tools/sverif/fresh_points.py --date 2026-12-06`.
This run used Python 3.14.4, mpmath 1.3.0 and numpy 2.3.5 as recorded in the TSV header;
the earlier environment version statements are historical. No download was needed.

Given each targeted D1/D2 statement, when its probe or audit runs, then it has the
evidence or specific skip reason in the statement table. The regression test
`tests/sverif.rs::d1_d2_report_records_evidence_or_specific_skip_reason` rejects the
old generic time-limit reason for these statements. D2.10-D2.13 remain SKIPPED for
the precise numerical coverage gaps listed there; their passing API probes are not
numerical formula verification. D1.15 remains SKIPPED for complete binding version coverage, with partial evidence listed.
F1 remains open for these and the other previously listed gaps; D2.14 is resolved.

Validation:

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 14 passed,
  zero failed or ignored (1.81 s); also 14 pass in the gate's no_std run (1.55 s).
- Focused clippy and Python generator lint pass; deterministic regeneration produces
  the identical SHA-256 digest. The no-default-features check passes.
- `XDG_CACHE_HOME="$PWD/target/gate-cache" nice -n 10 tools/gate.sh` passed all
  checks through Windows XLL compilation and lint, then exited 1 at the final
  Wine-backed XLL harness. Its failure is environmental:
  `wineserver: mkdir /run/user/1000/wine/server-2d-6a7968c: Read-only file system`.
  An earlier attempt needed the cache redirect because staticcheck's default cache
  was also read-only. Redirecting XDG_RUNTIME_DIR, TMPDIR and WINESERVER_SOCKET_DIR
  into target/ did not move Wine's socket directory. No gate check was weakened.
- The uncompleted test is `XLL: UDF harness under wine` (the final gate step).
  It needs a writable Wine runtime directory on the gate host. No `GATE GREEN`
  is claimed for this execution. All Rust changes and requested report updates
  are complete; the remaining D1.15/D2.10-D2.13 skips are documented above.

## F1 update: D5 binding and D7 provenance evidence

Rows D5.3, D5.6 to D5.9, D5.18 and D7.1 to D7.7 now carry command output in the table.
Error variants that no public binding replay triggers:

- C public calls: Panic (code 5) and UnknownError (code 6). NotConverged is built only in the internal `error_mapping` tests, not by a public dew or bubble call.
- Go cgo: NotConverged conversion is not exercised by `TestAgreement`.
- Python ctypes: NotConvergedError, NullPointerError, PanicError and UnknownError have no established trigger.
- wasm: boundary codes 4, 5 and 6 are not triggered by the 5700-row replay; only core codes 1 to 3 and BAD_CALL 100 appear.

## Recheck 2 (SVERIF-4-RECHECK-2)

Base commit: 8435bdb7930a75668236097cd57aab8c14520242. Date: 2026-12-06.

- All 23 pre-existing SVERIF tests pass, zero ignored (2.56 s). There was no ignored
  failing test to enable. Missing coverage has no failing reproducer; it stays open
  with its specific table reason rather than adding an invented ignored test.
- F1 remains open, grade B. The passing R2 probes close their targeted checks: shared
  API/derivative slice contracts D1.10-D1.14/D1.19, independent S D2.14, and the yes
  rows in D3/D4. They do not close the broader finding. Outstanding numerical checks:
  D1.15; D2.10-D2.13; D3.2/D3.3/D3.5/D3.7/D3.8/D3.13-D3.15/D3.18/D3.20;
  D4.13/D4.16-D4.18. Partial binding and provenance
  checks D5.1-D5.5/D5.8-D5.17 and D7.3-D7.5/D7.7 also remain explicit.
- F2 is closed as a behavior check: vle_nonfinite_inputs_and_callback_outcomes passes
  at both component positions and widths. No successful nonfinite output occurs.
  Accepted callback infinities are the zero-contribution limits described above;
  NaN/opposite infinities return NoValue. Missing public documentation belongs to F3.
- F3 remains open, grade B. Re-read shared item docs, numerical docs and release scope;
  D6.1/D6.3 still have their named gaps. D6.4-D6.6 now have concrete partial/gap
  evidence instead of the old generic time-limit skip. No production docs are fixed here.
- Independent recomputation used the existing fresh_points.py functions without writing
  generated data: all 20 functions, 120 fresh inputs and 230 scalar rows exactly match
  the stored O/S text, with O at 60 and S at 250 digits. No fixture was hand edited.
  D2.10-D2.13 remain unproved because the generator does not select these cases/keys.
- Optional tools retried: cargo --list has llvm-cov but no public-api. Coverage remains
  unrun because it is not numerical proof. Route X remains SKIPPED: PROVENANCE.md
  forbids activity-library source/code, and no authorized upstream text is available.
  No network or new source was used. D1.18 is an audited exclusion, D5.18 an absent
  optional binding, neither a missing implementation defect.
- Existing tests/replay_guard.rs provides the beyond-bound perturbation evidence missing
  from the earlier row; D7.5 remains partial for the full property/spec audit.
- The new Rust tests recheck_report_has_current_dispositions and
  recheck_followups_have_r3_scope_and_criteria first failed on the old artifacts.
  They check the report dispositions/stamp, specific skip reasons, and R3 row shape.
- Focused validation after report edits: 25 passed, 0 failed, 0 ignored (2.47 s).
  Both new artifact tests complete in under 0.01 s. Formatting passes.
  Workspace SVERIF also passes all 25 (3.16 s); replay_guard passes all seven
  perturbation/acceptance checks (0.46 s), and all 43 core doctests pass.
- Gate: pending final execution with the requested local temporary/cache folders.

## Follow-up R3-6: validation independence and bound evidence

F1 stays grade B; no ignored test existed. D7.3, D7.4, D7.7 now have executed evidence; D7.5 stays partial for the private replay loops of the four derivative test files. Other F1 items of Recheck 2 are unchanged.

- O/S/P map: tests/sverif.rs `ROUTE_MAP`, one line per spec (see D7.4). Route S is `fresh_route_s_f64`/`_f32` for the 20 fixture keys and the generator `S:` header agreement for the 8 derivative functions.
- Bounds: `k * eps * scale` per fixture row, as read; none loosened. A scale-0 (zero-fraction) output must stay exact.
- Optional sources and tools are not correctness evidence: route X, cargo public-api and llvm-cov stay SKIPPED (see Tools). PROVENANCE.md and AGENTS.md source rules are kept: no activity-library code read, no network.

Timing, each test alone (`cargo test --offline -q --test <file> -- --exact <name>`), and the wrong behavior that fails:

| Test | Time | Rejected mutant |
|---|---|---|
| sverif every_spec_has_an_executed_o_s_p_map_for_both_widths | 0.46 s | route_map_audit_rejects_a_missing_test, route_map_audit_rejects_an_ignored_test |
| sverif reference_routes_never_call_the_crate | 0.01 s | route_audit_rejects_a_crate_call, route_audit_rejects_a_foreign_import |
| sverif property_agree_rejects_swapped_outputs, property_agree_rejects_a_value_beyond_its_bound, property_close_rejects_nan_and_beyond_bound | 0.00 s each | the test is the mutant (should_panic) |
| replay_guard every_key_bound_is_tight_and_zero_fractions_are_checked (f64, f32) | 2.30 s | +2 bounds on all rows and on zero-fraction rows only |
| replay_guard every_key_rejects_wrong_errors_and_swapped_outputs (f64, f32) | 1.42 s | wrong error, value for error, reversed outputs |

## R3-4: binding version and error coverage (SVERIF-FIX-R3-4-BINDING-CONTRACTS)

Tests only. New tests and the command that runs each:

- `capi/tests/binding_contracts.rs` (`cargo test -p ricemath-activity-capi --test binding_contracts`, 7 passed): `rm_activity_version` equals core `VERSION` and the package version; InvalidInput detail carries the core name and reason; a later success clears code, set, counts, values, field and reason; a null output gives kind NullPointer with the field name `out`; a null detail pointer is accepted; the kind names for 0 to 6 and an unknown kind; eight threads with their own detail structs keep their own code and field (D1.15 for C, D5 error and detail coverage for C).
- `wasm/tests/named-generic.mjs` (`node wasm/tests/named-generic.mjs target/wasm/activity.wasm`, run by `tools/gate.sh`): 12 input pairs (f64 and f32; success, x1 out of range, NaN, t below zero) give equal result bits and equal status, code, input and reason through the named member, `call` with slots and `call` with an object; the wasm `version` equals the root Cargo.toml version; the run is under five seconds (D1.15 for wasm, D5.8).
- Go `TestVersionAndModule` and Python `test_contract` already compare their versions to Cargo.toml and were not changed.

Variants with no public trigger, classified by reading the code and not by an unsafe call:

- NotConverged: built only by `dew_pressure` after DEW_STEPS iterations (`src/vle.rs:211`); no fixture input that reaches it through a public binding is known, so C, cgo, ctypes and wasm code 3 stay untriggered here.
- Panic (code 5): `guard` uses `catch_unwind` (`capi/src/lib.rs:188`); no public input that panics is known, and none was invented.
- UnknownError (code 6): `Error` is `#[non_exhaustive]` (`src/error.rs:13`) and every current variant has a mapping (`capi/src/lib.rs:164`); the code can only occur after a new core variant is added.
- NullPointer is reachable in C (tested above); ctypes passes Python objects and builds its own pointers, and wasm boundary codes 4 to 6 come from the same C encoding, so neither has a public null trigger.

D1.15 stays SKIPPED for Perl, Excel, MATLAB and ctypes runtime version equality; the grade stays B.


## Recheck 3 (SVERIF-4-RECHECK-3)

Base commit: 4810cf4511854d6f910bc6c23a1bc17eb369760e. Date: 2026-12-07.

- `cargo test --offline --test sverif` before this row: 47 passed, 0 failed, 0 ignored (3.41 s).
  No fix row left an ignored test, so no `#[ignore]` was removed.
- R3-1 added tests but did not update the table. Re-read and re-graded: D3.2, D3.8, D3.13, D3.14,
  D3.18 now yes; D3.5 and D3.20 partial; D3.3 stays SKIPPED with its narrower reason; D3.7 is no (F4).
- F4 is new, grade C: the R3-1 test notes an overflow of `n * n` in `Interaction::new`. The ignored test
  `interaction_new_rejects_a_dimension_whose_square_overflows` fails in debug and in release builds
  (`cargo test --offline [--release] --test sverif interaction_new_rejects -- --ignored`: 1 failed, panic at
  src/interaction.rs:38 and :41). Code is not changed here.
- R3-2, R3-3, R3-6 rows were already recorded by their rows and still pass. D2.10-D2.13 stay SKIPPED:
  `grep -c 'dn\|stability' tools/sverif/fresh_points.py` prints 0, so the generator still writes no fresh
  derivative O/S rows; the oracle interpreter with mpmath is available, so the reason is missing generator
  scope, not a missing tool. Route X and cargo public-api stay SKIPPED (no permitted upstream text; tool absent).
- R3-4 rows stay as written: D1.15 SKIPPED for Perl, Excel, MATLAB and ctypes runtime versions; D5.3/D5.8/D5.9 partial.
- R3-5: D6.4 and D6.6 closed (yes); D6.1, D6.3, D6.5 partial. F3 stays open, grade B.
- F1 stays open, grade B: D1.15, D2.10-D2.13, D3.3, D3.5, D3.20, D5 partial rows, D7.5.
- Grade: C, the lowest open finding (F4). Follow-up rows: docs/sverif/followups.md (SVERIF-FIX-R4-1 to R4-6).
- Gate: `bash tools/gate.sh` with a run-local XDG_CACHE_HOME exits 0, last line `GATE GREEN`. With TMPDIR also
  inside the checkout (target/sverif-tmp) it exits 1 at the Octave `test_pkg` step: `out_dir must be outside
  the source tree`. That is a limit of the temporary folder location, not a test failure.

SVERIF: C 2026-12-07 4810cf4511854d6f910bc6c23a1bc17eb369760e

## Recheck 4 (SVERIF-4-RECHECK-4)

Base commit: 156a48ac32981bc367e0f59c41bdada38f4e6505. Date: 2026-12-26. The Recheck 4 text supersedes the grade and the dispositions above.

- New public names since 4810cf4511854d6f910bc6c23a1bc17eb369760e: 30 (38 to 68 names by `git grep`, `const fn` and
  `fn` forms of `batch_kernel` and `unifac_dn_work_len` counted once each): batch (6), electrolyte (5), uncertain
  electrolyte (3), `wilson_ln_gamma_dn`, the temperature forms of Wilson, NRTL, UNIQUAC, UNIFAC and Dortmund (14), and
  the two UNIFAC work-length functions. The definitions D1.20 to D7.9 were written in docs/sverif/dod.md before any body
  of them was read.
- Tests: `cargo test --offline --test sverif` -> `67 passed; 0 failed; 0 ignored`. 51 old tests plus 16 new tests in
  module `added`. `cargo clippy --offline --test sverif` prints no error; `python3 tools/lint/check_lints.py` prints
  `lint standard v1: ok`. The whole gate was not run in this row (too long for the session); the factory runs it.
- Fresh points: `python3 -I tools/sverif/fresh_points.py --date 2026-12-26` writes 290 rows (old 230 rows unchanged, 60 new
  rows for `dhll_ln_gamma`, `edh_ln_gamma`, `davies_ln_gamma`, `pitzer_ln_gamma`, `pitzer_osmotic_coefficient`,
  `edh_ln_gamma_propagate` (gradient), `wilson_ln_gamma_dt`, `wilson_excess_enthalpy`). Values come from mpmath at 60
  digits and a second method (120-digit closed form, a second differentiation step, or the Gibbs derivative for the
  enthalpy). The test `new_fresh_points_f64` and `new_fresh_points_f32` pass. NRTL, UNIQUAC, UNIFAC and Dortmund
  temperature forms and the amount matrices have no fresh O/S rows: they are checked by route P (central differences of the
  public activity functions, identities), not by mpmath points.
- Finding F4: closed. Test `interaction_new_rejects_a_dimension_whose_square_overflows` passes (usize::MAX and 2^32+1);
  `interaction_dimension_overflow_two_more_inputs` passes for usize::MAX/2+1 and usize::MAX-1.
- Finding F2: stays closed; `vle_nonfinite_inputs_and_callback_outcomes` passes.
- Finding F1: open, grade B. D2.10 to D2.13 stay SKIPPED (no fresh O/S rows for the binary derivatives, the NRTL, UNIQUAC and
  regular matrices; reason: generator scope). D3.3, D3.5, D3.20 stay as in the table. D1.15 and the D5 partial rows stay.
- Finding F3: open, grade B (D6.1, D6.3, D6.5 partial; the new items give `read: none` sources only).
- No new finding: no check of this row failed, so no test is ignored. Changed old row: D3.7 is yes (F4 closed).
- Old statements D1.1 to D7.8: all old tests ran again (see the count above); the table above keeps its yes, no, SKIPPED and
  partial values, with the one change D3.7 = yes.

### Statements added since 2026-12-07

| Id | Result | Evidence |
|---|---|---|
| D1.20 | yes | `new_fresh_points_f64` and `new_fresh_points_f32` call the five electrolyte functions in both types |
| D1.21 | yes | `edh_uncertain_forms` calls `edh_ln_gamma_u`, `edh_ln_gamma_propagate` and `PitzerSaltU::new_u` (exact fields) |
| D1.22 | yes | `new_fresh_points_f32` (Wilson, f32), `dt_forms_match_finite_differences_and_the_enthalpy_identity` (all six, f64); tests/derivatives_t.rs replays both types |
| D1.23 | yes | `dn_forms_match_finite_differences_and_symmetry` (f64); tests/derivatives_n.rs replays both types |
| D1.24 | yes | `unifac_work_lengths_and_minimum`: 7*g and 6*g; tests/unifac_derivatives.rs replays both types |
| D1.25 | yes | Recheck 5: `cargo test --offline --locked -j 2 --features simd --test batch -- --test-threads=1` executes `simd::both_kernels_equal_bits`, f64/f32 fixture comparisons and scalar override true/false. This target reports scalar; no unexecuted architecture kernel is claimed. |
| D2.16 | yes | fresh rows `dhll_ln_gamma`, `edh_ln_gamma`, `davies_ln_gamma` (6 each), `new_fresh_points_f64` |
| D2.17 | yes | fresh rows `pitzer_ln_gamma`, `pitzer_osmotic_coefficient` (6 each), `new_fresh_points_f64` |
| D2.18 | yes | fresh gradient rows `edh_ln_gamma_propagate` (12), `edh_uncertain_forms` (value, deviation, central difference) |
| D2.19 | yes | Recheck 5: regenerated fresh repair O/S rows check Wilson, NRTL and UNIQUAC temperature derivatives/enthalpies; `repairs::fresh_derivatives_f64`/`_f32` and `_round_once` pass; finite-difference/enthalpy identities also pass. |
| D2.20 | yes | Recheck 5: regenerated fresh repair O/S rows check UNIFAC and Dortmund temperature derivatives/enthalpies in both widths, with final-rounding and identity checks. |
| D2.21 | yes | Recheck 5: regenerated fresh repair O/S rows check Wilson, UNIFAC and Dortmund amount matrices in both widths, including exact zero amounts; symmetry/null-sum tests pass. |
| D2.22 | yes | `batch_forms_equal_scalar_lanes`: equal bits for the four batch forms, both types |
| D3.21 | yes | `electrolyte_rejects_bad_inputs_and_has_zero_limits`: NaN, both infinities, negative values, zero charge; I=0 gives 0 |
| D3.22 | yes | `electrolyte_range_ends_do_not_panic`: subnormal, MIN_POSITIVE, MAX, f32 narrowing gives NoValue |
| D3.23 | yes | `pitzer_edges`: unbalanced charge, zero count, alpha and a_phi not positive, negative molality; molality 0 gives 0 and 1 |
| D3.24 | yes | Recheck 5: `repairs::uncertain_error_variants` passes, explicitly matching Unavailable, BadStdDev and BadCorrelation; existing EDH error tests also pass. |
| D3.25 | yes | Recheck 5: `repairs::temperature_lengths_and_domains_both_widths` passes exact and one-short work/out at n=1,2,3 for Wilson, NRTL, UNIQUAC and Dortmund; `added::unifac_work_lengths_and_minimum` passes for group forms. |
| D3.26 | yes | Recheck 5: the same temperature boundary test passes zero-amount endpoints, all-zero/negative composition rejection and n=1 in both widths; existing group-form checks pass. |
| D3.27 | yes | `batch_forms_equal_scalar_lanes`: unequal lengths give BatchError with name and counts, empty batch, endpoints |
| D4.19 | yes | `electrolyte_identities`: ba=0 equal bits, Davies/dhll near 0, doubling a |
| D4.20 | yes | `pitzer_gibbs_duhem`: phi-1 = ln g - (1/m) int ln g dm to 1e-7 for two salts at three molalities |
| D4.21 | yes | Recheck 5: `repairs::pitzer_exact_uncertainty` verifies both Pitzer uncertain outputs equal the plain nominal bits and have zero deviations in both widths, including zero molality; EDH exact uncertainty tests pass. |
| D4.22 | yes | `dt_forms_match_finite_differences_and_the_enthalpy_identity`: hE = -R t^2 sum x dlnγ/dT for 8 cases, bit-equal under scaling by 2 |
| D4.23 | yes | `dn_forms_match_finite_differences_and_symmetry`: symmetry and null sums at 1e-10 |
| D4.24 | partial | `added::dt_forms_pure_and_permutation` passes the pure enthalpy limits; its body does not permute components. Temperature-form component permutation remains unverified; ordinary activity permutation tests do not close this statement. |
| D4.25 | yes | Recheck 5: `added::batch_forms_equal_scalar_lanes` passes lane reversal; `tests/batch.rs::simd::both_kernels_equal_bits` executes all four batch forms in both widths with scalar override true and false. Only kernels available on this target are covered. |
| D5.19 | yes | Recheck 5: `python3 -I tools/check_sverif_bindings.py --check` prints binding declaration inventory OK; `repairs::binding_inventory_is_current` passes. docs/sverif/bindings.md lists present/absent declarations for every added item in C/wasm/Python/Go; this is source inventory, not runtime coverage. |
| D6.7 | partial | Function section checks and doctests pass for the new functions; direct audit of PitzerSaltU type finds incomplete item-level metadata. Bibliography check explicitly retains 41 citation gaps; source availability and exhaustive example association remain limits. |
| D7.9 | yes | `new_fresh_points_cover_families_and_miss_fixtures`: 8 keys, at least 4 inputs each, no input in tests/data/electrolyte.tsv; the generator takes only inputs outside the fixture cases |

## Repair disposition (ACTIVITY-SVERIF-FIX-OPEN-FINDINGS)

The repair introduced the evidence below without assigning a grade. Recheck 5 independently
reruns that evidence; the current statement tables and rewritten follow-up ledger supersede
the repair proposals and earlier open/no/SKIPPED dispositions.

- 98 new independent derivative/enthalpy values cover 21 keys, with interior and
  zero-amount points. Tests: `repairs::fresh_derivatives_f64`, `_f32`, and
  `repairs::fresh_derivatives_round_once`. Generated by `tools/sverif/repair_points.py`.
- `repairs::temperature_lengths_and_domains_both_widths` checks exact/short buffers
  and invalid domains at dimensions 1–3. `repairs::uncertain_error_variants` checks
  error variants; `repairs::pitzer_exact_uncertainty` checks exact uncertain limits.
- `repairs::signed_zero_subnormal_max_both_widths` adds representative extreme-field
  probes. Exhaustive positional and all-domain claims are not inferred.
- `docs/sverif/bindings.md` replaces the missing new-name source inventory, including
  feature-gated declarations and explicit absences. Its standard-library generator is
  checked by `repairs::binding_inventory_is_current`.
- Shared constants have examples and explicit metadata. Literature verification remains
  limited by missing source texts, as recorded in the generated bibliography register.
- The ledger audit `repairs::every_open_statement_has_a_repair_or_repository_limit`
  prevents an unresolved report-table row from losing its disposition.
- Full gate execution belongs to the factory for this session; focused validation is
  recorded in the worker notes. Historical gate results above do not certify this head.

SVERIF: B 2026-12-26 156a48ac32981bc367e0f59c41bdada38f4e6505

## Recheck 5 (independent verification)

Date: 2026-12-31. Reviewed task base: 4a474c94821a9ecadfa7c5786b857c996364cef7.
This section supersedes the earlier finding dispositions and stamps. No production code,
fixture tolerance, model equation or source-read status was changed by this recheck.

| Finding | Status | Grade | Rechecked evidence and remaining scope |
|---|---|---|---|
| F1 | open | B | Fresh derivative references, uncertainty variants, temperature contracts, binding inventory and scalar override have executed proof. D1.15, D2.10, D3.3, D3.5, D3.20, D5.9, D7.5 and D4.24 remain partial or SKIPPED for the precise reasons in the statement tables. |
| F2 | closed | A | `cargo test --offline --locked -j 2 --test sverif vle_nonfinite_inputs_and_callback_outcomes -- --exact` passes. Bubble -inf and dew +inf callback limits yield finite pressure and a zero contribution; opposite infinities/NaN are rejected. This closes the observed behavior check, without inferring a blanket nonfinite rejection policy. |
| F3 | open | B | fn_docs, core doctests, function section and bibliography checks pass; the three named constant examples are repaired. D6.1, D6.3, D6.5 and D6.7 remain partial: item-level metadata and exhaustive example association are incomplete. Missing approved source texts are a literature-verification limit, not proof of an incorrect formula. |
| F4 | closed | A | `cargo test --offline --locked -j 2 --test sverif interaction_new_rejects_a_dimension_whose_square_overflows -- --exact` and `cargo test --offline --locked -j 2 --test sverif added::interaction_dimension_overflow_two_more_inputs -- --exact` pass. The two tests run without ignore and exercise checked dimension overflow. |

### Reproduction and limits

- System `python3 -I -c 'import mpmath'` succeeds; no fallback interpreter is needed.
  Actual oracle environment: Python 3.14.4, mpmath 1.3.0, numpy 2.3.5. Earlier claims
  of unavailable system mpmath or versions 1.4.1/2.5.5 are historical, not this run.
- `python3 -I tools/sverif/fresh_points.py --date 2026-12-26` writes 290 rows;
  `python3 -I tools/sverif/repair_points.py --date 2026-12-31` writes 98 rows.
  Both were independently rerun and compared byte-for-byte to the checked inputs.
  SHA256: fresh_points.tsv `aa8e548bbca927fbeb04de95b72c09e3020a49b7c1226dd7d79c994e16e99a80`;
  repairs.tsv `cbf0e5d9d327bcbdf9f9f2852ca71d9c51ea8e9c2fc0afba305bf601a3cb6b92`.
  O/S disagreements are rejected before rounding by the generators. Repair rows cover
  21 keys at an interior and a zero-amount point, not all possible inputs or isolated terms.
- Focused commands and final counts are recorded below. Every formerly no/SKIPPED/partial
  statement has a current table disposition backed by these runs or a direct source/test audit.
  No ignored runtime test remains; the ignored-test auditor's synthetic input is not an ignored test.
- `cargo --list` confirms public-api absent and llvm-cov present. The declaration inventory
  is checked directly; optional coverage was not run under the session instruction and is
  not mathematical evidence. Route X remains a repository limit: AGENTS.md forbids reading
  or running another activity library, and no authorized upstream implementation is present.
  It is a conditional route, not a failed numerical result. Missing source text cannot be
  replaced by invented locators or by prohibited parameter tables/paid standards.
- The full `tools/gate.sh` is reserved for the factory by the session rules. Historical
  GATE GREEN lines do not certify this head; acceptance criterion 3 awaits that run.

### Executed focused checks

All commands below exited 0 on the rechecked checkout. Cargo commands used `nice -n 10`
and `-j 2`; all are offline/locked. No whole-gate command was run.

| Command | Result |
|---|---|
| `cargo test --offline --locked -j 2 --test sverif --test replay_guard --test fn_docs` | SVERIF 78, replay_guard 10, fn_docs 11 passed; zero failed/ignored. |
| `cargo test --offline --locked -j 2 --no-default-features --test sverif` | 78 passed; zero failed/ignored. |
| `cargo test --offline --locked -j 2 --features simd --test batch -- --test-threads=1` | 3 passed, including scalar override true/false in both widths. |
| `cargo test --offline --locked -j 2 -p ricemath-activity-capi --test binding_contracts` | 7 passed; zero failed/ignored. |
| `cargo test --offline --locked -j 2 --doc` | 78 core doctests passed; zero failed/ignored. |
| `cargo build --offline --locked -j 2 --release -p ricemath-activity-capi` | Fresh static/shared C artifacts built. |
| `cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_activity_capi.a -ldl -lpthread -lm -o target/capi/smoke` then `target/capi/smoke` | 229 checks, 0 failures. |
| `cargo build --offline --locked -j 2 --release -p ricemath-activity-wasm --target wasm32-unknown-unknown` | Fresh wasm artifact built. |
| `node wasm/tests/check-types.mjs target/wasm32-unknown-unknown/release/ricemath_activity_wasm.wasm` | 3 exports, 47 members, package public. |
| `node wasm/tests/named-generic.mjs target/wasm32-unknown-unknown/release/ricemath_activity_wasm.wasm` | 50 input pairs agree in results and errors. |
| `cargo run --offline --locked -j 2 --quiet -p ricemath-activity-wasm --example fixture_results -- electrolyte derivatives > target/capi/sverif-wasm-fixtures.tsv` then `node wasm/tests/replay.mjs target/wasm32-unknown-unknown/release/ricemath_activity_wasm.wasm target/capi/sverif-wasm-fixtures.tsv` | 6027 fixture rows equal in bits; 94 native rows explicitly not stated on the wire are outside this comparison. |
| `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` | Passes without a new exception. |
| `RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked -j 2 --workspace --no-deps` | Passes; the prior strict-rustdoc locator finding stays closed. |
| `python3 -I tools/lint/check_lints.py` | lint standard v1: ok, 3 existing baseline exceptions. |
| `python3 -I tools/lint/check_fn_docs.py` | Public function rustdoc sections OK. |
| `python3 -I tools/check_sverif_bindings.py --check` | binding declaration inventory OK. |
| `python3 -I tools/bibliography.py --check` | 68 functions, 27 complete, 41 in the gap list. |

The updated report-grade regression failed before the Recheck 5 section existed, then
passed after the report update. A subsequent parser correction excludes the finding-table
header; it does not relax finding statuses, evidence or the lowest-open-grade assertion.
Both report/follow-up checks complete in under 0.01 s. The closed-finding commands in
the finding table were also run separately and each passed one exact test.

Grade B is the lowest grade of the open findings F1 and F3; F2 and F4 remain closed.

SVERIF: B 2026-12-31 4a474c94821a9ecadfa7c5786b857c996364cef7
