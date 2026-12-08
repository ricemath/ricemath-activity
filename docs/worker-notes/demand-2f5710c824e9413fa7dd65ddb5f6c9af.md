# Worker notes: ACTIVITY-MUTANTS-5-BINARY-UNIFAC

Plan: read the 4 missed mutant sites (van_laar `&&` guards in src/binary.rs, `+=` in unifac residual),
write tests in tests/mutants_5_binary_unifac.rs that fail on each mutant, list any equivalent ones in
docs/mutants/5-binary-unifac.md, then run cargo mutants and tools/gate.sh.

- start: reading src/binary.rs and src/unifac.rs at the mutant lines.
