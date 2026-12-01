# ricemath-activity

Liquid-phase activity coefficient models in Rust for `f32` and `f64`: Wilson, NRTL, UNIQUAC, the original
UNIFAC and the modified UNIFAC (Dortmund), the regular solution (Scatchard-Hildebrand, with and without the
Flory-Huggins term), the two-parameter Margules and the van Laar models, and the bubble and dew pressure by
the modified Raoult law. Each model gives `ln gamma_i` and the excess Gibbs energy `gE / (R T)`. `no_std`,
no allocation (the caller gives the scratch space), no unsafe code, results bit-identical on every platform
(all transcendental math through `libm`).

All model and group parameters are caller inputs: the crate holds no parameter table (the licence terms of
the published tables are not checked).

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the parameter types `Interaction` and `Groups`,
the Wilson model, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes
the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
