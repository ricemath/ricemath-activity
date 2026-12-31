# Worked examples

These examples use caller supplied values to answer common mixture questions.

## Estimate component activity

At 350 K, a two component liquid has mole amounts 0.4 and 0.6. The Wilson interaction inputs are dimensionless examples.

```rust
use ricemath_activity::{Interaction, WILSON_WORK, wilson_ln_gamma};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let lambda = Interaction::new(2, &a, &[], &[], &[])?;
let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
let mut work = [0.0; WILSON_WORK * 2];
let mut out = [0.0; 2];
wilson_ln_gamma(&lambda, t, &x, &mut work, &mut out)?;
println!("ln gamma = {out:?}");
```

```python
import pyrmathactivity as activity

lambda_ = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, 0, 0, 0])
x = [0.4, 0.6]
work, out = [0.0, 0.0], [0.0, 0.0]
activity.wilson_ln_gamma(lambda_, 350.0, x, work, out)
print(f"ln gamma = {out}")
```

Printed result:

```text
ln gamma = [0.022142640808548997, 0.013062357401335323]
```

The two values show each component's departure from ideal liquid behaviour.

## Compare mixing energy with an ideal liquid

At 300 K, the liquid has mole amounts 0.4 and 0.6, molar volumes 1e-4 and 2e-4 m³/mol, and solubility parameters 20000 and 15000 Pa^(1/2).

```rust
use ricemath_activity::regular_gibbs_excess;

let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let g = regular_gibbs_excess(&v, &delta, t, &x)?;
println!("gE/(R T) = {g}");
```

```python
import pyrmathactivity as activity

v = [1.0e-4, 2.0e-4]  # m^3/mol
delta = [20_000.0, 15_000.0]  # Pa^(1/2)
x = [0.4, 0.6]
g = activity.regular_gibbs_excess(v, delta, 300.0, x)
print(f"gE/(R T) = {g}")
```

Printed result:

```text
gE/(R T) = 0.3006808876068151
```

The positive value means mixing has a positive excess Gibbs energy relative to an ideal liquid.

## Find the pressure where liquid starts to boil

At 350 K, the liquid mole amounts are 0.25 and 0.75. The saturation pressures are 20 and 80 in one common pressure unit.

```rust
use ricemath_activity::{Interaction, WILSON_WORK, bubble_pressure, wilson_ln_gamma};

let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let lambda = Interaction::new(2, &a, &[], &[], &[])?;
let t = 350.0; // K
let psat = [20.0, 80.0]; // one common pressure unit
let mut model_work = [0.0; WILSON_WORK * 2];
let activity =
    |x: &[f64], out: &mut [f64]| wilson_ln_gamma(&lambda, t, x, &mut model_work, out);
let liquid = [0.25, 0.75]; // mole amounts
let mut vapor = [0.0; 2];
let p = bubble_pressure(&psat, &liquid, activity, &mut vapor)?;
println!("bubble pressure = {p}; vapor fractions = {vapor:?}");
```

```python
import pyrmathactivity as activity

lambda_ = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, 0, 0, 0])
t, psat, liquid = 350.0, [20.0, 80.0], [0.25, 0.75]
model_work, out = [0.0] * 4, [0.0, 0.0]
def calc(x, result):
    activity.wilson_ln_gamma(lambda_, t, x, model_work, result)
p = activity.bubble_pressure(psat, liquid, calc, out)
print(f"bubble pressure = {p}; vapor fractions = {out}")
```

Printed result:

```text
bubble pressure = 65.52786754109472; vapor fractions = [0.0792445741441843, 0.9207554258558156]
```

This pressure marks the start of boiling, and the fractions describe the first vapour.
