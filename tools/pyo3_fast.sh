#!/usr/bin/env bash
# Run the pyo3 package tests against the built module (the same call as tools/gate.sh).
set -eu
cd "$(dirname "$0")/.."
PYTHONPATH=python PYRMATHACTIVITY_PYO3_DIR="$PWD/target/pyo3/module" PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" \
  timeout 60 python3 -m pytest -q -p no:cacheprovider "$@" python/pyo3/tests
