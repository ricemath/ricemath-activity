#!/usr/bin/env bash
# Build the jar: classes from java/src/main plus every native/<os>-<arch>/<file> under the native root.
# Usage: build_jar.sh OUT_JAR NATIVE_ROOT   (NATIVE_ROOT holds the folder native/)
set -euo pipefail
out=$1
root=$2
classes=target/java/jar-classes
rm -rf "$classes"
mkdir -p "$classes" "$(dirname "$out")"
javac --release 22 -Xlint:all -Werror -d "$classes" java/src/main/java/com/ricemath/activity/*.java
rm -f "$out"
jar --create --file "$out" -C "$classes" . -C "$root" native
