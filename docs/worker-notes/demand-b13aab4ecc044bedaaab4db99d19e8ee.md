Inspect merged Python part 2 changes and author post-check findings.
Reduce added function count to at most 12 by reusing existing test helpers.
Run focused Python checks and the project gate; preserve the authorized scope.
Baseline: 137 Python tests pass; refurb exits cleanly and configured ruff checks pass.
Removed two function definitions by folding coverage into core-bit replay and using Mock for callback failures; retained exception identity and added single-call verification.
Focused verification: 136 Python tests pass in 0.96 seconds; configured ruff lint/format and refurb all exit 0.
AST comparison against dependency head confirms 12 net added functions (3 binding helpers, 9 test functions), down from 14. Full gate is running with checkout-local Go caches.
