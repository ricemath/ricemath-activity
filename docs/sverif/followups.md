KEY_TAIL: SVERIF-FIX-1-UNCHECKED-STATEMENTS
TITLE: SVERIF fix 1: tests for the dod.md statements that SVERIF-2 could not check (finding F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: the statements marked SKIPPED (D3 edge and error paths, D4 properties, D5 binding replays, D6 doc text, D7 provenance, D1.10 to D1.15). No ignored test is turned on: SVERIF-2 found no failing statement. Add tests in tests/sverif.rs for D3 and D4, and read the binding replays for D5. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a NaN or infinite float at each input position of each public function, when it is called, then it returns InvalidInput naming that argument.
2. Given the Gibbs excess and ln gamma of each model on an interior composition, when sum x_i ln gamma_i is compared with gE/(R t), then they agree within the bound of the key.
3. Given each binding replay (C, Go, Go cgo, Python ctypes), when its calls are listed, then every function and error variant of the surface present on the base is covered or named in the report.
4. Given the public items of the crate, when their docs are read, then each states units, range and citation, or the report names the item that does not.
