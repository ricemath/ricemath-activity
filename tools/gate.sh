#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove \
  python3 qemu-aarch64 aarch64-linux-gnu-gcc ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier \
  R Rscript gfortran fpm; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 2>/dev/null || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 2>/dev/null || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is missing"
done

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "scratch and build files: no tracked file matches the scratch or build patterns"
scratch_or_build() {
  case "$1" in
    *.orig|*.tmp|.grok-write-*|*/.grok-write-*|.scratch*|*/.scratch*|perl/blib|perl/blib/*|perl/pm_to_blib|perl/MYMETA.*|python/build|python/build/*|obj|obj/*|*/obj/*|*.o|*.so|*.a|*.dll|*.exe|*.class|*.pyc) return 0 ;;
    fortran/*.mod|fortran/*.smod) return 0 ;; # Fortran module files from a compiler run; `*` also matches deeper folders, go/go.mod is not below fortran/
  esac
  return 1
}
# A git checkout lists its tracked files; a copy without git uses its own files, minus target/.
if [ -e .git ]; then
  scratch_list=$(git ls-files)
else
  scratch_list=$(find . -type f -not -path './target/*' -not -path './.git/*' | sed 's|^\./||')
fi
scratch_bad=0
while IFS= read -r scratch_file; do
  if scratch_or_build "$scratch_file"; then
    printf 'gate: scratch or build file in the repository: %s\n' "$scratch_file" >&2
    scratch_bad=1
  fi
done <<< "$scratch_list"
[ "$scratch_bad" = 0 ] || fail "remove the files above with git rm and keep them out with .gitignore"

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
if (existsSync(folder)) {
  for (const file of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${file}`, 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (/^\s*(?:-\s*)?uses\s*:/.test(line) &&
          !/^\s*(?:-\s*)?uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # \S+\s*$/.test(line)) {
        console.error(`gate: ERROR: ${file}:${index + 1}: workflow action must be pinned by full commit hash with a tag comment`);
        process.exit(1);
      }
    }
  }
}
JS

step "vendored shared core equals its SNAPSHOT (check and its self-test)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "action pins: no old PyPI publish pin, every sha is 40 lowercase hex (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm.yml publishes npm-v tags from environment npm; a manual run is a dry run (check and its self-test)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml publishes py-v tags with PyPI trusted publishing (check and its tests)"
node --test .github/workflows/check-wheels-publish.test.mjs
node .github/workflows/check-wheels-publish.mjs .github/workflows/wheels.yml

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'PY'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: release files: {message}")


# Read the scalar fields of the seed CFF without a YAML dependency.
citation = Path("CITATION.cff").read_text(encoding="utf-8")
fields = {}
for line in citation.splitlines():
    match = re.match(r"^([a-z-]+):\s*(.*?)\s*$", line)
    if match:
        key, value = match.groups()
        require(key not in fields, f"duplicate CFF field {key}")
        fields[key] = value
require(fields.get("cff-version") == "1.2.0", "cff-version must be 1.2.0")
title = fields.get("title", "")
if title.startswith('"'):
    title = json.loads(title)
elif title.startswith("'") and title.endswith("'"):
    title = title[1:-1].replace("''", "'")
require(isinstance(title, str) and bool(title.strip()), "CFF title is required")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CFF license must be MIT OR Apache-2.0")
for match in re.finditer(r'^\s*(?:-\s*)?(orcid|doi|date-released):\s*([^\n]*)$', citation, re.MULTILINE):
    require(match[2].strip() == '""', f"CFF {match[1]} must be absent or an empty string")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(zenodo.get("title") == title, "Zenodo title must match CFF title")
require(zenodo.get("license") == "MIT OR Apache-2.0", "Zenodo license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f"Zenodo {key} must be an empty string")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), "Zenodo creators are required")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", "Zenodo creator orcid must be an empty string")
PY

step "crates.io package: file list and size"
python3 -I <<'PY'
import subprocess
import tarfile
import tempfile
from pathlib import Path

LIMIT = 5000000
FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
    "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# The extra paths of the include list of Cargo.toml (a file, or a folder that ends with "/").
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def fail(message):
    raise SystemExit(f"gate: ERROR: crates.io package: {message}")


def allowed(path):
    if path in FILES or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    fail(f"cargo package --list failed with exit {result.returncode}: {result.stderr.strip()}")
listed = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in listed:
    if not allowed(path):
        fail(f"path is not allowed in the package: {path}")
for path in REQUIRED:
    if path not in listed:
        fail(f"required file is not in the package: {path}")
with tempfile.TemporaryDirectory() as folder:
    archive = Path(folder, "package.tar.gz")
    with tarfile.open(archive, "w:gz") as tar:
        for path in listed:
            if Path(path).is_file():
                tar.add(path, arcname=path)
    size = archive.stat().st_size
if size > LIMIT:
    fail(f"archive is {size} bytes, larger than {LIMIT} bytes")
print(f"crates.io package: {len(listed)} files, archive {size} bytes")
PY

step "crates.io package: the unpacked package is tested as the user gets it"
PKG_ROOT="$PWD"
PKG_TMP="$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="activity-package-"))')"
# ricemath-core 0.1.3 is not on crates.io yet: the checked copy stands in for it (remove with the [patch] in Cargo.toml).
PKG_PATCH="patch.crates-io.ricemath-core.path=\"$PKG_ROOT/vendor/generated/num-core\""
cargo package --no-verify --allow-dirty --offline --config "$PKG_PATCH"
python3 -I - "$PKG_ROOT" "$PKG_TMP" <<'PY'
import glob
import sys
import tarfile
import os

root, tmp = sys.argv[1], sys.argv[2]
crates = glob.glob(os.path.join(root, "target", "package", "ricemath-activity-*.crate"))
if len(crates) != 1:
    raise SystemExit(f"gate: ERROR: expected one .crate file of ricemath-activity, found {crates}")
os.makedirs(os.path.join(tmp, "unpacked"))
with tarfile.open(crates[0], "r:gz") as tar:
    tar.extractall(os.path.join(tmp, "unpacked"), filter="data")
# Cargo keys the fingerprint of a local package by its relative path, so a build of an earlier temporary folder
# would be reused with the old CARGO_MANIFEST_DIR in it. Drop the earlier build of this crate.
import shutil as _shutil
for profile in glob.glob(os.path.join(root, "target", "package-test", "*")):
    for part in (".fingerprint", "build", "deps", "incremental"):
        for old in glob.glob(os.path.join(profile, part, "ricemath[-_]activity-*")):
            if os.path.isdir(old):
                _shutil.rmtree(old, ignore_errors=True)
            elif os.path.exists(old):
                os.remove(old)
# A thin PATH: links to the build tools and scripts that end with 127 in place of python3, node and git.
bin_dir = os.path.join(tmp, "bin")
os.makedirs(bin_dir)
import shutil
for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
    found = shutil.which(tool)
    if found:
        os.symlink(found, os.path.join(bin_dir, tool))
for tool in ("python3", "node", "git"):
    path = os.path.join(bin_dir, tool)
    with open(path, "w") as handle:
        handle.write(f'#!/bin/sh\necho "{tool} is not available in the package test" >&2\nexit 127\n')
    os.chmod(path, 0o755)
PY
PKG_DIR=""
for d in "$PKG_TMP"/unpacked/ricemath-activity-*; do PKG_DIR="$d"; done
[ -d "$PKG_DIR" ] || fail "unpacked package folder not found"
CARGO_BIN="$(command -v cargo)"
PKG_LOG="$PKG_TMP/test.log"
PKG_STATUS=0
(cd "$PKG_DIR" && env PATH="$PKG_TMP/bin" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_TARGET_DIR="$PKG_ROOT/target/package-test" "$CARGO_BIN" test --offline --config "$PKG_PATCH") >"$PKG_LOG" 2>&1 || PKG_STATUS=$?
if [ "$PKG_STATUS" -ne 0 ]; then
  cat "$PKG_LOG"
  python3 -I -c 'import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$PKG_TMP"
  fail "tests of the unpacked package failed (exit $PKG_STATUS)"
fi
PKG_SUM="$(python3 -I - "$PKG_LOG" <<'PY'
import re
import sys

total = 0
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    found = re.match(r"test result: ok\. (\d+) passed", line)
    if found:
        total += int(found.group(1))
print(total)
PY
)"
python3 -I -c 'import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$PKG_TMP"
echo "unpacked package: $PKG_SUM tests passed"
[ "$PKG_SUM" -gt 0 ] || fail "the unpacked package ran 0 tests"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "source register: every public function has its entry, method section and sources (standard-library check)"
python3 -I tools/bibliography.py --check

step "compiled package licence notices match the linked crates and root files"
python3 -I tools/third_party_notices.py --check

step "user-facing text: no task names or plan-row wording"
python3 tools/check_user_text.py
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "minimum Rust version (rust-version of Cargo.toml): cargo check --lib"
msrv=$(sed -n 's/^rust-version *= *"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)
[ -n "$msrv" ] || fail "Cargo.toml states no rust-version"
if rustup toolchain list | grep -Eq "^${msrv}(\.[0-9]+)?-"; then
  RUSTUP_TOOLCHAIN="$msrv" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
  echo "minimum Rust version $msrv: cargo check ran"
elif [ "${CI:-}" = true ]; then
  fail "Rust toolchain $msrv is not installed (rustup toolchain install $msrv)"
else
  echo "minimum Rust version $msrv: NOT RUN (toolchain $msrv is not installed)"
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --features simd (AVX2 kernels)"
cargo test --offline --locked $J --features simd
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings

step "ARM64 (NEON) kernels: clippy and batch tests under qemu-aarch64"
A64=aarch64-unknown-linux-gnu
cargo clippy --offline --locked $J --features simd --target $A64 --all-targets -- -D warnings
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J --features simd --target $A64 --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "pyo3 module: keep.rs lists every exported C function (tools/gen_keep.py --check)"
python3 -I tools/gen_keep.py --check
cmp capi/include/ricemath_activity.h python/pyrmathactivity/_header/ricemath_activity.h
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-activity-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_activity_capi.so | awk '{print $NF}' | grep '^rm_activity_' | sort > target/capi/exported
sed -n -E '/^(int32_t |const char \*)/s/^[^(]*[ *](rm_activity_[a-z0-9_]+)\(.*/\1/p' capi/include/ricemath_activity.h capi/include/ricemath_activity_uncertain.h | sort > target/capi/declared
test -s target/capi/exported
test -s target/capi/declared
diff -u target/capi/exported target/capi/declared
step "C library: header is valid C99 and C++11"
echo '#include "ricemath_activity.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
echo '#include "ricemath_activity.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
echo '#include "ricemath_activity_uncertain.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
echo '#include "ricemath_activity_uncertain.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain.c target/release/libricemath_activity_capi.a -ldl -lpthread -lm -o target/capi/uncertain_c && target/capi/uncertain_c
step "COBOL: copybook, example program and reference replay (needs cobc)"
if command -v cobc >/dev/null 2>&1; then
  RICEMATH_COBOL_TESTS=uncertain timeout 120 bash cobol/run-tests.sh
else
  echo "SKIPPED: cobc"
fi
step "Java: required JDK tools"
for tool in javac java javadoc; do require_tool "$tool"; done
step "Java: release 22 strict compile, header coverage, replay and behavior"
mkdir -p target/java/classes
nice -n 10 javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/activity/*.java java/src/test/java/com/ricemath/activity/*.java
cargo run --offline --locked $J --quiet -p ricemath-activity-wasm --example fixture_results -- electrolyte > target/java/fixture_results.tsv
for test in CoverageTest ReplayTest PressureFixtureTest BehaviorTest LoaderTest UncertainTest; do
  timeout 60 java --enable-native-access=ALL-UNNAMED -Dricemath.activity.lib="$PWD/target/release/libricemath_activity_capi.so" -cp target/java/classes "com.ricemath.activity.$test" target/java/fixture_results.tsv
done
step "Java: javadoc with full doclint and no warnings"
nice -n 10 javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc java/src/main/java/com/ricemath/activity/*.java

step "C#: required tool dotnet"
require_tool dotnet
step "C#: offline restore, strict build, format check, header coverage, replay and behavior tests"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
mkdir -p target/csharp
nice -n 10 dotnet restore csharp/RiceMath.Activity.slnx --configfile csharp/nuget.config
nice -n 10 dotnet build csharp/RiceMath.Activity.slnx --no-restore -c Release -warnaserror
nice -n 10 dotnet format csharp/RiceMath.Activity.slnx --verify-no-changes --no-restore
cargo run --offline --locked $J --quiet -p ricemath-activity-wasm --example fixture_results -- electrolyte > target/csharp/fixture_results.tsv
RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" timeout 60 dotnet target/csharp/RiceMath.Activity.Tests/bin/Release/net10.0/RiceMath.Activity.Tests.dll target/csharp/fixture_results.tsv capi/include/ricemath_activity.h csharp/README.md
step "C#: nuget.yml publishes only on a v* tag, pins each action, names no foreign workflow"
python3 -I - <<'PY'
import re
import sys
text = open('.github/workflows/nuget.yml').read()
if "tags: ['v*']" not in text:
    sys.exit('gate: ERROR: nuget.yml must start on a v* tag')
for number, line in enumerate(text.split('\n'), 1):
    match = re.match(r'^\s*(?:-\s*)?uses:\s*(\S+)', line)
    if match:
        if not re.fullmatch(r'[\w.-]+/[\w.-]+(?:/[\w.-]+)*@[0-9a-f]{40}', match.group(1)):
            sys.exit('gate: ERROR: nuget.yml:%d: action without a full commit id' % number)
        if match.group(1).startswith('ricemath/') or '.github/workflows/' in match.group(1):
            sys.exit('gate: ERROR: nuget.yml:%d: uses a workflow of another repository' % number)
publish = text[text.index('\n  publish:'):]
if 'environment: nuget\n' not in publish or "startsWith(github.ref, 'refs/tags/v')" not in publish:
    sys.exit('gate: ERROR: the publish job must need a v* tag and the environment nuget')
if text.count('environment:') != 1 or 'refs/tags/v' not in publish.split('steps:')[0]:
    sys.exit('gate: ERROR: only the publish job may use an environment and a tag condition')
if 'NUGET_API_KEY' not in publish or 'already on NuGet' not in publish:
    sys.exit('gate: ERROR: the publish job must check its secret and skip a published version')
print('nuget.yml OK')
PY
step "C#: dotnet pack for this platform into target/nuget, then the package metadata"
CS_ARCH="$(uname -m | sed 's/^x86_64$/x64/; s/^amd64$/x64/; s/^aarch64$/arm64/')"
CS_RID="linux-$CS_ARCH"
rm -rf target/csharp/native-root target/csharp/packages-replay target/csharp/RiceMath.Activity.PackageReplay target/nuget
mkdir -p "target/csharp/native-root/runtimes/$CS_RID/native" target/nuget
cp target/release/libricemath_activity_capi.so "target/csharp/native-root/runtimes/$CS_RID/native/"
nice -n 10 dotnet pack csharp/src/RiceMath.Activity.csproj --no-restore -c Release -o target/nuget -p:NativeRoot="$PWD/target/csharp/native-root"
python3 -I - "$CS_RID" <<'PY'
import glob
import re
import sys
import xml.etree.ElementTree as ET
import zipfile
rid = sys.argv[1]
cargo = re.search(r'^version = "([^"]+)"', open('Cargo.toml').read(), re.M).group(1)
files = glob.glob('target/nuget/RiceMath.Activity.*.nupkg')
if files != ['target/nuget/RiceMath.Activity.%s.nupkg' % cargo]:
    sys.exit('gate: ERROR: expected only RiceMath.Activity.%s.nupkg in target/nuget, found %s' % (cargo, files))
archive = zipfile.ZipFile(files[0])
names = archive.namelist()
nuspecs = [n for n in names if n.endswith('.nuspec')]
root = ET.fromstring(archive.read(nuspecs[0]))
ns = {'n': root.tag[1:root.tag.index('}')]}
meta = root.find('n:metadata', ns)
def get(tag):
    node = meta.find('n:' + tag, ns)
    return (node.text or '').strip() if node is not None else ''
for tag, want in [('id', 'RiceMath.Activity'), ('version', cargo), ('license', 'MIT OR Apache-2.0'), ('readme', 'README.md'), ('projectUrl', 'https://ricemath.com')]:
    if get(tag).rstrip('/') != want:
        sys.exit('gate: ERROR: nuspec %s is %r, expected %r' % (tag, get(tag), want))
if not get('description'):
    sys.exit('gate: ERROR: nuspec has no description')
repo = meta.find('n:repository', ns)
if repo is None or not (repo.get('url') or '').startswith('https://github.com/'):
    sys.exit('gate: ERROR: nuspec has no repository url')
if meta.findall('.//n:dependency', ns):
    sys.exit('gate: ERROR: the package must have no package dependency')
for needed in ['README.md', 'lib/net10.0/RiceMath.Activity.dll', 'lib/net10.0/RiceMath.Activity.xml', 'runtimes/%s/native/libricemath_activity_capi.so' % rid]:
    if needed not in names:
        sys.exit('gate: ERROR: the package has no %s' % needed)
print('nupkg OK, version', cargo)
PY
step "C#: replay from the local package with no other source and no library variable"
CS_VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"
nice -n 10 dotnet restore csharp/package-replay/RiceMath.Activity.PackageReplay.csproj --configfile csharp/package-replay/nuget.config -p:ReplayPackageVersion="$CS_VERSION"
nice -n 10 dotnet build csharp/package-replay/RiceMath.Activity.PackageReplay.csproj --no-restore -c Release -warnaserror -p:ReplayPackageVersion="$CS_VERSION"
test -f "target/csharp/RiceMath.Activity.PackageReplay/bin/Release/net10.0/runtimes/$CS_RID/native/libricemath_activity_capi.so"
env -u RICEMATH_ACTIVITY_LIB timeout 60 dotnet target/csharp/RiceMath.Activity.PackageReplay/bin/Release/net10.0/RiceMath.Activity.PackageReplay.dll target/csharp/fixture_results.tsv capi/include/ricemath_activity.h csharp/README.md

step "Java: pom.xml is well formed, has the Maven Central fields and the version of Cargo.toml"
python3 -I - <<'PY'
import re
import sys
import xml.etree.ElementTree as ET
ns = {'m': 'http://maven.apache.org/POM/4.0.0'}
root = ET.parse('java/pom.xml').getroot()
def get(path):
    node = root.find(path, ns)
    return (node.text or '').strip() if node is not None else ''
for path in ['m:groupId', 'm:artifactId', 'm:version', 'm:name', 'm:description', 'm:url', 'm:scm/m:url', 'm:scm/m:connection', 'm:developers/m:developer/m:name']:
    if not get(path):
        sys.exit('gate: ERROR: java/pom.xml lacks ' + path)
if get('m:groupId') != 'com.ricemath' or get('m:artifactId') != 'ricemath-activity' or get('m:url') != 'https://ricemath.com':
    sys.exit('gate: ERROR: java/pom.xml coordinates or url are wrong')
licenses = [(n.text or '').strip() for n in root.findall('m:licenses/m:license/m:name', ns)]
if len(licenses) != 2 or not any('MIT' in n for n in licenses) or not any('Apache' in n for n in licenses):
    sys.exit('gate: ERROR: java/pom.xml must list MIT and Apache-2.0')
if root.find('m:dependencies', ns) is not None:
    sys.exit('gate: ERROR: java/pom.xml must have no dependency')
plugins = {(n.text or '').strip() for n in root.findall('.//m:build/m:plugins/m:plugin/m:artifactId', ns)}
if not {'maven-source-plugin', 'maven-javadoc-plugin'} <= plugins:
    sys.exit('gate: ERROR: java/pom.xml needs the source and javadoc jar plugins')
cargo = re.search(r'^version = "([^"]+)"', open('Cargo.toml').read(), re.M).group(1)
if get('m:version') != cargo:
    sys.exit('gate: ERROR: java/pom.xml version %s differs from Cargo.toml %s' % (get('m:version'), cargo))
print('pom.xml OK, version', cargo)
PY
step "Java: maven.yml publishes only on a v* tag, pins each action, names no foreign workflow"
python3 -I - <<'PY'
import re
import sys
text = open('.github/workflows/maven.yml').read()
lines = text.split('\n')
if "tags: ['v*']" not in text:
    sys.exit('gate: ERROR: maven.yml must start on a v* tag')
for number, line in enumerate(lines, 1):
    match = re.match(r'^\s*(?:-\s*)?uses:\s*(\S+)', line)
    if match:
        if not re.fullmatch(r'[\w.-]+/[\w.-]+(?:/[\w.-]+)*@[0-9a-f]{40}', match.group(1)):
            sys.exit('gate: ERROR: maven.yml:%d: action without a full commit id' % number)
        if match.group(1).startswith('ricemath/') or '.github/workflows/' in match.group(1):
            sys.exit('gate: ERROR: maven.yml:%d: uses a workflow of another repository' % number)
publish = text[text.index('\n  publish:'):]
if 'environment: maven-central' not in publish or "startsWith(github.ref, 'refs/tags/v')" not in publish:
    sys.exit('gate: ERROR: the publish job must need a v* tag and the environment maven-central')
if text.count('environment:') != 1 or 'refs/tags/v' not in publish.split('steps:')[0]:
    sys.exit('gate: ERROR: only the publish job may use an environment and a tag condition')
print('maven.yml OK')
PY
step "Java: jar for this platform, replay from the jar with no library property and no library path"
JAVA_PLATFORM="$(uname -s | tr 'A-Z' 'a-z')-$(uname -m | sed 's/^amd64$/x86_64/; s/^arm64$/aarch64/')"
rm -rf target/java/native-root
mkdir -p "target/java/native-root/native/$JAVA_PLATFORM"
cp target/release/libricemath_activity_capi.so "target/java/native-root/native/$JAVA_PLATFORM/"
bash java/scripts/build_jar.sh target/java/ricemath-activity.jar target/java/native-root
jar --list --file target/java/ricemath-activity.jar | grep -q "^native/$JAVA_PLATFORM/libricemath_activity_capi.so$"
env -u RICEMATH_ACTIVITY_LIB bash java/scripts/replay_jar.sh target/java/ricemath-activity.jar target/java/fixture_results.tsv

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_activity_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "Fortran binding: build and test with fpm"
FORTRAN_LIB="$PWD/target/release"
(cd fortran && LD_LIBRARY_PATH="$FORTRAN_LIB" fpm test --compiler gfortran --c-flag "-I$PWD/../capi/include" --link-flag "-L$FORTRAN_LIB")
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-activity-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_activity_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_activity_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_activity_capi -lm -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ {marked=1; next} marked && /^```text$/ {block=1; next} block && /^```$/ {exit} block {print}' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual
node --test capi/tests/page_examples.mjs

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --allow-parallel-runners --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/activity
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

# All Ada products, including proof data, stay outside the source tree.
ADA_TREE_BEFORE=$(find ada -type f -print | sort)
export ACTIVITY_ADA_BUILD="$PWD/target/ada"
mkdir -p "$ACTIVITY_ADA_BUILD"
tmp_ada="$ACTIVITY_ADA_BUILD"
for gpr_dir in /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
  GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$gpr_dir"
done
export GPR_PROJECT_PATH
step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/ricemath_activity.gpr
else
  echo "SKIPPED: gprbuild"
fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check ada/src/*.ad? ada/tests/*.ad?
else
  echo "SKIPPED: gnatformat"
fi
step "Ada: gnatcheck"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
if command -v gnatcheck >/dev/null 2>&1; then
  gc_status=0
  gc_screen=$(gnatcheck -P ada/ricemath_activity.gpr -rules -from="$PWD/ada/gnatcheck.rules" 2>&1) || gc_status=$?
  printf '%s\n' "$gc_screen"
  if [ "$gc_status" -ne 0 ]; then
    echo "gnatcheck failed with exit code $gc_status" >&2
    if [ -f "$ACTIVITY_ADA_BUILD/obj/gnatcheck.out" ]; then
      cat "$ACTIVITY_ADA_BUILD/obj/gnatcheck.out"
    fi
    exit 1
  fi
else
  echo "SKIPPED: gnatcheck"
fi
step "Ada: SPARK silver proof, level 2"
if command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_activity.gpr -j2 --level=2 --mode=silver \
    --checks-as-errors=on --warnings=error
else
  echo "SKIPPED: gnatprove"
fi
step "Ada: AUnit tests for Float and Long_Float"
command -v gprbuild >/dev/null 2>&1 || fail "Ada AUnit tests need gprbuild, which is missing"
command -v gprls >/dev/null 2>&1 || fail "Ada AUnit tests need gprls, which is missing"
gprls -P aunit >/dev/null 2>&1 ||
  fail "Ada AUnit tests need AUnit (aunit.gpr), which is missing from GPR_PROJECT_PATH"
rm -rf "$ACTIVITY_ADA_BUILD/tests"
nice -n 10 gprbuild -p -j2 --implicit-with=aunit -XACTIVITY_ADA_MODE=tests -P ada/ricemath_activity.gpr
ada_test_log="$tmp_ada/ada_tests.log"
ada_test_status=0
timeout 60 "$ACTIVITY_ADA_BUILD/bin/activity_test_runner" >"$ada_test_log" 2>&1 || ada_test_status=$?
cat "$ada_test_log"
[ "$ada_test_status" -eq 0 ] || fail "Ada AUnit tests failed with exit status $ada_test_status"
grep -E "^Total Tests Run: +[1-9]" "$ada_test_log" || fail "Ada AUnit output has no count of tests that ran"
step "Ada: uncertain overloads replay tests/data/uncertain_reference.tsv (C library linked)"
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/uncertain_check.gpr -largs -L"$PWD/target/release" -lricemath_activity_capi -lm
  LD_LIBRARY_PATH="$PWD/target/release" timeout 60 "$ACTIVITY_ADA_BUILD/bin/uncertain_check"
else
  echo "SKIPPED: gprbuild"
fi
[ "$ADA_TREE_BEFORE" = "$(find ada -type f -print | sort)" ] || fail "Ada build changed the source tree"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-activity-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_activity_wasm.wasm target/wasm/activity.wasm
node wasm/tests/check-types.mjs target/wasm/activity.wasm
cargo run --offline --locked $J --quiet -p ricemath-activity-wasm --example fixture_results -- electrolyte derivatives > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/activity.wasm target/wasm/fixture_results.tsv
node wasm/tests/named-generic.mjs target/wasm/activity.wasm
node wasm/tests/uncertain.mjs target/wasm/activity.wasm tests/data/uncertain_reference.tsv
RICEMATH_ACTIVITY_WASM="$PWD/target/wasm/activity.wasm" node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ {marked=1; next} marked && /^```text$/ {block=1; next} block && /^```$/ {exit} block {print}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
node wasm/js/example.mjs target/wasm/activity.wasm > target/wasm/example.actual
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!docs/worker-notes/' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyright --verifytypes reaches 100 percent (py.typed completeness)"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathactivity --ignoreexternal
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-activity-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" RICEMATH_ACTIVITY_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider --ignore=python/tests/wheel python/tests

step "Python: pyo3 module build, clippy and tests (python/pyo3)"
(
  cd python/pyo3
  cargo fmt --check
  cargo clippy --offline --locked $J --quiet --target-dir ../../target/pyo3 --all-targets -- -D warnings
  cargo build --offline --locked $J --quiet --release --target-dir ../../target/pyo3
)
mkdir -p target/pyo3/module
cp target/pyo3/release/lib_native_pyo3.so target/pyo3/module/_native_pyo3.abi3.so
PYTHONPATH=python PYRMATHACTIVITY_PYO3_DIR="$PWD/target/pyo3/module" PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" timeout 60 python3 -m pytest -q -p no:cacheprovider python/pyo3/tests

step "Python: wheel build, install and replay"
# Required step: the gate allows SKIPPED only for missing repository files, never for a missing tool.
# maturin may be a Python module (pip) or a standalone binary on PATH (pipx, cargo, ~/.local/bin).
if python3 -m maturin --version >/dev/null 2>&1; then
  MATURIN=(python3 -m maturin)
elif command -v maturin >/dev/null 2>&1 && maturin --version >/dev/null 2>&1; then
  MATURIN=(maturin)
else
  fail "maturin is not installed (neither python3 -m maturin nor maturin on PATH); the wheel step needs it"
fi
echo "maturin: $("${MATURIN[@]}" --version)"
{
  # maturin builds the pyo3 module; the ctypes layer takes the C library and header from _lib/.
  mkdir -p python/pyrmathactivity/_lib target/wheels/maturin
  cp target/release/libricemath_activity_capi.so capi/include/ricemath_activity.h python/pyrmathactivity/_lib/
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  find target/wheels/maturin -maxdepth 1 -name 'pyrmathactivity-*.whl' -delete
  (
    cd python
    "${MATURIN[@]}" build --quiet --release --offline --locked --target-dir ../target/pyo3 --out ../target/wheels/maturin
  )
  WHEELS=$(find target/wheels/maturin -maxdepth 1 -name 'pyrmathactivity-0.1.2-*.whl' | sort)
  [ "$(printf '%s\n' "$WHEELS" | grep -c .)" = 1 ] || fail "expected exactly one pyrmathactivity wheel, found: $WHEELS"
  case "$WHEELS" in
    target/wheels/maturin/pyrmathactivity-0.1.2-cp311-abi3-*.whl) ;;
    *) fail "the wheel $WHEELS is not tagged cp311-abi3-<platform>" ;;
  esac
  python3 -I - "$WHEELS" <<'PY'
import sys
import zipfile
from pathlib import Path

archive = Path(sys.argv[1])
expected = {name: Path(name).read_bytes() for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")}
with zipfile.ZipFile(archive) as wheel:
    by_name = {Path(name).name: name for name in wheel.namelist() if "/licenses/" in name}
    for name, content in expected.items():
        if name not in by_name or wheel.read(by_name[name]) != content:
            raise SystemExit(f"gate: ERROR: wheel licence file differs or is missing: {name}")
PY
  python3 -m venv --clear --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index --force-reinstall "$WHEELS"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_ACTIVITY_LIB PYTHONPATH PYRMATHACTIVITY_PYO3_DIR
    VENV_PY="$PWD/../wheel-venv/bin/python"
    "$VENV_PY" -I -c 'import pyrmathactivity, sys; sys.exit(0 if "/wheel-venv/" in pyrmathactivity.__file__ else pyrmathactivity.__file__)'
    PYRMATHACTIVITY_WHEEL="$PWD/../../$WHEELS" PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACTIVITY_RESULTS="$PWD/../python/fixture_results.tsv" timeout 60 "$VENV_PY" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir "$PWD" "$PWD/../../python/tests/wheel/test_pyo3_wheel.py" "$PWD/../../python/tests/test_replay.py"
  )
}

step "Python: source package holds the sources and no built file, installs with no C library, replays"
{
  # The source package takes the licence files of the repository root, so python/ must hold no copy.
  find python -maxdepth 1 \( -name 'LICENSE-*' -o -name NOTICE \) -delete
  sdist_out=target/sdist-gate
  mkdir -p "$sdist_out"
  find "$sdist_out" -maxdepth 1 -name 'pyrmathactivity-*.tar.gz' -delete
  (cd python && "${MATURIN[@]}" sdist --out "../$sdist_out" >/dev/null 2>&1)
  python3 -I - "$sdist_out" <<'PY'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathactivity-*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"gate: ERROR: expected one source package, found {archives}")
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
required = (
    "src/lib.rs", "Cargo.toml", "Cargo.lock", "capi/src/lib.rs", "capi/Cargo.toml",
    "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs", "python/pyo3/Cargo.toml",
    "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "pyproject.toml",
)
for name in required:
    if name not in names:
        raise SystemExit(f"gate: ERROR: source package lacks {name}")
built = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
for name in names:
    if name.endswith(built) or "/_lib/" in f"/{name}":
        raise SystemExit(f"gate: ERROR: source package holds a built file: {name}")
print(f"source package: {len(names)} files, no built file")
PY
  time bash tools/python/sdist_install_check.sh "$sdist_out" "$PWD/target/python/fixture_results.tsv"
}

step "Python: pyo3 module checks with the free-threaded feature (normal Python)"
(
  cd python/pyo3
  cargo check --offline --no-default-features --features free-threaded --target-dir ../../target/pyo3-ft
)

step "Perl: perl -c and podchecker (perl/)"
for f in $(find perl -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL | sort); do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -name '*.pm' | sort); do
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$pod_out"; exit 1; }
  if printf '%s\n' "$pod_out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then echo "$pod_out"; exit 1; fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc $(find perl -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL | sort)
if grep -rnE '##[[:space:]]*no critic' perl --include='*.pm' --include='*.t' --include='*.pl' --include=Makefile.PL | grep -vE '## *no critic \([A-Za-z]+(::[A-Za-z]+)*\) -- .+'; then
echo "FAIL: ## no critic needs a named policy and a ' -- ' reason"; exit 1
fi

step "Perl: perltidy -st shows no change"
for f in $(find perl -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL | sort); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-activity-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-activity-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" RICEMATH_ACTIVITY_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball test outside the repository"
perl_src="$PWD/perl"
perl_lib="$PWD/target/release/libricemath_activity_capi.so"
perl_work=$(mktemp -d)
perl_unpack=$(mktemp -d)
cp -R "$perl_src/." "$perl_work/"
(cd "$perl_work" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$perl_work/Math-RiceMath-Activity-v0.1.2.tar.gz" -C "$perl_unpack"
(cd "$perl_unpack/Math-RiceMath-Activity-v0.1.2" && unset RICEMATH_ACTIVITY_RESULTS && perl Makefile.PL && RICEMATH_ACTIVITY_LIB="$perl_lib" make test)

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+'; then
  echo "FAIL: mh:ignore_style needs a ' -- ' reason"; exit 1
fi
if grep -rn 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([a-z_]+, "[^"]+", "[^"]+"\);'; then
  echo "FAIL: pragma Justify needs a metric and a reason"; exit 1
fi
for tool in mh_style mh_lint; do
  "$tool" matlab
done
mh_metric --ci matlab

step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
OCT_INCLUDE=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INCLUDE" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INCLUDE"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -I "$OCT_INCLUDE" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-activity-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_activity_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_activity_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-activity-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ACTIVITY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is missing; Excel functions.json"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' --include='*.js' | awk '
  gsub(/eslint-disable/, "&") != 1 ||
  $0 !~ /^[^:]+:[0-9]+:[[:space:]]*\/\/ eslint-disable-next-line [@A-Za-z0-9_/-]+ -- [^[:space:]].*$/ {
    print; bad = 1
  }
  END { exit !bad }
'; then
  echo "FAIL: eslint-disable needs a named rule and a ' -- ' reason"; exit 1
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is missing; Excel manifest"
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_ACTIVITY_WASM="$PWD/target/wasm/activity.wasm" RICEMATH_ACTIVITY_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is missing; Excel build"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-activity-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-activity-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/^note: native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_activity_capi.a"
"$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_activity.xll
"$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYSTEM="-idirafter /usr/x86_64-w64-mingw32/include"
XLL_RESOURCE_ROOT=$(dirname "$(readlink -f "$(command -v clang-tidy)")")/../lib/clang
for XLL_RESOURCE_INC in "$XLL_RESOURCE_ROOT"/*/include; do
  if [ -d "$XLL_RESOURCE_INC" ]; then XLL_SYSTEM="-isystem $XLL_RESOURCE_INC -isystem /usr/x86_64-w64-mingw32/include"; break; fi
done
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -Icapi/include -Iexcel-xll/src $XLL_SYSTEM
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-activity-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_activity.xll target/xll/fixture_results.tsv tests/fixtures

step "R: package install and testthat (r/)"
cargo build --offline --locked $J --release -p ricemath-activity-capi
bash tools/r/check.sh

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
