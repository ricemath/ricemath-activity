KEY_TAIL: SVERIF-FIX-R5-1-FRESH-DERIVATIVE-REFERENCES
TITLE: SVERIF R5-1: add fresh O/S rows for the derivative and enthalpy families
SIZE: m
DEPENDS_ON: none
TEXT: F1 is open, grade B, for D2.10 to D2.13 (SKIPPED) and for the NRTL, UNIQUAC, UNIFAC and Dortmund temperature forms, excess enthalpies and Wilson, UNIFAC and Dortmund amount matrices (D2.19 to D2.21 have route P evidence only). No ignored test exists to turn on. Extend tools/sverif/fresh_points.py with binary derivative and stability keys, and fresh mpmath rows for these families; replay them in tests/sverif.rs.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md
Limits: tests and generator only; at most 400 rows in the TSV.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the binary, NRTL, UNIQUAC, regular, UNIFAC and Dortmund derivative keys, When the generator runs, Then the TSV holds fresh mpmath rows for each key with inputs outside tests/fixtures/.
2. Given the new rows, When `cargo test --offline --test sverif` runs, Then each row passes in f64 and f32 within its bound.
3. Given the report, When D2.10 to D2.13 are read, Then each is yes with a test name or SKIPPED with a precise reason.

KEY_TAIL: SVERIF-FIX-R5-2-EDGE-REMAINDERS
TITLE: SVERIF R5-2: finish edge checks of core and derivative forms
SIZE: m
DEPENDS_ON: none
TEXT: F1 is open, grade B, for D3.3, D3.5, D3.20 and for the partial D3.24 to D3.26 and D4.21, D4.24, D4.25 of the new functions. No ignored test exists to turn on. Add the signed-zero, subnormal and MAX matrix, length matrices for NRTL, UNIQUAC and Dortmund temperature forms, n=1 and permutation tests, the exact UncertainError variants, the Pitzer `_u` zero deviation, and `force_scalar_kernel` under feature simd.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given -0.0, the smallest subnormal and MAX in each scalar field, When tests/sverif.rs calls each function, Then the result is the named error or a finite value in both types.
2. Given NRTL, UNIQUAC and Dortmund temperature forms at n=1, n=2 and n=3, When work or out is one entry short, Then InvalidInput names it and the exact length succeeds.
3. Given the new tests, When the gate runs, Then each runs under five seconds and the rows D3.24 to D3.26, D4.21, D4.24, D4.25 are yes.

KEY_TAIL: SVERIF-FIX-R5-3-ITEM-DOCS-AND-BINDINGS
TITLE: SVERIF R5-3: item sources, examples and binding coverage of new names
SIZE: m
DEPENDS_ON: none
TEXT: F3 is open, grade B, for D6.1, D6.3, D6.5 and D6.7; F1 is open for D1.15, D5.3, D5.8, D5.9 and D5.19 (SKIPPED). No ignored test exists to turn on. Give each public item an item-level Source line (read: none, locator: missing where no text was read) and a compiling example; search the C, wasm, Go and Python sources for the 30 new names and record present or absent with the base surface.
Files it may change: src/lib.rs, src/interaction.rs, src/groups.rs, tests/fn_docs.rs, capi/tests/, wasm/tests/, python/tests/, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public item inventory, When tests/fn_docs.rs runs, Then each item has units, domain, errors, a Source line and a precision class.
2. Given each public constant, When the doctests run, Then each has a passing example.
3. Given the binding sources, When searched for the 30 new names, Then D5.19 lists each as present or absent and the report cites the command output.

## Repair evidence

Retained review finding (strict rustdoc): repaired. VERSION's `Cargo.toml [package]`
locator is inline code, so rustdoc does not interpret the TOML section as an item link.
The gate's documentation step,
`RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked -j 2 --workspace --no-deps`,
reproduced exit 101 before the repair and passes after it. The existing warnings-as-errors
check is the regression proof; no lint exception was added.

This ledger supersedes the work proposals above. Historical report tables remain an audit trail;
`report.md` ends with the earlier check's stamp, not a newly assigned grade.
A repaired documentation claim does not assert unexecuted numerical or binding coverage.

| Finding or statement | Disposition and proof or repository limit |
|---|---|
| F1 | open: repaired in the areas below: fresh derivative references, temperature contracts, rounding, uncertainty variants, binding inventory. The remaining finite-test and unavailable-source limits are stated individually. |
| F2 | repaired previously; `vle_nonfinite_inputs_and_callback_outcomes` pins the finite zero-contribution limits and rejected callback values. No ignored test remains to enable. |
| F3 | open: repaired for shared-constant examples and explicit metadata; `repairs::shared_constant_examples_are_present` and core doctests. Source verification cannot close in this repository: authorized papers have not been read and no paper text is available offline; generated References and the function register retain their explicit missing-citation classifications. |
| F4 | repaired previously; `interaction_new_rejects_a_dimension_whose_square_overflows` and `added::interaction_dimension_overflow_two_more_inputs` execute without ignore. The historical D3.7 “no” is superseded. |
| D1.15 | open: `shared_api_constants_and_version` and `capi/tests/binding_contracts.rs` verify Rust/C versions. Complete runtime equality cannot close using core tests: independently installed Perl, Excel, MATLAB and Python packages are separate artifacts; source forwarding is not execution evidence. |
| D2.10 | open: `interaction_terms_separately_and_together` tests a/b/e/f separately and together in both widths. Fresh derivative rows use the existing all-term caller tables; they do not supply an independent reference per isolated term. The missing per-term generated comparison remains unverified, rather than inferred from the combined case. |
| D2.11 | repaired: `repairs::fresh_derivatives_f64` and `_f32` replay fresh binary derivative/stability rows; `repairs::fresh_derivatives_round_once` checks promotion and final rounding. |
| D2.12 | repaired: the same fresh replay tests compare every NRTL/UNIQUAC matrix entry against independent high-precision references. |
| D2.13 | repaired: the same fresh replay tests compare both regular matrices at interior and zero-amount inputs. |
| D3.3 | open: `repairs::signed_zero_subnormal_max_both_widths` probes signed zero, smallest subnormal and MAX in representative scalar/table positions. This is not an exhaustive cross-model positional matrix or a guarantee over every finite input. The general all-position requirement remains unverified. |
| D3.5 | repaired: fresh derivative replay includes zero-amount references for all seven matrix models; original `fresh_points_f64`/`_f32` retain near-endpoint activity evidence. Exact activity endpoint O rows outside the derivative families remain unverified. |
| D3.7 | repaired: `interaction_new_rejects_a_dimension_whose_square_overflows`, `added::interaction_dimension_overflow_two_more_inputs`, and constructor boundary tests; the old “no” predates checked multiplication. |
| D3.20 | repaired for derivative families: `repairs::fresh_derivatives_round_once` compares 21 derivative/stability/enthalpy keys. The existing binary rounding and VLE overflow tests remain; bitwise VLE promotion equivalence is not inferred from tolerance replay. |
| D5.3 | open: C compile-time layout probes and `binding_contracts` remain the evidence. Executing the C smoke program is a separate gate step; a Rust replay cannot close the C compiler/ABI claim. The factory must run that declared step. |
| D5.8 | repaired evidence pointer: `wasm/tests/named-generic.mjs` checks named/generic agreement; the earlier “not run in this row” is historical. Runtime proof requires a freshly built WebAssembly artifact and Node, independent of the Rust core replay. |
| D5.9 | repaired reachability explanation: null pointer, panic and unknown error are C boundary states, not three extra core numerical errors. `capi/tests/binding_contracts.rs` verifies reachable null handling. No public core trigger for panic/unknown exists; fabricating one would not prove the exported behavior. |
| D6.1 | open: constants now state domain, units, precision and errors; shared constructors already state units/input/error rules. An exhaustive item-level audit, including every generated number form, is not established by a section-heading checker. |
| D6.3 | open: generated References and `docs/bibliography/functions.toml` are the authoritative per-function register. `read: none` and missing locators remain explicit; this repository cannot close verification of unavailable source texts without approved documents. No locator or source-reading claim is invented. |
| D6.5 | repaired: GAS_CONSTANT, VERSION and NRTL_WORK have associated doctests, checked by `repairs::shared_constant_examples_are_present` and `cargo test --offline --locked --doc -j 2`. This repairs the three concrete missing examples identified by the independent check. |
| D7.5 | open: `tests/replay_guard.rs` proves the common replayer rejects wrong errors, swaps and beyond-bound perturbations. Private derivative replay loops are separate implementations and remain outside that mutation proof; passing fresh references does not establish mutation sensitivity of every private loop. |
| D1.25 | open: default-build batch equality does not execute feature-gated scalar override; `cargo test --offline --locked --features simd --test sverif` is the required separate configuration. |
| D3.24 | repaired: `repairs::uncertain_error_variants` distinguishes Unavailable, BadStdDev and BadCorrelation, instead of accepting any error. |
| D3.25 | repaired: `repairs::temperature_lengths_and_domains_both_widths` checks n=1,2,3 and exact/one-short work/output for Wilson, NRTL, UNIQUAC and Dortmund, both precisions; existing UNIFAC length tests remain. |
| D3.26 | repaired: the same temperature-domain matrix checks zero amounts, all-zero/negative compositions and n=1 in both widths. |
| D4.21 | repaired: `repairs::pitzer_exact_uncertainty` checks exact nominal equality and zero standard deviations for both Pitzer uncertain outputs, both precisions, including zero molality. |
| D4.24 | open: `added::dt_forms_pure_and_permutation` proves pure limits, despite its name. Temperature-form component permutation remains unverified; the core activity permutation tests cannot substitute for that distinct property. |
| D4.25 | open: default batch tests prove lane reversal, not execution of feature-gated scalar override. Feature-enabled verification is a separate gate configuration; no default-build result is presented as SIMD evidence. |
| D5.19 | repaired: `python3 -I tools/check_sverif_bindings.py --check` and `repairs::binding_inventory_is_current` check `docs/sverif/bindings.md`, listing every added item as present or absent for C, wasm, Python and Go. Identifier presence is not runtime coverage. |
| D6.7 | open: published-model accuracy uses f64 computation with one final rounding; source read status remains in generated References. The new numerical tests verify behavior, not the unavailable literature. |

Fresh references: `tools/sverif/repair_points.py --date 2026-12-31` writes
`tests/sverif/generated/repairs.tsv`. O differentiates the local model formulas at 60 digits;
S uses independent central differences at 250 digits (h=1e-100), or the closed Gibbs
energy derivative for enthalpy. O/S disagreement above 1e-40 times scale stops generation.
The replay bound is the existing derivative bound, 512 eps max(1,abs(reference)); it is
a test tolerance at these invented inputs, not a published accuracy bound over the domain.
No production equation or tolerance was changed. No external activity-library code was used.

Optional checks: route X cannot close because no authorized upstream implementation text
is provided and AGENTS.md forbids reading other activity-library code. `cargo public-api`
is optional inventory tooling, not numerical evidence; source declarations supply the inventory.
Coverage tooling is optional and a coverage percentage cannot establish mathematical correctness.
No ignored runtime test exists to enable; the ignored-test auditor includes a synthetic ignored
source string solely to verify that its parser rejects ignored tests.

### Work still required

The following are implementation/test gaps, not limitations imposed by the repository:
isolated-term fresh references (D2.10), exhaustive extreme-input positions (D3.3),
activity endpoint references (D3.5), VLE promotion comparisons (D3.20), exhaustive item
metadata (D6.1/D6.3/D6.7), mutation checks for private derivative replay loops (D7.5),
temperature-form permutation (D4.24), and explicit scalar-override tests (D1.25/D4.25).
They remain open and are not closed merely by this ledger. F1 and F3 remain open.
Authorized source text is additionally needed to close literature verification.
The full gate has not been run in this session, by instruction.
