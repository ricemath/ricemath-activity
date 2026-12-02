Port the nine NRTL and regular-solution functions to Go within the four assigned Go files.
Read the approved Rust implementations and tests, then add failing Go tests before implementation.
Replay both float fixture sets and derivative oracle rows, preserving validation order and errors.
Run the focused race tests and repository gate; leave changes on disk for the launcher.
- 2026-12-02T18:14:58Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-c9615d0de3ea45a497a22d5ea7fd3b71.md, go/nrtl_test.go, go/regular_test.go.
Read model formulas, validation order and Rust property tests; added Go fixture and derivative tests before the implementations, now checking the expected missing-symbol failure.
Confirmed tests fail with all nine missing symbols before implementation. Added the implementations with explicit float64 product rounding; focused race replay is running. Reviewing line limits and property coverage next.
Focused race tests pass: 874 main rows per type plus 21 NRTL and 28 regular derivative rows per type, including errors, scale invariance, rounding, symmetry, Gibbs-Duhem and numerical derivatives. Started the full gate; adding remaining model properties.
Expanded property coverage passes: Gibbs means, independent central differences, pure/ideal limits, volume entropy, amount scaling and f32 rounding. Full gate is still running; checking lint and reducing implementation/test duplication to meet the task limits.
Fixed lint findings by splitting test helpers and avoiding a builtin-name shadow. Added explicit simultaneous-invalid-input tests for validation precedence across activities, energies and derivatives. The full port currently exceeds the 400-line limit; evaluating reduction without dropping required coverage.
Focused race tests and golangci-lint now pass with zero issues. The first gate reached Go checks but staticcheck could not write its default read-only cache; rerunning the unchanged gate with writable /tmp caches. Four Go files total 677 lines, above the required 400-line cap.
Verified the Go gas constant matches the Rust constant and all product-plus-sum expressions use explicit float64 rounding. The gate rerun is progressing through Rust checks with writable caches. Preserving the complete, passing test coverage; the line-cap refactor remains outstanding.
