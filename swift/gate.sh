#!/usr/bin/env bash
# Swift gate step: generator check, strict build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "swift gate: ERROR: $*" >&2; exit 1; }
for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || fail "required tool $tool is not installed"
done

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-activity-capi
libdir="$PWD/target/release"
[ -f "$libdir/libricemath_activity_capi.so" ] || fail "the C library was not built: $libdir/libricemath_activity_capi.so"

out="$PWD/target/swift"
mkdir -p "$out"
cargo run --offline --locked -j 2 --quiet -p ricemath-activity-wasm --example fixture_results -- electrolyte > "$out/fixture_results.tsv"
[ -s "$out/fixture_results.tsv" ] || fail "the replay data is empty"
export RICEMATH_REPLAY_TSV="$out/fixture_results.tsv"

flags=(--package-path swift --scratch-path "$out" -Xlinker -L"$libdir" -Xlinker -rpath -Xlinker "$libdir" -Xswiftc -warnings-as-errors)
timeout 600 swift test "${flags[@]}" 2>&1 | tee "$out/test.log"
summary="$(grep -E "Executed [0-9]+ tests?, with [0-9]+ failures?" "$out/test.log" | tail -1 || true)"
[ -n "$summary" ] || fail "the log has no XCTest line 'Executed N tests'"
count="$(printf '%s\n' "$summary" | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')"
failures="$(printf '%s\n' "$summary" | sed -E 's/.*with ([0-9]+) failures?.*/\1/')"
[ "$count" -gt 0 ] || fail "no test ran"
[ "$failures" -eq 0 ] || fail "$failures test failures"
if grep -Eq "Test Case .* skipped|error:|warning:" "$out/test.log"; then fail "the test log has a skipped test, an error or a warning"; fi

# The example of the page: the page and the example program must agree, then run and compare.
python3 -I - "$out" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
body = text.partition("\n## Example")[2].partition("\n## ")[0]
code = re.search(r"```swift\n(.*?)```", body, re.DOTALL)
output = re.search(r"```text\n(.*?)```", body, re.DOTALL)
if not code or not output:
    sys.exit("swift gate: ERROR: the page has no complete example with its output")
source = pathlib.Path("swift/Sources/RiceMathActivityExample/main.swift").read_text(encoding="utf-8")
if code.group(1) != source:
    sys.exit("swift gate: ERROR: the example of the page differs from the example program")
(pathlib.Path(sys.argv[1]) / "expected.txt").write_text(output.group(1), encoding="utf-8")
PY
swift build "${flags[@]}" --product RiceMathActivityExample
"$out/debug/RiceMathActivityExample" > "$out/actual.txt"
diff -u "$out/expected.txt" "$out/actual.txt" || fail "the example of the page prints other text than the page"
echo "Swift: $count tests and the example of the page PASS"
