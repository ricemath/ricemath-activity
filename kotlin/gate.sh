#!/usr/bin/env bash
# Kotlin gate step: generator check, strict compile, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "kotlin gate: ERROR: $*" >&2; exit 1; }
for tool in javac java python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || fail "required tool $tool is not installed"
done
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in ../lib beside the real path of kotlinc"

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-activity-capi
lib="$PWD/target/release/libricemath_activity_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"

out=target/kotlin
mkdir -p "$out/java" "$out/classes" "$out/test" "$out/example"
cargo run --offline --locked -j 2 --quiet -p ricemath-activity-wasm --example fixture_results -- electrolyte > "$out/fixture_results.tsv"

javac --release 22 -Xlint:all -Werror -d "$out/java" java/src/main/java/com/ricemath/activity/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" kotlin/src/main/kotlin/com/ricemath/activity/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/test" kotlin/src/test/kotlin/*.kt

cp="$out/java:$out/classes:$out/test:$stdlib"
run() {
  timeout 120 java --enable-native-access=ALL-UNNAMED -Dricemath.activity.lib="$lib" -cp "$cp" "$@"
}
run TestMainKt coverage
run TestMainKt errors
run TestMainKt replay "$out/fixture_results.tsv"
run TestMainKt page

# The example of the page: compile, run, compare with the output of the page.
python3 -I - "$out/example" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path("kotlin/README.md").read_text(encoding="utf-8")
body = text.partition("\n## Example")[2].partition("\n## ")[0]
code = re.search(r"```kotlin\n(.*?)```", body, re.DOTALL)
output = re.search(r"```text\n(.*?)```", body, re.DOTALL)
if not code or not output:
    sys.exit("kotlin gate: ERROR: the page has no complete example with its output")
folder = pathlib.Path(sys.argv[1])
(folder / "Example.kt").write_text(code.group(1), encoding="utf-8")
(folder / "expected.txt").write_text(output.group(1), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes" "$out/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.activity.lib="$lib" \
  -cp "$out/java:$out/classes:$out/example/classes:$stdlib" ExampleKt > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt" || fail "the example of the page prints other text than the page"
echo "Kotlin: tests and the example of the page PASS"
