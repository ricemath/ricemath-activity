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
