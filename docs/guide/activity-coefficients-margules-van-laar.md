# Compute binary Margules and van Laar activity coefficients

Compute dimensionless activity logarithms `ln gamma_1` and `ln gamma_2`, and dimensionless excess Gibbs energy `gE/(R T)`, for binary liquid mixtures with two-parameter Margules or van Laar models.
Supply fitted dimensionless parameters and the mole fraction of component 1; these functions take no temperature argument.

## Compute from binary parameters

Run this body in a function returning `Result<(), ricemath_activity::Error>`.
The zero-parameter ideal limit is an API example, not fitted mixture data.

```rust
use ricemath_activity::{
    margules_gibbs_excess, margules_ln_gamma, van_laar_gibbs_excess, van_laar_ln_gamma,
};
let (a12, a21, x1) = (0.0_f64, 0.0, 0.4); // dimensionless
let margules = margules_ln_gamma(a12, a21, x1)?;
let van_laar = van_laar_ln_gamma(a12, a21, x1)?;
let gm = margules_gibbs_excess(a12, a21, x1)?;
let gv = van_laar_gibbs_excess(a12, a21, x1)?;
println!("Margules ln gamma = {margules:?}; gE/(R T) = {gm}");
println!("van Laar ln gamma = {van_laar:?}; gE/(R T) = {gv}");
assert!(
    margules
        .iter()
        .chain(&van_laar)
        .all(|value| value.abs() <= f64::EPSILON)
);
Ok::<(), ricemath_activity::Error>(())
```

## Supply inputs

All numeric inputs must be finite. Output order is component 1, then component 2.

| Input | Unit | Valid range or shape | Outside it |
|---|---|---|---|
| Margules `a12`, `a21` | Dimensionless | Any finite values | InvalidInput |
| van Laar `a12`, `a21` | Dimensionless | Both zero, or both nonzero with the same sign | InvalidInput (sign mismatch names a21) |
| `x1` | Mole fraction | [0, 1]; x2 = 1 − x1 | InvalidInput |

## Handle errors

Use `?`, or match `Error::InvalidInput { name, reason }` and correct the parameter or mole fraction.
`Error::NoValue` means arithmetic or the result is nonfinite; reduce numerical range after checking parameter units.
Match a wildcard arm for other cases of the non-exhaustive `Error`.

## Accuracy

[Report](../validation-report.json) worst errors are `|result − reference| / (eps × max(|reference|, 1))`, with result-type epsilon.
These are measurements over successful fixtures, not bounds over all inputs.

| Function | f64 | f32 |
|---|---|---|
| `margules_ln_gamma` | 8.356e-1 | 1.888e-1 |
| `margules_gibbs_excess` | 1.953e-3 | 6.250e-2 |
| `van_laar_ln_gamma` | 8.358e-1 | 2.322e-1 |
| `van_laar_gibbs_excess` | 1.953e-3 | 3.926e-2 |

## Avoid pitfalls

`a12` is ln gamma_1 at infinite dilution of component 1; `a21` is ln gamma_2 at infinite dilution of component 2.
Unlike composition slices, `x1` is already a fraction: the binary functions do not normalize amounts.
Both endpoints are valid. Negative van Laar parameters are allowed if both have the same sign; one zero alone is invalid.
The parameters must suit the required temperature even though no temperature is passed.
Both float types compute in f64; f32 rounds inputs and outputs and may overflow sooner. Outputs are ln gamma, not gamma.
Multiply `gE/(R T)` by `GAS_CONSTANT * T`, with T in K, for molar excess Gibbs energy in J/mol.

## Related

See [binary spec](../../spec/binary.yaml), [function index](../../README.md#function-index), [Wilson/NRTL/UNIQUAC](activity-coefficients-wilson-nrtl-uniquac.md), and [regular solution](activity-coefficients-regular-solution-flory-huggins.md).
