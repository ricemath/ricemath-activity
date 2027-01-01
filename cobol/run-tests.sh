#!/usr/bin/env bash
# Build and run the COBOL tests. Run after
# `cargo build --release -p ricemath-activity-capi`.
# Needs cobc (GnuCOBOL 3 or later). Does not install anything.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cobc >/dev/null 2>&1 || { echo "cobol: cobc (GnuCOBOL 3 or later) is not installed" >&2; exit 1; }
LIB="${RICEMATH_LIB_DIR:-$PWD/target/release}"
OUT="${RICEMATH_COBOL_OUT:-$PWD/target/cobol}"
mkdir -p "$OUT"
for t in ${RICEMATH_COBOL_TESTS:-replay functions derivatives uncertain}; do
  cobc -x -free -fstatic-call -I cobol/copy -o "$OUT/$t" "cobol/tests/$t.cob" \
    -L "$LIB" -lricemath_activity_capi -lm
  LD_LIBRARY_PATH="$LIB" "$OUT/$t"
done
