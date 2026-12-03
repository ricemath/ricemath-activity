package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Activity;

my @names = qw(wilson_ln_gamma wilson_gibbs_excess uniquac_ln_gamma
    uniquac_gibbs_excess unifac_ln_gamma unifac_gibbs_excess
    unifac_dortmund_ln_gamma unifac_dortmund_gibbs_excess unifac_work_len
    uniquac_ln_gamma_dn bubble_pressure dew_pressure);
# Given the part 3 API, when inspecting it, then all precision variants exist.
for my $base (@names) {
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Activity->can( $base . $suffix ), "$base$suffix exists" );
    }
}
done_testing;
1;
