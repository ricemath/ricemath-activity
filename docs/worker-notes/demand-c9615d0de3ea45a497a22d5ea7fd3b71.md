I will reduce the existing Go NRTL and regular model changes to the 400-line task budget.
I will preserve the model operations, validation order, and fixture and property coverage.
I will check the focused Go tests and the declared project gate, without git writes.
The initial focused race tests pass; the four Go files contain 677 lines. I will consolidate model dispatch and replay/property checks, preserving fixture counts and validation order.
I replaced duplicate model adapters with one public-API adapter and reused replayValues for derivative bounds; next I will consolidate thermodynamic properties and check formatting and the line budget.
The first consolidation reduced 677 lines to 513 after formatting. Compilation found a callback-signature mismatch and an unused import; I am fixing those while consolidating fixture dispatch further.
The shared dispatch now calls all nine public APIs, and property checks use f64 cases while separately checking rounded f32 calls. The formatted total is 465 lines; I am reducing redundant validation and test setup next.
All focused race tests pass after consolidation. Lint found one oversized test helper; its cache also needs a writable temporary directory. I will split that helper and run the full gate with a temporary lint cache.
I merged regular activity and energy accumulation while retaining each sum and final division order. The Go total is 454 lines; fixture tests are being rerun before further cuts.
The gate passed its Rust, C, fixture, and documentation checks, then staticcheck could not write its cache outside the workspace. I will rerun with a temporary staticcheck cache; the unified replay now checks exact totals for all three fixture files in both types.
- 2026-12-02T18:32:05Z launcher: no commit for 60 s; 609 s elapsed. Files changed so far: docs/worker-notes/demand-c9615d0de3ea45a497a22d5ea7fd3b71.md, go/nrtl.go, go/nrtl_test.go, go/regular.go, go/regular_test.go.
The four Go files now total 399 lines, down from 677. A full gate run reached GATE GREEN; I am running the final gate after restoring the original scale-dependent derivative property bound.
Finished: the final gate exits 0 with GATE GREEN, focused race replays pass all 874 base and 49 derivative rows per type, and the four Go files total 399 formatted lines. No git writes, publish, or push commands were run.
