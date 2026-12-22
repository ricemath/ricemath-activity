# ricemath-activity

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Real liquid mixtures do not behave like simple blends. Alcohol and water, for example, pull on each other, and this changes how easily each one turns to vapour. This library gives you numbers that describe this effect. The numbers are called activity coefficients. Chemical engineers use them to design stills, to plan solvent mixes and to check lab results. You give the library a mixture and a temperature, and it tells you how far each liquid is from ideal behaviour. For example, you can ask about a mix of 30 parts ethanol and 70 parts water at 330 K. The library gives you one number for each liquid, and from these you can find the pressure at which the mix starts to boil. The library holds no chemical data. You bring your own parameters.

## Words to know

- **Mixture:** a liquid made of two or more components.
- **Component:** one substance in a mixture, for example water.
- **Mole:** a counting unit for molecules. You can give amounts in moles or in any one unit, as long as you use it for all components.
- **Mole fraction:** the share of one component in the mixture. You get it when you divide the moles of the component by the total moles.
- **Activity coefficient:** a number that says how far a component is from ideal behaviour. It is 1 for an ideal mixture.
- **ln gamma:** the natural logarithm of the activity coefficient. The natural logarithm of 1 is 0, so zero means ideal behaviour.
- **Excess Gibbs energy:** the extra energy of a real mixture compared with an ideal one. This library divides it by `R t`, so it has no unit.
- **Kelvin (K):** a temperature scale. 0 degrees Celsius is 273.15 K.
- **Gas constant `R`:** a physical constant, about 8.314 J/(mol K). The library has it as `GAS_CONSTANT`.
- **Model:** a set of equations that predicts activity coefficients. This library has Wilson, NRTL, UNIQUAC, UNIFAC, Dortmund UNIFAC, regular solution, Flory-Huggins, Margules and Van Laar.
- **Interaction parameters:** numbers that say how strongly two components affect each other. You supply them. They form a square table that can depend on temperature (the `Interaction` type).
- **Group:** a part of a molecule, for example a CH2 group. UNIFAC describes a molecule as a set of groups (the `Groups` type).
- **Saturation pressure (`psat`):** the pressure at which a pure liquid boils at a given temperature.
- **Bubble pressure:** the pressure at which the first vapour bubble forms in a liquid mixture.
- **Dew pressure:** the pressure at which the first liquid drop forms in a vapour mixture.
- **Work slice:** a block of spare memory that you give to a function. The library does not allocate memory, so you provide it.
- **f32 and f64:** two sizes of floating point number. The library accepts both. It computes in f64.

## Setting up the parameters

These items make the parameter objects that the model functions need.

### Interaction::new

**In plain words:** Makes a table of interaction numbers between the components of a mixture. You need it for Wilson, NRTL, UNIQUAC and UNIFAC. The numbers can change with temperature.

**Inputs:**

- `n`: the number of rows and columns. A whole number above 0.
- `a`, `b`, `e`, `f`: four tables of `n * n` numbers each, row by row. A table can be empty, and then all its numbers are 0. The model uses `a + b/t + e ln t + f t`. `a` and `e` have no unit, `b` is in K and `f` is in 1/K. Each number must be finite. The numbers on the diagonal must be 0.

**Result:** A checked table that you pass to the model functions.

**It fails when:** `n` is 0 (error name `n`). Or a table has a length other than 0 or `n * n`, has a number that is not finite, or has a non-zero number on its diagonal (error name `a`, `b`, `e` or `f`).

**Method:** It checks the lengths and the numbers, and it keeps the slices.

### Interaction::count

**In plain words:** Tells you how many rows the interaction table has. You need it to size the arrays that you give to a model.

**Inputs:**

- The table that `Interaction::new` made.

**Result:** A whole number above 0, with no unit.

**It fails when:** It does not fail.

**Method:** It returns `n`.

### Groups::new

**In plain words:** Describes the molecules of a mixture as sets of groups. You need it before you call a UNIFAC function.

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

### Groups::components

**In plain words:** Tells you how many components the mixture has. You need it to size the composition array.

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The number of components, a whole number above 0.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

### Groups::subgroups

**In plain words:** Tells you how many subgroups the groups have. You need it to size the work slice.

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The number of subgroups, a whole number above 0.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

### Groups::main_groups

**In plain words:** Tells you how many main groups there are. The interaction table of UNIFAC needs this size.

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The number of main groups, a whole number above 0.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

### Groups::r

**In plain words:** Gives you back the size numbers of the subgroups that you passed in.

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The slice `r`.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

### Groups::q

**In plain words:** Gives you back the surface numbers of the subgroups that you passed in.

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The slice `q`.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

### Groups::main

**In plain words:** Gives you back the main group of each subgroup.

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The slice `main`.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

### Groups::nu

**In plain words:** Gives you back how many times each subgroup is in each component.

**Inputs:**

- The groups that `Groups::new` made.

**Result:** The slice `nu`, one component after the other.

**It fails when:** It does not fail.

**Method:** It returns a stored value.

## Wilson model

The Wilson model suits liquids that dissolve fully in each other.

### wilson_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `WILSON_WORK * n` entries. `WILSON_WORK` is 1.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the interaction terms of each component and takes the logarithm.

### wilson_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

**Inputs:**

- `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms of these terms, weighted by the mole fractions.

## NRTL model

The NRTL model also suits mixes that can split into two liquid layers.

### nrtl_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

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

### nrtl_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

**Inputs:**

- `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`.
- `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `alpha`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the NRTL logarithms, weighted by the mole fractions.

## UNIQUAC model

The UNIQUAC model uses the size and the surface of the molecules.

### uniquac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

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

### uniquac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

**Inputs:**

- `r`: the size number of each component. Each must be finite and above 0. No unit.
- `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit.
- `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `r`, `q`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums these parts, weighted by the mole fractions.

## UNIFAC models

UNIFAC predicts activity from the groups in each molecule. You need no data for each pair of molecules.

### unifac_work_len

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

**Inputs:**

- `n`: the number of components.
- `g`: the number of subgroups.

**Result:** The length `3 * g + n`, a whole number of f64 entries.

**It fails when:** It does not fail.

**Method:** It computes `3 * g + n`.

### unifac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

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

### unifac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms, weighted by the mole fractions.

### unifac_dortmund_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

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

### unifac_dortmund_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

**Inputs:**

- `groups`: the groups of the mixture, from `Groups::new`.
- `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It sums the logarithms, weighted by the mole fractions.

## Regular solution models

These models suit mixes of non-polar liquids when you know molar volumes and solubility parameters.

### regular_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term alone.

### regular_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term alone.

### regular_flory_huggins_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.
- `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term and the size term.

### regular_flory_huggins_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

**Inputs:**

- `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0.
- `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0.
- `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius.
- `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It uses the energy term and the size term.

## Binary models

These models are for a mixture of exactly two components. `a12` and `a21` are two parameters with no unit. `x1` is the share of component 1.

### margules_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules equations for the two components.

### margules_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Margules formula for the mixture.

### van_laar_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar equations for the two components.

### van_laar_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

**Inputs:**

- `a12`: the first parameter. It must be finite.
- `a21`: the second parameter. It must be finite.
- `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `Error::NoValue` when the result is not finite or does not fit in the output type.

**Method:** It evaluates the closed Van Laar formula for the mixture.

## Electrolyte models

These functions are for one salt in water. `ln gamma` is the natural logarithm of the mean activity coefficient. Molality is in mol per kg of solvent. They are in Rust, in the C library and in Perl (`Math::RiceMath::Activity`). In Perl each name also has a `_f32` form. The page `docs/perl.md` has the inputs, limits, errors and one checked example of each.

- `dhll_ln_gamma(a, z_plus, z_minus, ionic_strength)`: the Debye-Hueckel limiting law.
- `edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength)`: the extended Debye-Hueckel equation.
- `davies_ln_gamma(a, z_plus, z_minus, ionic_strength)`: the Davies equation.
- `pitzer_ln_gamma(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)`: the Pitzer equation for one salt.
- `pitzer_osmotic_coefficient(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)`: the osmotic coefficient of one salt.

## Electrolyte models in Python

- [`dhll_ln_gamma`](../../python/README.md#dhll_ln_gamma): Tells you the mean salt activity logarithm in a very dilute solution with the Debye-Hueckel limiting law.
- [`edh_ln_gamma`](../../python/README.md#edh_ln_gamma): Tells you the mean salt activity logarithm in a dilute solution with the extended Debye-Hueckel model.
- [`davies_ln_gamma`](../../python/README.md#davies_ln_gamma): Tells you the mean salt activity logarithm with the Davies model.
- [`pitzer_ln_gamma`](../../python/README.md#pitzer_ln_gamma): Tells you the mean activity logarithm of one salt with the Pitzer model.
- [`pitzer_osmotic_coefficient`](../../python/README.md#pitzer_osmotic_coefficient): Tells you the osmotic coefficient of one salt with the Pitzer model.

Each function also has an `_f32` form. The Python entries give the inputs, units, limits, errors and examples.

## Vapour-liquid equilibrium

These functions use the modified Raoult law. The vapour is ideal. The liquid follows an activity model that you choose.

### bubble_pressure

**In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `x`: the amount of each component in the liquid. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `y`: the place for the vapour fractions. It must have exactly one entry for each component.

**Result:** The bubble pressure, in the unit of `psat`. It also writes the vapour fractions into `y`.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`Error::InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`Error::NoValue`); this happens with `f32` when the pressure is too big.

**Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

### dew_pressure

**In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

**Inputs:**

- `psat`: the saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit.
- `ln_gamma`: a function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not.
- `y`: the amount of each component in the vapour. The same length as `psat`. Each must be finite and at least 0. The sum must be above 0.
- `work`: spare memory of the number type. It must be at least as long as `psat`.
- `x`: the place for the liquid fractions. It must have exactly one entry for each component.

**Result:** The dew pressure, in the unit of `psat`. It also writes the liquid fractions into `x`.

**It fails when:** `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`Error::InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`Error::NoValue`). Or the search does not settle within `DEW_STEPS` (200) steps (`Error::NotConverged`).

**Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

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

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

### wilson_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

### wilson_ln_gamma_dn

**In plain words:** Compute the composition derivative matrix.

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** An n by n dimensionless row-major matrix, sum(x) times d ln(gamma_i)/dN_j.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

### nrtl_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

Supply alpha at the given temperature and its n by n derivative alpha_dt in 1/K.

### nrtl_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

Supply alpha at the given temperature and its n by n derivative alpha_dt in 1/K.

### uniquac_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

### uniquac_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

**Method:** Analytic differentiation of the existing model, with caller-owned double scratch in the C interface.

C and Java calls and checked ideal examples are on their user pages.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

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
