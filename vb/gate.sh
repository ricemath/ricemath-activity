#!/usr/bin/env bash
# Visual Basic gate step: strict build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "vb gate: ERROR: $*" >&2; exit 1; }
for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || fail "required tool $tool is not installed"
done
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

cargo build --release --offline --locked -p ricemath-activity-capi
lib="$PWD/target/release/libricemath_activity_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"

out=target/vb
mkdir -p "$out/nosrc" "$out/example"
# The replay data: the command of the C# step, with its output in target/vb/.
cargo run --offline --locked -j 2 --quiet -p ricemath-activity-wasm --example fixture_results -- electrolyte > "$out/fixture_results.tsv"

nosrc="$PWD/$out/nosrc"
for project in vb/example/Example.vbproj vb/tests/RiceMath.Activity.Vb.Tests.vbproj; do
  nice -n 10 dotnet restore "$project" -p:RestoreSources="$nosrc"
  nice -n 10 dotnet build "$project" --no-restore -c Release -warnaserror
done

export RICEMATH_ACTIVITY_LIB="$lib"
timeout 120 dotnet "$out/RiceMath.Activity.Vb.Tests/bin/Release/net10.0/RiceMath.Activity.Vb.Tests.dll" \
  "$out/fixture_results.tsv" tests/data/uncertain_reference.tsv vb/README.md

# The example of the page: take the code and the output, run the example, compare.
python3 -I - "$out/example" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path("vb/README.md").read_text(encoding="utf-8")
body = text.partition("\n## Example")[2].partition("\n## ")[0]
code = re.search(r"```vb\n(.*?)```", body, re.DOTALL)
output = re.search(r"```text\n(.*?)```", body, re.DOTALL)
if not code or not output:
    sys.exit("vb gate: ERROR: the page has no complete example with its output")
folder = pathlib.Path(sys.argv[1])
(folder / "page_example.vb").write_text(code.group(1), encoding="utf-8")
(folder / "expected.txt").write_text(output.group(1), encoding="utf-8")
PY
# The example of the page must be the program of vb/example/Program.vb.
diff -u <(grep -v '^'"'" vb/example/Program.vb) "$out/example/page_example.vb" || fail "the example of the page is not vb/example/Program.vb"
timeout 120 dotnet "$out/Example/bin/Release/net10.0/Example.dll" > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt" || fail "the example of the page prints other text than the page"
echo "Visual Basic: tests and the example of the page PASS"
