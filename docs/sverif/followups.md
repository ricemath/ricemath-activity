KEY_TAIL: SVERIF-FIX-R2-1-CORE-EDGE-PROPERTIES
TITLE: SVERIF fix R2-1: tests for the D3 and D4 statements still SKIPPED (finding F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: statements D3.2 to D3.5, D3.9 to D3.20 and D4.2 to D4.18 are still SKIPPED. No ignored test is turned on: none exists. Add tests in tests/sverif.rs for these edge, error and property statements and update the table. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D3 statement still SKIPPED, when its edge or error input is passed to the function, then the result named by dod.md is returned.
2. Given each D4 statement still SKIPPED, when its property is evaluated on fresh interior inputs, then it holds within the bound of the key.
3. Given the report, when the table is read, then each of these statements is yes with a test name, or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R2-2-FRESH-POINTS-AND-D1
TITLE: SVERIF fix R2-2: fresh route S points and the D1 and D2 statements still SKIPPED (finding F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: D1.10 to D1.15, D1.17 to D1.19 and D2.10 to D2.14 are still SKIPPED; route S is not recomputed in fresh_points.py. Run the generator with the sverif venv python if `python3 -I -c 'import mpmath'` fails. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests and generator only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh inputs, when route S is computed in fresh_points.py, then the rows carry an S value and the tests compare it within the key.
2. Given each D1 or D2 statement still SKIPPED, when its test runs, then it passes, or the report names the reason for SKIPPED.

KEY_TAIL: SVERIF-FIX-R2-3-BINDINGS-AND-PROVENANCE
TITLE: SVERIF fix R2-3: D5 binding and D7 provenance statements still SKIPPED (finding F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: D5.3, D5.6 to D5.9, D5.18 and D7.1 to D7.7 are still SKIPPED, and the binding replays do not cover NotConverged, Panic or UnknownError through public calls. Read the replays and run the commands of dod.md. Files it may change: docs/sverif/report.md, tests/sverif.rs. Limits: tests and documents only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D5 and D7 statement still SKIPPED, when its command or read is done, then the report records the output as evidence.
2. Given the binding replays, when their calls are listed, then each uncovered error variant is named in the report.

KEY_TAIL: SVERIF-FIX-R2-4-DOC-GAPS-F2-F3
TITLE: SVERIF fix R2-4: check the documentation gaps and callback infinities again (findings F2, F3)
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2 and F3 of docs/sverif/report.md and statements D6.1, D6.3, D6.4 to D6.6. The test vle_nonfinite_inputs_and_callback_outcomes records the callback infinity behavior; no ignored test exists. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given D6.4 to D6.6, when the docs are read, then each is yes with evidence or SKIPPED with a reason.
2. Given a callback log of infinity at a component, when bubble or dew pressure runs, then a test pins the documented outcome and the report states if it is a defect.
