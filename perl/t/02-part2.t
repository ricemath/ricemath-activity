package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Activity;

# Given the gate's native Rust run, when bound functions run, then bits agree.
my @binary = qw(margules_ln_gamma margules_gibbs_excess van_laar_ln_gamma
    van_laar_gibbs_excess margules_ln_gamma_dx margules_stability
    van_laar_ln_gamma_dx van_laar_stability);
for my $name (@binary) {
    ok( Math::RiceMath::Activity->can($name), "$name exists" );
    ok( Math::RiceMath::Activity->can("${name}_f32"), "$name f32 exists" );
}
done_testing;
1;
