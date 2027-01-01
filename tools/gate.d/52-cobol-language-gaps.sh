step "COBOL: UNIFAC derivative reference replay and composition calls"
RICEMATH_COBOL_TESTS=derivatives timeout 60 bash cobol/run-tests.sh
cobc -x -free -fstatic-call -I cobol/copy -o target/cobol/functions cobol/tests/functions.cob \
  -L target/release -lricemath_activity_capi -lm
LD_LIBRARY_PATH="$PWD/target/release" timeout 60 target/cobol/functions derivatives
