KEY_TAIL: SVERIF-FIX-R4-1-INTERACTION-DIMENSION-OVERFLOW
TITLE: SVERIF R4-1: reject an interaction dimension whose square overflows
SIZE: m
DEPENDS_ON: none
TEXT: F4 is open, grade C (D3.7). `Interaction::new` computes `n * n` without an overflow check (src/interaction.rs:38) and panics for n = usize::MAX in debug and release builds. Return the named InvalidInput for n instead, for f64 and f32, and remove the `#[ignore]` of tests/sverif.rs `interaction_new_rejects_a_dimension_whose_square_overflows`. Check the other constructors and work-length helpers for the same product overflow.
Files it may change: src/interaction.rs, tests/sverif.rs, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given n = usize::MAX or 2^32 + 1 and a one-entry table, When Interaction::new runs, Then it returns InvalidInput naming n or the table and does not panic, in both widths.
2. Given the turned-on test interaction_new_rejects_a_dimension_whose_square_overflows, When `cargo test --offline --test sverif` runs, Then it passes and no test of the suite is ignored.
3. Given every fixture row, When the gate replays them, Then all results keep equal bits and each new test runs under five seconds.

KEY_TAIL: SVERIF-FIX-R4-2-CORE-EDGE-REMAINDERS
TITLE: SVERIF R4-2: finish signed-zero, endpoint and once-rounding edge checks
SIZE: m
DEPENDS_ON: none
TEXT: F1 is open, grade B, for D3.3, D3.5 and D3.20. No ignored test exists to turn on. Add a signed-zero/subnormal/MAX matrix over each scalar and constructor field, independent endpoint references for binary and derivative limits, and f32 once-rounded bit comparisons for the multicomponent activity calls and bubble/dew.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given -0.0, the smallest subnormal and MAX in each scalar and constructor field, When tests/sverif.rs calls each function, Then the result is the named error or a finite value as dod.md states, in both widths.
2. Given exactly promoted f32 inputs, When each multicomponent activity call and bubble/dew run in f32 and f64, Then the f32 bits equal the once-rounded f64 result or the row cites the declared bound.
3. Given the new tests, When the gate runs, Then each runs under five seconds and D3.3, D3.5 and D3.20 cite their tests.

KEY_TAIL: SVERIF-FIX-R4-3-FRESH-DERIVATIVE-REFERENCES
TITLE: SVERIF R4-3: add fresh derivative and interaction-term O/S rows
SIZE: m
DEPENDS_ON: none
TEXT: F1 is open, grade B, for D2.10-D2.13. No ignored test exists to turn on. Extend tools/sverif/fresh_points.py with the binary derivative/stability keys, the NRTL/UNIQUAC/regular derivative matrices and one row per interaction temperature term (a, b, e, f alone and together), using the existing oracle definitions only, and replay the rows in tests/sverif.rs.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the oracle modules, When fresh_points.py runs with the isolated oracle interpreter, Then it writes O (60 digits) and S (250 digits) rows for each derivative key and each interaction term, none equal to a fixture input.
2. Given the generated rows, When tests/sverif.rs replays them in f64 and f32, Then every value meets its unchanged key bound and the generator calls no crate code.
3. Given the new rows and tests, When the gate runs, Then each test runs under five seconds and D2.10-D2.13 cite them.

KEY_TAIL: SVERIF-FIX-R4-4-BINDING-REMAINDERS
TITLE: SVERIF R4-4: finish binding version and boundary code evidence
SIZE: m
DEPENDS_ON: none
TEXT: F1 is open, grade B, for D1.15 and D5.3, D5.8, D5.9 (partial). No ignored test exists to turn on. Compare the Perl, Excel, MATLAB and ctypes runtime versions with the Rust VERSION where the gate can run them, run capi/tests/smoke.c as a program, and trigger wasm boundary codes 4 to 6 where a public input reaches them; record a precise structural reason where none does.
Files it may change: capi/tests/, wasm/tests/, python/tests/, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each present binding, When its version probe runs in the gate, Then the reported version equals the Rust VERSION or the report names why the binding cannot run.
2. Given capi/tests/smoke.c and the wasm boundary codes, When the binding tests run, Then the layout probes execute and each code is triggered or has a structural reason in the report.
3. Given the new tests, When the gate runs, Then each runs under five seconds and D1.15, D5.3, D5.8 and D5.9 cite their command output.

KEY_TAIL: SVERIF-FIX-R4-5-ITEM-CITATIONS-AND-EXAMPLES
TITLE: SVERIF R4-5: add item-level source lines and examples
SIZE: m
DEPENDS_ON: none
TEXT: F3 is open, grade B, for D6.1, D6.3 and D6.5. No ignored test exists to turn on. Give each public constant, Interaction and Groups method and model function an item-level Source line (read: none, locator: missing where no text was read; no invented locator) and give GAS_CONSTANT, VERSION and the work-size constants an associated compiling example.
Files it may change: src/lib.rs, src/nrtl.rs, src/uniquac.rs, src/wilson.rs, src/regular.rs, src/interaction.rs, src/groups.rs, tests/fn_docs.rs, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public item inventory of src/lib.rs, When tests/fn_docs.rs runs, Then each public item has units, domain, errors, a Source line and a precision classification.
2. Given each public constant, When the doctests run, Then each has an associated passing example and no code line is changed.
3. Given the new checks, When the gate runs, Then each runs under five seconds and D6.1, D6.3 and D6.5 cite them.

KEY_TAIL: SVERIF-FIX-R4-6-DERIVATIVE-REPLAY-BOUNDS
TITLE: SVERIF R4-6: prove the derivative replay bounds fail when wrong
SIZE: m
DEPENDS_ON: none
TEXT: F1 is open, grade B, for D7.5 (partial). No ignored test exists to turn on. The private replay loops of tests/binary_dx.rs, tests/nrtl_dn.rs, tests/regular_dn.rs and tests/uniquac_dn.rs have no beyond-bound or wrong-error mutant. Add such mutants without loosening any bound.
Files it may change: tests/binary_dx.rs, tests/nrtl_dn.rs, tests/regular_dn.rs, tests/uniquac_dn.rs, tests/replay_guard.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each derivative fixture key, When a value is moved beyond its bound by +2 bounds, Then the replay check fails, and at +0.5 bound it passes, in both widths.
2. Given a wrong error variant or a value in place of an error, When the replay check runs, Then it fails for each derivative key.
3. Given the new tests, When timed alone, Then each runs under five seconds and D7.5 cites the timing.
