# demand-98cd notes
Fix bloat finding: task diff 671 lines > 400. Plan: compress sverif.rs ROUTE_MAP to a const string table, shorten helpers and replay_guard sweeps, trim report; keep all evidence and test names; rerun gate.
- rewrote sverif.rs tail: ROUTE_MAP as string table, merged helpers
- compacted replay_guard sweeps
- shrank tests to ~360 lines; next report
- tests pass (sverif 43, replay_guard 9); running gate
