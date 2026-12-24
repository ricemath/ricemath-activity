# Compute temperature derivatives and excess enthalpy

Find out how the activity logarithms of the Wilson, NRTL and UNIQUAC models change when the liquid gets warmer, and compute the molar excess enthalpy `hE` in J/mol (the heat that mixing takes up or gives out). The derivatives are exact formulas, not finite differences. As everywhere in this crate, you supply the fitted parameters; no parameter table is included.

## Compute from interaction parameters

Run this body in a function returning `Result<(), ricemath_activity::Error>`. The parameters are illustrative values that show the calls, not a fit for a real mixture. The temperature term `b` is what makes the enthalpy nonzero: with only `a` the interaction does not depend on `T` and `hE` is 0.

<!-- example: example -->
```rust
use ricemath_activity::derivatives_t::{
    nrtl_excess_enthalpy, uniquac_excess_enthalpy, wilson_excess_enthalpy, wilson_ln_gamma_dt,
};
use ricemath_activity::Interaction;
let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
let b = [0.0, 150.0, -200.0, 0.0]; // K
let interaction = Interaction::new(2, &a, &b, &[], &[])?;
let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
let (mut work, mut d_ln_gamma) = ([0.0; 4 * 2], [0.0; 2]);
wilson_ln_gamma_dt(&interaction, t, &x, &mut work, &mut d_ln_gamma)?;
let h_wilson = wilson_excess_enthalpy(&interaction, t, &x, &mut work)?;
let (alpha, alpha_dt) = ([0.0, 0.3, 0.3, 0.0], [0.0; 4]); // dimensionless, 1/K
let h_nrtl = nrtl_excess_enthalpy(&interaction, &alpha, &alpha_dt, t, &x, &mut work)?;
let (r, q) = ([2.1, 0.92], [1.97, 1.4]); // dimensionless
let h_uniquac = uniquac_excess_enthalpy(&r, &q, &interaction, t, &x, &mut work)?;
let text = format!(
    "Wilson d ln gamma/dT = [{:.3e}, {:.3e}] 1/K\n\
     hE Wilson = {h_wilson:.2} J/mol\n\
     hE NRTL = {h_nrtl:.2} J/mol\n\
     hE UNIQUAC = {h_uniquac:.2} J/mol",
    d_ln_gamma[0], d_ln_gamma[1]
);
Ok::<(), ricemath_activity::Error>(())
```

It prints:

```text
Wilson d ln gamma/dT = [-4.176e-5, 2.821e-5] 1/K
hE Wilson = -0.22 J/mol
hE NRTL = -148.46 J/mol
hE UNIQUAC = 14.48 J/mol
```

## Supply inputs

All numeric inputs must be finite. Invalid values or lengths return `Error::InvalidInput`. The inputs are those of the plain functions in [Wilson, NRTL and UNIQUAC](activity-coefficients-wilson-nrtl-uniquac.md), plus the scratch length and, for NRTL, `alpha_dt`.

| Input | Unit | Valid range or shape | Outside it |
|---|---|---|---|
| `t` | K | Greater than 0 | InvalidInput |
| `x` | Mole amounts, common unit | n nonnegative entries; finite positive sum | InvalidInput |
| `Interaction::new(n, a, b, e, f)` | a,e: dimensionless; b: K; f: K⁻¹ | n ≥ 1; each table empty or n × n, row-major, zero diagonal | InvalidInput |
| NRTL `alpha` | Dimensionless | n × n finite nonnegative values at `t` | InvalidInput |
| NRTL `alpha_dt` | K⁻¹ | n × n finite values at `t`; use all zeros for a constant `alpha` | InvalidInput |
| UNIQUAC `r`, `q` | Dimensionless | n positive entries each | InvalidInput |
| `work` | f64 scratch | At least 2 × n (Wilson) or 4 × n (NRTL, UNIQUAC) entries | InvalidInput |
| `out` (the `_dt` functions) | 1/K | Exactly n entries | InvalidInput |

The `_dt` functions write `d ln gamma_i / dT` in 1/K into `out`. The `_excess_enthalpy` functions return one number in J/mol.

## Handle errors

Propagate errors with `?`, as above, or match `Error::InvalidInput { name, reason }` to correct an argument. `Error::NoValue` means an intermediate or the result is nonfinite or outside the range of the result type; every component derivative must be finite, including the ones of components with a zero amount. Use a wildcard arm when matching the non-exhaustive `Error`. Discard outputs after an error.

## Avoid pitfalls

`hE = -R T^2 sum_i x_i d ln gamma_i/dT` with `x` normalized, so the result is molar and does not depend on the scale of the amounts. UNIQUAC keeps `r` and `q` fixed; for NRTL you must supply how `alpha` changes with `T`. The derivative is only as good as the temperature form `E(T) = ((a + b/T) + e ln T) + f T` of your fit. Both float types compute in f64; f32 rounds inputs and outputs. UNIFAC and Dortmund UNIFAC have their own derivative functions, listed in the [function index](../pages/functions.md).

## Related

See the [derivatives spec](../../spec/derivatives_t.yaml), [Wilson, NRTL and UNIQUAC](activity-coefficients-wilson-nrtl-uniquac.md), and the [guide index](index.md).
