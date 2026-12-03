package Math::RiceMath::Activity;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = '0.1.0';
our @EXPORT_OK;
use Math::RiceMath::Activity::FFI;
my @functions = (
    [ 'margules_ln_gamma',                  'binary',  'a12 a21 x1' ],
    [ 'margules_gibbs_excess',              'binary',  'a12 a21 x1' ],
    [ 'van_laar_ln_gamma',                  'binary',  'a12 a21 x1' ],
    [ 'van_laar_gibbs_excess',              'binary',  'a12 a21 x1' ],
    [ 'margules_ln_gamma_dx',               'binary',  'a12 a21 x1' ],
    [ 'margules_stability',                 'binary',  'a12 a21 x1' ],
    [ 'van_laar_ln_gamma_dx',               'binary',  'a12 a21 x1' ],
    [ 'van_laar_stability',                 'binary',  'a12 a21 x1' ],
    [ 'nrtl_ln_gamma_dn',                   'nrtl',    'tau alpha t x work out' ],
    [ 'nrtl_ln_gamma',                      'nrtl',    'tau alpha t x work out' ],
    [ 'nrtl_gibbs_excess',                  'nrtl',    'tau alpha t x' ],
    [ 'regular_ln_gamma',                   'regular', 'v delta t x out' ],
    [ 'regular_gibbs_excess',               'regular', 'v delta t x' ],
    [ 'regular_flory_huggins_ln_gamma',     'regular', 'v delta t x out' ],
    [ 'regular_flory_huggins_gibbs_excess', 'regular', 'v delta t x' ],
    [ 'regular_ln_gamma_dn',                'regular', 'v delta t x out' ],
    [ 'regular_flory_huggins_ln_gamma_dn',  'regular', 'v delta t x out' ],
);

for my $row (@functions) {
    my ( $base, $family, $arguments ) = @{$row};
    my $scalar = $base =~ /(?:gibbs_excess|stability)\z/xms;
    for my $f32 ( 0, 1 ) {
        my $name = $base . ( $f32 ? '_f32' : q{} );
        push @EXPORT_OK, $name;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public binding table.
        *{$name}
            = Math::RiceMath::Activity::FFI::binding( $name, $family, $scalar, !$scalar, $f32 );
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Activity - activity coefficient models over the ricemath C library

=head1 SYNOPSIS

    use Math::RiceMath::Activity;
    print $Math::RiceMath::Activity::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath activity crate with
L<FFI::Platypus>. Imports are optional via C<@EXPORT_OK>. Interaction C<tau>
is a hash reference with C<n> and optional array references C<a>, C<b>, C<e>, C<f>.
Other arrays are array references. C<work> holds at least C<2*n> doubles.
C<out> has exactly C<n> entries, or C<n*n> for derivatives. Array functions
write and return C<out>; binary pair functions return a two-element array reference.
Scalar functions return a number. The C ABI has no result structs in these models.
The C<_f32> forms round inputs and outputs to native float; work remains double.
Derivative matrices are row-major C<sum(x) * d(ln gamma_i)/dN_j>.

=head1 FUNCTIONS

=over

=item margules_ln_gamma(a12 a21 x1), margules_ln_gamma_f32(a12 a21 x1)

Returns an array reference.

=item margules_gibbs_excess(a12 a21 x1), margules_gibbs_excess_f32(a12 a21 x1)

Returns a scalar.

=item van_laar_ln_gamma(a12 a21 x1), van_laar_ln_gamma_f32(a12 a21 x1)

Returns an array reference.

=item van_laar_gibbs_excess(a12 a21 x1), van_laar_gibbs_excess_f32(a12 a21 x1)

Returns a scalar.

=item margules_ln_gamma_dx(a12 a21 x1), margules_ln_gamma_dx_f32(a12 a21 x1)

Returns an array reference.

=item margules_stability(a12 a21 x1), margules_stability_f32(a12 a21 x1)

Returns a scalar.

=item van_laar_ln_gamma_dx(a12 a21 x1), van_laar_ln_gamma_dx_f32(a12 a21 x1)

Returns an array reference.

=item van_laar_stability(a12 a21 x1), van_laar_stability_f32(a12 a21 x1)

Returns a scalar.

=item nrtl_ln_gamma_dn(tau alpha t x work out), nrtl_ln_gamma_dn_f32(tau alpha t x work out)

Returns an array reference.

=item nrtl_ln_gamma(tau alpha t x work out), nrtl_ln_gamma_f32(tau alpha t x work out)

Returns an array reference.

=item nrtl_gibbs_excess(tau alpha t x), nrtl_gibbs_excess_f32(tau alpha t x)

Returns a scalar.

=item regular_ln_gamma(v delta t x out), regular_ln_gamma_f32(v delta t x out)

Returns an array reference.

=item regular_gibbs_excess(v delta t x), regular_gibbs_excess_f32(v delta t x)

Returns a scalar.

=item regular_flory_huggins_ln_gamma(v delta t x out), regular_flory_huggins_ln_gamma_f32(v delta t x out)

Returns an array reference.

=item regular_flory_huggins_gibbs_excess(v delta t x), regular_flory_huggins_gibbs_excess_f32(v delta t x)

Returns a scalar.

=item regular_ln_gamma_dn(v delta t x out), regular_ln_gamma_dn_f32(v delta t x out)

Returns an array reference.

=item regular_flory_huggins_ln_gamma_dn(v delta t x out), regular_flory_huggins_ln_gamma_dn_f32(v delta t x out)

Returns an array reference.

=back

=head1 ERRORS

Nonzero C status throws a L<Math::RiceMath::Activity::Error> subclass with the
C detail fields. Numeric fields absent from the set mask are undef. Every call
owns its detail record. Missing libraries throw C<Error::LibraryNotFound> with
both search locations. Set C<RICEMATH_ACTIVITY_LIB> to override the release library.

=head1 LICENSE

MIT OR Apache-2.0

=cut
