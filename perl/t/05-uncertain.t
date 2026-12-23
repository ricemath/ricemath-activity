package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use Math::RiceMath::Activity qw(
    margules_ln_gamma margules_gibbs_excess dhll_ln_gamma pitzer_osmotic_coefficient
);

my $in_perl = -d 'perl';
my $table
    = File::Spec->catfile( ( $in_perl ? q{.} : q{..} ), qw(tests data uncertain_reference.tsv) );
plan( skip_all => 'repository checkout required' ) if !-f $table;

my %code = (
    margules_ln_gamma     => [ \&margules_ln_gamma,     [qw(a12 a21 x1)],                      2 ],
    margules_gibbs_excess => [ \&margules_gibbs_excess, [qw(a12 a21 x1)],                      1 ],
    dhll_ln_gamma         => [ \&dhll_ln_gamma,         [qw(a z_plus z_minus ionic_strength)], 1 ],
    pitzer_osmotic_coefficient => [
        \&pitzer_osmotic_coefficient,
        [qw(a_phi beta0 beta1 c_phi alpha z_m z_x nu_m nu_x molality)], 1
    ],
);

sub close_to {
    my ( $got, $want ) = @_;
    my $scale = abs $want > 1 ? abs $want : 1;
    return abs( $got - $want ) <= 1e-9 * $scale;
}

open my $fh, '<', $table or croak "cannot open $table: $!";
my @lines = <$fh>;
close $fh or croak "cannot close $table: $!";
my $checked = 0;
for my $line (@lines) {
    chomp $line;
    next if $line eq q{} || $line =~ /\A\#/xms;
    my ( $fn, $out, $ints, $point, $value, $gradient ) = split /\t/xms, $line;
    my $spec = $code{$fn} or next;
    my ( $call, $names, $outputs ) = @{$spec};
    my @reals = split /,/xms, $point;
    my @whole = length $ints ? split( /,/xms, $ints ) : ();
    my @grad  = split /,/xms, $gradient;

    for my $sd ( 0.01, 0 ) {
        my ( @args, @plain );
        my ( $r,    $c ) = ( 0, 0 );
        for my $name ( @{$names} ) {
            if ( $name =~ /\A(?:z_|nu_)/xms ) {
                push @args,  $whole[ $c++ ];
                push @plain, $args[-1];
                next;
            }
            push @args, { value => $reals[$r], std_dev => $sd };
            push @plain, $reals[ $r++ ];
        }
        my $result = $call->(@args);
        my $base   = $call->(@plain);
        my $cell   = $outputs > 1 ? $result->{value}[$out] : $result->{value};
        my $want   = $outputs > 1 ? $base->[$out]          : $base;
        is( $cell, $want, "$fn: value has the bits of the plain call" );
        ok( close_to( $cell, $value ), "$fn: value agrees with the table" );
        my $g = $outputs > 1 ? $result->{gradient}[$out] : $result->{gradient};
        ok( close_to( $g->[$_], $grad[$_] ), "$fn: gradient $_" ) for 0 .. $#grad;
        $checked++;
    }
}
ok( $checked > 0, 'rows checked' );

# A std_dev of 0 gives std_dev 0; a bad std_dev is an error that names std_dev.
my $exact = margules_gibbs_excess( { value => 1.3, std_dev => 0 }, 0.7, 0.35 );
is( $exact->{std_dev}, 0, 'exact inputs give std_dev 0' );
like( dies { margules_gibbs_excess( { value => 1.3, std_dev => -1 }, 0.7, 0.35 ) },
    qr/std_dev/xms, 'negative std_dev names std_dev' );

# An Uncertain object of the RiceMath uncertain library is refused.
my $object = bless { value => 1 }, 'Math::RiceMath::Uncertain';
like( dies { margules_gibbs_excess( $object, 0.7, 0.35 ) },
    qr/Uncertain/xms, 'an Uncertain object is an error' );

# Near the limit of x1 the full result comes back with a warning that names the input.
my @warned;
local $SIG{__WARN__} = sub { push @warned, @_ };
my $near = margules_gibbs_excess( 1.3, 0.7, { value => 0.99, std_dev => 0.01 } );
ok( @{ $near->{warnings} } && $near->{warnings}[0] =~ /near_limit.*x1/xms, 'near_limit names x1' );
ok( scalar @warned,                                                        'carp was called' );

done_testing;

1;
