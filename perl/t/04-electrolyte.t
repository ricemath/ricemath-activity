package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use Math::RiceMath::Activity qw(
    dhll_ln_gamma dhll_ln_gamma_f32 edh_ln_gamma edh_ln_gamma_f32
    davies_ln_gamma davies_ln_gamma_f32 pitzer_ln_gamma pitzer_ln_gamma_f32
    pitzer_osmotic_coefficient pitzer_osmotic_coefficient_f32
);

my $in_perl = -d 'perl';
my $table   = File::Spec->catfile( ( $in_perl ? q{.} : q{..} ), qw(tests data electrolyte.tsv) );
plan( skip_all => 'repository checkout required' ) if !-f $table;

my %code = (
    dhll_ln_gamma              => [ \&dhll_ln_gamma,   \&dhll_ln_gamma_f32 ],
    edh_ln_gamma               => [ \&edh_ln_gamma,    \&edh_ln_gamma_f32 ],
    davies_ln_gamma            => [ \&davies_ln_gamma, \&davies_ln_gamma_f32 ],
    pitzer_ln_gamma            => [ \&pitzer_ln_gamma, \&pitzer_ln_gamma_f32 ],
    pitzer_osmotic_coefficient =>
        [ \&pitzer_osmotic_coefficient, \&pitzer_osmotic_coefficient_f32 ],
);

# Given each row of the reference table, when the function is called, then it agrees within the tolerance.
open my $fh, '<', $table or croak "$table: $!";
my @lines = <$fh>;
close $fh or croak "close: $!";
my ( %seen, $rows );
for my $line (@lines) {
    chomp $line;
    next if $line =~ /\A[#f]/xms;
    my ( $name, $args, $want ) = split /\t/xms, $line;
    my @args = split /,/xms, $args;
    splice @args, 5, 1 if $name =~ /\Apitzer/xms;    # the table column "b" is not an input
    $rows++;
    $seen{$name}++;
    my $scale = abs($want) > 1 ? abs $want : 1;
    my $got   = $code{$name}[0]->(@args);
    ok( abs( $got - $want ) <= 1e-12 * $scale, "$name($args) f64" ) or diag("got $got want $want");
    my $narrow = $code{$name}[1]->(@args);
    ok( abs( $narrow - $want ) <= 2e-5 * $scale, "$name($args) f32" )
        or diag("got $narrow want $want");
}
is( [ sort keys %seen ], [ sort keys %code ], 'every function has rows' );
ok( $rows > 100, 'rows were read' );

# Given one invalid input for each function, when called, then InvalidInput names the argument.
my @pitzer = ( 0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 1, 1 );
my @bad    = (
    [ dhll_ln_gamma              => [ 0, 1, 1, 0.1 ],              'a' ],
    [ edh_ln_gamma               => [ 1.0, -1.0, 1, 1, 0.1 ],      'ba' ],
    [ davies_ln_gamma            => [ 1.0, 1, 1, -0.1 ],           'ionic_strength' ],
    [ pitzer_ln_gamma            => [ @pitzer[ 0 .. 8 ], -1.0 ],   'molality' ],
    [ pitzer_osmotic_coefficient => [ 0, @pitzer[ 1 .. 8 ], 1.0 ], 'a_phi' ],
);
for my $case (@bad) {
    my ( $name, $args, $field ) = @{$case};
    for my $f32 ( 0, 1 ) {
        my $error = dies { $code{$name}[$f32]->( @{$args} ) };
        isa_ok( $error, ['Math::RiceMath::Activity::Error::InvalidInput'], "$name $f32 class" );
        is( [ $error->kind_name, $error->field ], [ 'invalid_input', $field ], "$name $f32 field" );
    }
}

done_testing;

1;
