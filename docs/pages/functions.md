# ricemath-activity

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

## In plain words

In a real liquid mixture, the molecules pull on each other, so the mixture does not behave like a simple blend. This library gives you one number for each liquid, the [activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient), that says how far that liquid is from [ideal](https://en.wikipedia.org/wiki/Ideal_solution) behaviour.

**What you can do with it:**

- Find how far each liquid in a mix is from ideal with the Wilson, NRTL or UNIQUAC model: [`wilson_ln_gamma`](#wilson_ln_gamma), [`nrtl_ln_gamma`](#nrtl_ln_gamma), [`uniquac_ln_gamma`](#uniquac_ln_gamma).
- Predict the same numbers from the groups of atoms in each molecule with UNIFAC: [`Groups::new`](#groupsnew), [`unifac_ln_gamma`](#unifac_ln_gamma), [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma).
- Estimate the numbers for two liquids from two fitted values: [`margules_ln_gamma`](#margules_ln_gamma), [`van_laar_ln_gamma`](#van_laar_ln_gamma).
- Estimate them from molar volumes and solubility parameters: [`regular_ln_gamma`](#regular_ln_gamma).
- Get the extra energy of the whole mixture compared with an ideal one: [`wilson_gibbs_excess`](#wilson_gibbs_excess), [`nrtl_gibbs_excess`](#nrtl_gibbs_excess) and the same function for each other model.
- Find the pressure at which a liquid mixture starts to boil, or a vapour mixture starts to condense: [`bubble_pressure`](#bubble_pressure), [`dew_pressure`](#dew_pressure).
- Find how the numbers change with temperature, and the heat of mixing: [`wilson_ln_gamma_dt`](#wilson_ln_gamma_dt), [`wilson_excess_enthalpy`](#wilson_excess_enthalpy).
- Describe salt in water: the [electrolyte functions](#electrolyte-models).

**Who uses it:**

- Chemical engineers who design a [distillation](https://en.wikipedia.org/wiki/Distillation) column or a still. They need the boiling pressure of a mix.
- Process engineers who plan solvent mixes. They need to know how far the liquids are from ideal.
- Students and lab researchers who compare measured vapour-liquid data with a model.
- Geochemists and water-treatment engineers who work with [brine](https://en.wikipedia.org/wiki/Brine) and other salt solutions.
- Software developers who need a small thermodynamics routine. This library allocates no memory and gives the same result bits on every platform.

**Main topics:**

- [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient): a number that says how a liquid in a mixture differs from the same liquid in an ideal mixture.
- [Ideal solution](https://en.wikipedia.org/wiki/Ideal_solution): a mixture where every activity coefficient is 1.
- [Excess Gibbs energy](https://en.wikipedia.org/wiki/Excess_molar_quantity): the extra energy of the real mixture compared with the ideal one, from the [Gibbs free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy).
- [Vapour-liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium) and [Raoult's law](https://en.wikipedia.org/wiki/Raoult%27s_law): how a liquid and its vapour share the components. The library uses the modified Raoult law.
- <abbr title="The Wilson model writes the energy of a mixture with local compositions around each molecule. It suits liquids that mix fully.">Wilson model</abbr>: a model with one interaction number for each pair of components.
- [NRTL](https://en.wikipedia.org/wiki/Non-random_two-liquid_model): the non-random two-liquid model, with an extra number for how random the mixing is.
- [UNIQUAC](https://en.wikipedia.org/wiki/UNIQUAC): a model that uses the size and the surface of the molecules.
- [UNIFAC](https://en.wikipedia.org/wiki/UNIFAC) and the [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method): a model that predicts from the groups in each molecule. Dortmund UNIFAC is a modified form.
- [Regular solution](https://en.wikipedia.org/wiki/Regular_solution) and [Flory-Huggins theory](https://en.wikipedia.org/wiki/Flory%E2%80%93Huggins_solution_theory): models from molar volume and solubility parameter, and a size term for molecules of different size.
- [Margules](https://en.wikipedia.org/wiki/Margules_activity_model) and [Van Laar](https://en.wikipedia.org/wiki/Van_Laar_equation) equations: models for two liquids with two fitted numbers.
- [Debye-Hueckel theory](https://en.wikipedia.org/wiki/Debye%E2%80%93H%C3%BCckel_theory), the [Davies equation](https://en.wikipedia.org/wiki/Davies_equation) and the [Pitzer equations](https://en.wikipedia.org/wiki/Pitzer_equations): models for salt in water.
- [Enthalpy of mixing](https://en.wikipedia.org/wiki/Enthalpy_of_mixing) and the [Gibbs-Helmholtz equation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation): the heat of mixing, from the change of the activity with temperature.

**A small example.** Take two liquids and the Margules model with `a12 = a21 = 1`. Mix them half and half. Each liquid gets `ln gamma = 0.25`, so its activity coefficient is `exp(0.25)`, about 1.28. The liquid acts as if it were 28 percent more concentrated than in an ideal mixture. The result is from a doc test of the library.

```rust
use ricemath_activity::margules_ln_gamma;
let ln_gamma = margules_ln_gamma(1.0_f64, 1.0, 0.5).unwrap();
assert_eq!(ln_gamma, [0.25, 0.25]);
```

The next example is also a doc test. An ideal liquid has the saturation pressures 20 and 80, and it holds 25 percent of the first component. It starts to boil at the pressure 65, in the unit of `psat`. The first vapour holds 5/65 of the first component.

```rust
use ricemath_activity::bubble_pressure;
let mut y = [0.0_f64; 2];
let p = bubble_pressure(
    &[20.0, 80.0], &[0.25, 0.75],
    |_, lg| { lg.fill(0.0); Ok(()) }, &mut y).unwrap();
assert!((p - 65.0).abs() < 1e-12);
```

![Graph of ln gamma of each liquid against the mole fraction x1 for the Margules model with a12 = a21 = 1: both curves meet at 0.25 when x1 is 0.5, and the dashed line at 0 is ideal behaviour](../images/activity-ln-gamma-curves.svg)

**Before you start:**

- The library holds no chemical data. You bring your own parameters.
- Give the temperature in [kelvin](https://en.wikipedia.org/wiki/Kelvin), not in degrees Celsius.
- Give the amounts in [moles](https://en.wikipedia.org/wiki/Mole_%28unit%29), or in any one unit for all components. The functions turn them into [mole fractions](https://en.wikipedia.org/wiki/Mole_fraction).
- Most model functions need a <abbr title="A block of spare memory that you give to a function, because this library allocates none.">work slice</abbr>. Each section says how long it must be.
- The functions accept both [single and double precision](https://en.wikipedia.org/wiki/Floating-point_arithmetic) numbers (`f32` and `f64`). They compute in `f64`.

## Number types

Each plain function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds once at the end. The `name_u` form takes measured numbers, and `name_ratio` takes integers and exact ratios. A ratio result is exact when the listed formula uses only exact arithmetic. An integer that `f64` cannot hold exactly is an error instead of being rounded. See `docs/number-forms.tsv` for the complete list.

For example, `margules_gibbs_excess(1.0, 1.0, 0.5)` returns `0.25`; `margules_gibbs_excess_f32(1.0, 1.0, 0.5)` returns `0.25_f32`; `margules_gibbs_excess_u(1±0, 1±0, 0.5±0)` returns `0.25 ± 0`; and `margules_gibbs_excess_ratio(1, 2, (1, 3))` returns exactly `8/27`.

## Words to know

- **Mixture:** a liquid made of two or more components.
- **Component:** one substance in a mixture, for example water.
- **[Mole](https://en.wikipedia.org/wiki/Mole_%28unit%29):** a counting unit for molecules. You can give amounts in moles or in any one unit, as long as you use it for all components.
- **[Mole fraction](https://en.wikipedia.org/wiki/Mole_fraction):** the share of one component in the mixture. You get it when you divide the moles of the component by the total moles.
- **[Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient):** a number that says how far a component is from ideal behaviour. It is 1 for an [ideal mixture](https://en.wikipedia.org/wiki/Ideal_solution).
- **ln gamma:** the [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) of the activity coefficient. The natural logarithm of 1 is 0, so zero means ideal behaviour.
- **[Excess Gibbs energy](https://en.wikipedia.org/wiki/Excess_molar_quantity):** the extra energy of a real mixture compared with an ideal one. This library divides it by `R t`, so it has no unit.
- **[Kelvin](https://en.wikipedia.org/wiki/Kelvin) (K):** a temperature scale. 0 degrees Celsius is 273.15 K.
- **[Gas constant](https://en.wikipedia.org/wiki/Gas_constant) `R`:** a physical constant, about 8.314 J/(mol K). The library has it as `GAS_CONSTANT`.
- **Model:** a set of equations that predicts activity coefficients. This library has Wilson, NRTL, UNIQUAC, UNIFAC, Dortmund UNIFAC, regular solution, Flory-Huggins, Margules and Van Laar.
- **Interaction parameters:** numbers that say how strongly two components affect each other. You supply them. They form a square table that can depend on temperature (the `Interaction` type).
- **[Group](https://en.wikipedia.org/wiki/Functional_group):** a part of a molecule, for example a CH2 group. UNIFAC describes a molecule as a set of groups (the `Groups` type).
- **Saturation pressure (`psat`):** the pressure at which a pure liquid boils at a given temperature. It is the [vapour pressure](https://en.wikipedia.org/wiki/Vapor_pressure) of the pure liquid.
- **Bubble pressure:** the pressure at which the first vapour bubble forms in a liquid mixture.
- **Dew pressure:** the pressure at which the first liquid drop forms in a vapour mixture.
- **[Raoult's law](https://en.wikipedia.org/wiki/Raoult%27s_law):** for an ideal mixture, the vapour pressure of a component is its mole fraction times its saturation pressure. The modified law of this library also multiplies by the activity coefficient.
- **[Excess enthalpy](https://en.wikipedia.org/wiki/Excess_molar_quantity):** the heat that real mixing takes up or gives out, compared with ideal mixing. The unit is J/mol.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative):** the rate of change of one quantity when another changes. Here it is the change of `ln gamma` with temperature or with the amounts.
- **[Molality](https://en.wikipedia.org/wiki/Molality):** the moles of a dissolved salt for each kilogram of solvent. The unit is mol/kg.
- **[Ionic strength](https://en.wikipedia.org/wiki/Ionic_strength):** a measure of the electric charge of the ions in a solution. The electrolyte functions use it.
- **[Osmotic coefficient](https://en.wikipedia.org/wiki/Osmotic_coefficient):** a number that says how far the solvent in a salt solution is from ideal behaviour. It is 1 at zero molality.
- **Work slice:** a block of spare memory that you give to a function. The library does not allocate memory, so you provide it.
- **[f32 and f64](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** two sizes of floating point number ([single](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [double](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) precision). The library accepts both. It computes in f64.

## How the parts fit together

![Flow diagram: first make the parameters with Interaction::new and Groups::new, then choose a model, then use the activity logarithms for the bubble pressure, the dew pressure, or the derivatives and the heat of mixing](../images/activity-function-map.svg)

- **Step 1, make the parameters.** [`Interaction::new`](#interactionnew) makes the table of interaction numbers for Wilson, NRTL, UNIQUAC and UNIFAC. [`Groups::new`](#groupsnew) describes the molecules for UNIFAC. The regular solution models take plain arrays, and the Margules and Van Laar models take two numbers.
- **Step 2, choose a model.** Each model has a `_ln_gamma` function (one number for each component) and a `_gibbs_excess` function (one number for the whole mixture). The second number is the mole-fraction weighted sum of the first.
  - Use [`wilson_ln_gamma`](#wilson_ln_gamma) or [`nrtl_ln_gamma`](#nrtl_ln_gamma) when you have fitted interaction numbers for each pair. NRTL has an extra number `alpha`.
  - Use [`uniquac_ln_gamma`](#uniquac_ln_gamma) when the size and the shape of the molecules matter.
  - Use [`unifac_ln_gamma`](#unifac_ln_gamma) or [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma) when you know the groups of each molecule and have group interaction numbers. Call [`unifac_work_len`](#unifac_work_len) first for the work slice.
  - Use [`regular_ln_gamma`](#regular_ln_gamma) when you know only molar volumes and solubility parameters.
  - Use [`margules_ln_gamma`](#margules_ln_gamma) or [`van_laar_ln_gamma`](#van_laar_ln_gamma) for two liquids with two fitted numbers.
- **Step 3, use the result.** Put a model in a closure and pass it to [`bubble_pressure`](#bubble_pressure) or [`dew_pressure`](#dew_pressure). Add the saturation pressure of each pure liquid.
- **Temperature and heat.** The `_ln_gamma_dt` and `_excess_enthalpy` functions take the same inputs as the model, for example [`wilson_ln_gamma_dt`](#wilson_ln_gamma_dt) and [`wilson_excess_enthalpy`](#wilson_excess_enthalpy).
- **Work slice sizes.** `WILSON_WORK` is 1, `NRTL_WORK` is 2 and `UNIQUAC_WORK` is 1, each times `n`. For UNIFAC use [`unifac_work_len`](#unifac_work_len).
- **Salt in water.** The [electrolyte functions](#electrolyte-models) stand alone. They do not use the parameter objects.

## Setting up the parameters

These items make the parameter objects that the model functions need.

### Interaction::new

**In plain words:** Makes a table of interaction numbers between the components of a mixture. You need it for Wilson, NRTL, UNIQUAC and UNIFAC. The numbers can change with temperature.

**More detail:** The table holds one number `E_ij` for each pair of components. The library finds it at your temperature `t` as `a + b/t + e ln t + f t`, where `ln` is the [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm). What `E_ij` means depends on the model: the natural logarithm of the Wilson number, `tau` for NRTL, or the natural logarithm of the UNIQUAC or UNIFAC number. The function checks the sizes and the numbers and keeps your slices. It copies nothing, because this library allocates no memory.

**How it fits:** Call it first. Then pass the table to [`wilson_ln_gamma`](#wilson_ln_gamma), [`nrtl_ln_gamma`](#nrtl_ln_gamma), [`uniquac_ln_gamma`](#uniquac_ln_gamma) or, with [`Groups::new`](#groupsnew), to [`unifac_ln_gamma`](#unifac_ln_gamma). Use [`Interaction::count`](#interactioncount) to read the number of rows.

**Inputs:**

- `n`: the number of rows and columns. A whole number above 0.
- `a`, `b`, `e`, `f`: four tables of `n * n` numbers each, row by row. A table can be empty, and then all its numbers are 0. The model uses `a + b/t + e ln t + f t`. `a` and `e` have no unit, `b` is in K and `f` is in 1/K. Each number must be finite. The numbers on the diagonal must be 0.

**Result:** A checked table that you pass to the model functions.

**It fails when:** `n` is 0 (error name `n`). Or a table has a length other than 0 or `n * n`, has a number that is not finite, or has a non-zero number on its diagonal (error name `a`, `b`, `e` or `f`).

**Method:** It checks the lengths and the numbers, and it keeps the slices.

**Sources:** Method: `docs/methods/interaction.md#interactionnew`. Complete.

### Interaction::count

**In plain words:** Tells you how many rows the interaction table has. You need it to size the arrays that you give to a model.

**More detail:** The result is `n`, the number of components (for UNIFAC, the number of main groups). You need `n` to size the arrays that the model functions take. `out` needs `n` entries and `work` needs a multiple of `n`, for example `WILSON_WORK * n`.

**How it fits:** Call it after [`Interaction::new`](#interactionnew). Use the result to size the arrays for [`wilson_ln_gamma`](#wilson_ln_gamma) and the other model functions.

**Inputs:**

- The table that `Interaction::new` made.

**Result:** A whole number above 0, with no unit.

**It fails when:** It does not fail.

**Method:** It returns `n`.

**Sources:** Method: `docs/methods/interaction.md#interactioncount`. Complete.

### Groups::new

**In plain words:** Describes the molecules of a mixture as sets of groups. You need it before you call a UNIFAC function.

**More detail:** UNIFAC treats a molecule as a set of [functional groups](https://en.wikipedia.org/wiki/Functional_group), for example CH3, CH2 or OH. Each subgroup `k` has a volume number `R_k` (`r`) and a surface number `Q_k` (`q`), and belongs to one main group. The count `nu[i * g + k]` says how often subgroup `k` is in component `i`, where `g` is the number of subgroups. From these counts the model finds the size `r_i = sum_k nu_ik R_k` and the surface `q_i = sum_k nu_ik Q_k` of each component. This is the [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method).

**How it fits:** Call it once for a mixture. Then pass the result to [`unifac_ln_gamma`](#unifac_ln_gamma), [`unifac_gibbs_excess`](#unifac_gibbs_excess), [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma) or [`unifac_dortmund_gibbs_excess`](#unifac_dortmund_gibbs_excess), together with an interaction table from [`Interaction::new`](#interactionnew).

**Inputs:**

- `n`: the number of components. A whole number above 0.
- `m`: the number of main groups. A whole number above 0.
- `r`: the size number of each subgroup. At least one entry. Each must be finite and above 0. No unit.
- `q`: the surface number of each subgroup. The same length as `r`. Each must be finite and above 0. No unit.
- `main`: the main group of each subgroup, as an index. The same length as `r`. Each index must be below `m`.
- `nu`: how many times each subgroup is in each component. It has `n` times (the length of `r`) entries, one component after the other. Each must be a finite whole number, 0 or more. Each component needs at least one group.

**Result:** A checked set of groups that you pass to the UNIFAC functions.

**It fails when:** `n` or `m` is 0, or `r` is empty or has an entry that is not above 0, or `q`, `main` or `nu` has the wrong length or a bad entry, or an index in `main` is `m` or more, or `nu` has a negative or fractional number, or a component has no group (`Error::InvalidInput`).

**Method:** It checks the sizes and the numbers, and it keeps the slices.

**Sources:** Method: `docs/methods/groups.md#groupsnew`. Complete.

### Groups::components

**In plain words:** Tells you how many components the mixture has. You need it to size the composition array.

**More detail:** The result is `n`. The amounts `x` and the answers `out` of the UNIFAC functions have this length. The library stores the value when you call [`Groups::new`](#groupsnew), so the call costs nothing.

**How it fits:** Use it with [`unifac_work_len`](#unifac_work_len), which needs `n` and the number from [`Groups::subgroups`](#groupssubgroups).

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The number of components, a whole number above 0.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

**Sources:** Method: `docs/methods/groups.md#groups-accessors`. Complete.

### Groups::subgroups

**In plain words:** Tells you how many subgroups the groups have. You need it to size the work slice.

**More detail:** The result is `g`, the number of subgroups. The arrays `r`, `q` and `main` have this length, and `nu` has `n * g` entries. The UNIFAC work slice grows with `g`.

**How it fits:** Pass it to [`unifac_work_len`](#unifac_work_len) to get the length of the work slice. Use [`Groups::components`](#groupscomponents) for the other size.

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The number of subgroups, a whole number above 0.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

**Sources:** Method: `docs/methods/groups.md#groups-accessors`. Complete.

### Groups::main_groups

**In plain words:** Tells you how many main groups there are. The interaction table of UNIFAC needs this size.

**More detail:** The result is `m`. A main group is a family of subgroups. For example, the main group CH2 holds the subgroups CH3, CH2, CH and C. The table of group interactions works on main groups, so it has `m` rows and `m` columns. [`Interaction::count`](#interactioncount) of that table must equal this number.

**How it fits:** Use it to size the `psi` table that you build with [`Interaction::new`](#interactionnew) for [`unifac_ln_gamma`](#unifac_ln_gamma).

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The number of main groups, a whole number above 0.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

**Sources:** Method: `docs/methods/groups.md#groups-accessors`. Complete.

### Groups::r

**In plain words:** Gives you back the size numbers of the subgroups that you passed in.

**More detail:** The numbers `R_k` are the relative volumes of the subgroups. They have no unit. The model adds them up, weighted by `nu`, to get the size `r_i` of each molecule.

**How it fits:** You gave these numbers to [`Groups::new`](#groupsnew). Read the surface numbers with [`Groups::q`](#groupsq).

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The slice `r`.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

**Sources:** Method: `docs/methods/groups.md#groups-accessors`. Complete.

### Groups::q

**In plain words:** Gives you back the surface numbers of the subgroups that you passed in.

**More detail:** The numbers `Q_k` are the relative surface areas of the subgroups. They have no unit. The model adds them up, weighted by `nu`, to get the surface `q_i` of each molecule.

**How it fits:** You gave these numbers to [`Groups::new`](#groupsnew). Read the volume numbers with [`Groups::r`](#groupsr).

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The slice `q`.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

**Sources:** Method: `docs/methods/groups.md#groups-accessors`. Complete.

### Groups::main

**In plain words:** Gives you back the main group of each subgroup.

**More detail:** Each entry is the index of the main group of one subgroup. An index runs from 0 up to `m - 1`. The model uses it to pick the right row and column of the `psi` table.

**How it fits:** Use it with [`Groups::main_groups`](#groupsmain_groups). You gave these indexes to [`Groups::new`](#groupsnew).

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The slice `main`.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

**Sources:** Method: `docs/methods/groups.md#groups-accessors`. Complete.

### Groups::nu

**In plain words:** Gives you back how many times each subgroup is in each component.

**More detail:** The slice has `n * g` entries. The entry `nu[i * g + k]` says how many times subgroup `k` is in component `i`. For example, a molecule with two CH2 groups has the number 2 at the place of that subgroup.

**How it fits:** You gave these counts to [`Groups::new`](#groupsnew). [`unifac_ln_gamma`](#unifac_ln_gamma) uses them to turn group effects into molecule effects.

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The slice `nu`, one component after the other.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

**Sources:** Method: `docs/methods/groups.md#groups-accessors`. Complete.

## Wilson model

The Wilson model suits liquids that dissolve fully in each other.

### wilson_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

**More detail:** The Wilson model describes a mixture with local compositions: each molecule sees its neighbours in a ratio that depends on the interaction numbers. With the mole fractions `x` it finds `S_i = sum_j x_j Lambda_ij` and then `ln gamma_i = (1 - ln S_i) - sum_k x_k Lambda_ki / S_k`. A pure component (amount 1) gives 0, as in the doc test of the function. A component with amount 0 gets its value at infinite dilution. The Wilson model cannot describe two liquid layers, and this library does not compute liquid-liquid equilibrium.

**How it fits:** Make `lambda` with [`Interaction::new`](#interactionnew). Use [`wilson_gibbs_excess`](#wilson_gibbs_excess) for the energy of the whole mixture, or [`uniquac_ln_gamma`](#uniquac_ln_gamma) when the size of the molecules matters. Pass the result to [`bubble_pressure`](#bubble_pressure) or [`dew_pressure`](#dew_pressure) through a closure.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `WILSON_WORK * n` entries. `WILSON_WORK` is 1.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the interaction terms of each component and takes the logarithm.

**Sources:** Method: `docs/methods/wilson.md#wilson_ln_gamma`. Wilson (1964), Vapor-Liquid Equilibrium. XI. A New Expression for the Excess Free Energy of Mixing, Journal of the American Chemical Society, DOI 10.1021/ja01056a002: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

### wilson_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

**More detail:** The [excess Gibbs energy](https://en.wikipedia.org/wiki/Excess_molar_quantity) is the Gibbs energy of the real mixture minus that of an ideal mixture. This function gives it divided by `R t`, so the result is a plain number: `gE / (R t) = -sum_i x_i ln S_i`. It also equals the mole-fraction weighted sum of the values of [`wilson_ln_gamma`](#wilson_ln_gamma); the library tests this for one example to 1e-15. A pure component gives 0.

**How it fits:** Use the same inputs as [`wilson_ln_gamma`](#wilson_ln_gamma), but no work slice. Use [`wilson_excess_enthalpy`](#wilson_excess_enthalpy) when you need the heat of mixing.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms of these terms, weighted by the mole fractions.

**Sources:** Method: `docs/methods/wilson.md#wilson_gibbs_excess`. Wilson (1964), Vapor-Liquid Equilibrium. XI. A New Expression for the Excess Free Energy of Mixing, Journal of the American Chemical Society, DOI 10.1021/ja01056a002: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

## NRTL model

The NRTL model also suits mixes that can split into two liquid layers.

### nrtl_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

**More detail:** NRTL uses the interaction numbers `tau_ij` and the non-randomness numbers `alpha_ij`. It sets `G_ij = exp(-alpha_ij tau_ij)`, `S_j = sum_k x_k G_kj` and `C_j = sum_k x_k tau_kj G_kj`. Then `ln gamma_i = C_i / S_i + sum_j (x_j G_ij / S_j) (tau_ij - C_j / S_j)`. The form of the model can describe liquids that do not mix fully; this library does not compute the liquid layers themselves. You supply `alpha` at your temperature as a separate table of `n * n` numbers.

**How it fits:** Make `tau` with [`Interaction::new`](#interactionnew). Use [`nrtl_gibbs_excess`](#nrtl_gibbs_excess) for the whole mixture. Compare [`wilson_ln_gamma`](#wilson_ln_gamma) (no `alpha`) and [`uniquac_ln_gamma`](#uniquac_ln_gamma) (size and shape of molecules).

**Inputs:**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `NRTL_WORK * n` entries. `NRTL_WORK` is 2.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.

**Sources:** Method: `docs/methods/nrtl.md#nrtl_ln_gamma`. Renon and Prausnitz (1968), Local compositions in thermodynamic excess functions for liquid mixtures, AIChE Journal, DOI 10.1002/aic.690140124: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

### nrtl_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

**More detail:** The result is `gE / (R t) = sum_i x_i C_i / S_i`, with the same `S` and `C` as in [`nrtl_ln_gamma`](#nrtl_ln_gamma). It has no unit. It equals the mole-fraction weighted sum of the `ln gamma` values of that function.

**How it fits:** Use the same inputs as [`nrtl_ln_gamma`](#nrtl_ln_gamma), but no work slice. Use [`nrtl_excess_enthalpy`](#nrtl_excess_enthalpy) for the heat of mixing.

**Inputs:**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `alpha`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the NRTL logarithms, weighted by the mole fractions.

**Sources:** Method: `docs/methods/nrtl.md#nrtl_gibbs_excess`. Renon and Prausnitz (1968), Local compositions in thermodynamic excess functions for liquid mixtures, AIChE Journal, DOI 10.1002/aic.690140124: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

## UNIQUAC model

The UNIQUAC model uses the size and the surface of the molecules.

### uniquac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

**More detail:** UNIQUAC splits `ln gamma` into two parts: `ln gamma_i = comb_i + res_i`. The combinatorial part comes from the size `r` and the surface `q` of the molecules. The residual part comes from the interaction numbers and the surfaces. The library uses the coordination number `z = 10`, so `z / 2` is 5. The table of [`Interaction::new`](#interactionnew) holds the natural logarithm of `tau`.

**How it fits:** Make `tau` with [`Interaction::new`](#interactionnew). Use [`uniquac_gibbs_excess`](#uniquac_gibbs_excess) for the whole mixture. Group-based [`unifac_ln_gamma`](#unifac_ln_gamma) uses the same two-part idea.

**Inputs:**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `UNIQUAC_WORK * n` entries. `UNIQUAC_WORK` is 1.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It adds a part for the size of the molecules and a part for how the molecules touch.

**Sources:** Method: `docs/methods/uniquac.md#uniquac_ln_gamma`. Abrams and Prausnitz (1975), Statistical thermodynamics of liquid mixtures: A new expression for the excess Gibbs energy of partly or completely miscible systems, AIChE Journal, DOI 10.1002/aic.690210115: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

### uniquac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

**More detail:** The result is `gE / (R t)`, with no unit. It is the sum, weighted by the mole fractions, of the combinatorial part and the residual part. It equals the mole-fraction weighted sum of the values of [`uniquac_ln_gamma`](#uniquac_ln_gamma).

**How it fits:** Use the same inputs as [`uniquac_ln_gamma`](#uniquac_ln_gamma), but no work slice. Use [`uniquac_excess_enthalpy`](#uniquac_excess_enthalpy) for the heat of mixing.

**Inputs:**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `r`, `q`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums these parts, weighted by the mole fractions.

**Sources:** Method: `docs/methods/uniquac.md#uniquac_gibbs_excess`. Abrams and Prausnitz (1975), Statistical thermodynamics of liquid mixtures: A new expression for the excess Gibbs energy of partly or completely miscible systems, AIChE Journal, DOI 10.1002/aic.690210115: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

## UNIFAC models

UNIFAC predicts activity from the groups in each molecule. You need no data for each pair of molecules.

### unifac_work_len

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

**More detail:** The original UNIFAC functions use `3 * g` entries as scratch space for group values and `n` entries for the residual part of `ln gamma`. The library allocates no memory, so you must make the slice yourself. The length is a number of f64 entries, and the call can never fail.

**How it fits:** Call it with [`Groups::components`](#groupscomponents) and [`Groups::subgroups`](#groupssubgroups). Then pass a slice of that length to [`unifac_ln_gamma`](#unifac_ln_gamma) or [`unifac_gibbs_excess`](#unifac_gibbs_excess). The Dortmund functions use the same length.

**Inputs:**

- `n`: the number of components.
- `g`: the number of subgroups.

**Result:** The length `3 * g + n`, a whole number of f64 entries.

**It fails when:** It does not fail.

**Method:** It computes `3 * g + n`.

**Sources:** Method: `docs/methods/unifac.md#unifac_work_len`. Complete.

### unifac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

**More detail:** [UNIFAC](https://en.wikipedia.org/wiki/UNIFAC) predicts activity from the groups in each molecule. It adds a combinatorial part (from size and surface of the molecules) and a residual part (from the interactions of the groups): `ln gamma_i = ln gamma_i^C + ln gamma_i^R`. The residual part sums over the groups, `sum_k nu_ik (ln Gamma_k - ln Gamma_k^(i))`, where `Gamma_k` is the activity of group `k` in the mixture and in the pure component `i`. The table `psi` holds `ln psi_mn` over the main groups. When your model has `psi_mn = exp(-a_mn / t)`, put `-a_mn` in the table `b` of [`Interaction::new`](#interactionnew).

**How it fits:** Build `groups` with [`Groups::new`](#groupsnew) and `psi` with [`Interaction::new`](#interactionnew). Size `work` with [`unifac_work_len`](#unifac_work_len). Use [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma) for the modified model and [`unifac_gibbs_excess`](#unifac_gibbs_excess) for the energy.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It adds a part for the size and surface of the molecules and a part for the groups.

**Sources:** Method: `docs/methods/unifac.md#unifac_ln_gamma`. Fredenslund and others (1975), Group-contribution estimation of activity coefficients in nonideal liquid mixtures, AIChE Journal, DOI 10.1002/aic.690210607: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

### unifac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

**More detail:** The result is `gE / (R t) = sum_i x_i ln gamma_i`, with the mole fractions `x_i`. The function does the same computation as [`unifac_ln_gamma`](#unifac_ln_gamma) and then adds up the values in index order. It has no unit.

**How it fits:** Use the same inputs as [`unifac_ln_gamma`](#unifac_ln_gamma). For the temperature effect use `unifac_excess_enthalpy`.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms, weighted by the mole fractions.

**Sources:** Method: `docs/methods/unifac.md#unifac_gibbs_excess`. Fredenslund and others (1975), Group-contribution estimation of activity coefficients in nonideal liquid mixtures, AIChE Journal, DOI 10.1002/aic.690210607: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

### unifac_dortmund_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

**More detail:** Dortmund UNIFAC is a modified UNIFAC. It changes the combinatorial part: the size `r_i` enters as `r_i^(3/4)`. The residual part is the one of the original model, with group interactions that depend on temperature as `psi = exp(-(a + b t + c t^2) / t)`. To use this form, put `-b` in the table `a`, `-a` in the table `b` and `-c` in the table `f` of [`Interaction::new`](#interactionnew). You supply the Dortmund `R_k` and `Q_k` in [`Groups::new`](#groupsnew).

**How it fits:** Use it like [`unifac_ln_gamma`](#unifac_ln_gamma), with the same groups, table and work slice size ([`unifac_work_len`](#unifac_work_len)). Use [`unifac_dortmund_gibbs_excess`](#unifac_dortmund_gibbs_excess) for the whole mixture.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.

**Sources:** Method: `docs/methods/unifac_dortmund.md#unifac_dortmund_ln_gamma`. Weidlich and Gmehling (1987), A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity, Industrial & Engineering Chemistry Research, DOI 10.1021/ie00067a018: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

### unifac_dortmund_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

**More detail:** The result is `gE / (R t) = sum_i x_i ln gamma_i` for the Dortmund model. The function computes `ln gamma` as [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma) does and adds up the values. It has no unit.

**How it fits:** Use the same inputs as [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma). The original model has [`unifac_gibbs_excess`](#unifac_gibbs_excess).

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms, weighted by the mole fractions.

**Sources:** Method: `docs/methods/unifac_dortmund.md#unifac_dortmund_gibbs_excess`. Weidlich and Gmehling (1987), A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity, Industrial & Engineering Chemistry Research, DOI 10.1021/ie00067a018: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

## Regular solution models

These models suit mixes of non-polar liquids when you know molar volumes and solubility parameters.

### regular_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

**More detail:** The [regular solution](https://en.wikipedia.org/wiki/Regular_solution) model (Scatchard-Hildebrand) looks only at how different the [solubility parameters](https://en.wikipedia.org/wiki/Hildebrand_solubility_parameter) `delta` of the liquids are. With the mean `delta_bar` weighted by volume, `ln gamma_i = v_i (delta_i - delta_bar)^2 / (R t)`. The value is never below 0, so this model only gives activity coefficients of 1 or more. It suits non-polar liquids.

**How it fits:** Use it when you know the molar volumes and solubility parameters and have no fitted table. Add the size term with [`regular_flory_huggins_ln_gamma`](#regular_flory_huggins_ln_gamma). For the energy use [`regular_gibbs_excess`](#regular_gibbs_excess).

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term alone.

**Sources:** Method: `docs/methods/regular.md#regular_ln_gamma`. Not complete: source not read; the equations were written from memory.

### regular_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

**More detail:** The result is `gE / (R t) = sum_i (x_i v_i) (delta_i - delta_bar)^2 / (R t)`. It has no unit. It is never below 0.

**How it fits:** Use the same inputs as [`regular_ln_gamma`](#regular_ln_gamma). Use [`regular_flory_huggins_gibbs_excess`](#regular_flory_huggins_gibbs_excess) to add the size term.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term alone.

**Sources:** Method: `docs/methods/regular.md#regular_gibbs_excess`. Not complete: source not read; the equations were written from memory.

### regular_flory_huggins_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

**More detail:** This function adds the [Flory-Huggins](https://en.wikipedia.org/wiki/Flory%E2%80%93Huggins_solution_theory) size term `ln(v_i / v_bar) + 1 - v_i / v_bar` to the result of [`regular_ln_gamma`](#regular_ln_gamma). The term is 0 when all molar volumes are equal and never above 0. `v_bar` is the mean molar volume of the mixture, weighted by the mole fractions.

**How it fits:** Use it instead of [`regular_ln_gamma`](#regular_ln_gamma) when the molecules differ much in size, for example a solvent and a polymer. For the energy use [`regular_flory_huggins_gibbs_excess`](#regular_flory_huggins_gibbs_excess).

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term and the size term.

**Sources:** Method: `docs/methods/regular.md#regular_flory_huggins_ln_gamma`. Flory (1942), Thermodynamics of High Polymer Solutions, The Journal of Chemical Physics, DOI 10.1063/1.1723621: formula, read none, locator missing. Huggins (1942), Some Properties of Solutions of Long-chain Compounds., The Journal of Physical Chemistry, DOI 10.1021/j150415a018: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

### regular_flory_huggins_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

**More detail:** The result is the regular solution energy plus `sum_i x_i ln(v_i / v_bar)`. It has no unit. With equal molar volumes it equals [`regular_gibbs_excess`](#regular_gibbs_excess).

**How it fits:** Use the same inputs as [`regular_flory_huggins_ln_gamma`](#regular_flory_huggins_ln_gamma).

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term and the size term.

**Sources:** Method: `docs/methods/regular.md#regular_flory_huggins_gibbs_excess`. Flory (1942), Thermodynamics of High Polymer Solutions, The Journal of Chemical Physics, DOI 10.1063/1.1723621: formula, read none, locator missing. Huggins (1942), Some Properties of Solutions of Long-chain Compounds., The Journal of Physical Chemistry, DOI 10.1021/j150415a018: formula, read none, locator missing. Not complete: source not read; the equations were written from memory.

## Binary models

These models are for a mixture of exactly two components. `a12` and `a21` are two parameters with no unit. `x1` is the share of component 1.

### margules_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

**More detail:** The [Margules](https://en.wikipedia.org/wiki/Margules_activity_model) form has two parameters. `a12` is `ln gamma_1` for a very dilute component 1, and `a21` is `ln gamma_2` for a very dilute component 2. With `x2 = 1 - x1`: `ln gamma_1 = x2^2 (a12 + 2 (a21 - a12) x1)` and `ln gamma_2 = x1^2 (a21 + 2 (a12 - a21) x2)`. For `a12 = a21 = 1` and `x1 = 0.5` both results are 0.25. The parameters are valid for one temperature only.

**How it fits:** Fit `a12` and `a21` to your own data first. Use [`margules_gibbs_excess`](#margules_gibbs_excess) for the mixture energy and [`van_laar_ln_gamma`](#van_laar_ln_gamma) for the other two-parameter form.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules equations for the two components.

**Sources:** Method: `docs/methods/binary.md#margules_ln_gamma`. Complete.

### margules_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

**More detail:** The result is `gE / (R t) = x1 x2 (a21 x1 + a12 x2)`. It has no unit. For `a12 = a21 = 1` and `x1 = 0.5` it is 0.25.

**How it fits:** Use the same inputs as [`margules_ln_gamma`](#margules_ln_gamma). Compare [`van_laar_gibbs_excess`](#van_laar_gibbs_excess).

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules formula for the mixture.

**Sources:** Method: `docs/methods/binary.md#margules_gibbs_excess`. Complete.

### van_laar_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

**More detail:** The [Van Laar equation](https://en.wikipedia.org/wiki/Van_Laar_equation) also has the two parameters `a12` and `a21`. With `d = a12 x1 + a21 x2`: `ln gamma_1 = a12 (a21 x2 / d)^2` and `ln gamma_2 = a21 (a12 x1 / d)^2`. When both parameters are 0 the results are 0. The parameters must have the same sign, because `d` could be 0 for some mixture if they had opposite signs.

**How it fits:** Fit `a12` and `a21` to your own data first. Use [`van_laar_gibbs_excess`](#van_laar_gibbs_excess) for the mixture energy and [`margules_ln_gamma`](#margules_ln_gamma) for the other two-parameter form.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar equations for the two components.

**Sources:** Method: `docs/methods/binary.md#van_laar_ln_gamma`. Laar (1910), Über Dampfspannungen von binären Gemischen, Zeitschrift für Physikalische Chemie, DOI 10.1515/zpch-1910-7236: see-also, read none, locator missing. Complete.

### van_laar_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

**More detail:** The result is `gE / (R t) = a12 a21 x1 x2 / d`, with `d = a12 x1 + a21 x2`. It has no unit. When both parameters are 0 it is 0.

**How it fits:** Use the same inputs as [`van_laar_ln_gamma`](#van_laar_ln_gamma). Compare [`margules_gibbs_excess`](#margules_gibbs_excess).

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar formula for the mixture.

**Sources:** Method: `docs/methods/binary.md#van_laar_gibbs_excess`. Laar (1910), Über Dampfspannungen von binären Gemischen, Zeitschrift für Physikalische Chemie, DOI 10.1515/zpch-1910-7236: see-also, read none, locator missing. Complete.

## Electrolyte models

These functions are for one salt in water. `ln gamma` is the natural logarithm of the mean activity coefficient. Molality is in mol per kg of solvent. They are in Rust, in the C library and in Perl (`Math::RiceMath::Activity`). In Perl each name also has a `_f32` form. The page `docs/perl.md` has the inputs, limits, errors and one checked example of each.

- `dhll_ln_gamma(a, z_plus, z_minus, ionic_strength)`: the [Debye-Hueckel](https://en.wikipedia.org/wiki/Debye%E2%80%93H%C3%BCckel_theory) limiting law.
- `edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength)`: the extended Debye-Hueckel equation.
- `davies_ln_gamma(a, z_plus, z_minus, ionic_strength)`: the [Davies equation](https://en.wikipedia.org/wiki/Davies_equation).
- `pitzer_ln_gamma(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)`: the [Pitzer equation](https://en.wikipedia.org/wiki/Pitzer_equations) for one salt.
- `pitzer_osmotic_coefficient(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)`: the [osmotic coefficient](https://en.wikipedia.org/wiki/Osmotic_coefficient) of one salt.

**How to choose:** the stronger the solution, the more you need a richer model. The numbers are from the doc comments of the functions, and they are about values.

- `dhll_ln_gamma`: very dilute solutions, with an [ionic strength](https://en.wikipedia.org/wiki/Ionic_strength) below about 0.001 mol/kg.
- `edh_ln_gamma`: dilute solutions, below about 0.1 mol/kg. It adds an ion-size term.
- `davies_ln_gamma`: solutions up to about 0.5 mol/kg, with no ion-specific parameter.
- `pitzer_ln_gamma` and `pitzer_osmotic_coefficient`: one salt with fitted parameters, in the range of their fit.

## Electrolyte models in Python

- [`dhll_ln_gamma`](../../python/README.md#dhll_ln_gamma): Tells you the mean salt activity logarithm in a very dilute solution with the Debye-Hueckel limiting law.
- [`edh_ln_gamma`](../../python/README.md#edh_ln_gamma): Tells you the mean salt activity logarithm in a dilute solution with the extended Debye-Hueckel model.
- [`davies_ln_gamma`](../../python/README.md#davies_ln_gamma): Tells you the mean salt activity logarithm with the Davies model.
- [`pitzer_ln_gamma`](../../python/README.md#pitzer_ln_gamma): Tells you the mean activity logarithm of one salt with the Pitzer model.
- [`pitzer_osmotic_coefficient`](../../python/README.md#pitzer_osmotic_coefficient): Tells you the osmotic coefficient of one salt with the Pitzer model.

Each function also has an `_f32` form. The Python entries give the inputs, units, limits, errors and examples.

## Vapour-liquid equilibrium

These functions use the modified Raoult law. The vapour is ideal. The liquid follows an activity model that you choose.

The drawing shows the idea for an ideal mixture of two components. A liquid starts to boil on the bubble line. A vapour starts to condense on the dew curve. The two points are the examples of the two functions.

![Graph of pressure against the mole fraction of component 1 for an ideal mixture with saturation pressures 20 and 80: a straight bubble line above a curved dew curve, with the liquid, vapour and two-phase regions marked](../images/activity-bubble-dew.svg)

### bubble_pressure

**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

**More detail:** The function uses the [modified Raoult law](https://en.wikipedia.org/wiki/Raoult%27s_law): the vapour is an ideal gas and the liquid has activity coefficients. The bubble pressure is `p = sum_i x_i gamma_i psat_i`, and the vapour fractions are `y_i = x_i gamma_i psat_i / p`. It needs no iteration. In the doc test, an ideal liquid with `psat` 20 and 80 and `x` of 0.25 and 0.75 gives `p = 65`.

**How it fits:** Get `ln_gamma` from [`wilson_ln_gamma`](#wilson_ln_gamma), [`nrtl_ln_gamma`](#nrtl_ln_gamma), [`uniquac_ln_gamma`](#uniquac_ln_gamma) or another model of this library, at a fixed temperature. The reverse problem is [`dew_pressure`](#dew_pressure). The library holds no `psat` data, so you bring your own.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `x`: the amount of each component in the liquid. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `y`: the place for the vapour fractions. It must have exactly one entry for each component.

**Result:** The bubble pressure, in the unit of `psat`. It also writes the vapour fractions into `y`.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`Error::InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`Error::NoValue`); this happens with `f32` when the pressure is too big.

**Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

**Sources:** Method: `docs/methods/vle.md#bubble_pressure`. Not complete: textbook relation (modified Raoult law); no source named and none read.

### dew_pressure

**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

**More detail:** The dew pressure follows `1 / p = sum_i y_i / (gamma_i psat_i)`. The activity coefficients depend on the liquid, which is not known yet, so the function uses [fixed-point iteration](https://en.wikipedia.org/wiki/Fixed-point_iteration). It starts from an ideal liquid and repeats until the relative change of the pressure and the change of the fractions are each at most 16 times the machine epsilon of the number type. It stops with `Error::NotConverged` after `DEW_STEPS` (200) steps. In the doc test, an ideal vapour with `psat` 20 and 80 and `y` of 0.5 and 0.5 gives `p = 32`.

**How it fits:** Pass the same `ln_gamma` closure as for [`bubble_pressure`](#bubble_pressure), built from [`wilson_ln_gamma`](#wilson_ln_gamma) or another model. Use [`bubble_pressure`](#bubble_pressure) when you know the liquid instead of the vapour.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `y`: the amount of each component in the vapour. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `work`: spare memory of the number type. It must be at least as long as `psat`.
- `x`: the place for the liquid fractions. It must have exactly one entry for each component.

**Result:** The dew pressure, in the unit of `psat`. It also writes the liquid fractions into `x`.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`Error::InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`Error::NoValue`). Or the search does not settle within `DEW_STEPS` (200) steps (`Error::NotConverged`).

**Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

**Sources:** Method: `docs/methods/vle.md#dew_pressure`. Not complete: textbook relation (modified Raoult law); no source named and none read.

## Electrolyte functions in Ada

The native Ada package `Ricemath_Activity.Electrolyte` supports `Float` and `Long_Float`:

- [`Dhll_Ln_Gamma`](../ada.md#dhll_ln_gamma): inputs, units, errors and a checked example.
- [`Edh_Ln_Gamma`](../ada.md#edh_ln_gamma): inputs, units, errors and a checked example.
- [`Davies_Ln_Gamma`](../ada.md#davies_ln_gamma): inputs, units, errors and a checked example.
- [`Pitzer_Ln_Gamma`](../ada.md#pitzer_ln_gamma): inputs, units, errors and a checked example.
- [`Pitzer_Osmotic_Coefficient`](../ada.md#pitzer_osmotic_coefficient): inputs, units, errors and a checked example.

## Temperature derivatives and excess enthalpy

### wilson_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**More detail:** This function gives `d ln gamma_i / dT` for each component, in 1/K, at fixed mole amounts. It tells you how fast the activity logarithm changes when the liquid gets warmer. The library derives it analytically by the product and quotient rules, not with small steps. For the interaction table, `dE/dT = -b/T^2 + e/T + f`. The work slice needs `2 * n` f64 entries.

**How it fits:** Call it with the same inputs as [`wilson_ln_gamma`](#wilson_ln_gamma). [`wilson_excess_enthalpy`](#wilson_excess_enthalpy) turns the derivatives into a heat of mixing.

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

**Sources:** Method: `docs/methods/derivatives_t.md#wilson_ln_gamma_dt`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.

### wilson_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

**More detail:** The excess enthalpy is the heat that real mixing takes up or gives out, compared with ideal mixing (which has none). The function uses the [Gibbs-Helmholtz relation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation) `hE = -R T^2 sum_i x_i d ln gamma_i / dT`, in J/mol. An ideal mixture has an excess enthalpy of 0. The work slice is the same as for the temperature derivatives of the Wilson model.

**How it fits:** It uses the result of [`wilson_ln_gamma_dt`](#wilson_ln_gamma_dt). The energy at one temperature is [`wilson_gibbs_excess`](#wilson_gibbs_excess).

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

**Sources:** Method: `docs/methods/derivatives_t.md#wilson_excess_enthalpy`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.

### wilson_ln_gamma_dn

**In plain words:** Compute the composition derivative matrix.

**More detail:** The result is an `n` by `n` matrix `D` with `D_ik = s d ln gamma_i / dN_k`. Here `N_k` are the mole amounts, `s` is their sum, and the temperature stays fixed. The matrix has no unit and is stored row by row. Solvers of phase equilibrium often use such a matrix in [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method).

**How it fits:** Call it with the same inputs as [`wilson_ln_gamma`](#wilson_ln_gamma). The other models have `nrtl_ln_gamma_dn`, `uniquac_ln_gamma_dn` and `unifac_ln_gamma_dn`.

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** An n by n dimensionless row-major matrix, sum(x) times d ln(gamma_i)/dN_j.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

**Sources:** Method: `docs/methods/derivatives_n.md#wilson_ln_gamma_dn`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.

### nrtl_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**More detail:** This function gives `d ln gamma_i / dT` for each component, in 1/K, at fixed mole amounts. It tells you how fast the activity logarithm changes when the liquid gets warmer. The library derives it analytically by the product and quotient rules, not with small steps. For the interaction table, `dE/dT = -b/T^2 + e/T + f`. The work slice needs `4 * n` f64 entries. You give `alpha` at the temperature and its derivative `alpha_dt` in 1/K.

**How it fits:** Call it with the same inputs as [`nrtl_ln_gamma`](#nrtl_ln_gamma), plus `alpha_dt`. [`nrtl_excess_enthalpy`](#nrtl_excess_enthalpy) turns the derivatives into a heat of mixing.

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

Supply alpha at the given temperature and its n by n derivative alpha_dt in 1/K.

**Sources:** Method: `docs/methods/derivatives_t.md#nrtl_ln_gamma_dt`. Renon and Prausnitz (1968), Local compositions in thermodynamic excess functions for liquid mixtures, AIChE Journal, DOI 10.1002/aic.690140124: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.

### nrtl_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

**More detail:** The excess enthalpy is the heat that real mixing takes up or gives out, compared with ideal mixing (which has none). The function uses the [Gibbs-Helmholtz relation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation) `hE = -R T^2 sum_i x_i d ln gamma_i / dT`, in J/mol. An ideal mixture has an excess enthalpy of 0. The work slice is the same as for the temperature derivatives of the NRTL model.

**How it fits:** It uses the result of [`nrtl_ln_gamma_dt`](#nrtl_ln_gamma_dt). The energy at one temperature is [`nrtl_gibbs_excess`](#nrtl_gibbs_excess).

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

Supply alpha at the given temperature and its n by n derivative alpha_dt in 1/K.

**Sources:** Method: `docs/methods/derivatives_t.md#nrtl_excess_enthalpy`. Renon and Prausnitz (1968), Local compositions in thermodynamic excess functions for liquid mixtures, AIChE Journal, DOI 10.1002/aic.690140124: see-also, read none, locator missing. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.

### uniquac_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**More detail:** This function gives `d ln gamma_i / dT` for each component, in 1/K, at fixed mole amounts. It tells you how fast the activity logarithm changes when the liquid gets warmer. The library derives it analytically by the product and quotient rules, not with small steps. For the interaction table, `dE/dT = -b/T^2 + e/T + f`. The work slice needs `2 * n` f64 entries. The sizes `r` and the surfaces `q` stay fixed.

**How it fits:** Call it with the same inputs as [`uniquac_ln_gamma`](#uniquac_ln_gamma). [`uniquac_excess_enthalpy`](#uniquac_excess_enthalpy) turns the derivatives into a heat of mixing.

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

**Sources:** Method: `docs/methods/derivatives_t.md#uniquac_ln_gamma_dt`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.

### uniquac_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

**More detail:** The excess enthalpy is the heat that real mixing takes up or gives out, compared with ideal mixing (which has none). The function uses the [Gibbs-Helmholtz relation](https://en.wikipedia.org/wiki/Gibbs%E2%80%93Helmholtz_equation) `hE = -R T^2 sum_i x_i d ln gamma_i / dT`, in J/mol. An ideal mixture has an excess enthalpy of 0. The work slice is the same as for the temperature derivatives of the UNIQUAC model.

**How it fits:** It uses the result of [`uniquac_ln_gamma_dt`](#uniquac_ln_gamma_dt). The energy at one temperature is [`uniquac_gibbs_excess`](#uniquac_gibbs_excess).

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

C and Java calls and checked ideal examples are on their user pages.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** Method: `docs/methods/derivatives_t.md#uniquac_excess_enthalpy`. Not complete: derived from a model whose source was not read; the starting equations are not from a read source.

## Rust temperature and composition derivatives

These functions use module paths. Temperatures are in K and mole amounts are normalized
internally; zero amounts are allowed. Structural size and area parameters stay fixed.

```rust
use ricemath_activity::{Interaction, derivatives_t::wilson_excess_enthalpy};
let p = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
let h = wilson_excess_enthalpy(&p, 300.0, &[1.0], &mut [0.0; 2]).unwrap();
assert_eq!(h, 0.0);
```

| Module and function | Result | Scratch entries |
|---|---|---|
| derivatives_t::wilson_ln_gamma_dt | n derivatives, 1/K | 2*n |
| derivatives_t::wilson_excess_enthalpy | molar excess enthalpy, J/mol | 2*n |
| derivatives_t::nrtl_ln_gamma_dt | n derivatives, 1/K | 4*n |
| derivatives_t::nrtl_excess_enthalpy | molar excess enthalpy, J/mol | 4*n |
| derivatives_t::uniquac_ln_gamma_dt | n derivatives, 1/K | 2*n |
| derivatives_t::uniquac_excess_enthalpy | molar excess enthalpy, J/mol | 2*n |
| derivatives_n::wilson_ln_gamma_dn | n*n scaled amount derivatives, no unit | n |
| unifac_derivatives::unifac_ln_gamma_dt | n derivatives, 1/K | 7*g |
| unifac_derivatives::unifac_excess_enthalpy | molar excess enthalpy, J/mol | 7*g |
| unifac_derivatives::unifac_ln_gamma_dn | n*n scaled amount derivatives, no unit | 6*g |
| unifac_derivatives::unifac_dortmund_ln_gamma_dt | n derivatives, 1/K | 7*g |
| unifac_derivatives::unifac_dortmund_excess_enthalpy | molar excess enthalpy, J/mol | 7*g |
| unifac_derivatives::unifac_dortmund_ln_gamma_dn | n*n scaled amount derivatives, no unit | 6*g |

NRTL takes alpha at the specified temperature and alpha_dt in 1/K, both n*n entries;
alpha is finite and nonnegative, alpha_dt finite. UNIQUAC r and q are finite and positive.
Each Interaction uses its documented temperature form. All scratch entries are f64; all
results support f32 and f64. Errors cover invalid parameters, nonpositive/nonfinite
temperature, negative/nonfinite amounts or invalid sums, wrong slice lengths, and nonfinite
calculations or results. Each public function has a complete Rust documentation example.
Derivations and signatures, with the UNIFAC functions (g subgroups), are in
[the expansion note](../expansion/x65-excess-enthalpy-t-derivative.md).
The [COBOL call guide](../../cobol/README.md#composition-and-unifac-derivatives) gives
the composition and UNIFAC derivative calls, both scratch-length helpers, and the version call.

## Numbers with an uncertainty

This section is for a reader who has measured inputs. The plain calls above do not change, and you can use the library without it. The [guide](../guide/numbers-with-an-uncertainty.md) explains the idea and has a worked example. The full list of functions is in [the scope table](../uncertainty-scope.md).

An uncertain form takes one measured number (value and `std_dev`) for each real input, in the order of the plain function. It gives the same value and a standard deviation. Each line below names the uncertain form, the limits that give a `near_limit` warning (the value plus or minus 2 standard deviations leaves the range), and the jumps where an output is unavailable.

- `margules_ln_gamma_u`, `margules_gibbs_excess_u`, `margules_ln_gamma_dx_u`, `margules_stability_u`: warning when `x1` is within 2 standard deviations of 0 or 1. No jump: no output is unavailable.
- `van_laar_ln_gamma_u`, `van_laar_gibbs_excess_u`, `van_laar_ln_gamma_dx_u`, `van_laar_stability_u`: warning when `x1` is within 2 standard deviations of 0 or 1. When `a12` and `a21` are both 0 and a `std_dev` is above 0, the output is unavailable, because the slope depends on the direction. The value is continuous there. A function with one output gives an error.
- `dhll_ln_gamma_u`, `edh_ln_gamma_u`, `davies_ln_gamma_u`: warning when `a` is within 2 standard deviations of 0, or `ionic_strength` (or `ba`) is within 2 standard deviations of 0. When `ionic_strength` is 0 and its `std_dev` is above 0, the output is unavailable (square root). The charges stay whole numbers.
- `pitzer_ln_gamma_u`, `pitzer_osmotic_coefficient_u`: warning when `a_phi` or `alpha` is within 2 standard deviations of 0, or `molality` is within 2 standard deviations of 0. When `molality` is 0 and its `std_dev` is above 0, the output is unavailable (square root). Charges and counts stay whole numbers.

These functions take plain numbers only, because they take arrays, a callback or whole numbers: `wilson_ln_gamma`, `wilson_gibbs_excess`, `nrtl_ln_gamma`, `nrtl_gibbs_excess`, `uniquac_ln_gamma`, `uniquac_gibbs_excess`, `unifac_ln_gamma`, `unifac_gibbs_excess`, `unifac_dortmund_ln_gamma`, `unifac_dortmund_gibbs_excess`, `regular_ln_gamma`, `regular_gibbs_excess`, `regular_flory_huggins_ln_gamma`, `regular_flory_huggins_gibbs_excess`, `bubble_pressure`, `dew_pressure`, the derivative and excess enthalpy functions, the batch functions and the helper functions.

## Rust uncertain forms

The type `Measured` is shared by the ricemath libraries (it is the type of `ricemath-core`), so a measured value of another ricemath library goes into a `_u` function with no conversion.

Each function of the binary and electrolyte models has a form with the suffix `_u` in the Rust
modules `uncertain_binary` and `uncertain_electrolyte`. It takes one `Measured` number (value and
standard deviation) for each real input, in the order of the plain function, and gives the same
value with a standard deviation. The plain functions do not change. A `_propagate` form takes
arrays and an optional correlation matrix, and gives the full gradient.

- `margules_ln_gamma_u`, `margules_gibbs_excess_u`, `margules_ln_gamma_dx_u`, `margules_stability_u`.
- `van_laar_ln_gamma_u`, `van_laar_gibbs_excess_u`, `van_laar_ln_gamma_dx_u`, `van_laar_stability_u`.
- `dhll_ln_gamma_u`, `edh_ln_gamma_u`, `davies_ln_gamma_u`: the charges stay plain integers.
- `pitzer_ln_gamma_u`, `pitzer_osmotic_coefficient_u`: the salt is a `PitzerSaltU`.

**Warnings:** a result has the `near_limit` warning when the value plus or minus 2 standard
deviations of an input leaves its range (`x1` in `[0, 1]`, `ionic_strength` and `molality` at
least 0, and the positive parameters above 0).

**Unavailable outputs:** where the slope is not finite or has no single value, an output is
unavailable with a reason that names the input. This is the case for van Laar at `a12 = a21 = 0`
(the slope depends on the direction) and for `ionic_strength` or `molality` equal to 0 with a
standard deviation above 0 (square root). A function with one output gives an error then. The
corners and jumps are in [the scope table](../uncertainty-scope.md).
