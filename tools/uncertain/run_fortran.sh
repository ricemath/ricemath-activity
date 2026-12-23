#!/usr/bin/env bash
# Build and run the Fortran tests against the C library in target/release.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
lib="$root/target/release"
cd "$root/fortran"
LD_LIBRARY_PATH="$lib" fpm test --compiler gfortran --c-flag "-I$root/capi/include" --link-flag "-L$lib" 2>&1 | tail -40
