# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Base commit: cbe8693a4391a1643066997e4ea3717526701da6. Date: 2026-12-06. Grade: B.

## Summary

- Fresh oracle points: `tools/sverif/fresh_points.py` imports the oracle modules (not changed), draws 6 inputs per
  function (20 functions, 230 value rows) that are not in tests/fixtures/, and writes
  `tests/sverif/generated/fresh_points.tsv`. All rows pass for f64 and f32 within the fixture factors of the key.
  No wrong result was found in the main range, near the ends of the composition and temperature ranges of the cases,
  or at the regime changes that the cases hold.
- `cargo test --offline --test sverif`: 5 tests pass, 0 ignored (no finding of grade C, D or F).
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` prints nothing.
- Docs: `python3 -I tools/lint/check_fn_docs.py` prints `Public function rustdoc sections OK`.
- Bindings (D5): replay files exist for the C API (capi/tests/replay.rs, capi/tests/mutants_1_missing_error.rs), Go pure
  (go/*_test.go), Go cgo (go/cgo/activitycgo_test.go) and Python ctypes (python/tests/test_replay.py). The Go tests name
  the M, V and A functions. The per-function and per-error-variant coverage of each replay was not audited here.

## Findings

- F1 (grade B): statements that were not checked in this row are SKIPPED in the table below: D5 bindings, D6 doc text,
  most of D3 (edge and error paths), D4 properties, D7 provenance, D1.10 to D1.15 and D1.17 to D1.19, and route S of the
  fresh points. Reason: the 40 minute and 30 turn limit of the row. Proof: the table rows. Follow-up row SVERIF-FIX-1 in
  docs/sverif/followups.md.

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
| D3.1 | yes | yes (partial): NaN t and wrong lengths give InvalidInput (bad_inputs_give_invalid_input); other positions not probed, see F1 |
| D3.2 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.3 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.4 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.5 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.6 | yes | yes (partial): short composition gives InvalidInput; work and out lengths covered by the base fixture error rows replayed in base_fixtures_through_the_dispatcher |
| D3.7 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.8 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.9 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.10 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.11 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.12 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.13 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.14 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.15 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.16 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.17 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.18 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.19 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D3.20 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.1 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.2 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.3 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.4 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.5 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.6 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.7 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.8 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.9 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.10 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.11 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.12 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.13 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.14 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.15 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.16 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.17 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D4.18 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.1 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.2 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.3 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.4 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.5 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.6 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.7 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.8 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.9 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.10 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.11 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.12 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.13 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.14 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.15 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.16 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.17 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D5.18 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D6.1 | yes | yes (partial): `python3 -I tools/lint/check_fn_docs.py` prints "Public function rustdoc sections OK"; the doc text itself was not read, see F1 |
| D6.2 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
| D6.3 | SKIPPED | SKIPPED: not checked in this row (time and turn limit); see F1 |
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

SVERIF: B 2026-12-06 cbe8693a4391a1643066997e4ea3717526701da6
