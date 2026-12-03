package Math::RiceMath::Activity;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = '0.1.0';
our @EXPORT_OK;
use Math::RiceMath::Activity::FFI;
my @functions = (
    [qw(margules_ln_gamma rm_activity_margules_ln_gamma a12 a21 x1)],
    [qw(margules_gibbs_excess rm_activity_margules_gibbs_excess a12 a21 x1)],
    [qw(van_laar_ln_gamma rm_activity_van_laar_ln_gamma a12 a21 x1)],
    [qw(van_laar_gibbs_excess rm_activity_van_laar_gibbs_excess a12 a21 x1)],
    [qw(margules_ln_gamma_dx rm_activity_margules_ln_gamma_dx a12 a21 x1)],
    [qw(margules_stability rm_activity_margules_stability a12 a21 x1)],
    [qw(van_laar_ln_gamma_dx rm_activity_van_laar_ln_gamma_dx a12 a21 x1)],
    [qw(van_laar_stability rm_activity_van_laar_stability a12 a21 x1)],
    [qw(nrtl_ln_gamma_dn rm_activity_nrtl_ln_gamma_dn tau alpha t x work out)],
    [qw(nrtl_ln_gamma rm_activity_nrtl_ln_gamma tau alpha t x work out)],
    [qw(nrtl_gibbs_excess rm_activity_nrtl_gibbs_excess tau alpha t x)],
    [qw(regular_ln_gamma rm_activity_regular_ln_gamma v delta t x out)],
    [qw(regular_gibbs_excess rm_activity_regular_gibbs_excess v delta t x)],
    [qw(regular_flory_huggins_ln_gamma rm_activity_regular_flory_huggins_ln_gamma v delta t x out)],
    [   qw(regular_flory_huggins_gibbs_excess rm_activity_regular_flory_huggins_gibbs_excess v delta t x)
    ],
    [qw(regular_ln_gamma_dn rm_activity_regular_ln_gamma_dn v delta t x out)],
    [   qw(regular_flory_huggins_ln_gamma_dn rm_activity_regular_flory_huggins_ln_gamma_dn v delta t x out)
    ],
);

for my $row (@functions) {
    my ( $base, $c_name, @arguments ) = @{$row};
    my $scalar = $base =~ /(?:gibbs_excess|stability)\z/xms;
    for my $f32 ( 0, 1 ) {
        my $name = $base . ( $f32 ? '_f32' : q{} );
        push @EXPORT_OK, $name;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public binding table.
        *{$name} = Math::RiceMath::Activity::FFI::binding( $c_name, $scalar, $f32 );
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
Scalar functions return a number.
The C<_f32> forms round inputs and outputs to native float; work remains double.
Derivative matrices are row-major C<sum(x) * d(ln gamma_i)/dN_j>.

=head1 FUNCTIONS

C<margules_ln_gamma(a12 a21 x1)>, C<margules_ln_gamma_f32(a12 a21 x1)>
C<margules_gibbs_excess(a12 a21 x1)>, C<margules_gibbs_excess_f32(a12 a21 x1)>
C<van_laar_ln_gamma(a12 a21 x1)>, C<van_laar_ln_gamma_f32(a12 a21 x1)>
C<van_laar_gibbs_excess(a12 a21 x1)>, C<van_laar_gibbs_excess_f32(a12 a21 x1)>
C<margules_ln_gamma_dx(a12 a21 x1)>, C<margules_ln_gamma_dx_f32(a12 a21 x1)>
C<margules_stability(a12 a21 x1)>, C<margules_stability_f32(a12 a21 x1)>
C<van_laar_ln_gamma_dx(a12 a21 x1)>, C<van_laar_ln_gamma_dx_f32(a12 a21 x1)>
C<van_laar_stability(a12 a21 x1)>, C<van_laar_stability_f32(a12 a21 x1)>
C<nrtl_ln_gamma_dn(tau alpha t x work out)>, C<nrtl_ln_gamma_dn_f32(tau alpha t x work out)>
C<nrtl_ln_gamma(tau alpha t x work out)>, C<nrtl_ln_gamma_f32(tau alpha t x work out)>
C<nrtl_gibbs_excess(tau alpha t x)>, C<nrtl_gibbs_excess_f32(tau alpha t x)>
C<regular_ln_gamma(v delta t x out)>, C<regular_ln_gamma_f32(v delta t x out)>
C<regular_gibbs_excess(v delta t x)>, C<regular_gibbs_excess_f32(v delta t x)>
C<regular_flory_huggins_ln_gamma(v delta t x out)>, C<regular_flory_huggins_ln_gamma_f32(v delta t x out)>
C<regular_flory_huggins_gibbs_excess(v delta t x)>, C<regular_flory_huggins_gibbs_excess_f32(v delta t x)>
C<regular_ln_gamma_dn(v delta t x out)>, C<regular_ln_gamma_dn_f32(v delta t x out)>
C<regular_flory_huggins_ln_gamma_dn(v delta t x out)>, C<regular_flory_huggins_ln_gamma_dn_f32(v delta t x out)>

=head1 ERRORS

Nonzero C status throws a L<Math::RiceMath::Activity::Error> subclass with the
C detail fields. Numeric fields absent from the set mask are undef. Every call
owns its detail record. Missing libraries throw C<Error::LibraryNotFound> with
both search locations. Set C<RICEMATH_ACTIVITY_LIB> to override the release library.

=head1 LICENSE

MIT OR Apache-2.0

=cut
