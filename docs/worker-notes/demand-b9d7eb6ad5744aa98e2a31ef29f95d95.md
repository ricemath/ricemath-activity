This attempt addresses the post-check findings for the Python ctypes binding.
I will preserve the packet scope and existing behavior while reducing added lines to 400.
I will run Python lint, focused tests, and the declared gate, and record any blocker.

Initial checks: refurb reports no diagnostics; explicit ruff ALL reveals assertion, namespace, and comma rules omitted by the existing gate command.
Focused baseline passed: 73 tests in 0.41 seconds. Refactoring reuses shipped stubs for the callable table and the generated header for ctypes declarations.
Focused refactor tests passed again (73 cases); reducing shared marshaling and derivative documentation next.
- 2026-12-03T11:03:45Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: capi/include/ricemath_activity.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-b9d7eb6ad5744aa98e2a31ef29f95d95.md, python/ricemath_activity/__init__.py, python/ricemath_activity/__init__.pyi, python/ricemath_activity/_errors.py, python/ricemath_activity/_functions.py, python/ricemath_activity/_native.py, python/tests/test_part1.py, tools/gate.sh.
Marshaling now uses the header parameter table for lengths and argument order. All 73 focused tests pass; strict lint fixes are in progress.
Gate passed Rust and C checks (223 C smoke checks); Go staticcheck failed because its default cache is outside writable roots. Next run uses a target-local cache.
All 72 focused tests pass after consolidating the isolated-import check into the public contract test. The strict lint command is now included in the Python gate step.
Strict ruff ALL and format checks now pass. Refurb text mode also passes; its unavailable structured report appears to be a runner-format issue. Budget reduction remains incomplete.
- 2026-12-03T11:07:16Z launcher: no commit for 60 s; 603 s elapsed. Files changed so far: capi/include/ricemath_activity.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-b9d7eb6ad5744aa98e2a31ef29f95d95.md, python/ricemath_activity/__init__.py, python/ricemath_activity/__init__.pyi, python/ricemath_activity/_errors.py, python/ricemath_activity/_functions.py, python/ricemath_activity/_native.py, python/tests/test_part1.py, tools/gate.sh.
Final verification: strict ruff ALL and format checks pass; refurb text mode exits successfully. With XDG_CACHE_HOME under target/cache, tools/gate.sh exits 0 and ends GATE GREEN; its Python step passes 72 tests in 0.65 seconds.
Stopping with the budget finding unresolved: Python files total 417 physical lines, down from 455, and the required C exports, header, smoke checks, documentation and gate additions also count toward the 400-line task budget. No git writes, publication, service changes or network calls were made.
