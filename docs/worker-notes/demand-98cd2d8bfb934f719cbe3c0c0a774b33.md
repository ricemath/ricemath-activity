# demand-98cd2d8b notes
Task SVERIF R3-6: add O/S/P execution map test for 12 specs x 2 widths, route audit (oracle never calls crate), replay_guard mutant rejection tests, timing; update docs/sverif/report.md.
Plan: read AGENTS.md, tests/sverif.rs, tests/replay_guard.rs, report.md; add tests; run gate.
- turn6: confirmed 12 specs map to O/S/P test files; oracle python imports only stdlib/mpmath/numpy/formulas. Next: write map+audit tests in sverif.rs, mutants in replay_guard.rs.
- wrote route map, route audit and property mutant tests in sverif.rs; next run them
- added mutant sweeps in replay_guard.rs; running
- replay_guard sweeps pass both widths (scale-0 exact rows kept exact for the inside mutant). Next: clippy, timings, report.
- clippy fixed; next report + gate
