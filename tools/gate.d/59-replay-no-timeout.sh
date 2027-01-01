step "Java: replay script needs no program timeout (runs where timeout fails; no line starts timeout)"
check_no_timeout() {
  # Fails when a line starts the command timeout or gtimeout.
  ! grep -Eq '^[[:space:]]*(env[[:space:]]+[^ ]+[[:space:]]+)*(g?timeout)([[:space:]]|$)' "$@"
}
scripts=(java/scripts/replay_jar.sh)
for called in $(grep -o 'java/scripts/[A-Za-z0-9_.-]*\.sh' .github/workflows/maven.yml | sort -u); do
  case " ${scripts[*]} " in *" $called "*) ;; *) scripts+=("$called") ;; esac
done
# Part C: self-test with an incorrect copy.
bad=$(mktemp)
sed 's/^  java /  timeout 60 java /' java/scripts/replay_jar.sh > "$bad"
if check_no_timeout "$bad"; then echo "gate: ERROR: the check missed a timeout line" >&2; rm -f "$bad"; exit 1; fi
rm -f "$bad"
# Part B
for f in "${scripts[@]}"; do
  check_no_timeout "$f" || { echo "gate: ERROR: $f starts timeout or gtimeout" >&2; exit 1; }
done
# Part A
timeout() { echo "timeout: command not found" >&2; return 127; }
export -f timeout
env -u RICEMATH_ACTIVITY_LIB bash java/scripts/replay_jar.sh target/java/ricemath-activity.jar target/java/fixture_results.tsv
