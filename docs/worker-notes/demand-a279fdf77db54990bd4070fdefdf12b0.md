I will update the crates.io release workflow to use the organisation token in the publish step.
I will first inspect the repository rules and the existing release-workflow checker.
I will add regression coverage for misplaced tokens and retain the existing release safeguards.
I will run the focused Node tests and the declared project gate without publishing or changing branches.
Located the OIDC assertions in gate-prerequisites.mjs; I will reuse that checker for positive and misplaced-token regression cases, preserving all other release checks.
Confirmed the new release tests fail against the OIDC workflow, then applied the token-only workflow changes. All 86 prerequisite tests now pass, including job-level, second-step and duplicate-token rejection. The full offline gate is running.
The offline gate has passed release validation, package checks, fixtures, specs, Rust formatting and clippy; it is progressing through the remaining language checks. The workflow diff contains only the requested comment, authentication and token changes.
All focused regression tests remain green. The full gate is compiling the Rust test workspace after passing language lint checks; no gate failure has appeared.
The full Rust workspace tests and doc tests passed, and the generated validation report matches. The gate is now checking no_std mode and the binding builds.
The gate continues compiling the no_std Rust test target without reporting any failure; I am waiting for this required check rather than changing unrelated files.
The no_std tests, documentation build, microcontroller build, generated C header checks and C smoke test passed (229 checks, zero failures). Remaining binding and packaging checks are still running.
The first full gate stopped at Go staticcheck because its default cache is on a read-only filesystem. I will rerun the unchanged gate with XDG_CACHE_HOME under target/ so tool caches are writable.
The rerun with a writable cache has passed the release regressions, Rust workspace/no_std/doc checks and C checks again, and reached Go static analysis without the previous read-only cache error.
Go static analysis reports zero issues; Go race tests and benchmark smoke runs passed. Cross-platform builds and the remaining bindings are next in the unchanged gate.
The second run passed Go analysis, race tests and cross builds, then the launcher Git wrapper produced an invalid archive for the standalone Go check. The identical read-only archive command succeeds with /usr/bin/git. I will rerun using system Git only for archive operations and retaining the writable cache environment.
The third gate run is green through the release regressions, Rust checks, C checks and Go analysis/race tests. It uses the same repository gate with environment-only cache and read-only Git archive adjustments.
- 2026-12-15T01:39:00Z launcher: no commit for 60 s; 768 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-a279fdf77db54990bd4070fdefdf12b0.md.
The standalone Go archive check now passes. WebAssembly replay matched all 5700 rows, its documentation tests passed, and all 195 Python ctypes tests passed; the gate has reached the pyo3 binding.
All 163 pyo3 tests passed. The unchanged gate is building the local Python wheel for its install/replay check; no publish command has been run.
- 2026-12-15T01:41:37Z launcher: no commit for 60 s; 925 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-a279fdf77db54990bd4070fdefdf12b0.md.
Local wheel checks passed (9 tests), all 467 Perl repository tests passed, and the standalone Perl package check passed. The gate has reached MATLAB validation.
- 2026-12-15T01:42:43Z launcher: no commit for 60 s; 991 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-a279fdf77db54990bd4070fdefdf12b0.md.
MATLAB lint and Octave tests passed; Octave replay covered all 5700 rows with zero differences. The gate is now validating the Excel add-in.
Excel formatting, metadata, all 15 Node tests and the add-in build passed. The gate is checking the Windows XLL cross build and C analysis.
The third gate passed through the XLL build and analysis, then Wine could not create its runtime directory under read-only /run/user/1000. I will rerun with XDG_RUNTIME_DIR in target/ as well as the existing cache and read-only archive environment adjustments.
The fourth run has passed release, Rust and C checks again and reached Go checks. Writable cache/runtime directories and system Git for archive operations address the three observed environment failures without editing the gate.
- 2026-12-15T01:47:00Z launcher: no commit for 61 s; 1248 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-a279fdf77db54990bd4070fdefdf12b0.md.
The fourth run passed Go standalone/cross/race checks, WebAssembly replay and Python ctypes tests again. It is continuing through pyo3 and the remaining binding checks with no new failure.
The fourth run passed pyo3 tests and local wheel install/replay again. Perl checks are in progress; the requested workflow and checker changes remain complete and unchanged.
- 2026-12-15T01:49:39Z launcher: no commit for 60 s; 1406 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-a279fdf77db54990bd4070fdefdf12b0.md.
The fourth run has passed Perl and MATLAB/Octave, including the complete fixture replay, and returned to Excel/XLL validation. No further environment failure has appeared.
Final verification: the workflow uses only the organisation secret in the guarded publish step; 86 prerequisite tests pass, including misplaced and duplicated token rejection. Four full gate attempts were made; the last passed every check before the final XLL Wine harness, which cannot create /run/user/1000/wine on this read-only host even with XDG_RUNTIME_DIR overridden. GATE GREEN was not reached. All requested code and tests are written; the remaining verification requires a host with a writable Wine runtime directory. No publishing, tagging, pushing or git writes were performed.
