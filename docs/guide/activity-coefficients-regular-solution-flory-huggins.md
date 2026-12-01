# Compute regular solution and Flory–Huggins activity coefficients

Compute dimensionless liquid activity logarithms `ln gamma_i` with the Scatchard–Hildebrand regular solution model, using molar volumes in m³/mol and solubility parameters in Pa½, alone or with the Flory–Huggins combinatorial term.
The crate also returns dimensionless molar excess Gibbs energy `gE/(R T)`.

## Compute from volumes and solubility parameters

Run this body in a function returning `Result<(), ricemath_activity::Error>`.
These illustrative inputs come from the regular-solution rustdoc examples.

```rust
use ricemath_activity::{
    GAS_CONSTANT, regular_flory_huggins_gibbs_excess, regular_flory_huggins_ln_gamma,
    regular_gibbs_excess, regular_ln_gamma,
};
let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let mut out = [0.0; 2]; // no scratch needed
regular_ln_gamma(&v, &delta, t, &x, &mut out)?;
let g = regular_gibbs_excess(&v, &delta, t, &x)?;
println!("Regular ln gamma = {out:?}; gE/(R T) = {g}");
regular_flory_huggins_ln_gamma(&v, &delta, t, &x, &mut out)?;
let g = regular_flory_huggins_gibbs_excess(&v, &delta, t, &x)?;
println!(
    "With Flory-Huggins ln gamma = {out:?}; gE = {} J/mol",
    g * GAS_CONSTANT * t
);
assert!(out.iter().all(|value| value.is_finite()) && g.is_finite());
Ok::<(), ricemath_activity::Error>(())
```

## Supply inputs

All numeric inputs must be finite; n is the number of components.

| Input | Unit | Valid range or shape | Outside it |
|---|---|---|---|
| `v` | m³/mol | n ≥ 1 positive entries | InvalidInput |
| `delta` | Pa½ | n nonnegative entries | InvalidInput |
| `t` | K | Greater than 0 | InvalidInput |
| `x` | Mole amounts, common unit | n nonnegative entries; finite positive sum | InvalidInput |
| `out` | Dimensionless ln gamma | Exactly n entries | InvalidInput |

## Handle errors

Propagate with `?`, or inspect `Error::InvalidInput { name, reason }` and correct the named input.
`Error::NoValue` reports a nonfinite intermediate or result; inspect input magnitudes and units.
Use a wildcard arm for other cases of the non-exhaustive `Error`; discard outputs after an error.

## Accuracy

[Report](../validation-report.json) worst errors are `|result − reference| / (eps × max(|reference|, 1))`, with result-type epsilon.
These measure successful fixtures, not bounds over all inputs.

| Function | f64 | f32 |
|---|---|---|
| `regular_ln_gamma` | 7.403e0 | 3.760e-1 |
| `regular_gibbs_excess` | 2.500e-1 | 1.089e-1 |
| `regular_flory_huggins_ln_gamma` | 8.528e0 | 3.835e-1 |
| `regular_flory_huggins_gibbs_excess` | 7.500e-1 | 1.203e-1 |

## Avoid pitfalls

Convert volumes and solubility parameters to the stated SI units before calling. Use absolute temperature in K.
Equal delta removes the regular term; the Flory–Huggins term can remain when volumes differ.
Zero mole amounts are allowed; amounts are normalized internally. Outputs are ln gamma, not gamma.
Both types compute in f64; f32 rounds inputs and outputs and may overflow where f64 succeeds.
To obtain molar excess Gibbs energy in J/mol, multiply the dimensionless result by `GAS_CONSTANT * t`.

## Related

See [regular-solution spec](../../spec/regular.yaml), [function index](../../README.md#function-index), [Wilson/NRTL/UNIQUAC](activity-coefficients-wilson-nrtl-uniquac.md), and [binary fits](activity-coefficients-margules-van-laar.md).
