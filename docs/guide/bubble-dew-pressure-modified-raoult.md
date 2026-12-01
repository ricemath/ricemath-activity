# Compute bubble and dew pressure by modified Raoult law

Compute bubble-point or dew-point pressure and vapor–liquid equilibrium (VLE) mole fractions with modified Raoult law, using liquid activity coefficients and an ideal vapor; pressure uses the same unit as the supplied saturation pressures.

## Compute pressure from liquid or vapor composition

Run this body in a function returning `Result<(), ricemath_activity::Error>`. These illustrative Wilson parameters and saturation pressures demonstrate the API, not a fit for a real mixture. All saturation pressures must describe the same temperature as the activity model.

```rust
use ricemath_activity::{
    Interaction, WILSON_WORK, bubble_pressure, dew_pressure, wilson_ln_gamma,
};
let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless, illustrative
let lambda = Interaction::new(2, &a, &[], &[], &[])?;
let t = 350.0; // K
let psat = [20.0, 80.0]; // one common pressure unit
let liquid = [0.25, 0.75]; // mole amounts
let mut model_work = [0.0; WILSON_WORK * 2];
let mut activity = |x: &[f64], out: &mut [f64]| {
    wilson_ln_gamma(&lambda, t, x, &mut model_work, out)
};
let mut vapor = [0.0; 2];
let bubble = bubble_pressure(&psat, &liquid, &mut activity, &mut vapor)?;
let (mut dew_work, mut recovered) = ([0.0; 2], [0.0; 2]);
let dew = dew_pressure(&psat, &vapor, &mut activity, &mut dew_work, &mut recovered)?;
println!("Bubble pressure = {bubble}; vapor fractions = {vapor:?}");
println!("Dew pressure = {dew}; liquid fractions = {recovered:?}");
assert!((dew - bubble).abs() <= 1024.0 * f64::EPSILON * bubble);
for (actual, expected) in recovered.iter().zip(liquid) {
    assert!((actual - expected).abs() <= 1024.0 * f64::EPSILON);
}
Ok::<(), ricemath_activity::Error>(())
```

## Supply inputs

All numeric inputs must be finite. The pressure functions take no temperature argument: capture the model temperature in the callback.

| Input | Unit | Valid range or shape | Outside it |
|---|---|---|---|
| `psat` | Any one pressure unit | n ≥ 1 positive pure-component saturation pressures at the model temperature | InvalidInput |
| Bubble `x`, dew `y` | Mole amounts, common unit | n nonnegative entries; finite positive sum; normalized internally | InvalidInput |
| `ln_gamma` | Dimensionless natural logarithms | Callback writes n liquid activity logarithms for its input composition | Callback errors propagate |
| Bubble `y`, dew `x` | Mole fractions, dimensionless | Exactly n output entries | InvalidInput |
| Dew `work` | Scratch, input float type | At least n entries, separate from model scratch | InvalidInput |

## Handle errors

Propagate errors with `?`, or inspect `Error::InvalidInput { name, reason }` to correct the named argument. `Error::NoValue` reports a nonfinite intermediate or an output outside its float range. `Error::NotConverged { steps }` means dew successive substitution exhausted `DEW_STEPS` (200) iterations. Model errors propagate; outputs are unspecified on error. Use a wildcard arm when matching the non-exhaustive error enum.

## Accuracy

[Report](../validation-report.json) worst errors are `|result − reference| / (eps × |reference|)`, with result-type epsilon; a zero reference must be exact. Each row includes pressure and phase-fraction outputs. These measure successful fixtures, not bounds over all inputs. The example checks one round trip; it does not establish convergence for every mixture.

| Function | f64 | f32 |
|---|---|---|
| `bubble_pressure` | 1.768e0 | 6.781e-1 |
| `dew_pressure` | 1.681e2 | 1.824e2 |

## Avoid pitfalls

Pass natural logarithms, not gamma, from the activity callback. Bubble pressure starts from liquid composition and returns vapor fractions; dew pressure starts from vapor composition and returns liquid fractions. For ideal Raoult law, use a callback that fills its output with zero. Keep component order identical in saturation pressures, compositions and model parameters. These functions solve pressure at a supplied temperature, not bubble or dew temperature, and do not include vapor fugacity corrections or a liquid–liquid flash. Dew convergence tests both pressure and liquid composition; convergence is not guaranteed for every input.

## Related

See the [VLE spec](../../spec/vle.yaml), [Wilson/NRTL/UNIQUAC guide](activity-coefficients-wilson-nrtl-uniquac.md), [function index](../../README.md#function-index), and [guide index](index.md).
