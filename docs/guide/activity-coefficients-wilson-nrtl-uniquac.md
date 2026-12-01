# Compute Wilson, NRTL and UNIQUAC activity coefficients

Compute dimensionless liquid activity coefficients as natural logarithms, `ln gamma_i`, with Wilson, Renon–Prausnitz NRTL (non-random two-liquid), or Abrams–Prausnitz UNIQUAC (universal quasi-chemical).
Use parameters fitted for your model, mixture and temperature; the crate supplies no parameter database.

## Compute activity logarithms

Run this body in a function returning `Result<(), ricemath_activity::Error>`. These illustrative rustdoc parameters demonstrate calls, not a fit for a real mixture.

```rust
use ricemath_activity::{
    Interaction, NRTL_WORK, nrtl_ln_gamma, uniquac_ln_gamma, wilson_ln_gamma,
};
let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let interaction = Interaction::new(2, &a, &[], &[], &[])?;
let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
let (mut work, mut out) = ([0.0; NRTL_WORK * 2], [0.0; 2]);
wilson_ln_gamma(&interaction, t, &x, &mut work, &mut out)?;
println!("Wilson ln gamma = {out:?}");
let alpha = [0.0, 0.3, 0.3, 0.0]; // dimensionless, row-major
nrtl_ln_gamma(&interaction, &alpha, t, &x, &mut work, &mut out)?;
println!("NRTL ln gamma = {out:?}");
let (r, q) = ([2.1, 0.92], [1.97, 1.4]); // dimensionless
uniquac_ln_gamma(&r, &q, &interaction, t, &x, &mut work, &mut out)?;
println!("UNIQUAC ln gamma = {out:?}");
assert!(out.iter().all(|value| value.is_finite()));
Ok::<(), ricemath_activity::Error>(())
```

## Supply inputs

All numeric inputs must be finite. Invalid values or lengths return `Error::InvalidInput`.

| Input | Unit | Valid range or shape | Outside it |
|---|---|---|---|
| `t` | K | Greater than 0 | InvalidInput |
| `x` | Mole amounts, common unit | n nonnegative entries; finite positive sum | InvalidInput |
| `Interaction::new(n, a, b, e, f)` | a,e: dimensionless; b: K; f: K⁻¹ | n ≥ 1; each table empty or n × n, row-major, zero diagonal | InvalidInput |
| NRTL `alpha` | Dimensionless | n × n finite nonnegative values | InvalidInput |
| UNIQUAC `r`, `q` | Dimensionless | n positive entries each | InvalidInput |
| `work`, `out` | f64 scratch, result entries | Work ≥ model's `WILSON_WORK`, `NRTL_WORK` or `UNIQUAC_WORK` × n; out exactly n | InvalidInput |

## Handle errors

Propagate errors with `?`, as above, or match `Error::InvalidInput { name, reason }` to correct an argument.
`Error::NoValue` means an intermediate or result is nonfinite, including exponential overflow; inspect parameter signs and units.
Use a wildcard arm when matching the non-exhaustive `Error`. Discard outputs after an error.

## Accuracy

[Report](../validation-report.json) worst errors are `|result − reference| / (eps × max(|reference|, 1))`, with result-type epsilon.
These measure successful fixtures, not bounds over all inputs.

| Function | f64 | f32 |
|---|---|---|
| `wilson_ln_gamma` | 2.000e0 | 3.576e-1 |
| `nrtl_ln_gamma` | 1.747e0 | 4.645e-1 |
| `uniquac_ln_gamma` | 4.650e1 | 4.469e-1 |

## Avoid pitfalls

`E(T) = ((a + b/T) + e ln T) + f T` means ln Lambda for Wilson, tau for NRTL, and ln tau for UNIQUAC.
The example reuses one table only to show signatures; fitted tables are model-specific. UNIQUAC uses z = 10.
Zero mole amounts give infinite-dilution values. Amounts need not sum to one. Exponentiate `ln gamma` to obtain gamma.
Both float types compute in f64; f32 rounds inputs and outputs and can lose tiny mole amounts or overflow a result.

## Related

Use `wilson_gibbs_excess`, `nrtl_gibbs_excess` or `uniquac_gibbs_excess` for dimensionless `gE/(R T)`; see [function index](../../README.md#function-index).
See [specs](../../spec/), [UNIFAC groups](activity-coefficients-unifac-dortmund.md), [regular solution](activity-coefficients-regular-solution-flory-huggins.md), and [binary fits](activity-coefficients-margules-van-laar.md).
