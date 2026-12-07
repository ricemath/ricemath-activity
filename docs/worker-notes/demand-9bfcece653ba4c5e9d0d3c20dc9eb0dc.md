# Worker notes ACTIVITY-PYTHON-PYO3-PYRMACTIVITY-1
Plan: add python/pyo3 cdylib package (pyo3 pinned, abi3-py311), module pyrmactivity._native_pyo3,
exception classes matching python/pyrmactivity/_errors.py, root workspace exclude, gate step building it,
tests proving each criterion. Why: part (a) of the pyo3 Python route.
- wrote Cargo.toml, lib.rs, workspace exclude; fixing clippy
- module builds, clippy clean; 25/44 tests pass, fixing found field and numpy check
- 44 tests pass, ruff clean; running full gate
