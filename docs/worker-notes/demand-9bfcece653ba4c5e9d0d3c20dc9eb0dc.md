# Worker notes ACTIVITY-PYTHON-PYO3-PYRMACTIVITY-1
Plan: add python/pyo3 cdylib package (pyo3 pinned, abi3-py311), module pyrmactivity._native_pyo3,
exception classes matching python/pyrmactivity/_errors.py, root workspace exclude, gate step building it,
tests proving each criterion. Why: part (a) of the pyo3 Python route.
- wrote Cargo.toml, lib.rs, workspace exclude; fixing clippy
- module builds, clippy clean; 25/44 tests pass, fixing found field and numpy check
- 44 tests pass, ruff clean; running full gate
- 2026-12-07T20:39:05Z launcher: no commit for 60 s; 309 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py, python/pyo3/tests/test_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:40:07Z launcher: no commit for 61 s; 372 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py, python/pyo3/tests/test_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:41:09Z launcher: no commit for 60 s; 433 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py, python/pyo3/tests/test_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:42:11Z launcher: no commit for 60 s; 495 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py, python/pyo3/tests/test_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:43:11Z launcher: no commit for 60 s; 556 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py, python/pyo3/tests/test_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:44:12Z launcher: no commit for 60 s; 616 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py, python/pyo3/tests/test_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:45:14Z launcher: no commit for 60 s; 678 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py, python/pyo3/tests/test_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:46:14Z launcher: no commit for 60 s; 739 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py, python/pyo3/tests/test_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:47:15Z launcher: no commit for 60 s; 799 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py, python/pyo3/tests/test_pyo3_package.py, tools/gate.sh.
- gate passed pyo3 step; waiting for GATE GREEN
- full gate GATE GREEN (exit 0); docs and changelog added after; final commit
