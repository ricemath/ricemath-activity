# Math::RiceMath::Activity

This module calculates activity coefficients and excess Gibbs energy.
It covers the UNIFAC, UNIQUAC, Wilson, NRTL, Margules, van Laar and regular solution models.
It calls the ricemath C library through FFI::Platypus.

## Install

Get the prebuilt C archive from <https://github.com/ricemath/ricemath-activity/releases>.
Then install the module:

    cpanm Math::RiceMath::Activity

Set `RICEMATH_ACTIVITY_LIB` to the path of the native library.
The file is `libricemath_activity_capi.so` on Linux, `libricemath_activity_capi.dylib` on macOS
and `ricemath_activity_capi.dll` on Windows.

## Example

    use strict;
    use warnings;
    use Math::RiceMath::Activity qw(margules_ln_gamma);

    my $ln_gamma = margules_ln_gamma( 1.0, 1.5, 0.4 );
    printf "margules ln gamma: %.6f %.6f\n", @{$ln_gamma};

## Documentation

See [docs/perl.md](https://github.com/ricemath/ricemath-activity/blob/HEAD/docs/perl.md).

The licence is MIT OR Apache-2.0.

## UNIFAC derivatives

The double-precision functions `unifac_ln_gamma_dt`, `unifac_excess_enthalpy`,
`unifac_ln_gamma_dn`, `unifac_dortmund_ln_gamma_dt`,
`unifac_dortmund_excess_enthalpy` and `unifac_dortmund_ln_gamma_dn` take
`($groups, $psi, $t, $x, $work, $out)`; enthalpy omits `$out` and returns a number
in J/mol. Temperature derivatives return one inverse-kelvin value per component.
Composition derivatives return a row-major `n * n` matrix of
`sum(x) * d(ln gamma_i)/d(x_j)`. Vector calls return the caller's `$out` reference.

Allocate double scratch with `unifac_dt_work_len($g)` for temperature derivatives
and enthalpy, or `unifac_dn_work_len($g)` for composition derivatives, for either
model. Here `$g` is the length of `$groups->{r}`. The module POD gives full call
examples and error behavior. Replay tests use the generated
`tests/data/unifac_derivatives.tsv` references in a repository checkout.
