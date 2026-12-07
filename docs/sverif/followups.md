KEY_TAIL: SVERIF-FIX-R3-1-CORE-EDGES
TITLE: SVERIF R3-1: complete core input and precision edge checks
SIZE: m
DEPENDS_ON: none
TEXT: F1 remains grade B for D3.2, D3.3, D3.5, D3.7, D3.8, D3.13, D3.14, D3.18 and D3.20. No ignored test exists to turn on. Extend the existing positional dispatcher with binary sign rules, signed zero/subnormal/MAX inputs, pure/dilution endpoints, constructor dimensions/index/count boundaries, paired-invalid precedence for derivative/UNIFAC signatures, and once-rounded f32 comparisons for M/A/V. Use existing oracle definitions for endpoint references; do not type reference values. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given valid surrounding inputs, When tests/sverif.rs probes each missing domain/constructor/paired-invalid boundary, Then the named result matches dod.md for both widths and each targeted D3 row cites its test.
2. Given pure/dilution and exactly promoted f32 inputs, When endpoint O references and once-rounded outputs are checked in tests/sverif.rs, Then all covered M/A/V calls meet their declared bounds or exact rounding policy, with no tolerance increase.
3. Given the new tests, When the gate runs, Then each test runs under five seconds, the suite passes without new ignored tests, and no production implementation changes.

KEY_TAIL: SVERIF-FIX-R3-2-MODEL-PROPERTIES
TITLE: SVERIF R3-2: complete fresh core model property checks
SIZE: m
DEPENDS_ON: none
TEXT: F1 remains grade B for D4.3-D4.7 and D4.9-D4.10. No ignored test exists to turn on. Cover doubling for all amount-based M/A/V calls, asymmetric component/group/interaction-axis permutations, pure binary endpoints, ideal Wilson/NRTL/UNIQUAC, equal-volume Flory-Huggins, Margules dilution/exchange and zero-parameter van Laar derivative/stability identities. Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh asymmetric inputs, When tests/sverif.rs doubles amounts and permutes every matching axis, Then scalar results are preserved and vector/matrix results transform within the declared property bound in both widths.
2. Given the targeted ideal and endpoint inputs, When tests/sverif.rs evaluates each model identity, Then D4.5-D4.7/D4.9-D4.10 have independent expected outcomes and passing named tests.
3. Given all new tests, When timed under the gate, Then each runs under five seconds and production code and fixture bounds are unchanged.

KEY_TAIL: SVERIF-FIX-R3-3-FRESH-DERIVATIVES-AND-VLE
TITLE: SVERIF R3-3: verify fresh derivative references and remaining VLE identities
SIZE: m
DEPENDS_ON: none
TEXT: F1 remains grade B for D2.10-D2.13, D3.15 and D4.13/D4.16-D4.18. No ignored test exists to turn on. Enable each interaction temperature term separately/together; add fresh binary derivative/stability and NRTL/UNIQUAC/regular matrix O/S references from the existing oracle definitions, symmetric/weighted-null/finite-difference identities, a fresh azeotrope and component equilibrium residuals. Stop at a useful boundary and request a dependent continuation if writing would exceed forty minutes. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh temperature and derivative inputs, When independent O/S references are generated and replayed in tests/sverif.rs, Then D2.10-D2.13 have both-width numerical evidence within unchanged key bounds, with no crate call in the generator.
2. Given fresh derivative matrices and binary compositions, When tests/sverif.rs checks finite differences and algebraic identities, Then symmetry, weighted null sums and stability identities satisfy declared bounds, including endpoints and zero parameters.
3. Given a fresh azeotrope and converged nonideal phases, When tests/sverif.rs checks closure and component equilibrium residuals, Then D3.15/D4.13 pass in both widths with exact zeros where required; each new test runs under five seconds.

KEY_TAIL: SVERIF-FIX-R3-4-BINDING-CONTRACTS
TITLE: SVERIF R3-4: finish binding version and error coverage checks
SIZE: m
DEPENDS_ON: none
TEXT: F1 remains grade B for D1.15 and partial/audited D5 rows. No ignored test exists to turn on. Execute C layout probes and present binding replays, compare binding versions to the Rust version, compare wasm named/generic calls, and trigger reachable error variants. C public NotConverged/Panic/UnknownError, cgo NotConverged, ctypes NotConverged/NullPointer/Panic/UnknownError and wasm boundary codes 4/5/6 lack established public triggers. Classify structurally unreachable variants by read evidence rather than inventing unsafe calls. No new binding is required. Files it may change: capi/tests/, wasm/tests/, go/cgo/activitycgo_test.go, python/tests/, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each present binding, When its existing replay and version probes run, Then D1.15 and D5 have command output and explicit function/precision coverage in the report.
2. Given reachable boundary/core errors and concurrent detail calls, When binding tests exercise public calls, Then code/name/input/reason/steps and detail clearing are preserved; unreachable variants have precise structural reasons.
3. Given wasm named and generic calls, When the same inputs run through both in wasm/tests/, Then results and errors agree and each new test runs under five seconds.

KEY_TAIL: SVERIF-FIX-R3-5-PUBLIC-DOCUMENTATION
TITLE: SVERIF R3-5: close the public documentation gaps
SIZE: m
DEPENDS_ON: none
TEXT: F3 remains grade B for D6.1/D6.3-D6.6, including the public description of F2 callback infinity limits. No ignored test exists to turn on. Document units/ranges/errors, honest source/read/locator metadata, f32 policy or not-applicable classification, and an associated compiling example for each public item. Correct the release-scope summaries that omit module-qualified derivatives or present binding additions; retain explicit exclusions and caller-owned parameters. Read no unapproved external source and preserve read:none/locator:missing where appropriate. Files it may change: src/, README.md, docs/, tests/fn_docs.rs, tests/doc_examples.rs, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public item inventory, When the documentation audit and tests/fn_docs.rs run, Then D6.1/D6.3/D6.4 have complete per-item units/domain/error/citation/precision classifications with no invented locator.
2. Given public examples and release summaries, When doctests and tests/doc_examples.rs run, Then every public item has an associated passing example and D6.5/D6.6 match the present scope and explicit exclusions.
3. Given the passing callback limits test, When the VLE public docs are read, Then accepted zero-contribution infinities and rejected nonfinite outcomes are stated consistently without an implementation change; each new test runs under five seconds.

KEY_TAIL: SVERIF-FIX-R3-6-VALIDATION-PROVENANCE
TITLE: SVERIF R3-6: complete validation independence and bound evidence
SIZE: m
DEPENDS_ON: none
TEXT: F1 remains grade B for partial D7.3-D7.5/D7.7. No ignored test exists to turn on. Map all twelve specs to executed O/S/P tests for both widths, audit the oracle dependency routes and property assertions, and reuse tests/replay_guard.rs beyond-bound/error mutants to prove meaningful failures. Separate optional unavailable sources/tools from correctness evidence and preserve source restrictions. Files it may change: tests/sverif.rs, tests/replay_guard.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the twelve specs and permitted oracle/test sources, When the route audit and named Rust tests run, Then each spec has an explicit O/S/P execution map for both widths and no reference route calls the crate.
2. Given declared bounds and exact-zero fractions, When tests/replay_guard.rs and property assertion audits run, Then outside-bound values, wrong errors and swapped outputs fail without loosening any bound.
3. Given new verification tests, When individually timed and checked against corresponding wrong behavior, Then each runs under five seconds and the report names the timing and rejection evidence.
