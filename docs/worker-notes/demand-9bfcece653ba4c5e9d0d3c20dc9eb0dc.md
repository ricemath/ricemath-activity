# demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc (round 2)

Fix post-check findings: pyright errors in python/pyo3/tests/test_pyo3_package.py (lines 12, 104, 121) and bloat 460>400 lines.
Plan: tighten lib.rs and the test file, keep all DoD tests, rerun pyo3 gate step.
- lib.rs cut 219->175 lines, clippy clean; next: pyright fixes + trim tests
