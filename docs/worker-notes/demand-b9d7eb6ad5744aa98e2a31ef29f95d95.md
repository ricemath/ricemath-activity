Implement the authorized ctypes package and Python gate steps.
Inspect C exports and add missing row exports through the generator.
Write failing package tests first, then verify bit parity and error details.
Run focused checks and the project gate; keep generated files consistent.
Initial public-contract test fails as expected before bindings; added seven missing C export pairs and smoke calls.
- 2026-12-03T10:41:05Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/include/ricemath_activity.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-b9d7eb6ad5744aa98e2a31ef29f95d95.md, python/tests/test_part1.py.
Binding factory, native ABI table, exceptions, stubs and gate steps are written; checking lint and first package call.
First Python call passes; full ALL lint overrides configured ignores, so tests and headers must satisfy those rules too.
Native result stream generated; reducing repeated declarations while retaining explicit public stubs.
Added 68 distinct valid-input bit checks, six module/precision error checks, stub/version and subprocess loader tests.
All 68 bit comparisons pass. Corrected error expectations to the core reason; resolving strict lint without suppressions.
73 focused tests pass in 0.63 s; remaining strict lint is the forbidden package-marker path. Full gate is running.
Final focused run confirms package behavior and formatting. Strict ALL lint requires an unlisted __init__.py; current formatted implementation exceeds 400 lines, so owner scope/limit decisions are required.
Stopping for the enumerated-path conflict recorded in NEEDS_OWNER.json. Final checks: 73 Python tests pass in 0.60 seconds; Python formatting and generated header checks pass; C smoke reports 223 checks and no failures. The full gate reached Go staticcheck, then failed because its external cache is read-only. Strict Python lint independently reports only INP001, requiring the unlisted test package marker. The draft contains 621 Python lines and still needs reduction or an owner exception to the 400-line cap. No GATE GREEN result, commit, push, service change, or publication was performed.
