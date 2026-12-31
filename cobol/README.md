# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

The plain calls of the C library do not change. This page also shows the optional calls for numbers with an uncertainty.

Copy books are in `cobol/copy/`. Build and run the tests with `cobol/run-tests.sh` after `cargo build --release -p ricemath-activity-capi`. The f32 functions, `bubble_pressure` and `dew_pressure` are not called from COBOL.

## Functions

Each function is a call of the C library. Fill the structures of `cobol/copy/RMSTRUCT.cpy`, pass a structure `BY REFERENCE`, a number `BY VALUE`, and a table `BY REFERENCE` with its length `BY VALUE`. Each call gives a status in `RC`; 0 is success. Names of the C declaration are in `capi/include/ricemath_activity.h`.

Not in this language: bubble_pressure, dew_pressure

### wilson_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

**Call:** `CALL "rm_activity_wilson_ln_gamma" USING BY REFERENCE RM-INTERACTION BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_wilson_ln_gamma(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** - `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. - `work`: spare memory of f64 numbers. It needs at least `WILSON_WORK * n` entries. `WILSON_WORK` is 1. - `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### wilson_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

**Call:** `CALL "rm_activity_wilson_gibbs_excess" USING BY REFERENCE RM-INTERACTION BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_wilson_gibbs_excess(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `lambda`: the interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### nrtl_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

**Call:** `CALL "rm_activity_nrtl_ln_gamma" USING BY REFERENCE RM-NRTL BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_nrtl_ln_gamma(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** - `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. - `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. - `work`: spare memory of f64 numbers. It needs at least `NRTL_WORK * n` entries. `NRTL_WORK` is 2. - `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### nrtl_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

**Call:** `CALL "rm_activity_nrtl_gibbs_excess" USING BY REFERENCE RM-NRTL BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_nrtl_gibbs_excess(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `tau`: the interaction table. For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. - `alpha`: the non-randomness numbers, `n * n` entries, row by row. Each must be finite and at least 0. No unit. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `alpha`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### uniquac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

**Call:** `CALL "rm_activity_uniquac_ln_gamma" USING BY REFERENCE RM-UNIQUAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_uniquac_ln_gamma(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** - `r`: the size number of each component. Each must be finite and above 0. No unit. - `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit. - `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. - `work`: spare memory of f64 numbers. It needs at least `UNIQUAC_WORK * n` entries. `UNIQUAC_WORK` is 1. - `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### uniquac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

**Call:** `CALL "rm_activity_uniquac_gibbs_excess" USING BY REFERENCE RM-UNIQUAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_uniquac_gibbs_excess(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `r`: the size number of each component. Each must be finite and above 0. No unit. - `q`: the surface number of each component. The same length as `r`. Each must be finite and above 0. No unit. - `tau`: the interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `r`, `q`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### unifac_work_len

**In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

**Call:** `CALL "rm_activity_unifac_work_len" USING BY VALUE N BY VALUE G BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_work_len(size_t n, size_t g, size_t *out, rm_activity_error_detail *detail);`

**Inputs:** - `n`: the number of components. - `g`: the number of subgroups.

**Result:** The length `3 * g + n`, a whole number of f64 entries.

**It fails when:** It does not fail.

### unifac_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

**Call:** `CALL "rm_activity_unifac_ln_gamma" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_ln_gamma(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** - `groups`: the groups of the mixture, from `Groups::new`. - `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. - `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries. - `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### unifac_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

**Call:** `CALL "rm_activity_unifac_gibbs_excess" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_gibbs_excess(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `groups`: the groups of the mixture, from `Groups::new`. - `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. - `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### unifac_dortmund_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

**Call:** `CALL "rm_activity_unifac_dortmund_ln_gamma" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_dortmund_ln_gamma(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** - `groups`: the groups of the mixture, from `Groups::new`. - `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. - `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries. - `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### unifac_dortmund_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

**Call:** `CALL "rm_activity_unifac_dortmund_gibbs_excess" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_dortmund_gibbs_excess(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `groups`: the groups of the mixture, from `Groups::new`. - `psi`: the interaction table over the main groups. Its size must equal `groups.main_groups()`. Each entry is the natural logarithm of the UNIFAC number. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. - `work`: spare memory of f64 numbers. It needs at least `unifac_work_len(n, groups.subgroups())` entries.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### regular_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

**Call:** `CALL "rm_activity_regular_ln_gamma" USING BY REFERENCE RM-REGULAR BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_regular_ln_gamma(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** - `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. - `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. - `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### regular_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

**Call:** `CALL "rm_activity_regular_gibbs_excess" USING BY REFERENCE RM-REGULAR BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_regular_gibbs_excess(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. - `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### regular_flory_huggins_ln_gamma

**In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

**Call:** `CALL "rm_activity_regular_flory_huggins_ln_gamma" USING BY REFERENCE RM-REGULAR BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_regular_flory_huggins_ln_gamma(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** - `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. - `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. - `out`: the place for the answers. It must have exactly one entry for each component.

**Result:** Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### regular_flory_huggins_gibbs_excess

**In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

**Call:** `CALL "rm_activity_regular_flory_huggins_gibbs_excess" USING BY REFERENCE RM-REGULAR BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_regular_flory_huggins_gibbs_excess(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `v`: the molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. - `delta`: the solubility parameter of each component in Pa^(1/2). The same length as `v`. Each must be finite and at least 0. - `t`: the temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. - `x`: the amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** An input check fails (`Error::InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `Error::NoValue` when the result is not finite or does not fit in the output type.

### margules_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

**Call:** `CALL "rm_activity_margules_ln_gamma" USING BY VALUE A12 BY VALUE A21 BY VALUE X1 BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_margules_ln_gamma(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `a12`: the first parameter. It must be finite. - `a21`: the second parameter. It must be finite. - `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Or `Error::NoValue` when the result is not finite or does not fit in the output type.

### margules_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

**Call:** `CALL "rm_activity_margules_gibbs_excess" USING BY VALUE A12 BY VALUE A21 BY VALUE X1 BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_margules_gibbs_excess(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `a12`: the first parameter. It must be finite. - `a21`: the second parameter. It must be finite. - `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Or `Error::NoValue` when the result is not finite or does not fit in the output type.

### van_laar_ln_gamma

**In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

**Call:** `CALL "rm_activity_van_laar_ln_gamma" USING BY VALUE A12 BY VALUE A21 BY VALUE X1 BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_van_laar_ln_gamma(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `a12`: the first parameter. It must be finite. - `a21`: the second parameter. It must be finite. - `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `Error::NoValue` when the result is not finite or does not fit in the output type.

### van_laar_gibbs_excess

**In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

**Call:** `CALL "rm_activity_van_laar_gibbs_excess" USING BY VALUE A12 BY VALUE A21 BY VALUE X1 BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_van_laar_gibbs_excess(double a12, double a21, double x1, double *out, rm_activity_error_detail *detail);`

**Inputs:** - `a12`: the first parameter. It must be finite. - `a21`: the second parameter. It must be finite. - `x1`: the mole fraction of component 1. A finite number from 0 to 1, both included.

**Result:** One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

**It fails when:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`Error::InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `Error::NoValue` when the result is not finite or does not fit in the output type.

### wilson_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Call:** `CALL "rm_activity_wilson_ln_gamma_dt" USING BY REFERENCE RM-INTERACTION BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_wilson_ln_gamma_dt(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### wilson_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

**Call:** `CALL "rm_activity_wilson_excess_enthalpy" USING BY REFERENCE RM-INTERACTION BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_wilson_excess_enthalpy(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### wilson_ln_gamma_dn

**In plain words:** Compute the composition derivative matrix.

**Call:** `CALL "rm_activity_wilson_ln_gamma_dn" USING BY REFERENCE RM-INTERACTION BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_wilson_ln_gamma_dn(const rm_activity_interaction *lambda, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Caller-owned WILSON parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** An n by n dimensionless row-major matrix, sum(x) times d ln(gamma_i)/dN_j.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### nrtl_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Call:** `CALL "rm_activity_nrtl_ln_gamma_dt" USING BY REFERENCE RM-NRTL BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE ALPHA-DT(1) BY VALUE ALPHA-DT-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_nrtl_ln_gamma_dt(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, const double *alpha_dt, size_t alpha_dt_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### nrtl_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

**Call:** `CALL "rm_activity_nrtl_excess_enthalpy" USING BY REFERENCE RM-NRTL BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE ALPHA-DT(1) BY VALUE ALPHA-DT-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_nrtl_excess_enthalpy(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, const double *alpha_dt, size_t alpha_dt_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** Caller-owned NRTL parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### uniquac_ln_gamma_dt

**In plain words:** Compute temperature derivatives of activity logarithms.

**Call:** `CALL "rm_activity_uniquac_ln_gamma_dt" USING BY REFERENCE RM-UNIQUAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_uniquac_ln_gamma_dt(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** One derivative per component in 1/K, at fixed mole amounts.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

### uniquac_excess_enthalpy

**In plain words:** Compute molar excess enthalpy.

**Call:** `CALL "rm_activity_uniquac_excess_enthalpy" USING BY REFERENCE RM-UNIQUAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_uniquac_excess_enthalpy(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** Caller-owned UNIQUAC parameters, positive temperature in K, and nonnegative mole amounts with a positive finite sum. The interaction uses a + b/T + e ln(T) + f T.

**Result:** Molar excess enthalpy in J/mol.

**It fails when:** Inputs or buffer lengths are invalid, or a calculation has no finite result.

Example of the group of temperature functions (the test `cobol/tests/functions.cob` runs these calls):

```cobol
           CALL "rm_activity_wilson_ln_gamma_dt" USING
              BY REFERENCE RM-INTERACTION BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O64(1) BY VALUE N-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
```


## Numbers with an uncertainty

This section is optional. A program that does not use it does not change.

`cobol/copy/RMUNCERT.cpy` has one group `<FUNCTION>-U` for each function that takes real numbers, for example `MARGULES-LN-GAMMA-U`. Fill `U-VALUE` and `U-STD-DEV` (one measured number for each real input, in the order of the plain function) and `U-INTS` (charges and counts, exact), then call the C function with the ending `_propagate`. `cobol/copy/RMUNCALL.cpy` shows each call, and `cobol/tests/uncertain.cob` is the example program. Both are made by `tools/uncertain/gen_cobol_uncertain.py`.

```cobol
      *> plain call
           CALL "rm_activity_margules_ln_gamma" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING RC
      *> uncertain call: values, std_devs, no correlation (NULL)
           CALL "rm_activity_margules_ln_gamma_propagate" USING
              BY REFERENCE U-VALUE OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE U-STD-DEV OF MARGULES-LN-GAMMA-U (1)
              BY VALUE RMU-NULL
              BY REFERENCE U-OUT-VALUE OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE U-OUT-STD-DEV OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE U-OUT-NOTE OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE U-GRAD OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE RM-DETAIL RETURNING RC
```

How to read the note: `U-OUT-NOTE (k)` is 0, or kind + 256 * (input position + 1). Kind 1 is `near_limit`: an input is within 2 standard deviations of its limit; the result is complete and the status is 0. Kind 2 is `unavailable`: value and std_dev of that output are NaN. A call with `CALL "rm_activity_note_text" USING BY VALUE note RETURNING pointer` gives the text. A std_dev that is negative, infinite or NaN gives status 7 (plus 256 * position). The example program tests the note and the error.

Plain calls do not change.

## Release notes

This page now names each function of the library that COBOL can call.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Composition and UNIFAC derivatives

The callable paragraphs in `cobol/copy/RMDCALL.cpy` can be copied into the PROCEDURE DIVISION. The paragraphs use the variable names in the calls below and the structures of RMSTRUCT.cpy. `cobol/tests/derivatives.cob` replays the six UNIFAC results from `tests/data/unifac_derivatives.tsv`, including zero amounts and non-unit sums, and checks both sizing helpers. The other composition derivatives and version are called by `cobol/tests/functions.cob`; run `target/cobol/functions derivatives` with the C library on LD_LIBRARY_PATH to select those checks.

### nrtl_ln_gamma_dn

**In plain words:** Find how activity logarithms change with mole amounts.

**Call:** `CALL "rm_activity_nrtl_ln_gamma_dn" USING BY REFERENCE RM-NRTL BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_nrtl_ln_gamma_dn(const rm_activity_nrtl *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-NRTL from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. WORK has at least 2 * n scratch entries. OUT-LEN equals n * n.

**Result:** The row-major matrix sum(X) * d(ln gamma_i)/dN_j, with no unit; element (i,j) is OUT(1 + i*n + j) for indices starting at zero.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### regular_flory_huggins_ln_gamma_dn

**In plain words:** Find how activity logarithms change with mole amounts.

**Call:** `CALL "rm_activity_regular_flory_huggins_ln_gamma_dn" USING BY REFERENCE RM-REGULAR BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_regular_flory_huggins_ln_gamma_dn(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-REGULAR from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. OUT-LEN equals n * n.

**Result:** The row-major matrix sum(X) * d(ln gamma_i)/dN_j, with no unit; element (i,j) is OUT(1 + i*n + j) for indices starting at zero.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### regular_ln_gamma_dn

**In plain words:** Find how activity logarithms change with mole amounts.

**Call:** `CALL "rm_activity_regular_ln_gamma_dn" USING BY REFERENCE RM-REGULAR BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_regular_ln_gamma_dn(const rm_activity_regular *model, double t, const double *x, size_t x_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-REGULAR from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. OUT-LEN equals n * n.

**Result:** The row-major matrix sum(X) * d(ln gamma_i)/dN_j, with no unit; element (i,j) is OUT(1 + i*n + j) for indices starting at zero.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### unifac_dn_work_len

**In plain words:** Find the scratch length before calling the UNIFAC derivatives.

**Call:** `CALL "rm_activity_unifac_dn_work_len" USING BY VALUE G BY REFERENCE WORK-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_dn_work_len(size_t g, size_t *out, rm_activity_error_detail *detail);`

**Inputs:** G is the subgroup count, BINARY-DOUBLE UNSIGNED. WORK-LEN is a BINARY-DOUBLE UNSIGNED result, not a COMP-2 value.

**Result:** The required count of COMP-2 scratch entries (6 * G). The same length serves original and Dortmund UNIFAC.

**It fails when:** The output pointer is null. The count saturates at the largest size_t value if the product overflows; this is not an allocation size that can be satisfied.

### unifac_dortmund_excess_enthalpy

**In plain words:** Compute molar excess enthalpy from the temperature dependence.

**Call:** `CALL "rm_activity_unifac_dortmund_excess_enthalpy" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_dortmund_excess_enthalpy(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-UNIFAC from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. Obtain WORK-LEN from unifac_dt_work_len with the subgroup count G, and provide at least that many scratch entries. The interaction dimension equals the main-group count.

**Result:** One molar excess enthalpy in J/mol in OUT(1). No output-length argument is passed.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### unifac_dortmund_ln_gamma_dn

**In plain words:** Find how activity logarithms change with mole amounts.

**Call:** `CALL "rm_activity_unifac_dortmund_ln_gamma_dn" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_dortmund_ln_gamma_dn(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-UNIFAC from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. Obtain WORK-LEN from unifac_dn_work_len with the subgroup count G, and provide at least that many scratch entries. The interaction dimension equals the main-group count. OUT-LEN equals n * n.

**Result:** The row-major matrix sum(X) * d(ln gamma_i)/dN_j, with no unit; element (i,j) is OUT(1 + i*n + j) for indices starting at zero.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### unifac_dortmund_ln_gamma_dt

**In plain words:** Find how activity logarithms change with temperature.

**Call:** `CALL "rm_activity_unifac_dortmund_ln_gamma_dt" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_dortmund_ln_gamma_dt(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-UNIFAC from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. Obtain WORK-LEN from unifac_dt_work_len with the subgroup count G, and provide at least that many scratch entries. The interaction dimension equals the main-group count. OUT-LEN equals n.

**Result:** One temperature derivative of ln gamma per component, in 1/K, at fixed mole amounts.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### unifac_dt_work_len

**In plain words:** Find the scratch length before calling the UNIFAC derivatives.

**Call:** `CALL "rm_activity_unifac_dt_work_len" USING BY VALUE G BY REFERENCE WORK-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_dt_work_len(size_t g, size_t *out, rm_activity_error_detail *detail);`

**Inputs:** G is the subgroup count, BINARY-DOUBLE UNSIGNED. WORK-LEN is a BINARY-DOUBLE UNSIGNED result, not a COMP-2 value.

**Result:** The required count of COMP-2 scratch entries (7 * G). The same length serves original and Dortmund UNIFAC.

**It fails when:** The output pointer is null. The count saturates at the largest size_t value if the product overflows; this is not an allocation size that can be satisfied.

### unifac_excess_enthalpy

**In plain words:** Compute molar excess enthalpy from the temperature dependence.

**Call:** `CALL "rm_activity_unifac_excess_enthalpy" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_excess_enthalpy(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-UNIFAC from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. Obtain WORK-LEN from unifac_dt_work_len with the subgroup count G, and provide at least that many scratch entries. The interaction dimension equals the main-group count.

**Result:** One molar excess enthalpy in J/mol in OUT(1). No output-length argument is passed.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### unifac_ln_gamma_dn

**In plain words:** Find how activity logarithms change with mole amounts.

**Call:** `CALL "rm_activity_unifac_ln_gamma_dn" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_ln_gamma_dn(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-UNIFAC from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. Obtain WORK-LEN from unifac_dn_work_len with the subgroup count G, and provide at least that many scratch entries. The interaction dimension equals the main-group count. OUT-LEN equals n * n.

**Result:** The row-major matrix sum(X) * d(ln gamma_i)/dN_j, with no unit; element (i,j) is OUT(1 + i*n + j) for indices starting at zero.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### unifac_ln_gamma_dt

**In plain words:** Find how activity logarithms change with temperature.

**Call:** `CALL "rm_activity_unifac_ln_gamma_dt" USING BY REFERENCE RM-UNIFAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_unifac_ln_gamma_dt(const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-UNIFAC from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. Obtain WORK-LEN from unifac_dt_work_len with the subgroup count G, and provide at least that many scratch entries. The interaction dimension equals the main-group count. OUT-LEN equals n.

**Result:** One temperature derivative of ln gamma per component, in 1/K, at fixed mole amounts.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### uniquac_ln_gamma_dn

**In plain words:** Find how activity logarithms change with mole amounts.

**Call:** `CALL "rm_activity_uniquac_ln_gamma_dn" USING BY REFERENCE RM-UNIQUAC BY VALUE T BY REFERENCE X(1) BY VALUE X-LEN BY REFERENCE WORK(1) BY VALUE WORK-LEN BY REFERENCE OUT(1) BY VALUE OUT-LEN BY REFERENCE RM-DETAIL RETURNING RC`

**C declaration:** `int32_t rm_activity_uniquac_ln_gamma_dn(const rm_activity_uniquac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail);`

**Inputs:** Fill RM-UNIQUAC from RMSTRUCT.cpy with caller-owned parameters. T is positive temperature in K; X holds nonnegative mole amounts with a positive finite sum, and X-LEN equals the component count n. Real tables and T use COMP-2; all lengths use BINARY-DOUBLE UNSIGNED. WORK has at least 2 * n scratch entries. OUT-LEN equals n * n.

**Result:** The row-major matrix sum(X) * d(ln gamma_i)/dN_j, with no unit; element (i,j) is OUT(1 + i*n + j) for indices starting at zero.

**It fails when:** A parameter or buffer length is invalid, or a calculation has no finite result. RC is zero on success; RM-DETAIL gives the error details.

### version

**In plain words:** Read the version of the linked C library.

**Call:** `CALL "rm_activity_version" RETURNING NAME-PTR`

**C declaration:** `const char *rm_activity_version(void);`

**Inputs:** None. NAME-PTR is a POINTER, not a numeric status.

**Result:** A pointer to a library-owned, null-terminated version string. Do not modify or free it; this call has no error-detail argument.

**It fails when:** It does not return a status.
