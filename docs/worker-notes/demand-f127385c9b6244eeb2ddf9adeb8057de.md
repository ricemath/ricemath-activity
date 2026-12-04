Continue retained MATLAB error forms and fixture replay implementation.
Check the reported C detail pointer mismatch and repair its cause.
Preserve existing acceptance tests and allowed scope; run the declared gate.
Confirmed both scalar dispatch paths passed a pointer-to-pointer; corrected them to forward the caller-owned detail pointer.
The first focused build needed target/matlab created; reran with that build directory. MEX now compiles; Octave replay is running.
Focused error tests pass (5/5). Full gate passed manifest, specs, formatting, Clippy and initial lint checks; replay timing is pending.
Focused Octave suite passed all 18 blocks: 5700 replay rows across 29 functions, zero differences, 30.112 seconds. Full gate remains running.
- 2026-12-04T12:44:05Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: docs/worker-notes/demand-f127385c9b6244eeb2ddf9adeb8057de.md, excel/src/functions.ts, excel/tests/lib/fixtures.ts, excel/tests/replay.test.ts, matlab/src/mex_core.c.
Full gate passed Rust std/no_std tests, rustdoc, microcontroller builds and C smoke checks (229 checks, zero failures); now checking Go and later bindings.
Gate stopped at Staticcheck because its default home cache is read-only in this sandbox. Rerun with XDG_CACHE_HOME in target/cache; no source workaround is needed.
Gate rerun passed Staticcheck and golangci-lint (0 issues) using writable target/cache; Go race tests also passed.
Gate cross-builds and WebAssembly replay passed; WebAssembly matched all 5700 rows. Python binding tests are now running.
Gate exposed two MEX Clang-Tidy findings after the pointer fix: removed else after return and moved the requested output count outside the loop to meet complexity 20.
Focused MEX Clang-Tidy now exits 0. Running the full gate again with the two lint fixes and writable cache.
Clang-Tidy passed in the gate; cppcheck then required any_single scoped inside its array branch. Applied that local declaration change; rerunning the gate.
Full gate now passes all MATLAB style, metric and C lint checks; rebuilt MEX and is running Octave tests.
Final validation: XDG_CACHE_HOME=/home/kevin/.cache/skybuild-keeper-runs/run-78861-3de1816b9a20453d88118a6d91633c8e/demand-f127385c9b6244eeb2ddf9adeb8057de-20261204-064053/work/target/cache nice -n 10 tools/gate.sh exited 0 and ended GATE GREEN. All 18 Octave test blocks passed; replay matched 5700 rows across 29 functions. Focused Octave suite measured 30.112 seconds.
Complete: fixed scalar detail-pointer forwarding and three MEX lint findings; only matlab/src/mex_core.c and this required worker note were changed in this session.
