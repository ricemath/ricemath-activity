#!/usr/bin/env bash
# Gate of the PHP package: generated files, build, replay data, syntax, tests, page example.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" = "${BASH_SOURCE[0]}" ] && here="."
cd "$here/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
fail() { echo "php/gate.sh: ERROR: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2 ($(php -r 'echo PHP_VERSION;'))"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail 'the PHP extension ffi is not loaded'

echo "PHP: generated files are current"
python3 -I tools/gen_php.py --check || fail "run python3 -I tools/gen_php.py"

echo "PHP: build the C library"
cargo build --release --offline --locked -p ricemath-activity-capi
lib="$PWD/target/release/libricemath_activity_capi.so"
[ -f "$lib" ] || fail "the build made no $lib"

echo "PHP: make the replay data (the command of the Java step)"
mkdir -p target/php
cargo run --offline --locked -j 2 --quiet -p ricemath-activity-wasm --example fixture_results -- electrolyte > target/php/fixture_results.tsv

echo "PHP: syntax"
for file in php/src/*.php php/tests/*.php; do php -l "$file" >/dev/null || fail "syntax error in $file"; done

export RICEMATH_ACTIVITY_LIB="$lib"
for test in coverage loader errors replay page; do
  echo "PHP: test $test"
  timeout 120 php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$test.php" target/php/fixture_results.tsv
done
echo "PHP: all checks passed"
