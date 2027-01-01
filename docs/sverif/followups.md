# Open work after independent Recheck 5

Grade B, 2026-12-31; base 4a474c94821a9ecadfa7c5786b857c996364cef7.
These are follow-up proposals, not changes to any planned task or its work packet.
Only remaining scope is listed; repaired derivative, uncertainty, constant-example,
C smoke, binding-inventory and scalar-override checks need no repeat repair row.

KEY_TAIL: SVERIF-FIX-R6-1-NUMERICAL-REMAINDERS
TITLE: SVERIF R6-1: Finish isolated-term, endpoint and temperature permutation proof
SIZE: m
DEPENDS_ON: none
TEXT: F1: D2.10, D3.3, D3.5, D3.20 and D4.24 remain open. Add missing independent references and positional/property comparisons without changing production formulas or tolerances.
Files it may change: tests/sverif.rs, tests/sverif/, tools/sverif/
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given isolated a/b/e/f terms and activity endpoints, When independently generated O/S rows are replayed in tests/sverif.rs, Then both widths satisfy existing bounds (tests/sverif.rs::fresh_points_f64 and fresh_points_f32).
2. Given signed zero, smallest subnormal and MAX in each float position, When the positional matrix runs in tests/sverif.rs, Then each call yields its named error or an independently checked finite result without panic (new extreme_positions test).
3. Given exactly promoted f32 VLE inputs and permuted temperature-form components, When tests/sverif.rs compares the calls, Then VLE rounds once and temperature outputs/enthalpy obey permutation (new vle_round_once and temperature_permutation tests).

KEY_TAIL: SVERIF-FIX-R6-2-ITEM-DOCUMENTATION
TITLE: SVERIF R6-2: Complete public item metadata and example associations
SIZE: m
DEPENDS_ON: none
TEXT: F3: D6.1, D6.3, D6.5 and D6.7 remain partial. Include types, constructors, constants and generated forms. Keep honest missing/read:none metadata where sources were not read.
Files it may change: src/, tests/fn_docs.rs, docs/bibliography/, docs/methods/
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public item including Interaction and PitzerSaltU, When tests/fn_docs.rs audits item metadata, Then units/domain/errors/precision and honest citation explanations are present (new public_item_metadata test).
2. Given every public item, When its associated example is compiled by core doctests and the mapping is checked in tests/fn_docs.rs, Then each item has a passing named association (new public_item_examples test).

KEY_TAIL: SVERIF-FIX-R6-3-BINDING-VERSIONS
TITLE: SVERIF R6-3: Verify remaining installed binding versions and reachable error states
SIZE: m
DEPENDS_ON: none
TEXT: F1: D1.15 and D5.9 remain partial. Verify independent package versions; preserve explicit no-public-trigger limits for boundary-only or forward-compatible errors.
Files it may change: capi/tests/, wasm/tests/, python/tests/, perl/, excel/, matlab/, tests/sverif.rs
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given built binding packages, When their version entry points run, Then each reports the package/core version (capi/tests/binding_contracts.rs::version_equals_core_and_package_version plus new runtime comparisons).
2. Given malformed wasm dispatch and every publicly reachable numerical/boundary error, When wasm/tests/named-generic.mjs and wasm/tests/replay.mjs run, Then status/code/input/reason agree; untriggerable variants retain source-based explanations.

KEY_TAIL: SVERIF-FIX-R6-4-DERIVATIVE-REPLAY-GUARDS
TITLE: SVERIF R6-4: Prove private derivative replayers reject beyond-bound mutations
SIZE: m
DEPENDS_ON: none
TEXT: F1: D7.5 remains partial for the private derivative replay loops. Do not weaken assertion bounds.
Files it may change: tests/binary_dx.rs, tests/nrtl_dn.rs, tests/uniquac_dn.rs, tests/regular_dn.rs, tests/sverif/
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each private derivative replay family in both widths, When its result is perturbed beyond the existing declared bound, Then a Rust regression in its test file rejects it (new rejects_beyond_bound tests).
2. Given private derivative replay expected outputs, When outputs or error variants are swapped, Then the same Rust regressions reject the mutation while original rows still pass.

## Repair evidence

This ledger records executed evidence from independent Recheck 5. Each open row states
what remains; the report contains commands, counts and the current grade.

| Finding or statement | Disposition and proof or repository limit |
|---|---|
| F1 | open: grade B; remaining numerical, version and replay gaps are listed in Recheck 5. |
| F2 | repaired previously; `vle_nonfinite_inputs_and_callback_outcomes` pins the finite zero-contribution limits and rejected callback values. No ignored test remains to enable. |
| F3 | open: repaired for shared-constant examples and explicit metadata; `repairs::shared_constant_examples_are_present` and core doctests. Source verification cannot close in this repository: authorized papers have not been read and no paper text is available offline; generated References and the function register retain their explicit missing-citation classifications. |
| F4 | repaired previously; `interaction_new_rejects_a_dimension_whose_square_overflows` and `added::interaction_dimension_overflow_two_more_inputs` execute without ignore. The historical D3.7 “no” is superseded. |
| D1.15 | open: `shared_api_constants_and_version` and C `version_equals_core_and_package_version` pass. Runtime equality for all independently installed bindings remains unverified; Rust/C equality does not prove Perl, Excel, MATLAB or ctypes package equality. |
| D2.10 | open: Reason: `interaction_terms_separately_and_together` passes in both widths against independent closed-form Wilson arithmetic; source order in src/interaction.rs matches G5. Fresh high-precision O/S rows for each isolated a/b/e/f term remain absent; repair rows use combined terms. |
| D2.11 | repaired Recheck 5: byte-identical O/S regeneration of 98 repair values; `repairs::fresh_derivatives_f64`, `repairs::fresh_derivatives_f32`, `repairs::fresh_derivatives_round_once` pass for binary derivatives/stability, including zero fractions. |
| D2.12 | repaired Recheck 5: the same regenerated repair rows and three replay/rounding tests check every NRTL/UNIQUAC matrix entry in both widths at interior and zero-amount inputs. |
| D2.13 | repaired Recheck 5: the same regenerated repair rows and three replay/rounding tests check both regular matrices in both widths at interior and zero-amount inputs. |
| D3.3 | open: `repairs::signed_zero_subnormal_max_both_widths` and constructor/domain tests pass. Representative fields are covered; an exhaustive cross-model positional signed-zero/subnormal/MAX matrix with independent finite reference comparisons is still absent. |
| D3.5 | open: Fresh derivative repair rows include exact zero-amount references, checked by `repairs::fresh_derivatives_f64`/`_f32`; activity fresh rows cover near endpoints. `fresh_model_scale_and_pure_limits` and binary endpoint tests pass. Exact independent activity endpoint rows across M remain absent. |
| D3.7 | repaired Recheck 5: `interaction_new_rejects_a_dimension_whose_square_overflows`, `added::interaction_dimension_overflow_two_more_inputs`, constructor dimension/nonfinite tests pass without ignore. src/interaction.rs uses checked_mul and names n on overflow. F4 is closed. |
| D3.20 | open: `f32_outputs_round_once_from_promoted_f64` passes for binary activity/Gibbs; `repairs::fresh_derivatives_round_once` passes for 21 derivative/stability/enthalpy keys. Narrowing overflow tests pass. VLE bitwise promoted-f32 equivalence remains untested. |
| D5.3 | repaired Recheck 5: freshly built C static library, strict C99 compile and execution of capi/tests/smoke.c pass; C binding_contracts passes all seven tests. Compile-time struct/layout probes and runtime callbacks cover both precisions. |
| D5.8 | repaired Recheck 5: freshly built wasm; check-types.mjs reports 3 exports, 47 members; named-generic.mjs reports 50 input pairs agree in results and errors; replay.mjs checks named derivative/VLE fixture dispatch and callbacks. Commands and counts below. |
| D5.9 | open: Fresh wasm type/named-generic/replay checks pass; malformed calls and numerical errors retain their fields. C binding_contracts verifies reachable null outputs. No public wasm trigger is known for boundary codes 4/5/6 or numerical NotConverged; source mapping is audited, runtime coverage is not claimed. |
| D6.1 | open: Public function section checker and fn_docs tests pass; repaired constants now state units/domain/errors/precision. Direct audit: Interaction type has only a summary, and PitzerSaltU type lacks complete item-level units/domain/error metadata. Exhaustive item/generated-form coverage remains unproved. |
| D6.3 | open: `python3 -I tools/bibliography.py --check` passes: 68 functions, 27 complete, 41 in the gap list. Shared constants have honest read:none / locator:missing lines. Interaction type and PitzerSaltU type still lack complete item-level citation explanations. No unavailable text is presented as read. |
| D6.5 | open: Core doctests pass, including GAS_CONSTANT, VERSION and NRTL_WORK; `repairs::shared_constant_examples_are_present` passes. The three concrete missing examples are repaired; no exhaustive association of every public item/generated form with an executed example has been established. |
| D7.5 | open: Recheck 5: replay_guard passes all 10 tests, including beyond-bound/zero-fraction/wrong-error/swapped-output rejection in both widths. SVERIF property rejection probes pass. Private derivative replay loops still lack equivalent mutation sweeps; no bound was relaxed. |
| D1.25 | repaired Recheck 5: `cargo test --offline --locked -j 2 --features simd --test batch -- --test-threads=1` executes `simd::both_kernels_equal_bits`, f64/f32 fixture comparisons and scalar override true/false. This target reports scalar; no unexecuted architecture kernel is claimed. |
| D3.24 | repaired Recheck 5: `repairs::uncertain_error_variants` passes, explicitly matching Unavailable, BadStdDev and BadCorrelation; existing EDH error tests also pass. |
| D3.25 | repaired Recheck 5: `repairs::temperature_lengths_and_domains_both_widths` passes exact and one-short work/out at n=1,2,3 for Wilson, NRTL, UNIQUAC and Dortmund; `added::unifac_work_lengths_and_minimum` passes for group forms. |
| D3.26 | repaired Recheck 5: the same temperature boundary test passes zero-amount endpoints, all-zero/negative composition rejection and n=1 in both widths; existing group-form checks pass. |
| D4.21 | repaired Recheck 5: `repairs::pitzer_exact_uncertainty` verifies both Pitzer uncertain outputs equal the plain nominal bits and have zero deviations in both widths, including zero molality; EDH exact uncertainty tests pass. |
| D4.24 | open: `added::dt_forms_pure_and_permutation` passes the pure enthalpy limits; its body does not permute components. Temperature-form component permutation remains unverified; ordinary activity permutation tests do not close this statement. |
| D4.25 | repaired Recheck 5: `added::batch_forms_equal_scalar_lanes` passes lane reversal; `tests/batch.rs::simd::both_kernels_equal_bits` executes all four batch forms in both widths with scalar override true and false. Only kernels available on this target are covered. |
| D5.19 | repaired Recheck 5: `python3 -I tools/check_sverif_bindings.py --check` prints binding declaration inventory OK; `repairs::binding_inventory_is_current` passes. docs/sverif/bindings.md lists present/absent declarations for every added item in C/wasm/Python/Go; this is source inventory, not runtime coverage. |
| D6.7 | open: Function section checks and doctests pass for the new functions; direct audit of PitzerSaltU type finds incomplete item-level metadata. Bibliography check explicitly retains 41 citation gaps; source availability and exhaustive example association remain limits. |


## Repository and source limits

Route X requires another activity-library implementation, forbidden by AGENTS.md;
that conditional route stays unavailable. Literature verification needs approved source
texts and honest locators; prohibited paid standards and unlicensed tables cannot close it.
These limits do not close missing item metadata or substitute for numerical tests.
No new external source was read. The full gate awaits the factory run.
