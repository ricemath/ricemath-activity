# Perl binding

## Status

The `Math::RiceMath::Activity` dist in `perl/` is not on CPAN and is not published.
Build it from this repository.

## Why this route

The dist uses FFI::Platypus to call the C library of `capi/`, so every number has the bits of the Rust core.
It has no XS code and no second implementation; see [c-api.md](c-api.md).

## Setup

1. Build the C library: `cargo build --release -p ricemath-activity-capi`.
2. Install FFI::Platypus 2.00 or later, and Test2::V0 for the tests.
3. Set `RICEMATH_ACTIVITY_LIB` to the path of `libricemath_activity_capi.so`, or leave it unset to use `target/release/` of this repository.
4. Run `perl -Iperl/lib script.pl`.

## API

Import the names you need: `use Math::RiceMath::Activity qw(margules_ln_gamma);`.
Every function also has an `_f32` form (for example `margules_ln_gamma_f32`) that rounds inputs and outputs to native float; scratch arrays stay double.
The `_f32` names are: `unifac_work_len_f32`, `unifac_ln_gamma_f32`, `unifac_gibbs_excess_f32`, `unifac_dortmund_ln_gamma_f32`, `unifac_dortmund_gibbs_excess_f32`, `uniquac_ln_gamma_f32`, `uniquac_ln_gamma_dn_f32`, `uniquac_gibbs_excess_f32`, `bubble_pressure_f32`, `dew_pressure_f32`, `wilson_ln_gamma_f32`, `wilson_gibbs_excess_f32`, `margules_ln_gamma_f32`, `margules_gibbs_excess_f32`, `margules_ln_gamma_dx_f32`, `margules_stability_f32`, `van_laar_ln_gamma_f32`, `van_laar_gibbs_excess_f32`, `van_laar_ln_gamma_dx_f32`, `van_laar_stability_f32`, `nrtl_ln_gamma_f32`, `nrtl_ln_gamma_dn_f32`, `nrtl_gibbs_excess_f32`, `regular_ln_gamma_f32`, `regular_ln_gamma_dn_f32`, `regular_gibbs_excess_f32`, `regular_flory_huggins_ln_gamma_f32`, `regular_flory_huggins_ln_gamma_dn_f32`, `regular_flory_huggins_gibbs_excess_f32`.
Arrays are array references. `tau`, `psi` and `lambda` are hashes with `n` and array references `a`, `b`, `e`, `f`.
`groups` is a hash with `n`, `m`, `r`, `q`, `main` and `nu`. `work` holds at least `2*n` doubles; `out` holds `n` entries, or `n*n` for derivatives.

| Function | Arguments | Result |
| --- | --- | --- |
| `unifac_work_len` | `n g` | integer scratch length |
| `unifac_ln_gamma` | `groups psi t x work out` | `out` |
| `unifac_gibbs_excess` | `groups psi t x work` | number |
| `unifac_dortmund_ln_gamma` | `groups psi t x work out` | `out` |
| `unifac_dortmund_gibbs_excess` | `groups psi t x work` | number |
| `uniquac_ln_gamma` | `r q tau t x work out` | `out` |
| `uniquac_ln_gamma_dn` | `r q tau t x work out` | `out` (matrix) |
| `uniquac_gibbs_excess` | `r q tau t x` | number |
| `bubble_pressure` | `psat x ln_gamma y` | pressure; `y` is written |
| `dew_pressure` | `psat y ln_gamma work x` | pressure; `x` is written |
| `wilson_ln_gamma` | `lambda t x work out` | `out` |
| `wilson_gibbs_excess` | `lambda t x` | number |
| `margules_ln_gamma` | `a12 a21 x1` | two-element array reference |
| `margules_gibbs_excess` | `a12 a21 x1` | number |
| `margules_ln_gamma_dx` | `a12 a21 x1` | two-element array reference |
| `margules_stability` | `a12 a21 x1` | number |
| `van_laar_ln_gamma` | `a12 a21 x1` | two-element array reference |
| `van_laar_gibbs_excess` | `a12 a21 x1` | number |
| `van_laar_ln_gamma_dx` | `a12 a21 x1` | two-element array reference |
| `van_laar_stability` | `a12 a21 x1` | number |
| `nrtl_ln_gamma` | `tau alpha t x work out` | `out` |
| `nrtl_ln_gamma_dn` | `tau alpha t x work out` | `out` (matrix) |
| `nrtl_gibbs_excess` | `tau alpha t x` | number |
| `regular_ln_gamma` | `v delta t x out` | `out` |
| `regular_ln_gamma_dn` | `v delta t x out` | `out` (matrix) |
| `regular_gibbs_excess` | `v delta t x` | number |
| `regular_flory_huggins_ln_gamma` | `v delta t x out` | `out` |
| `regular_flory_huggins_ln_gamma_dn` | `v delta t x out` | `out` (matrix) |
| `regular_flory_huggins_gibbs_excess` | `v delta t x` | number |

The `ln_gamma` argument of the pressure functions is a code reference that fills the output array from the composition array.

## Errors

A nonzero C status throws an object of a subclass of `Math::RiceMath::Activity::Error`:
`InvalidInput`, `NoValue`, `NotConverged`, `NullPointer`, `Panic`, `UnknownError` or `LibraryNotFound`.
Test it with `->isa`. The accessors are `status`, `kind`, `kind_name`, `field`, `reason`, `position`, `expected`, `found`, `index`, `expected_value` and `found_value`; an absent field is `undef`.

## Lint and tests

The gate runs these Perl steps: `perl -c` and `podchecker`, `perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc`, and `prove -I perl/lib -r perl/t`.
A `## no critic` comment must name one policy and give a reason:

```text
## no critic (Policy::Name) -- reason
```

`perl/t/20-docs.t` runs the example below and compares its output with this document. `perl/t/21-dist.t` builds the dist in a temporary copy.

## Example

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
