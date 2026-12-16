# X66: liquid-liquid flash, electrolyte models, Lyngby UNIFAC, PSRK, gamma-phi (non-ideal vapor), t^2 form

Search of `src/` on 2026-12-15 by name (`liquid.liquid`, `electrolyte`, `lyngby`, `psrk`, `gamma.phi`,
`virial`, `fugacity`, `flash`, `t2`). The only hit is a doc line in `src/lib.rs:16` that says liquid-liquid
equilibrium is not covered. No function exists for any of the six.

| Function | Result | Evidence |
|---|---|---|
| Liquid-liquid flash | missing, left out | no code in `src/`; `PLAN.md` scope cut 3 ("Not in 0.1") and "Later" list |
| Electrolyte models | missing at the search; built 2026-12-16 (row ...-RS-3), see below | `src/electrolyte.rs`, `tests/electrolyte.rs` |
| Lyngby UNIFAC | missing, left out (not in task step 2) | `PLAN.md` scope cut 3; also needs a parameter table, licence not checked (`AGENTS.md` 1.4) |
| PSRK | missing, left out (not in task step 2) | same as Lyngby UNIFAC |
| Gamma-phi with non-ideal vapor | missing, left out | `PLAN.md` scope cut 3 |
| t^2 interaction form | missing, left out | `PLAN.md` scope cut 4: "a form with `t^2` or `1/t^2` terms is later" |

## Why the three buildable ones are not built here

1. Each needs a new public function exported from `src/lib.rs` and a new module; `AGENTS.md` section 3.1
   forbids a row to edit `src/lib.rs`, `src/interaction.rs`, `tests/common/` and `tools/`.
2. Tests need independent reference values from mpmath. `tools/oracle/formulas.py` has no definition for
   them, a row may not edit `tools/` or `tests/fixtures/`, and no value may be typed by hand
   (`AGENTS.md` section 2). This offline run has no mpmath.
3. The task scope lists `src/` and this doc only; the fixture and `tools/` changes are outside it.

No public function was added. 

## Next step for the owner

A seed row that adds oracle definitions (LLE flash, gamma-phi with a virial vapor, `t^2` term of the
interaction form), regenerates fixtures and MANIFEST, and exports the modules in `src/lib.rs`; then one
function row per item.

## Lyngby UNIFAC and PSRK (row ...-RS-2, 2026-12-16)

Not built. Both stay missing. Reasons:

- A public function needs a new module and an export in `src/lib.rs`, and a test needs an mpmath fixture from `tools/oracle` and a MANIFEST entry. A function row may edit none of these (`AGENTS.md` section 3.1, section 2).
- Both methods need a group-interaction parameter table (Lyngby: temperature-dependent a, b, c; PSRK: its own a, b, c and group volumes). No table with a clear licence is in the repository, and this run is offline. No table is added; a caller must supply the parameters.
- Owner decision: the owner adds a seed row (oracle definitions, fixtures, MANIFEST, `lib.rs` exports); a function row then builds them with caller-supplied parameters.

Planned names (carry the method abbreviation): `unifac_lyngby_gamma`, `unifac_psrk_gamma`. No signature exists yet.
