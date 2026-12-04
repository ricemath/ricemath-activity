I will check the repository rules and existing mutation coverage first.
I will keep changes within the authorized tests and mutation report, plus this required record.
I will verify the five reported survivors and the copy_text timeout without changing production behavior.
I will run focused Rust tests and the declared project gate, and record the results.
Existing tests cover the five listed mutations; the first mutation pass is running (66 mutations). I am strengthening observable details and core comparisons before the final pass.
Focused baseline passed all six inherited tests. Added exact error detail masks, untouched scalar output bits, and core error comparisons for empty UNIQUAC and regular fields; added reason-buffer boundary coverage.
Seven focused tests passed in 0.01 seconds. The first mutation run reproduced the copy_text /= timeout; its loop has no progress or iteration bound under the mutation. Production code remains unchanged.
Workspace Clippy passed. The gate is running; the report now separates the timeout from the five killed survivors and describes numeric masks, text boundaries, and core error parity.
First full mutation pass completed: 66 tested, 63 caught, 2 unviable, 1 timeout, no MISSED. Started the required second full pass against the strengthened tests; the gate is checking the workspace.
The second mutation baseline passed. The gate has passed format, Clippy, Rust/C/Python/shell lint and is still in workspace tests; no production source changes are present.
The gate workspace tests passed, including all seven row tests in 0.08 seconds. The second mutation pass again reproduced only the documented copy_text timeout so far.
Workspace tests and the strengthened boundary checks are green. Waiting for the remaining gate checks and final mutation summary; no additional code changes are needed.
The gate passed workspace tests, no_std host tests, and documentation checks. The final mutation pass and platform/binding gate checks are still running.
C smoke tests passed all 229 checks; core microcontroller compilation passed. Corrected the report table to describe all seven decoded kinds and boundary codes precisely.
Second full mutation pass finished with the same result: 63 caught, 2 unviable, 1 documented timeout, no MISSED. Added the verified counts to the report; waiting for the gate to finish.
The first gate stopped at Go staticcheck because its default cache directory is read-only. Retrying the unchanged gate with XDG_CACHE_HOME in writable /tmp; the second mutation pass is complete.
The retry has passed Rust and C checks again and reached Go checks with a writable cache. Both mutation runs have no MISSED entries; all required test and report work is written.
Writable cache resolved staticcheck: Go static analysis reports 0 issues. The gate is now running Go race tests and the remaining binding checks.
- 2026-12-04T05:49:03Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: capi/tests/mutants_1_missing_error.rs, docs/mutants/capi-1-missing-error.md, docs/worker-notes/demand-aec484bbd21a449baa3c0cf6d6c42c13.md.
Go race tests and benchmarks passed. The gate continues through its cross-build matrix; there are no test failures and no further source edits.
Go cross builds passed. WebAssembly replay matched all 5700 rows bit-for-bit, and all 139 Python binding tests passed; Perl checks are running.
Finished: the unchanged gate exits 0 and ends with GATE GREEN using XDG_CACHE_HOME=/tmp/activity-capi-check-cache. Both full mutation runs found no MISSED results; all five survivors are caught and the unbounded mutated copy_text loop is documented. Production code is unchanged.
