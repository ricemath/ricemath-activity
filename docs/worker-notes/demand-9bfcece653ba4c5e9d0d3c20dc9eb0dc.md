# demand-9bfcece653ba4c5e9d0d3c20dc9eb0dc, attempt fixing post-check findings
- Fix vulture findings at test line 96 (Detail attributes set by assignment): build Detail with keyword args.
- Cut the diff by 60+ lines: replace the Fault struct in lib.rs by plain parameters, merge tests.
- Then run the gate step (cargo clippy, build, pytest) and tools/gate.sh.
- 20:58 test vulture fix + Fault tuple done; clippy/build ok
- 20:58 raise_status takes a tuple, docs/Cargo comments/tests trimmed; 43 pass; next full gate
