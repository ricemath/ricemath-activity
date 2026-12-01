# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64; computation in f64), `Error` with the input checks,
  `Interaction` (temperature-dependent interaction tables), `Groups` (UNIFAC groups), `GAS_CONSTANT`.
- The Wilson model (`wilson_ln_gamma`, `wilson_gibbs_excess`), with unit tests and the replay of every
  fixture row (f64 and f32).
- Stub modules and specs for NRTL, UNIQUAC, original and Dortmund UNIFAC, the regular solution (with and
  without the Flory-Huggins term), Margules and van Laar, and the bubble and dew pressure; fixtures for all
  of them from an mpmath oracle with a second route; fixture and spec checks in the gate.
