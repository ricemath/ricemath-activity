This task adds the first common-task guides and public-API example tests.
I will use README links, module specifications, and the validation report as sources.
I will keep the existing plan and library behavior unchanged and run the declared gate.
README reserves five guide paths; this row covers the first four groups and leaves pressure for the next row.
CodeGraph status confirms this checkout, but its empty index returns no symbols; reading local module docs instead.
Added guide acceptance checks first; focused test fails because the four guide files do not exist yet.
- 2026-12-01T15:41:28Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-e9bafb72d877474188dee91f9fcf8bea.md, tests/doc_examples.rs.
All four public-API example tests run; the documentation parity check caught rustfmt differences. Synchronizing the displayed blocks before rerunning the gate.
Four examples compile and run; parity and page-length checks caught formatting drift and pages over 70 lines. Corrected both. Gate also exposes an existing validation-report lint-baseline mismatch outside this task.
Focused suite passes: 9 tests, including four runnable blocks, exact guide/test parity, section checks, and report-value checks. Running the complete declared gate.
Complete: four README-linked guides, each at most 70 lines, with matching runnable public-API tests. All 9 documentation tests pass in default and no_std modes.
Final gate exits 0 and ends GATE GREEN; validation report comparison, rustdoc, clippy, and microcontroller build pass. The existing validation-report exception-count mismatch is reported by the gate and remains outside this task.
