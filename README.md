# ricemath-activity

Liquid-phase activity coefficient models in Rust for `f32` and `f64`: Wilson, NRTL, UNIQUAC, the original
UNIFAC and the modified UNIFAC (Dortmund), the regular solution (Scatchard-Hildebrand, with and without the
Flory-Huggins term), the two-parameter Margules and the van Laar models, and the bubble and dew pressure by
the modified Raoult law. Each model gives `ln gamma_i` and the excess Gibbs energy `gE / (R T)`. `no_std`,
no allocation (the caller gives the scratch space), no unsafe code, results bit-identical on every platform
(all transcendental math through `libm`).

All model and group parameters are caller inputs: the crate holds no parameter table (the licence terms of
the published tables are not checked).

## Status: release 0.1 ready for the owner

All release 0.1 model functions are implemented and validated. Nothing is on crates.io yet;
the crate keeps `publish = false`. The owner performs the first publish using
[`docs/release-checklist-0.1.md`](docs/release-checklist-0.1.md).

Every function is checked against an mpmath oracle at 60 digits and a second route at 250 digits (the
derivative of `N gE / (R T)`, which gives `ln gamma_i` from the closed form of `gE`), and by properties.
Temperatures are in K; compositions are mole amounts.

```rust
use ricemath_activity::{Interaction, wilson_ln_gamma};

// ln Lambda_ij = a_ij + b_ij / T
let lambda = Interaction::new(2, &[0.0, -0.3, 0.2, 0.0], &[0.0, -150.0, -420.0, 0.0], &[], &[]).unwrap();
let (mut work, mut ln_gamma) = ([0.0; 2], [0.0; 2]);
wilson_ln_gamma(&lambda, 350.0_f64, &[0.4, 0.6], &mut work, &mut ln_gamma).unwrap();
```

A caller-supplied NRTL interaction table uses the same temperature form:

```rust
use ricemath_activity::{Interaction, NRTL_WORK, nrtl_ln_gamma};

let tau = Interaction::new(2, &[0.0, 0.4, 0.7, 0.0], &[], &[], &[]).unwrap();
let alpha = [0.0, 0.3, 0.3, 0.0];
let mut work = [0.0; NRTL_WORK * 2];
let mut ln_gamma = [0.0; 2];
nrtl_ln_gamma(&tau, &alpha, 350.0_f64, &[0.4, 0.6], &mut work, &mut ln_gamma).unwrap();
assert!(ln_gamma.iter().all(|value| value.is_finite()));
```

## Functions

The 20 model functions below follow the summaries and ranges in `spec/`.
All inputs must be finite; compositions are mole amounts.

Errors below are the largest route O `|y - o| / (eps * scale)` from
`docs/validation-report.json`, measured over successful fixture values, not error cases.
`eps` is the result type's machine epsilon. For ln gamma and gE/(R T),
`scale = max(|o|, 1)`; for pressure and phase fractions, `scale = |o|`
(zero must be exact). Pressure rows include both pressure and composition outputs.
These are measured fixture errors, not a bound over all valid inputs.

| Function | What it gives | Stated range (short form) | f64 error | f32 error |
|---|---|---|---|---|
| `wilson_ln_gamma` | Wilson: ln gamma_i | T > 0 K; x >= 0, sum > 0; n >= 1; overflow: NoValue | 2.000e0 | 3.576e-1 |
| `wilson_gibbs_excess` | Wilson: gE/(R T) | T > 0 K; x >= 0, sum > 0; n >= 1; overflow: NoValue | 5.000e-1 | 2.497e-1 |
| `nrtl_ln_gamma` | NRTL: ln gamma_i | T > 0 K; alpha >= 0; x >= 0, sum > 0 | 1.747e0 | 4.645e-1 |
| `nrtl_gibbs_excess` | NRTL: gE/(R T) | T > 0 K; alpha >= 0; x >= 0, sum > 0 | 8.368e-1 | 3.810e-1 |
| `uniquac_ln_gamma` | UNIQUAC (z = 10): ln gamma_i | T > 0 K; r, q > 0; x >= 0, sum > 0 | 4.650e1 | 4.469e-1 |
| `uniquac_gibbs_excess` | UNIQUAC (z = 10): gE/(R T) | T > 0 K; r, q > 0; x >= 0, sum > 0 | 2.983e1 | 3.986e-1 |
| `unifac_ln_gamma` | Original UNIFAC, caller groups: ln gamma_i | T > 0 K; caller groups; x >= 0, sum > 0 | 1.131e1 | 4.882e-1 |
| `unifac_gibbs_excess` | Original UNIFAC, caller groups: gE/(R T) | T > 0 K; caller groups; x >= 0, sum > 0 | 4.250e0 | 1.946e-1 |
| `unifac_dortmund_ln_gamma` | Dortmund UNIFAC, caller groups: ln gamma_i | T > 0 K; caller groups; x >= 0, sum > 0; psi terms a, b, f | 1.107e1 | 4.623e-1 |
| `unifac_dortmund_gibbs_excess` | Dortmund UNIFAC, caller groups: gE/(R T) | T > 0 K; caller groups; x >= 0, sum > 0; psi terms a, b, f | 4.000e0 | 2.453e-1 |
| `regular_ln_gamma` | Regular solution (Scatchard-Hildebrand): ln gamma_i | T > 0 K; v > 0 m^3/mol; delta >= 0 Pa^(1/2); x >= 0, sum > 0 | 7.403e0 | 3.760e-1 |
| `regular_gibbs_excess` | Regular solution (Scatchard-Hildebrand): gE/(R T) | T > 0 K; v > 0 m^3/mol; delta >= 0 Pa^(1/2); x >= 0, sum > 0 | 2.500e-1 | 1.089e-1 |
| `regular_flory_huggins_ln_gamma` | Regular solution (Scatchard-Hildebrand) + Flory-Huggins: ln gamma_i | T > 0 K; v > 0 m^3/mol; delta >= 0 Pa^(1/2); x >= 0, sum > 0 | 8.528e0 | 3.835e-1 |
| `regular_flory_huggins_gibbs_excess` | Regular solution (Scatchard-Hildebrand) + Flory-Huggins: gE/(R T) | T > 0 K; v > 0 m^3/mol; delta >= 0 Pa^(1/2); x >= 0, sum > 0 | 7.500e-1 | 1.203e-1 |
| `margules_ln_gamma` | Margules: ln gamma_i | 0 <= x1 <= 1; finite a12, a21 | 8.356e-1 | 1.888e-1 |
| `margules_gibbs_excess` | Margules: gE/(R T) | 0 <= x1 <= 1; finite a12, a21 | 1.953e-3 | 6.250e-2 |
| `van_laar_ln_gamma` | van Laar: ln gamma_i | 0 <= x1 <= 1; finite a12, a21; both zero or same sign | 8.358e-1 | 2.322e-1 |
| `van_laar_gibbs_excess` | van Laar: gE/(R T) | 0 <= x1 <= 1; finite a12, a21; both zero or same sign | 1.953e-3 | 3.926e-2 |
| `bubble_pressure` | Modified Raoult law, caller ln gamma: Bubble pressure and vapor composition | psat > 0; compositions >= 0, sum > 0; fixtures: Wilson | 1.768e0 | 6.781e-1 |
| `dew_pressure` | Modified Raoult law, caller ln gamma: Dew pressure and liquid composition | psat > 0; compositions >= 0, sum > 0; fixtures: Wilson | 1.681e2 | 1.824e2 |

`unifac_work_len(n, g)` also returns the caller scratch-space length; it has no route O error.
Constructors and accessors are documented in the API reference.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
