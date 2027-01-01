# Math::RiceMath::Activity, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-activity/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-activity/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-activity/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-activity/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

Real liquid mixtures do not behave like simple blends. Alcohol and water, for example, pull on each other, and this changes how easily each one turns to vapour. This library gives you numbers that describe this effect. The numbers are called activity coefficients. Chemical engineers use them to design stills, to plan solvent mixes and to check lab results. You give the library a mixture and a temperature, and it tells you how far each liquid is from ideal behaviour. For example, you can ask about a mix of 30 parts ethanol and 70 parts water at 330 K. The library gives you one number for each liquid, and from these you can find the pressure at which the mix starts to boil. The library holds no chemical data. You bring your own parameters.

This page is for the Perl module `Math::RiceMath::Activity`. It calls the C library of this repository, so each number has the bits of the Rust result. The module is on CPAN as version 0.1.2, so `cpanm Math::RiceMath::Activity` installs it. It is also in this repository.

## Install

Install the module from CPAN:

1. Get the C library. Download a prebuilt `libricemath_activity_capi.so` from the releases page: `https://github.com/ricemath/ricemath-activity/releases`. Or install it in a system library path.
2. If you do not install it in a system path, set `RICEMATH_ACTIVITY_LIB` to the path of `libricemath_activity_capi.so`.
3. Install the module: `cpanm Math::RiceMath::Activity`
4. Read the module documentation on MetaCPAN: `https://metacpan.org/pod/Math::RiceMath::Activity`

The module needs FFI::Platypus 2.00 or later. `cpanm` installs it for you.

To build from source, use the steps below.

Build it from a checkout of the repository:

1. Get the code: `git clone https://github.com/ricemath/ricemath-activity.git`
2. Build the C library: `cargo build --release -p ricemath-activity-capi`
3. Install FFI::Platypus 2.00 or later. Install Test2::V0 if you want to run the tests.
4. Set `RICEMATH_ACTIVITY_LIB` to the path of `libricemath_activity_capi.so`. If you do not set it, the module looks in `target/release/` of the checkout.
5. Run your script with `perl -Iperl/lib script.pl`.

- Perl 5 with FFI::Platypus is needed. The C library builds on Linux and on other platforms that Rust supports.
- Import line: `use Math::RiceMath::Activity qw(margules_ln_gamma);`

## Quick start

This program gets results, and it ends with a caught error:

```perl
package main;

use strict;
use warnings;
use Math::RiceMath::Activity
    qw(margules_ln_gamma van_laar_gibbs_excess regular_gibbs_excess nrtl_ln_gamma margules_stability);

my $margules = margules_ln_gamma( 1.0, 1.5, 0.4 );
printf "margules ln gamma: %.6f %.6f\n", @{$margules};

printf "van Laar gE/RT: %.6f\n", van_laar_gibbs_excess( 1.0, 1.5, 0.4 );

printf "regular gE/RT: %.6f\n",
    regular_gibbs_excess( [ 50.0, 80.0 ], [ 15.0, 18.0 ], 300.0, [ 0.4, 0.6 ] );

my $tau = { n => 2, a => [ 0.0, 0.5, 0.3, 0.0 ] };
my $nrtl
    = nrtl_ln_gamma( $tau, [ 0.0, 0.3, 0.3, 0.0 ], 300.0, [ 0.4, 0.6 ], [ (0) x 4 ], [ (0) x 2 ] );
printf "nrtl ln gamma: %.6f %.6f\n", @{$nrtl};

printf "margules stability: %.6f\n", margules_stability( 1.0, 1.5, 0.4 );

my $error = eval { margules_ln_gamma( 1.0, 1.5, 2.0 ); 0 } || $@;
if ( ref $error && $error->isa('Math::RiceMath::Activity::Error') ) {
    print "caught error: ", $error->kind_name // 'none', "\n";
}
else {
    print "no error\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
margules ln gamma: 0.504000 0.144000
van Laar gE/RT: 0.276923
regular gE/RT: 0.050939
nrtl ln gamma: 0.274051 0.115242
margules stability: 0.472000
caught error: invalid_input
```

This program shows an error:

```perl
package main;

use strict;
use warnings;
use Math::RiceMath::Activity qw(margules_ln_gamma);

# x1 = 2.0 is outside 0 to 1.
my $result = eval { margules_ln_gamma( 1.0, 1.5, 2.0 ) };
my $error  = $@;
if ( ref $error && $error->isa('Math::RiceMath::Activity::Error') ) {
    print 'kind: ', $error->kind_name, "\n";
}

1;
```

```text
kind: invalid_input
```

## Functions

Import the names that you need. Except for the eight double-precision UNIFAC derivative and scratch-length additions below, each function also has a form with the ending `_f32`. The index lists each function. Each name links to its section.

Arrays are array references. Some inputs are hashes:

- An interaction table (`lambda`, `tau`, `psi`) is a hash with `n` and the array references `a`, `b`, `e`, `f`. Each array has `n * n` numbers, row by row. An array can be missing.
- `groups` is a hash with `n`, `m`, `r`, `q`, `main` and `nu`.
- `work` is an array of at least the length that the function names. `out` has `n` entries, or `n * n` for derivatives.
- The `ln_gamma` input of the pressure functions is a code reference. It gets the composition array and an output array, and it fills the output array.

| Function | Use |
|---|---|
| [`wilson_ln_gamma`](#wilson_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model |
| [`wilson_gibbs_excess`](#wilson_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model |
| [`nrtl_ln_gamma`](#nrtl_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model |
| [`nrtl_ln_gamma_dn`](#nrtl_ln_gamma_dn) | Tells you how the activity numbers change when you add more of one component, with the NRTL model |
| [`nrtl_gibbs_excess`](#nrtl_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model |
| [`uniquac_ln_gamma`](#uniquac_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape |
| [`uniquac_ln_gamma_dn`](#uniquac_ln_gamma_dn) | Tells you how the activity numbers change when you add more of one component, with the UNIQUAC model |
| [`uniquac_gibbs_excess`](#uniquac_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC |
| [`unifac_dt_work_len`](#unifac_dt_work_len) | Scratch length in double entries |
| [`unifac_dn_work_len`](#unifac_dn_work_len) | Scratch length in double entries |
| [`unifac_ln_gamma_dt`](#unifac_ln_gamma_dt) | Activity logarithm temperature derivatives in inverse kelvin |
| [`unifac_excess_enthalpy`](#unifac_excess_enthalpy) | Excess molar enthalpy in J/mol |
| [`unifac_ln_gamma_dn`](#unifac_ln_gamma_dn) | Activity logarithm derivative matrix |
| [`unifac_dortmund_ln_gamma_dt`](#unifac_dortmund_ln_gamma_dt) | Activity logarithm temperature derivatives in inverse kelvin |
| [`unifac_dortmund_excess_enthalpy`](#unifac_dortmund_excess_enthalpy) | Excess molar enthalpy in J/mol |
| [`unifac_dortmund_ln_gamma_dn`](#unifac_dortmund_ln_gamma_dn) | Activity logarithm derivative matrix |
| [`unifac_work_len`](#unifac_work_len) | Tells you how long the work slice must be for the original UNIFAC functions |
| [`unifac_ln_gamma`](#unifac_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model |
| [`unifac_gibbs_excess`](#unifac_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model |
| [`unifac_dortmund_ln_gamma`](#unifac_dortmund_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model |
| [`unifac_dortmund_gibbs_excess`](#unifac_dortmund_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model |
| [`regular_ln_gamma`](#regular_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model |
| [`regular_ln_gamma_dn`](#regular_ln_gamma_dn) | Tells you how the activity numbers change when you add more of one component, with the regular solution model |
| [`regular_gibbs_excess`](#regular_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model |
| [`regular_flory_huggins_ln_gamma`](#regular_flory_huggins_ln_gamma) | Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term |
| [`regular_flory_huggins_ln_gamma_dn`](#regular_flory_huggins_ln_gamma_dn) | Tells you how the activity numbers change when you add more of one component, with the regular solution model and the Flory-Huggins term |
| [`regular_flory_huggins_gibbs_excess`](#regular_flory_huggins_gibbs_excess) | Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term |
| [`margules_ln_gamma`](#margules_ln_gamma) | Tells you how far each of two liquids is from ideal behaviour, with the Margules equation |
| [`margules_ln_gamma_dx`](#margules_ln_gamma_dx) | Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Margules equation |
| [`margules_gibbs_excess`](#margules_gibbs_excess) | Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation |
| [`margules_stability`](#margules_stability) | Tells you if a two-component mixture is stable, with the Margules equation |
| [`van_laar_ln_gamma`](#van_laar_ln_gamma) | Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation |
| [`van_laar_ln_gamma_dx`](#van_laar_ln_gamma_dx) | Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Van Laar equation |
| [`van_laar_gibbs_excess`](#van_laar_gibbs_excess) | Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation |
| [`van_laar_stability`](#van_laar_stability) | Tells you if a two-component mixture is stable, with the Van Laar equation |
| [`bubble_pressure`](#bubble_pressure) | Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds |
| [`dew_pressure`](#dew_pressure) | Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds |
| [`dhll_ln_gamma`](#dhll_ln_gamma) | Tells you how far the ions of a salt in water are from ideal behaviour, with the Debye-Hueckel limiting law |
| [`edh_ln_gamma`](#edh_ln_gamma) | Tells you how far the ions of a salt in water are from ideal behaviour, with the extended Debye-Hueckel equation |
| [`davies_ln_gamma`](#davies_ln_gamma) | Tells you how far the ions of a salt in water are from ideal behaviour, with the Davies equation |
| [`pitzer_ln_gamma`](#pitzer_ln_gamma) | Tells you how far the ions of one salt in water are from ideal behaviour, with the Pitzer equation |
| [`pitzer_osmotic_coefficient`](#pitzer_osmotic_coefficient) | Tells you the osmotic coefficient of one salt in water, with the Pitzer equation |
| [`wilson_ln_gamma_dt`](#wilson_ln_gamma_dt) | Tells you how the activity numbers change with temperature with the Wilson model |
| [`wilson_excess_enthalpy`](#wilson_excess_enthalpy) | Calculates the excess enthalpy with the Wilson model |
| [`wilson_ln_gamma_dn`](#wilson_ln_gamma_dn) | Tells you how the activity numbers change when you add more of one component with the Wilson model |
| [`nrtl_ln_gamma_dt`](#nrtl_ln_gamma_dt) | Tells you how the activity numbers change with temperature with the NRTL model |
| [`nrtl_excess_enthalpy`](#nrtl_excess_enthalpy) | Calculates the excess enthalpy with the NRTL model |
| [`uniquac_ln_gamma_dt`](#uniquac_ln_gamma_dt) | Tells you how the activity numbers change with temperature with the UNIQUAC model |
| [`uniquac_excess_enthalpy`](#uniquac_excess_enthalpy) | Calculates the excess enthalpy with the UNIQUAC model |

### `wilson_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Wilson model. You need it when you want one activity number for each component.

- **Call:** `wilson_ln_gamma($lambda, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | hash ref | none | The interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | It needs at least `n` entries. |
| `out` | array ref | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns the `out` array reference. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `t`, `x`, `work`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(wilson_ln_gamma);
my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 2 ];
wilson_ln_gamma( $lambda, 330, $x, [ (0) x 2 ], $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
-0.125095 -0.017268
```

- **Method:** It sums the interaction terms of each component and takes the logarithm.

- **Single precision:** `wilson_ln_gamma_f32` takes and gives native float values. Scratch arrays stay double.

### `wilson_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Wilson model. You need it for an energy check.

- **Call:** `wilson_gibbs_excess($lambda, $t, $x)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | hash ref | none | The interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`, the number of components. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns a number. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `t`, `x`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(wilson_gibbs_excess);
my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
my $x = [ 0.3, 0.7 ];
printf "%.6f\n", wilson_gibbs_excess( $lambda, 330, $x );
```

```text
-0.049616
```

- **Method:** It sums the logarithms of these terms, weighted by the mole fractions.

- **Single precision:** `wilson_gibbs_excess_f32` takes and gives native float values. Scratch arrays stay double.

### `nrtl_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the NRTL model. You need it when you have NRTL numbers for your liquids.

- **Call:** `nrtl_ln_gamma($tau, $alpha, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | hash ref | none | The interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | array ref | none | The non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | It needs at least `2 * n` entries. |
| `out` | array ref | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns the `out` array reference. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(nrtl_ln_gamma);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $alpha = [ 0, 0.3, 0.3, 0 ];
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 2 ];
nrtl_ln_gamma( $tau, $alpha, 330, $x, [ (0) x 4 ], $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
-1.024794 -0.175343
```

- **Method:** It applies the NRTL equations, with `G = exp(-alpha tau)`.

- **Single precision:** `nrtl_ln_gamma_f32` takes and gives native float values. Scratch arrays stay double.

### `nrtl_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers change when you add more of one component, with the NRTL model. You need it to test if a mixture is stable.

- **Call:** `nrtl_ln_gamma_dn($tau, $alpha, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | hash ref | none | The interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | array ref | none | The non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | It needs at least `2 * n` entries. |
| `out` | array ref | none | The place for the answers. | It must have exactly `n * n` entries. |

- **Result:** It returns the `out` array reference. `n * n` numbers in `out`, row by row. Entry `i * n + k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`. They have no unit.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `alpha`, `t`, `x`, `work`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(nrtl_ln_gamma_dn);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $alpha = [ 0, 0.3, 0.3, 0 ];
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 4 ];
nrtl_ln_gamma_dn( $tau, $alpha, 330, $x, [ (0) x 4 ], $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
1.919653 -0.822708 -0.822708 0.352589
```

- **Method:** It differentiates the closed form of the model at fixed temperature.

- **Single precision:** `nrtl_ln_gamma_dn_f32` takes and gives native float values. Scratch arrays stay double.

### `nrtl_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the NRTL model. You need it for an energy check.

- **Call:** `nrtl_gibbs_excess($tau, $alpha, $t, $x)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | hash ref | none | The interaction table. | For NRTL, each entry is the number `tau`, with no unit. Its size sets `n`. |
| `alpha` | array ref | none | The non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. No unit. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns a number. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `alpha`, `t`, `x`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(nrtl_gibbs_excess);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $alpha = [ 0, 0.3, 0.3, 0 ];
my $x = [ 0.3, 0.7 ];
printf "%.6f\n", nrtl_gibbs_excess( $tau, $alpha, 330, $x );
```

```text
-0.430179
```

- **Method:** It sums the NRTL logarithms, weighted by the mole fractions.

- **Single precision:** `nrtl_gibbs_excess_f32` takes and gives native float values. Scratch arrays stay double.

### `uniquac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape. You need it when you have UNIQUAC numbers.

- **Call:** `uniquac_ln_gamma($r, $q, $tau, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | array ref | none | The size number of each component. | Each must be finite and above 0. No unit. |
| `q` | array ref | none | The surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | hash ref | none | The interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | It needs at least `n` entries. |
| `out` | array ref | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns the `out` array reference. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(uniquac_ln_gamma);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $r = [ 1.2, 0.9 ];
my $q = [ 1.1, 0.8 ];
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 2 ];
uniquac_ln_gamma( $r, $q, $tau, 330, $x, [ (0) x 2 ], $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
0.568116 0.171242
```

- **Method:** It adds a part for the size of the molecules and a part for how the molecules touch.

- **Single precision:** `uniquac_ln_gamma_f32` takes and gives native float values. Scratch arrays stay double.

### `uniquac_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers change when you add more of one component, with the UNIQUAC model. You need it to test if a mixture is stable.

- **Call:** `uniquac_ln_gamma_dn($r, $q, $tau, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | array ref | none | The size number of each component. | Each must be finite and above 0. No unit. |
| `q` | array ref | none | The surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | hash ref | none | The interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | It needs at least `n` entries. |
| `out` | array ref | none | The place for the answers. | It must have exactly `n * n` entries. |

- **Result:** It returns the `out` array reference. `n * n` numbers in `out`, row by row. Entry `i * n + k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`. They have no unit.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `r`, `q`, `t`, `x`, `work`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(uniquac_ln_gamma_dn);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $r = [ 1.2, 0.9 ];
my $q = [ 1.1, 0.8 ];
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 4 ];
uniquac_ln_gamma_dn( $r, $q, $tau, 330, $x, [ (0) x 2 ], $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
-1.477095 0.633041 0.633041 -0.271303
```

- **Method:** It differentiates the closed form of the model at fixed temperature.

- **Single precision:** `uniquac_ln_gamma_dn_f32` takes and gives native float values. Scratch arrays stay double.

### `uniquac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC. You need it for an energy check.

- **Call:** `uniquac_gibbs_excess($r, $q, $tau, $t, $x)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | array ref | none | The size number of each component. | Each must be finite and above 0. No unit. |
| `q` | array ref | none | The surface number of each component. | The same length as `r`. Each must be finite and above 0. No unit. |
| `tau` | hash ref | none | The interaction table. | For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets `n`. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns a number. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `r`, `q`, `t`, `x`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(uniquac_gibbs_excess);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $r = [ 1.2, 0.9 ];
my $q = [ 1.1, 0.8 ];
my $x = [ 0.3, 0.7 ];
printf "%.6f\n", uniquac_gibbs_excess( $r, $q, $tau, 330, $x );
```

```text
0.290304
```

- **Method:** It sums these parts, weighted by the mole fractions.

- **Single precision:** `uniquac_gibbs_excess_f32` takes and gives native float values. Scratch arrays stay double.

### UNIFAC derivatives

These functions use double precision and the same `groups` and `psi` hashes as
`unifac_ln_gamma`. Temperature must be finite and positive (K). Component amounts
must be finite and nonnegative, with a positive finite sum. Zero amounts are allowed.
Scratch entries remain double precision. Invalid lengths throw `InvalidInput`;
non-finite results throw `NoValue`. Vector calls fill and return the caller's output.

### `unifac_dt_work_len`

Call `unifac_dt_work_len($g)` with the subgroup count, the length of `$groups->{r}`.
Returns a scratch length in double entries for either UNIFAC model.
The result saturates at the native `size_t` maximum on overflow.

### `unifac_dn_work_len`

Call `unifac_dn_work_len($g)` with the subgroup count, the length of `$groups->{r}`.
Returns a scratch length in double entries for either UNIFAC model.
The result saturates at the native `size_t` maximum on overflow.

### `unifac_ln_gamma_dt`

Call `unifac_ln_gamma_dt($groups, $psi, $t, $x, $work, $out)`.
Allocate at least `unifac_dt_work_len($g)` scratch entries. Returns `n` temperature derivatives in inverse kelvin.
Original UNIFAC uses this function; the module POD includes a complete example.

### `unifac_excess_enthalpy`

Call `unifac_excess_enthalpy($groups, $psi, $t, $x, $work)`.
Allocate at least `unifac_dt_work_len($g)` scratch entries. Returns a scalar in J/mol.
Original UNIFAC uses this function; the module POD includes a complete example.

### `unifac_ln_gamma_dn`

Call `unifac_ln_gamma_dn($groups, $psi, $t, $x, $work, $out)`.
Allocate at least `unifac_dn_work_len($g)` scratch entries. Returns a row-major `n * n` matrix of `sum(x) * d(ln gamma_i)/d(x_j)`.
Original UNIFAC uses this function; the module POD includes a complete example.

### `unifac_dortmund_ln_gamma_dt`

Call `unifac_dortmund_ln_gamma_dt($groups, $psi, $t, $x, $work, $out)`.
Allocate at least `unifac_dt_work_len($g)` scratch entries. Returns `n` temperature derivatives in inverse kelvin.
Dortmund UNIFAC uses this function; the module POD includes a complete example.

### `unifac_dortmund_excess_enthalpy`

Call `unifac_dortmund_excess_enthalpy($groups, $psi, $t, $x, $work)`.
Allocate at least `unifac_dt_work_len($g)` scratch entries. Returns a scalar in J/mol.
Dortmund UNIFAC uses this function; the module POD includes a complete example.

### `unifac_dortmund_ln_gamma_dn`

Call `unifac_dortmund_ln_gamma_dn($groups, $psi, $t, $x, $work, $out)`.
Allocate at least `unifac_dn_work_len($g)` scratch entries. Returns a row-major `n * n` matrix of `sum(x) * d(ln gamma_i)/d(x_j)`.
Dortmund UNIFAC uses this function; the module POD includes a complete example.

### `unifac_work_len`

- **In plain words:** Tells you how long the work slice must be for the original UNIFAC functions. You need it before you call them.

- **Call:** `unifac_work_len($n, $g)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | none | The number of components. | none |
| `g` | integer | none | The number of subgroups. | none |

- **Result:** It returns a number. The length `3 * g + n`, a whole number of double entries.

- **Errors:** It does not fail.

- **Example:**

```perl
use Math::RiceMath::Activity qw(unifac_work_len);
print unifac_work_len( 2, 3 ), "\n";
```

```text
11
```

- **Method:** It computes `3 * g + n`.

- **Single precision:** `unifac_work_len_f32` takes and gives native float values. Scratch arrays stay double.

### `unifac_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the original UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `unifac_ln_gamma($groups, $psi, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | hash ref | none | The groups of the mixture, from a hash with `n`, `m`, `r`, `q`, `main`, `nu`. | none |
| `psi` | hash ref | none | The interaction table over the main groups. | Its size must equal ``m` of the groups hash`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | It needs at least `unifac_work_len(n, `g`)` entries. |
| `out` | array ref | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns the `out` array reference. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(unifac_ln_gamma);
my $groups = {
    n    => 2,
    m    => 2,
    r    => [ 1.0, 0.8, 0.6 ],
    q    => [ 1.1, 0.9, 0.7 ],
    main => [ 0, 0, 1 ],
    nu   => [ 1, 1, 0, 0, 1, 2 ],
};
my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 2 ];
unifac_ln_gamma( $groups, $psi, 330, $x, [ (0) x 11 ], $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
-0.059258 -0.008168
```

- **Method:** It adds a part for the size and surface of the molecules and a part for the groups.

- **Single precision:** `unifac_ln_gamma_f32` takes and gives native float values. Scratch arrays stay double.

### `unifac_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the original UNIFAC model. You need it for an energy check.

- **Call:** `unifac_gibbs_excess($groups, $psi, $t, $x, $work)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | hash ref | none | The groups of the mixture, from a hash with `n`, `m`, `r`, `q`, `main`, `nu`. | none |
| `psi` | hash ref | none | The interaction table over the main groups. | Its size must equal ``m` of the groups hash`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | It needs at least `unifac_work_len(n, `g`)` entries. |

- **Result:** It returns a number. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(unifac_gibbs_excess);
my $groups = {
    n    => 2,
    m    => 2,
    r    => [ 1.0, 0.8, 0.6 ],
    q    => [ 1.1, 0.9, 0.7 ],
    main => [ 0, 0, 1 ],
    nu   => [ 1, 1, 0, 0, 1, 2 ],
};
my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
my $x = [ 0.3, 0.7 ];
printf "%.6f\n", unifac_gibbs_excess( $groups, $psi, 330, $x, [ (0) x 11 ] );
```

```text
-0.023495
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

- **Single precision:** `unifac_gibbs_excess_f32` takes and gives native float values. Scratch arrays stay double.

### `unifac_dortmund_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the Dortmund UNIFAC model. You need it when you know the groups of each molecule.

- **Call:** `unifac_dortmund_ln_gamma($groups, $psi, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | hash ref | none | The groups of the mixture, from a hash with `n`, `m`, `r`, `q`, `main`, `nu`. | none |
| `psi` | hash ref | none | The interaction table over the main groups. | Its size must equal ``m` of the groups hash`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | It needs at least `unifac_work_len(n, `g`)` entries. |
| `out` | array ref | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns the `out` array reference. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(unifac_dortmund_ln_gamma);
my $groups = {
    n    => 2,
    m    => 2,
    r    => [ 1.0, 0.8, 0.6 ],
    q    => [ 1.1, 0.9, 0.7 ],
    main => [ 0, 0, 1 ],
    nu   => [ 1, 1, 0, 0, 1, 2 ],
};
my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 2 ];
unifac_dortmund_ln_gamma( $groups, $psi, 330, $x, [ (0) x 11 ], $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
-0.058059 -0.007967
```

- **Method:** It adds the Dortmund part for the size of the molecules and a part for the groups.

- **Single precision:** `unifac_dortmund_ln_gamma_f32` takes and gives native float values. Scratch arrays stay double.

### `unifac_dortmund_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the Dortmund UNIFAC model. You need it for an energy check.

- **Call:** `unifac_dortmund_gibbs_excess($groups, $psi, $t, $x, $work)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | hash ref | none | The groups of the mixture, from a hash with `n`, `m`, `r`, `q`, `main`, `nu`. | none |
| `psi` | hash ref | none | The interaction table over the main groups. | Its size must equal ``m` of the groups hash`. Each entry is the natural logarithm of the UNIFAC number. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | It needs at least `unifac_work_len(n, `g`)` entries. |

- **Result:** It returns a number. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `psi`, `t`, `x`, `work`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(unifac_dortmund_gibbs_excess);
my $groups = {
    n    => 2,
    m    => 2,
    r    => [ 1.0, 0.8, 0.6 ],
    q    => [ 1.1, 0.9, 0.7 ],
    main => [ 0, 0, 1 ],
    nu   => [ 1, 1, 0, 0, 1, 2 ],
};
my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
my $x = [ 0.3, 0.7 ];
printf "%.6f\n", unifac_dortmund_gibbs_excess( $groups, $psi, 330, $x, [ (0) x 11 ] );
```

```text
-0.022995
```

- **Method:** It sums the logarithms, weighted by the mole fractions.

- **Single precision:** `unifac_dortmund_gibbs_excess_f32` takes and gives native float values. Scratch arrays stay double.

### `regular_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model. You need it when you know the volumes and the solubility parameters.

- **Call:** `regular_ln_gamma($v, $delta, $t, $x, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | array ref | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | array ref | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `out` | array ref | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns the `out` array reference. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(regular_ln_gamma);
my $v = [ 5.8e-5, 1.8e-5 ];
my $delta = [ 1.5e4, 2.3e4 ];
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 2 ];
regular_ln_gamma( $v, $delta, 300, $x, $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
0.262513 0.155365
```

- **Method:** It uses the energy term alone.

- **Single precision:** `regular_ln_gamma_f32` takes and gives native float values. Scratch arrays stay double.

### `regular_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers change when you add more of one component, with the regular solution model. You need it to test if a mixture is stable.

- **Call:** `regular_ln_gamma_dn($v, $delta, $t, $x, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | array ref | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | array ref | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `out` | array ref | none | The place for the answers. | It must have exactly `n * n` entries. |

- **Result:** It returns the `out` array reference. `n * n` numbers in `out`, row by row. Entry `i * n + k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`. They have no unit.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(regular_ln_gamma_dn);
my $v = [ 5.8e-5, 1.8e-5 ];
my $delta = [ 1.5e4, 2.3e4 ];
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 4 ];
regular_ln_gamma_dn( $v, $delta, 300, $x, $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
-1.015051 0.435022 0.435022 -0.186438
```

- **Method:** It differentiates the closed form of the model at fixed temperature.

- **Single precision:** `regular_ln_gamma_dn_f32` takes and gives native float values. Scratch arrays stay double.

### `regular_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model. You need it for an energy check.

- **Call:** `regular_gibbs_excess($v, $delta, $t, $x)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | array ref | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | array ref | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns a number. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(regular_gibbs_excess);
my $v = [ 5.8e-5, 1.8e-5 ];
my $delta = [ 1.5e4, 2.3e4 ];
my $x = [ 0.3, 0.7 ];
printf "%.6f\n", regular_gibbs_excess( $v, $delta, 300, $x );
```

```text
0.187509
```

- **Method:** It uses the energy term alone.

- **Single precision:** `regular_gibbs_excess_f32` takes and gives native float values. Scratch arrays stay double.

### `regular_flory_huggins_ln_gamma`

- **In plain words:** Tells you how far each liquid in a mixture is from ideal behaviour, with the regular solution model with the Flory-Huggins size term. You need it when you know the volumes and the solubility parameters.

- **Call:** `regular_flory_huggins_ln_gamma($v, $delta, $t, $x, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | array ref | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | array ref | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `out` | array ref | none | The place for the answers. | It must have exactly one entry for each component. |

- **Result:** It returns the `out` array reference. Writes one number for each component into `out`: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(regular_flory_huggins_ln_gamma);
my $v = [ 5.8e-5, 1.8e-5 ];
my $delta = [ 1.5e4, 2.3e4 ];
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 2 ];
regular_flory_huggins_ln_gamma( $v, $delta, 300, $x, $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
-0.011575 0.044539
```

- **Method:** It uses the energy term and the size term.

- **Single precision:** `regular_flory_huggins_ln_gamma_f32` takes and gives native float values. Scratch arrays stay double.

### `regular_flory_huggins_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers change when you add more of one component, with the regular solution model and the Flory-Huggins term. You need it to test if a mixture is stable.

- **Call:** `regular_flory_huggins_ln_gamma_dn($v, $delta, $t, $x, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | array ref | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | array ref | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |
| `out` | array ref | none | The place for the answers. | It must have exactly `n * n` entries. |

- **Result:** It returns the `out` array reference. `n * n` numbers in `out`, row by row. Entry `i * n + k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`. They have no unit.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`, `out`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(regular_flory_huggins_ln_gamma_dn);
my $v = [ 5.8e-5, 1.8e-5 ];
my $delta = [ 1.5e4, 2.3e4 ];
my $x = [ 0.3, 0.7 ];
my $out = [ (0) x 4 ];
regular_flory_huggins_ln_gamma_dn( $v, $delta, 300, $x, $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
```

```text
-0.143940 0.061689 0.061689 -0.026438
```

- **Method:** It differentiates the closed form of the model at fixed temperature.

- **Single precision:** `regular_flory_huggins_ln_gamma_dn_f32` takes and gives native float values. Scratch arrays stay double.

### `regular_flory_huggins_gibbs_excess`

- **In plain words:** Tells you the extra energy of a whole mixture compared with an ideal one, with the regular solution model with the Flory-Huggins size term. You need it for an energy check.

- **Call:** `regular_flory_huggins_gibbs_excess($v, $delta, $t, $x)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | array ref | m^3/mol | The molar volume of each component in cubic metres per mole (m^3/mol). | At least one entry. Each must be finite and above 0. |
| `delta` | array ref | Pa^(1/2) | The solubility parameter of each component in Pa^(1/2). | The same length as `v`. Each must be finite and at least 0. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component, in moles or in one other amount unit. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. |

- **Result:** It returns a number. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** An input check fails (`InvalidInput` names the input; the order is `v`, `delta`, `t`, `x`), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(regular_flory_huggins_gibbs_excess);
my $v = [ 5.8e-5, 1.8e-5 ];
my $delta = [ 1.5e4, 2.3e4 ];
my $x = [ 0.3, 0.7 ];
printf "%.6f\n", regular_flory_huggins_gibbs_excess( $v, $delta, 300, $x );
```

```text
0.027705
```

- **Method:** It uses the energy term and the size term.

- **Single precision:** `regular_flory_huggins_gibbs_excess_f32` takes and gives native float values. Scratch arrays stay double.

### `margules_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Margules equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `margules_ln_gamma($a12, $a21, $x1)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | The first parameter. | It must be finite. |
| `a21` | number | none | The second parameter. | It must be finite. |
| `x1` | number | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns an array reference with two numbers. An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`InvalidInput`). Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(margules_ln_gamma);
my $r = margules_ln_gamma( 1.0, 1.5, 0.4 );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";
```

```text
0.504000 0.144000
```

- **Method:** It evaluates the closed Margules equations for the two components.

- **Single precision:** `margules_ln_gamma_f32` takes and gives native float values. Scratch arrays stay double.

### `margules_ln_gamma_dx`

- **In plain words:** Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Margules equation. You need it to find where a mixture splits in two liquids.

- **Call:** `margules_ln_gamma_dx($a12, $a21, $x1)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | The first parameter. | It must be finite. |
| `a21` | number | none | The second parameter. | It must be finite. |
| `x1` | number | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns an array reference with two numbers. Two numbers: the change of `ln gamma` of component 1 and of component 2 when the share of component 1 changes. They have no unit.

- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`InvalidInput`). Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(margules_ln_gamma_dx);
my $r = margules_ln_gamma_dx( 1.0, 1.5, 0.4 );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";
```

```text
-1.320000 0.880000
```

- **Method:** It differentiates the closed equations along the line where share 2 is 1 minus share 1.

- **Single precision:** `margules_ln_gamma_dx_f32` takes and gives native float values. Scratch arrays stay double.

### `margules_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation. You need it for an energy check.

- **Call:** `margules_gibbs_excess($a12, $a21, $x1)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | The first parameter. | It must be finite. |
| `a21` | number | none | The second parameter. | It must be finite. |
| `x1` | number | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns a number. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`InvalidInput`). Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(margules_gibbs_excess);
printf "%.6f\n", margules_gibbs_excess( 1.0, 1.5, 0.4 );
```

```text
0.288000
```

- **Method:** It evaluates the closed Margules formula for the mixture.

- **Single precision:** `margules_gibbs_excess_f32` takes and gives native float values. Scratch arrays stay double.

### `margules_stability`

- **In plain words:** Tells you if a two-component mixture is stable, with the Margules equation. You need it to find where a mixture splits in two liquids.

- **Call:** `margules_stability($a12, $a21, $x1)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | The first parameter. | It must be finite. |
| `a21` | number | none | The second parameter. | It must be finite. |
| `x1` | number | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns a number. One number `D`, with no unit. `D = 1 + x1 * d(ln gamma 1)/d(x1)`. A value below 0 means that the mixture is not stable (it is inside the spinodal).

- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`InvalidInput`). Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(margules_stability);
printf "%.6f\n", margules_stability( 1.0, 1.5, 0.4 );
```

```text
0.472000
```

- **Method:** It adds 1 to the share of component 1 times the change of `ln gamma 1`.

- **Single precision:** `margules_stability_f32` takes and gives native float values. Scratch arrays stay double.

### `van_laar_ln_gamma`

- **In plain words:** Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation. You need it when you have fitted `a12` and `a21` for your pair.

- **Call:** `van_laar_ln_gamma($a12, $a21, $x1)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | The first parameter. | It must be finite. |
| `a21` | number | none | The second parameter. | It must be finite. |
| `x1` | number | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns an array reference with two numbers. An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(van_laar_ln_gamma);
my $r = van_laar_ln_gamma( 1.0, 1.5, 0.4 );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";
```

```text
0.479290 0.142012
```

- **Method:** It evaluates the closed Van Laar equations for the two components.

- **Single precision:** `van_laar_ln_gamma_f32` takes and gives native float values. Scratch arrays stay double.

### `van_laar_ln_gamma_dx`

- **In plain words:** Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Van Laar equation. You need it to find where a mixture splits in two liquids.

- **Call:** `van_laar_ln_gamma_dx($a12, $a21, $x1)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | The first parameter. | It must be finite. |
| `a21` | number | none | The second parameter. | It must be finite. |
| `x1` | number | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns an array reference with two numbers. Two numbers: the change of `ln gamma` of component 1 and of component 2 when the share of component 1 changes. They have no unit.

- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(van_laar_ln_gamma_dx);
my $r = van_laar_ln_gamma_dx( 1.0, 1.5, 0.4 );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";
```

```text
-1.228949 0.819299
```

- **Method:** It differentiates the closed equations along the line where share 2 is 1 minus share 1.

- **Single precision:** `van_laar_ln_gamma_dx_f32` takes and gives native float values. Scratch arrays stay double.

### `van_laar_gibbs_excess`

- **In plain words:** Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation. You need it for an energy check.

- **Call:** `van_laar_gibbs_excess($a12, $a21, $x1)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | The first parameter. | It must be finite. |
| `a21` | number | none | The second parameter. | It must be finite. |
| `x1` | number | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns a number. One number with no unit: the excess Gibbs energy of the mixture divided by `R t`. `R` is the gas constant and `t` is the temperature.

- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(van_laar_gibbs_excess);
printf "%.6f\n", van_laar_gibbs_excess( 1.0, 1.5, 0.4 );
```

```text
0.276923
```

- **Method:** It evaluates the closed Van Laar formula for the mixture.

- **Single precision:** `van_laar_gibbs_excess_f32` takes and gives native float values. Scratch arrays stay double.

### `van_laar_stability`

- **In plain words:** Tells you if a two-component mixture is stable, with the Van Laar equation. You need it to find where a mixture splits in two liquids.

- **Call:** `van_laar_stability($a12, $a21, $x1)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a12` | number | none | The first parameter. | It must be finite. |
| `a21` | number | none | The second parameter. | It must be finite. |
| `x1` | number | mole fraction | The mole fraction of component 1. | A finite number from 0 to 1, both included. |

- **Result:** It returns a number. One number `D`, with no unit. `D = 1 + x1 * d(ln gamma 1)/d(x1)`. A value below 0 means that the mixture is not stable (it is inside the spinodal).

- **Errors:** `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1 (`InvalidInput`). Van Laar also needs `a12` and `a21` to be both 0, or both above 0, or both below 0. Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(van_laar_stability);
printf "%.6f\n", van_laar_stability( 1.0, 1.5, 0.4 );
```

```text
0.508421
```

- **Method:** It adds 1 to the share of component 1 times the change of `ln gamma 1`.

- **Single precision:** `van_laar_stability_f32` takes and gives native float values. Scratch arrays stay double.

### `bubble_pressure`

- **In plain words:** Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds. You need it to design a still or to check a boiling point.

- **Call:** `bubble_pressure($psat, $x, $ln_gamma, $y)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | array ref | one pressure unit (for example Pa) | The saturation pressure of each pure component at the temperature of the model. | At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit. |
| `ln_gamma` | code ref | as the model | A function of yours. | It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component in the liquid. | The same length as `psat`. Each must be finite and at least 0. The sum must be above 0. |
| `y` | array ref | one amount unit | The place for the vapour fractions. | It must have exactly one entry for each component. |

- **Result:** It returns a number. The bubble pressure, in the unit of `psat`. It also writes the vapour fractions into `y`.

- **Errors:** `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length (`InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error, and the function passes it on. Or the pressure or a fraction is not finite (`NoValue`); this happens with `f32` when the pressure is too big.

- **Example:**

```perl
use Math::RiceMath::Activity qw(bubble_pressure margules_ln_gamma);
my $psat = [ 8.0e4, 3.0e4 ];
my $y    = [ 0, 0 ];
my $ln_gamma = sub {
    my ( $x, $out ) = @_;
    @{$out} = @{ margules_ln_gamma( 1.0, 1.5, $x->[0] ) };
    return;
};
my $p = bubble_pressure( $psat, [ 0.3, 0.7 ], $ln_gamma, $y );
printf "%.2f ", $p;
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$y} ), "\n";
```

```text
67946.96 0.667862 0.332138
```

- **Method:** It sums mole fraction times activity coefficient times saturation pressure over the components.

- **Single precision:** `bubble_pressure_f32` takes and gives native float values. Scratch arrays stay double.

### `dew_pressure`

- **In plain words:** Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds. You need it when you know the vapour and want the liquid.

- **Call:** `dew_pressure($psat, $y, $ln_gamma, $work, $x)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psat` | array ref | one pressure unit (for example Pa) | The saturation pressure of each pure component at the temperature of the model. | At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit. |
| `ln_gamma` | code ref | as the model | A function of yours. | It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call `wilson_ln_gamma` at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not. |
| `y` | array ref | one amount unit | The amount of each component in the vapour. | The same length as `psat`. Each must be finite and at least 0. The sum must be above 0. |
| `work` | array ref | count of double entries | Spare memory of the number type. | It must be at least as long as `psat`. |
| `x` | array ref | one amount unit (for example mol) | The place for the liquid fractions. | It must have exactly one entry for each component. |

- **Result:** It returns a number. The dew pressure, in the unit of `psat`. It also writes the liquid fractions into `x`.

- **Errors:** `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length (`InvalidInput`, checked in this order). Or your function `ln_gamma` returns an error. Or the pressure or a fraction is not finite (`NoValue`). Or the search does not settle within `the limit of 200 steps` (200) steps (`NotConverged`).

- **Example:**

```perl
use Math::RiceMath::Activity qw(dew_pressure margules_ln_gamma);
my $psat = [ 8.0e4, 3.0e4 ];
my $x    = [ 0, 0 ];
my $ln_gamma = sub {
    my ( $x, $out ) = @_;
    @{$out} = @{ margules_ln_gamma( 1.0, 1.5, $x->[0] ) };
    return;
};
my $p = dew_pressure( $psat, [ 0.3, 0.7 ], $ln_gamma, [ 0, 0 ], $x );
printf "%.2f ", $p;
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$x} ), "\n";
```

```text
40393.98 0.059328 0.940672
```

- **Method:** It starts from an ideal liquid and repeats a substitution step until the pressure and the fractions stop changing.

- **Single precision:** `dew_pressure_f32` takes and gives native float values. Scratch arrays stay double.

### `dhll_ln_gamma`

- **In plain words:** Tells you how far the ions of a salt in water are from ideal behaviour, with the Debye-Hueckel limiting law. You need it for very dilute salt solutions.

- **Call:** `dhll_ln_gamma($a, $z_plus, $z_minus, $ionic_strength)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | (kg/mol)^(1/2) | The Debye-Hueckel slope parameter A of the solvent. | It must be finite and above 0. |
| `z_plus` | number | charge | The charge number of the cation. | A whole number of 1 or more. |
| `z_minus` | number | charge | The size of the charge number of the anion. | A whole number of 1 or more. |
| `ionic_strength` | number | mol/kg | The ionic strength of the solution. | It must be finite and at least 0. |

- **Result:** It returns one number: the natural logarithm of the mean activity coefficient of the salt. It has no unit.

- **Errors:** `a`, `z_plus`, `z_minus` or `ionic_strength` is outside its limits (`InvalidInput`, with the name of the argument). Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(dhll_ln_gamma);
printf "%.6f\n", dhll_ln_gamma(1.1743, 1, 1, 0.01);
```

```text
-0.117430
```

- **Method:** It evaluates the limiting law, the product of `a`, the two charge numbers and the square root of the ionic strength, with a minus sign.

- **Single precision:** `dhll_ln_gamma_f32` takes and gives native float values.

### `edh_ln_gamma`

- **In plain words:** Tells you how far the ions of a salt in water are from ideal behaviour, with the extended Debye-Hueckel equation. You need it for dilute salt solutions with an ion size.

- **Call:** `edh_ln_gamma($a, $ba, $z_plus, $z_minus, $ionic_strength)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | (kg/mol)^(1/2) | The Debye-Hueckel slope parameter A of the solvent. | It must be finite and above 0. |
| `ba` | number | (kg/mol)^(1/2) | The Debye-Hueckel B times the ion size. | It must be finite and at least 0. |
| `z_plus` | number | charge | The charge number of the cation. | A whole number of 1 or more. |
| `z_minus` | number | charge | The size of the charge number of the anion. | A whole number of 1 or more. |
| `ionic_strength` | number | mol/kg | The ionic strength of the solution. | It must be finite and at least 0. |

- **Result:** It returns one number: the natural logarithm of the mean activity coefficient of the salt. It has no unit.

- **Errors:** An argument is outside its limits (`InvalidInput`, with the name of the argument). Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(edh_ln_gamma);
printf "%.6f\n", edh_ln_gamma(1.1743, 1.5, 1, 1, 0.01);
```

```text
-0.102113
```

- **Method:** It divides the limiting law by one plus `ba` times the square root of the ionic strength.

- **Single precision:** `edh_ln_gamma_f32` takes and gives native float values.

### `davies_ln_gamma`

- **In plain words:** Tells you how far the ions of a salt in water are from ideal behaviour, with the Davies equation. You need it for salt solutions up to about 0.5 mol/kg.

- **Call:** `davies_ln_gamma($a, $z_plus, $z_minus, $ionic_strength)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | (kg/mol)^(1/2) | The Debye-Hueckel slope parameter A of the solvent. | It must be finite and above 0. |
| `z_plus` | number | charge | The charge number of the cation. | A whole number of 1 or more. |
| `z_minus` | number | charge | The size of the charge number of the anion. | A whole number of 1 or more. |
| `ionic_strength` | number | mol/kg | The ionic strength of the solution. | It must be finite and at least 0. |

- **Result:** It returns one number: the natural logarithm of the mean activity coefficient of the salt. It has no unit.

- **Errors:** An argument is outside its limits (`InvalidInput`, with the name of the argument). Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(davies_ln_gamma);
printf "%.6f\n", davies_ln_gamma(1.1743, 1, 1, 0.01);
```

```text
-0.103232
```

- **Method:** It evaluates the Davies equation with its fixed linear term.

- **Single precision:** `davies_ln_gamma_f32` takes and gives native float values.

### `pitzer_ln_gamma`

- **In plain words:** Tells you how far the ions of one salt in water are from ideal behaviour, with the Pitzer equation. You need it for salt solutions at higher molality.

- **Call:** `pitzer_ln_gamma($a_phi, $beta0, $beta1, $c_phi, $alpha, $z_m, $z_x, $nu_m, $nu_x, $molality)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a_phi` | number | (kg/mol)^(1/2) | The Debye-Hueckel slope of the osmotic coefficient. | It must be finite and above 0. |
| `beta0` | number | kg/mol | The Pitzer parameter beta 0 of the salt. | It must be finite. |
| `beta1` | number | kg/mol | The Pitzer parameter beta 1 of the salt. | It must be finite. |
| `c_phi` | number | (kg/mol)^2 | The Pitzer parameter C of the salt. | It must be finite. |
| `alpha` | number | (kg/mol)^(1/2) | The decay constant of the beta 1 term, usually 2. | It must be finite and above 0. |
| `z_m` | number | charge | The charge number of the cation. | A whole number of 1 or more. |
| `z_x` | number | charge | The size of the charge number of the anion. | A whole number of 1 or more. |
| `nu_m` | number | count | The number of cations in one formula unit. | A whole number of 1 or more. |
| `nu_x` | number | count | The number of anions in one formula unit. | A whole number of 1 or more. The product `nu_m z_m` must equal `nu_x z_x`. |
| `molality` | number | mol/kg | The molality of the salt. | It must be finite and at least 0. |

- **Result:** It returns one number: the natural logarithm of the mean activity coefficient of the salt. It has no unit.

- **Errors:** An argument is outside its limits (`InvalidInput`, with the name of the argument). Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(pitzer_ln_gamma);
printf "%.6f\n", pitzer_ln_gamma(0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 1, 1);
```

```text
-0.403304
```

- **Method:** It evaluates the Pitzer equation for one salt from the derivative of the excess Gibbs energy.

- **Single precision:** `pitzer_ln_gamma_f32` takes and gives native float values.

### `pitzer_osmotic_coefficient`

- **In plain words:** Tells you the osmotic coefficient of one salt in water, with the Pitzer equation. You need it for the water activity of a salt solution.

- **Call:** `pitzer_osmotic_coefficient($a_phi, $beta0, $beta1, $c_phi, $alpha, $z_m, $z_x, $nu_m, $nu_x, $molality)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a_phi` | number | (kg/mol)^(1/2) | The Debye-Hueckel slope of the osmotic coefficient. | It must be finite and above 0. |
| `beta0` | number | kg/mol | The Pitzer parameter beta 0 of the salt. | It must be finite. |
| `beta1` | number | kg/mol | The Pitzer parameter beta 1 of the salt. | It must be finite. |
| `c_phi` | number | (kg/mol)^2 | The Pitzer parameter C of the salt. | It must be finite. |
| `alpha` | number | (kg/mol)^(1/2) | The decay constant of the beta 1 term, usually 2. | It must be finite and above 0. |
| `z_m` | number | charge | The charge number of the cation. | A whole number of 1 or more. |
| `z_x` | number | charge | The size of the charge number of the anion. | A whole number of 1 or more. |
| `nu_m` | number | count | The number of cations in one formula unit. | A whole number of 1 or more. |
| `nu_x` | number | count | The number of anions in one formula unit. | A whole number of 1 or more. The product `nu_m z_m` must equal `nu_x z_x`. |
| `molality` | number | mol/kg | The molality of the salt. | It must be finite and at least 0. |

- **Result:** It returns one number: the osmotic coefficient of the solution. It has no unit.

- **Errors:** An argument is outside its limits (`InvalidInput`, with the name of the argument). Or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(pitzer_osmotic_coefficient);
printf "%.6f\n", pitzer_osmotic_coefficient(0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 1, 1);
```

```text
0.949794
```

- **Method:** It evaluates the Pitzer equation for one salt from the derivative of the excess Gibbs energy.

- **Single precision:** `pitzer_osmotic_coefficient_f32` takes and gives native float values.

### `wilson_ln_gamma_dt`

- **In plain words:** Tells you how the activity numbers change with temperature with the Wilson model.

- **Call:** `wilson_ln_gamma_dt($lambda, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | hash ref | none | The interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | Give at least `4 * n` entries. |
| `out` | array ref | none | The place for the answers, with the length named under Result. | See Result. |

- **Result:** It returns the `out` array reference with `n` numbers, one for each component: the change of `ln gamma` per kelvin, in 1/K.

- **Errors:** An input check fails (`InvalidInput` names the input), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(wilson_ln_gamma_dt);
my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
my $x = [ 0.3, 0.7 ];
my $work = [ (0) x 8 ];
my $out = [ (0) x 2 ];
my $val = wilson_ln_gamma_dt( $lambda, 330, $x, $work, $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";
```

```text
-0.000000 -0.000000
```

- **Single precision:** `wilson_ln_gamma_dt_f32` takes and gives native float values. Scratch arrays stay double.

### `wilson_excess_enthalpy`

- **In plain words:** Calculates the excess enthalpy with the Wilson model.

- **Call:** `wilson_excess_enthalpy($lambda, $t, $x, $work)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | hash ref | none | The interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | Give at least `4 * n` entries. |

- **Result:** It returns one number: the excess enthalpy of the mixture, for one mole of mixture. It uses the unit J/mol.

- **Errors:** An input check fails (`InvalidInput` names the input), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(wilson_excess_enthalpy);
my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
my $x = [ 0.3, 0.7 ];
my $work = [ (0) x 8 ];
my $result = wilson_excess_enthalpy( $lambda, 330, $x, $work );
print sprintf( q{%.6f}, $result ), "\n";
```

```text
-0.000000
```

- **Single precision:** `wilson_excess_enthalpy_f32` takes and gives native float values. Scratch arrays stay double.

### `wilson_ln_gamma_dn`

- **In plain words:** Tells you how the activity numbers change when you add more of one component with the Wilson model.

- **Call:** `wilson_ln_gamma_dn($lambda, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | hash ref | none | The interaction table. | For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets `n`. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | Give at least `4 * n` entries. |
| `out` | array ref | none | The place for the answers, with the length named under Result. | See Result. |

- **Result:** It returns the `out` array reference with `n * n` numbers, row by row. Entry `i * n + k` is the total amount times the change of `ln gamma` of component `i` when you add component `k`. They have no unit.

- **Errors:** An input check fails (`InvalidInput` names the input), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(wilson_ln_gamma_dn);
my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
my $x = [ 0.3, 0.7 ];
my $work = [ (0) x 8 ];
my $out = [ (0) x 4 ];
my $val = wilson_ln_gamma_dn( $lambda, 330, $x, $work, $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";
```

```text
0.202969 -0.086987 -0.086987 0.037280
```

- **Single precision:** `wilson_ln_gamma_dn_f32` takes and gives native float values. Scratch arrays stay double.

### `nrtl_ln_gamma_dt`

- **In plain words:** Tells you how the activity numbers change with temperature with the NRTL model.

- **Call:** `nrtl_ln_gamma_dt($tau, $alpha, $t, $x, $alpha_dt, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | hash ref | none | The interaction table. | Its size sets `n`. |
| `alpha` | array ref | none | The non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |
| `alpha_dt` | array ref | 1/K | The change of each `alpha` with temperature, `n * n` entries. | See Result. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | Give at least `4 * n` entries. |
| `out` | array ref | none | The place for the answers, with the length named under Result. | See Result. |

- **Result:** It returns the `out` array reference with `n` numbers, one for each component: the change of `ln gamma` per kelvin, in 1/K.

- **Errors:** An input check fails (`InvalidInput` names the input), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(nrtl_ln_gamma_dt);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $alpha = [ 0, 0.3, 0.3, 0 ];
my $alpha_dt = [ map { $_ / 1024 } @{$alpha} ];
my $x = [ 0.3, 0.7 ];
my $work = [ (0) x 8 ];
my $out = [ (0) x 2 ];
my $val = nrtl_ln_gamma_dt( $tau, $alpha, 330, $x, $alpha_dt, $work, $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";
```

```text
0.003249 0.000453
```

- **Single precision:** `nrtl_ln_gamma_dt_f32` takes and gives native float values. Scratch arrays stay double.

### `nrtl_excess_enthalpy`

- **In plain words:** Calculates the excess enthalpy with the NRTL model.

- **Call:** `nrtl_excess_enthalpy($tau, $alpha, $t, $x, $alpha_dt, $work)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | hash ref | none | The interaction table. | Its size sets `n`. |
| `alpha` | array ref | none | The non-randomness numbers, `n * n` entries, row by row. | Each must be finite and at least 0. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |
| `alpha_dt` | array ref | 1/K | The change of each `alpha` with temperature, `n * n` entries. | See Result. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | Give at least `4 * n` entries. |

- **Result:** It returns one number: the excess enthalpy of the mixture, for one mole of mixture. It uses the unit J/mol.

- **Errors:** An input check fails (`InvalidInput` names the input), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(nrtl_excess_enthalpy);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $alpha = [ 0, 0.3, 0.3, 0 ];
my $alpha_dt = [ map { $_ / 1024 } @{$alpha} ];
my $x = [ 0.3, 0.7 ];
my $work = [ (0) x 8 ];
my $result = nrtl_excess_enthalpy( $tau, $alpha, 330, $x, $alpha_dt, $work );
print sprintf( q{%.6f}, $result ), "\n";
```

```text
-1169.804224
```

- **Single precision:** `nrtl_excess_enthalpy_f32` takes and gives native float values. Scratch arrays stay double.

### `uniquac_ln_gamma_dt`

- **In plain words:** Tells you how the activity numbers change with temperature with the UNIQUAC model.

- **Call:** `uniquac_ln_gamma_dt($r, $q, $tau, $t, $x, $work, $out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | array ref | none | The size number of each component. | Each must be finite and above 0. |
| `q` | array ref | none | The surface number of each component. | The same length as `r`. Each must be finite and above 0. |
| `tau` | hash ref | none | The interaction table. | Its size sets `n`. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | Give at least `4 * n` entries. |
| `out` | array ref | none | The place for the answers, with the length named under Result. | See Result. |

- **Result:** It returns the `out` array reference with `n` numbers, one for each component: the change of `ln gamma` per kelvin, in 1/K.

- **Errors:** An input check fails (`InvalidInput` names the input), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(uniquac_ln_gamma_dt);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $r = [ 1.2, 0.9 ];
my $q = [ 1.1, 0.8 ];
my $x = [ 0.3, 0.7 ];
my $work = [ (0) x 8 ];
my $out = [ (0) x 2 ];
my $val = uniquac_ln_gamma_dt( $r, $q, $tau, 330, $x, $work, $out );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";
```

```text
-0.001009 -0.000474
```

- **Single precision:** `uniquac_ln_gamma_dt_f32` takes and gives native float values. Scratch arrays stay double.

### `uniquac_excess_enthalpy`

- **In plain words:** Calculates the excess enthalpy with the UNIQUAC model.

- **Call:** `uniquac_excess_enthalpy($r, $q, $tau, $t, $x, $work)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | array ref | none | The size number of each component. | Each must be finite and above 0. |
| `q` | array ref | none | The surface number of each component. | The same length as `r`. Each must be finite and above 0. |
| `tau` | hash ref | none | The interaction table. | Its size sets `n`. |
| `t` | number | K | The temperature in kelvin (K). | It must be finite and above 0. Do not use degrees Celsius. |
| `x` | array ref | one amount unit (for example mol) | The amount of each component. | Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. |
| `work` | array ref | count of double entries | Spare memory of double numbers. | Give at least `4 * n` entries. |

- **Result:** It returns one number: the excess enthalpy of the mixture, for one mole of mixture. It uses the unit J/mol.

- **Errors:** An input check fails (`InvalidInput` names the input), or `NoValue` when the result is not finite or does not fit in the output type.

- **Example:**

```perl
use Math::RiceMath::Activity qw(uniquac_excess_enthalpy);
my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
my $r = [ 1.2, 0.9 ];
my $q = [ 1.1, 0.8 ];
my $x = [ 0.3, 0.7 ];
my $work = [ (0) x 8 ];
my $result = uniquac_excess_enthalpy( $r, $q, $tau, 330, $x, $work );
print sprintf( q{%.6f}, $result ), "\n";
```

```text
574.790956
```

- **Single precision:** `uniquac_excess_enthalpy_f32` takes and gives native float values. Scratch arrays stay double.

## Errors

A call that fails throws an object. Its class is a subclass of `Math::RiceMath::Activity::Error`: `InvalidInput`, `NoValue`, `NotConverged`, `NullPointer`, `Panic`, `UnknownError` or `LibraryNotFound`. The `InvalidInput` class means that an input is wrong. `NoValue` means that the result is not finite. `NotConverged` means that the dew pressure search did not settle. The other classes mean a fault in the C library or in the set-up.

Catch it with `eval`, and test it with `->isa`:

| Accessor | Meaning |
|---|---|
| `status` | the number of the C status |
| `kind` | the number of the error kind |
| `kind_name` | the name, for example `invalid_input` |
| `field` | the name of the input that is wrong |
| `reason` | why it is wrong |
| `position` | the place of the input in the call |
| `expected`, `found` | the expected and the found value, when they are numbers |
| `index` | the index of a wrong array entry |
| `expected_value`, `found_value` | the expected and the found number |

An accessor that has no value gives `undef`. The object gives its message when you print it. The second program in Quick start shows this.

## Number types

Numbers are Perl numbers. The module passes them to the C library as double numbers. A function with the ending `_f32` rounds its inputs and outputs to native float (single precision). The scratch arrays stay double. The `_f32` names are the names above with `_f32` at the end, for example `margules_ln_gamma_f32`.

## Accuracy

The Rust code was compared with a reference calculation with 60 digits (mpmath) on many test cases, for both float types. The largest error was 168 times `eps * scale` for `f64` and 182 times `eps * scale` for `f32`. `eps` is the size of the last digit of the float type. `scale` is the larger of the reference value and 1 for `ln gamma` and excess energy, and the reference value for pressures. These numbers come from the test cases. They are not a bound for all inputs. The Perl module calls the same Rust code through the C library, so its results have the same bits as the Rust results.

## Release notes

- **0.1.2:** the Perl module is on CPAN. It is also in this repository, and it holds all the functions on this page.
- **0.1.1:** the Rust crate was released on crates.io on 2026-12-08. The C library of this repository has the same functions.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-activity/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-activity/issues).

## Numbers with an uncertainty

Plain calls do not change: the same arguments give the same result, with the same bits.

A caller who knows the standard deviation of a measured input passes a hash reference for that argument. The other arguments stay plain numbers. This covers the Margules, van Laar and electrolyte functions that docs/uncertainty-scope.md marks as in scope. Charges and counts stay whole numbers.

```perl
use Math::RiceMath::Activity qw(margules_gibbs_excess);

my $plain     = margules_gibbs_excess( 1.3, 0.7, 0.35 );
my $uncertain = margules_gibbs_excess(
    { value => 1.3, std_dev => 0.05 }, 0.7, { value => 0.35, std_dev => 0.01 } );
printf "%.6f +/- %.6f\n", $uncertain->{value}, $uncertain->{std_dev};
```

The result is a hash reference with `value` (the same bits as the plain result), `std_dev`, `gradient` (the partial derivatives of every real input, in the order of the plain function), `warnings` (an array) and `unavailable` (a hash that maps the output number to the reason). A function with two outputs gives array references in `value`, `std_dev` and `gradient`. A number without a hash is exact (`std_dev` 0).

The inputs count as independent. When they are not, use `gradient` with your own correlation matrix: variance = sum over i and j of g[i] g[j] u[i] u[j] r[i][j].

An input that is within 2 standard deviations of its limit gives the full result, a `near_limit` entry in `warnings` that names the input, and a call of `carp`. A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`. An `Uncertain` object of the RiceMath uncertain library is an error, because its correlations would be lost.

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Technical notes

- The module uses FFI::Platypus to call the C library of `capi/` ([c-api.md](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md)). It has no XS code and no second implementation.
- The gate runs `perl -c` and `podchecker`, `perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc`, and `prove -I perl/lib -r perl/t`.
- A `## no critic` comment must name one policy and give a reason: `## no critic (Policy::Name) -- reason`.
- `perl/t/20-docs.t` runs the examples of this page and compares their output with the page. `perl/t/21-dist.t` builds the dist in a temporary copy.
- The outputs of the function examples were made with the Go port, which uses the same inputs, because FFI::Platypus was not installed where the page was written. `perl/t/20-docs.t` checks them against the real module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-activity/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
