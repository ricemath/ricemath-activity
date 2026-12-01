# Compute original and Dortmund UNIFAC activity coefficients from groups

Compute dimensionless liquid activity logarithms `ln gamma_i` from molecular groups with Fredenslund–Jones–Prausnitz original UNIFAC or Weidlich–Gmehling modified UNIFAC (Dortmund).
Supply your own group counts, volume and area parameters, and interactions; no published parameter tables are included.

## Compute group contributions

Run this body in a function returning `Result<(), ricemath_activity::Error>`.
The group-constructor rustdoc inputs below are illustrative, not published molecular data.

```rust
use ricemath_activity::{
    Groups, Interaction, unifac_dortmund_ln_gamma, unifac_ln_gamma, unifac_work_len,
};
let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
let mut work = [0.0; unifac_work_len(2, 3)]; // f64 scratch
let mut out = [0.0; 2];
unifac_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out)?;
println!("Original UNIFAC ln gamma = {out:?}");
unifac_dortmund_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out)?;
println!("Dortmund UNIFAC ln gamma = {out:?}");
assert!(out.iter().all(|value| value.is_finite()));
Ok::<(), ricemath_activity::Error>(())
```

## Supply inputs

All numeric inputs must be finite. `n`, `g`, `m` denote components, subgroups and main groups.

| Input | Unit | Valid range or shape | Outside it |
|---|---|---|---|
| `Groups::new(n, m, r, q, main, nu)` | Counts, dimensionless R and Q | n,m,g ≥ 1; r,q positive, length g; main length g with indices < m | InvalidInput |
| `nu` | Whole subgroup counts | n × g row-major nonnegative entries; each component has a group | InvalidInput |
| `psi` | ln psi dimensionless | Interaction count m; tables empty or m × m finite, zero diagonal | InvalidInput |
| Interaction `a,b,e,f` | a,e: dimensionless; b: K; f: K⁻¹ | Finite; `E(T) = ((a + b/T) + e ln T) + f T` | InvalidInput |
| `t`, `x` | K, mole amounts | t > 0; x length n, nonnegative, finite positive sum | InvalidInput |
| `work`, `out` | f64 scratch, result entries | Work ≥ `unifac_work_len(n, g)` = 3g+n; out exactly n | InvalidInput |

## Handle errors

Use `?` to propagate errors. For `Error::InvalidInput { name, reason }`, correct the named constructor or function argument.
For `Error::NoValue`, inspect interactions and numerical range; intermediate or result overflow is not a usable coefficient.
Match other cases with a wildcard because `Error` is non-exhaustive. Discard outputs after errors.

## Accuracy

[Report](../validation-report.json) worst errors are `|result − reference| / (eps × max(|reference|, 1))`, using result-type epsilon.
These are successful-fixture measurements, not bounds over all inputs.

| Function | f64 | f32 |
|---|---|---|
| `unifac_ln_gamma` | 1.131e1 | 4.882e-1 |
| `unifac_dortmund_ln_gamma` | 1.107e1 | 4.623e-1 |

## Avoid pitfalls

Interactions index main groups, not subgroups. Original `psi = exp(-a_mn/T)` uses shared table b = −a_mn.
Dortmund `exp(-(a_mn + b_mn T + c_mn T²)/T)` maps to shared a = −b_mn, b = −a_mn, f = −c_mn.
Use parameters for the chosen variant. This example reuses illustrative groups only to demonstrate both APIs.
Zero mole amounts and absent subgroups are allowed. Both types compute in f64; f32 rounds inputs and outputs and has a smaller finite range.
Results are natural logarithms, not gamma. Numerical input checks do not establish physical validity.

## Related

`unifac_gibbs_excess` and `unifac_dortmund_gibbs_excess` return dimensionless `gE/(R T)` and also need scratch; see [function index](../../README.md#function-index).
See [original spec](../../spec/unifac.yaml), [Dortmund spec](../../spec/unifac_dortmund.yaml), [Wilson/NRTL/UNIQUAC](activity-coefficients-wilson-nrtl-uniquac.md), and [regular solution](activity-coefficients-regular-solution-flory-huggins.md).
