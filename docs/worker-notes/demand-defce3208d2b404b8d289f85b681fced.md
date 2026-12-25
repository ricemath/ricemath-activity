# Worker Notes: ACTIVITY-TESTS-HAVE-NO-SHORT-TIME-LIMITS

Plan:
1. Search `tests/replay_guard.rs` and `tests/sverif.rs` for `elapsed()` time limits.
2. Update the time limits from 5 s (or any limit below 120 s) to 120 seconds while keeping all other checks intact.
3. Run `cargo test --offline --locked --test replay_guard --test sverif` and check formatting/clippy on those tests.
4. Commit the changes.
- Found `elapsed()` limits at `tests/replay_guard.rs:267` and `tests/sverif.rs:2381`, both 5.0 s. Updated both to 120.0 s.
- Ran `nice -n 10 cargo test --offline --locked -j 2 --test replay_guard --test sverif` (10 passed in replay_guard; 50 passed, 1 ignored in sverif) and `cargo fmt --check` (passed).
