#!/usr/bin/env bash
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# Install the Python source package in a new virtual environment with NO built C library, check that
# the ctypes layer loaded the C functions from the pyo3 module file, then run the replay test.
set -euo pipefail
[ "$#" = 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "$0")/../.." && pwd)"
folder="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
archive=$(find "$folder" -maxdepth 1 -name 'pyrmathactivity-*.tar.gz' | sort | head -n 1)
[ -n "$archive" ] || { echo "no pyrmathactivity-*.tar.gz in $folder" >&2; exit 1; }
# A new folder outside the repository; the exit trap removes it.
work="$(mktemp -d)"
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_ACTIVITY_LIB PYTHONPATH PYRMATHACTIVITY_PYO3_DIR
offline=()
[ "${CARGO_NET_OFFLINE:-}" = true ] && offline=(--offline)

python3 -m venv --system-site-packages "$work/venv"
bin="$work/venv/bin"
[ -x "$bin/python" ] || bin="$work/venv/Scripts"
if "$bin/python" -m maturin --version >/dev/null 2>&1; then
  "$bin/python" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  # maturin is only a program: build the wheel from the unpacked archive and install it.
  mkdir "$work/unpacked"
  tar -xzf "$archive" -C "$work/unpacked"
  (cd "$work/unpacked"/pyrmathactivity-* && maturin build --quiet --release "${offline[@]}" --out "$work/wheels")
  "$bin/python" -m pip install --quiet --no-deps --no-index "$work"/wheels/pyrmathactivity-*.whl
fi

mkdir "$work/run"
cd "$work/run"
"$bin/python" -I - <<'PY'
import importlib.util
import sys
from pathlib import Path

spec = importlib.util.find_spec("pyrmathactivity")
package = Path(spec.origin).parent
if (package / "_lib").exists():
    sys.exit(f"sdist install check: {package / '_lib'} exists; the source package holds no C library")
import pyrmathactivity._native as native

module = importlib.util.find_spec("pyrmathactivity._native_pyo3").origin
if Path(native.LIB._name).resolve() != Path(module).resolve():
    sys.exit(f"sdist install check: the ctypes layer loaded {native.LIB._name}, not {module}")
print("ctypes layer loaded", native.LIB._name)
PY
PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACTIVITY_RESULTS="$results" timeout 120 "$bin/python" -m pytest -q \
  -p no:cacheprovider --import-mode=importlib --rootdir "$work/run" "$root/python/tests/test_replay.py"
echo "sdist install check: passed"
