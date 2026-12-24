# Compute liquid activity coefficients, excess Gibbs energy and VLE pressure

Find Rust how-to guides for dimensionless liquid activity coefficients (`ln gamma_i`), excess Gibbs energy (`gE/(R T)`) and bubble-point or dew-point pressure by modified Raoult law, in the unit of your saturation pressures.

## Compute activity coefficients

- [Compute Wilson, NRTL and UNIQUAC activity coefficients](activity-coefficients-wilson-nrtl-uniquac.md): Use Wilson, Renon–Prausnitz NRTL or Abrams–Prausnitz UNIQUAC with caller-supplied interaction parameters.
- [Compute original and Dortmund UNIFAC activity coefficients from groups](activity-coefficients-unifac-dortmund.md): Use Fredenslund–Jones–Prausnitz original UNIFAC or Weidlich–Gmehling modified UNIFAC with caller-supplied molecular groups.
- [Compute regular solution and Flory–Huggins activity coefficients](activity-coefficients-regular-solution-flory-huggins.md): Use Scatchard–Hildebrand solubility parameters and molar volumes, with an optional Flory–Huggins term.
- [Compute binary Margules and van Laar activity coefficients](activity-coefficients-margules-van-laar.md): Use two fitted parameters and a binary liquid mole fraction.
- [Compute temperature derivatives and excess enthalpy](temperature-derivatives-and-excess-enthalpy.md): Get how Wilson, NRTL and UNIQUAC activity logarithms change with temperature, and the molar excess enthalpy in J/mol.

## Compute bubble and dew pressure

- [Compute bubble and dew pressure by modified Raoult law](bubble-dew-pressure-modified-raoult.md): Use saturation pressures and a liquid activity callback to compute pressure and the other phase's composition.

## Uncertain numbers

- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a measured number and its standard deviation, and get the result with its standard deviation. Plain calls stay as they are.

## Which function do I need?

| Question or synonym | Public function or method | Guide |
|---|---|---|
| How do I compute a liquid activity coefficient, gamma, or ln gamma from fitted interactions? | `wilson_ln_gamma`, `nrtl_ln_gamma`, `uniquac_ln_gamma`; outputs are natural logarithms | [Wilson, NRTL and UNIQUAC](activity-coefficients-wilson-nrtl-uniquac.md) |
| How do I use group contribution, original UNIFAC or modified UNIFAC (Dortmund)? | `unifac_ln_gamma`, `unifac_dortmund_ln_gamma`; size scratch with `unifac_work_len` | [UNIFAC groups](activity-coefficients-unifac-dortmund.md) |
| How do I use solubility parameters, regular solution theory or a Flory–Huggins size term? | `regular_ln_gamma`, `regular_flory_huggins_ln_gamma` | [Regular solution and Flory–Huggins](activity-coefficients-regular-solution-flory-huggins.md) |
| How do I use binary Margules or van Laar parameters? | `margules_ln_gamma`, `van_laar_ln_gamma` | [Binary models](activity-coefficients-margules-van-laar.md) |
| How do I compute excess Gibbs energy or gE/(R T) with interaction models? | `wilson_gibbs_excess`, `nrtl_gibbs_excess`, `uniquac_gibbs_excess` | [Interaction models](activity-coefficients-wilson-nrtl-uniquac.md) |
| How do I compute excess Gibbs energy from molecular groups? | `unifac_gibbs_excess`, `unifac_dortmund_gibbs_excess` | [UNIFAC groups](activity-coefficients-unifac-dortmund.md) |
| How do I compute excess Gibbs energy from volumes and solubility parameters? | `regular_gibbs_excess`, `regular_flory_huggins_gibbs_excess` | [Regular solution](activity-coefficients-regular-solution-flory-huggins.md) |
| How do I compute binary excess Gibbs energy? | `margules_gibbs_excess`, `van_laar_gibbs_excess` | [Binary models](activity-coefficients-margules-van-laar.md) |
| How do I compute bubble pressure or vapor composition from liquid composition? | `bubble_pressure` | [Modified Raoult VLE](bubble-dew-pressure-modified-raoult.md) |
| How do I compute dew pressure or liquid composition from vapor composition? | `dew_pressure` | [Modified Raoult VLE](bubble-dew-pressure-modified-raoult.md) |
| How do I compute ideal Raoult-law pressure? | `bubble_pressure` or `dew_pressure` with zero activity logarithms | [Modified Raoult VLE](bubble-dew-pressure-modified-raoult.md) |
| How do I compute excess enthalpy, heat of mixing, or d ln gamma/dT? | `wilson_excess_enthalpy`, `nrtl_excess_enthalpy`, `uniquac_excess_enthalpy`, `wilson_ln_gamma_dt`, `nrtl_ln_gamma_dt`, `uniquac_ln_gamma_dt` | [Temperature derivatives and excess enthalpy](temperature-derivatives-and-excess-enthalpy.md) |

All README task groups have a guide. All model parameters come from the caller; the crate includes no published parameter tables. For units, error types and the full API, see the [README function index](../../README.md#function-index), [specifications](../../spec/) and [validation report](../validation-report.json). Model checks establish numerical input validity; choose parameters appropriate for your mixture and temperature.
