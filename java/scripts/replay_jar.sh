#!/usr/bin/env bash
# Run the Java replay tests from the jar, with no library property and no library path.
# Usage: replay_jar.sh JAR FIXTURE_TSV
set -euo pipefail
jar=$1
fixtures=$2
tests=target/java/jar-test-classes
rm -rf "$tests"
mkdir -p "$tests"
javac --release 22 -Xlint:all -Werror -cp "$jar" -d "$tests" java/src/test/java/com/ricemath/activity/*.java
sep=:
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) sep=';' ;; esac
unset RICEMATH_ACTIVITY_LIB
for test in CoverageTest ReplayTest PressureFixtureTest; do
  timeout 60 java --enable-native-access=ALL-UNNAMED -cp "$jar$sep$tests" "com.ricemath.activity.$test" "$fixtures"
done
