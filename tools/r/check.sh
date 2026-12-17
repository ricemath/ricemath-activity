#!/usr/bin/env bash
# The R step of the gate: install r/ into target/r/lib and run its testthat tests.
# The caller has built the C library in target/release. Offline.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH:$HOME/.local/rlang/bin"
cd "$(dirname "$0")/../.."
root="$PWD"
mkdir -p target/r/lib
cargo run --offline --locked -j 2 --quiet -p ricemath-activity-wasm --example fixture_results > target/r/fixture_results.tsv
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp -R r/. "$tmp/"
RICEMATH_ACTIVITY_INCLUDE="$root/capi/include" RICEMATH_ACTIVITY_LIB_DIR="$root/target/release" \
  R CMD INSTALL --preclean --library="$root/target/r/lib" "$tmp"
cd "$tmp/tests"
R_LIBS="$root/target/r/lib" RICEMATH_ACTIVITY_RESULTS="$root/target/r/fixture_results.tsv" \
  RICEMATH_ACTIVITY_DATA="$root/tests/data" timeout 60 Rscript testthat.R
