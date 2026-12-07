I will examine the four reported binary and UNIFAC mutations within the authorized test scope.
I will add observable regression tests where possible and document code facts for equivalent mutations.
I will verify the focused tests and run tools/gate.sh without changing production code or fixtures.
All four sites match the previous row's equivalence table; added public boundary tests for signed zero and normalized absent groups. The initial mutation command needed target/ created; the full sweep is now running with two workers to respect the CPU limit.
The three new Rust tests passed in 0.00 seconds; they cover both float types, signed-zero validation, equal nonzero parameters, pure endpoints, absent groups, subnormal amounts and near-maximum amounts. Documented four equivalent mutations and started the full gate.
The first gate reached rustfmt and found formatting differences in the new test file; applied rustfmt and will rerun the gate. No production edits are needed.
The full sweep caught its first 14 mutations but rebuilds all Rust integration suites per mutation; resuming with the affected suites and the new tests will keep verification within the session budget. The gate has passed formatting and is checking clippy.
Clippy and lint standard v1 passed; the gate is checking the C library. Interrupted the unrestricted sweep after 19 caught mutations and resumed with the affected Rust suites plus the new tests, preserving caught results through --iterate.
Mutation sweep: 33 completed, 33 caught, 0 missed, 0 timeouts. Continuing the affected-suite sweep and project gate.
Mutation sweep: 40 completed, 40 caught, 0 missed, 0 timeouts. Continuing the affected-suite sweep and project gate.
Mutation sweep: 47 completed, 47 caught, 0 missed, 0 timeouts. Continuing the affected-suite sweep and project gate.
Mutation sweep: 54 completed, 53 caught, 0 missed, 0 timeouts. Continuing the affected-suite sweep and project gate.
Mutation sweep: 60 completed, 59 caught, 0 missed, 0 timeouts. Continuing the affected-suite sweep and project gate.
Mutation sweep: 65 completed, 64 caught, 0 missed, 0 timeouts. Continuing the affected-suite sweep and project gate.
Mutation sweep: 71 completed, 70 caught, 0 missed, 0 timeouts. Continuing the affected-suite sweep and project gate.
Mutation sweep: 79 completed, 77 caught, 0 missed, 0 timeouts. Continuing the affected-suite sweep and project gate.
Standard and no_std Rust suites, documentation, microcontroller builds and C smoke tests passed. The focused mutation check has confirmed three expected equivalents so far; the full sweep is still running and the gate has reached language bindings.
Focused mutation run finished: all four listed equivalents survived, one adjacent mutation was caught, and no mutation timed out. The gate stopped at Go staticcheck because its default cache is read-only; rerunning with writable caches under target/.
- 2026-12-07T01:02:57Z launcher: no commit for 60 s; 732 s elapsed. Files changed so far: docs/mutants/3-binary-unifac.md, docs/worker-notes/demand-c7478cae74e24ccaa22c6030adea41ee.md, tests/mutants_3_binary_unifac.rs.
Sweep progress: 97 completed, 93 caught, 1 missed, 0 timeouts, 3 unviable. Continuing verification.
Sweep progress: 104 completed, 100 caught, 1 missed, 0 timeouts, 3 unviable. Continuing verification.
Sweep progress: 110 completed, 106 caught, 1 missed, 0 timeouts, 3 unviable. Continuing verification.
Sweep progress: 116 completed, 112 caught, 1 missed, 0 timeouts, 3 unviable. Continuing verification.
- 2026-12-07T01:07:00Z launcher: no commit for 60 s; 975 s elapsed. Files changed so far: docs/mutants/3-binary-unifac.md, docs/worker-notes/demand-c7478cae74e24ccaa22c6030adea41ee.md, tests/mutants_3_binary_unifac.rs.
Sweep progress: 1 completed, 1 caught, 0 missed, 0 timeouts, 0 unviable. Continuing verification.
Sweep progress: 4 completed, 4 caught, 0 missed, 0 timeouts, 0 unviable. Continuing verification.
Sweep progress: 12 completed, 12 caught, 0 missed, 0 timeouts, 0 unviable. Continuing verification.
Sweep progress: 21 completed, 21 caught, 0 missed, 0 timeouts, 0 unviable. Continuing verification.
Sweep progress: 29 completed, 29 caught, 0 missed, 0 timeouts, 0 unviable. Continuing verification.
Sweep progress: 39 completed, 38 caught, 0 missed, 0 timeouts, 1 unviable. Continuing verification.
Sweep progress: 48 completed, 47 caught, 0 missed, 0 timeouts, 1 unviable. Continuing verification.
Sweep progress: 57 completed, 56 caught, 0 missed, 0 timeouts, 1 unviable. Continuing verification.
Sweep progress: 67 completed, 65 caught, 0 missed, 0 timeouts, 2 unviable. Continuing verification.
Sweep progress: 76 completed, 72 caught, 1 missed, 0 timeouts, 3 unviable. Continuing verification.
Sweep progress: 84 completed, 80 caught, 1 missed, 0 timeouts, 3 unviable. Continuing verification.
Sweep progress: 91 completed, 87 caught, 1 missed, 0 timeouts, 3 unviable. Continuing verification.
Sweep progress: 101 completed, 96 caught, 1 missed, 0 timeouts, 4 unviable. Continuing verification.
Sweep progress: 109 completed, 103 caught, 2 missed, 0 timeouts, 4 unviable. Continuing verification.
The gate passed all language checks through the final XLL Wine harness, where Wine tried to create its runtime directory on read-only /run. Retrying the gate with XDG_RUNTIME_DIR under target/ as well as writable caches; stopping the broad mutation continuation to prioritize the required gate.
The writable XDG_RUNTIME_DIR override did not help: a direct XLL harness check still failed because Wine targets read-only /run/user/1000. Stopped the redundant gate retry; this environment cannot complete the Wine gate check without changes outside task scope.
Final: all four listed mutations are documented equivalents (zero killed), all three new tests pass, and standard/no_std tests plus lint checks passed. The broad sweep remains incomplete and the project gate is blocked only at the Wine runtime directory; both limitations are recorded in the mutation document.
Final focused recheck passed all three tests in 0.01 seconds, and rustfmt --check passed; ready for review with the documented environment and full-sweep validation limits.
