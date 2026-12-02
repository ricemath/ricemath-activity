Implement the Go float helpers, Groups, and Interaction from the permitted Rust sources.
Write Go tests first, including fixture replay and validation-order coverage.
Keep changes to the five task files plus this required worker note.
Run the focused race tests and project gate; the launcher handles commits.

Tests written first; Rust has no direct fixture replay for these types, so replay shared cases against constructor errors.

Confirmed tests fail without implementation; implemented validation, accessors, and float conversion helpers. Focused race tests are running.

Groups replay passed for both precisions; Interaction replay initially included group-constructor failures, now restricted to component interaction cases.
Focused race tests passed for both precisions; running lint and the full gate.
Split replay parsing to meet complexity limits; kept fixture success and expected-error assertions.
Lint passes with no exceptions. Full gate has passed fixture integrity, Rust lint, Rust/C tests; remaining gate steps are running.
Gate stopped at staticcheck because its default cache is read-only; rerunning with tool caches in /tmp.
