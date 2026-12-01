This run continues the retained UNIQUAC implementation and preserves its acceptance criteria.
I will reproduce the cognitive-complexity failure and split the affected test into focused tests.
Only the authorized UNIQUAC files and this required worker note will change.
Validation will include focused Rust tests, no-default-features tests, and the project gate.
Reproduced Clippy cognitive complexity 23/20 in input_checks; split Gibbs energy checks into a separate test without removing assertions. CodeGraph status matched this checkout, but its empty index returned no code; inspected the named files directly.
Completed: all 9 UNIQUAC tests pass with default features and no-default-features, including unchanged replay counts and property checks. The full gate exits 0 with GATE GREEN, covering Clippy, fixture integrity, specs, documentation, and the microcontroller build. git diff --check passes; no library, spec, fixture, helper, or tool changes were needed.
