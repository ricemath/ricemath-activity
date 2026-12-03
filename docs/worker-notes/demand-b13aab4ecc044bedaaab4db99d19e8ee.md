Inspect merged Python part 2 changes and author post-check findings.
Reduce added function count to at most 12 by reusing existing test helpers.
Run focused Python checks and the project gate; preserve the authorized scope.
Baseline: 137 Python tests pass; refurb exits cleanly and configured ruff checks pass.
Removed two function definitions by folding coverage into core-bit replay and using Mock for callback failures; retained exception identity and added single-call verification.
