# Milestone ACTIVITY-MS-RELEASE-c71899db: Release: the next version

- ACTIVITY-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/activity: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | c4f67d35b7aa43ad502c4117c36ca405229295ec
- ACTIVITY-PYTHON-PYO3-PYRMATHACTIVITY | Python pyrmathactivity by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - ACTIVITY-PYTHON-PYO3-PYRMATHACTIVITY-1 | pyo3 package python/pyo3 with module pyrmathactivity._native_pyo3 and exception classes equal to _errors.py | 88e184ad7c89ce7afcc00c93ee5971ef97052dcb
    - ACTIVITY-PYTHON-WHEEL-PYRMATHACTIVITY | Python wheel pyrmathactivity: the Rust C library inside a platform wheel, import package pyrmathactivity, gate step, wheel workflow | e5ae94864b6351d41aa5cb196b6740308bcde48f
  - ACTIVITY-PYTHON-PYO3-PYRMATHACTIVITY-2 | pyo3 functions with the same names, parameters and defaults as the ctypes package, and the __init__ import switch | 21ac8c3f309a285b33d82b2e6b2f633c961f99e8
  - ACTIVITY-PYTHON-PYO3-PYRMATHACTIVITY-3 | pyo3 replay with equal bits, maturin wheel switch, gate wheel step, wheels workflow and docs/python.md | ee513b84d44b2b7c0d3c0f90974b9c7244097013
