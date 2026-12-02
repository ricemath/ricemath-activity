Implement caller-owned C error details in capi/src/lib.rs and append the documented C boundary rules to AGENTS.md.
Start with Rust regression tests covering layout, failures, clearing, text copying, panic, and independent callers.
Preserve core error codes and outputs; add the fixed C metadata functions and constants.
Validate with focused C library tests, no-default-features check, and tools/gate.sh.
- 2026-12-02T07:30:55Z launcher: no commit for 60 s; 577 s elapsed. Files changed so far: docs/worker-notes/demand-f458f8937ee744ed9c0fef527bc15bb0.md.
Regression tests failed on the missing struct and ABI additions as required. Implemented compact faults, details, metadata, and macro-based argument changes; next compile and resolve strict lint findings.
Focused tests pass (13 tests). f32 maximum Gibbs inputs produce a finite result, so that test preserves core parity rather than expecting the f64 overflow. Host no-default-features check exposed the existing missing panic runtime for staticlib/cdylib; investigating an in-scope boundary fix while the gate runs.
The first full gate passed lint checks and all Rust tests; it is finishing the embedded build. Added the hosted panic-runtime link within capi/src/lib.rs so the explicitly required no-default-features host check can complete.
- 2026-12-02T07:35:58Z launcher: no commit for 60 s; 880 s elapsed. Files changed so far: AGENTS.md, capi/src/lib.rs, docs/worker-notes/demand-f458f8937ee744ed9c0fef527bc15bb0.md.
- 2026-12-02T07:36:59Z launcher: no commit for 60 s; 941 s elapsed. Files changed so far: AGENTS.md, capi/src/lib.rs, docs/worker-notes/demand-f458f8937ee744ed9c0fef527bc15bb0.md.
- 2026-12-02T07:38:01Z launcher: no commit for 60 s; 1003 s elapsed. Files changed so far: AGENTS.md, capi/src/lib.rs, docs/worker-notes/demand-f458f8937ee744ed9c0fef527bc15bb0.md.
- 2026-12-02T07:39:02Z launcher: no commit for 60 s; 1064 s elapsed. Files changed so far: AGENTS.md, capi/src/lib.rs, docs/worker-notes/demand-f458f8937ee744ed9c0fef527bc15bb0.md.
- 2026-12-02T07:40:04Z launcher: no commit for 60 s; 1126 s elapsed. Files changed so far: AGENTS.md, capi/src/lib.rs, docs/worker-notes/demand-f458f8937ee744ed9c0fef527bc15bb0.md.
Host no-default-features check now passes, as do 11 C library tests without default features. The first gate ended GATE GREEN. Added reason-buffer boundary tests (127/128/long ASCII and a split UTF-8 character) and started the final gate on the complete implementation.
The final gate found a test-only items-after-statements lint in the added truncation case; replaced the local const with a local binding. The required host check passes again; rerunning the gate after this correction.
Completed: final tools/gate.sh exited 0 with last line GATE GREEN; host no-default-features check passed, and C library tests passed with and without default features. Error details, metadata, layout, UTF-8 limits, output preservation, clearing, panic and thread isolation are covered. Changes remain in the authorized C boundary and AGENTS appendix plus this required worker record; no git writes or publication performed.
