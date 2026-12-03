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

sub take_array {
    my ($args) = @_;
    my $n = shift @{$args};
    return [ splice @{$args}, 0, $n ];
}
sub table {
    my ($args) = @_;
    my $tau = { n => shift @{$args} };
    for my $key (qw(a b e f)) { $tau->{$key} = take_array($args) }
    return $tau;
}
sub arguments {
    my ( $name, $args, $count ) = @_;
    return @{$args} if $name eq 'unifac_work_len';
    my @call;
    if ( $name =~ /uniquac/xms ) { @call = ( take_array($args), take_array($args), table($args) ) }
    elsif ( $name =~ /unifac/xms ) {
        my $groups = { n => shift @{$args}, m => shift @{$args} };
        for my $key (qw(r q main nu)) { $groups->{$key} = take_array($args) }
        @call = ( $groups, table($args) );
    }
    else { @call = (table($args)) }
    push @call, shift @{$args}, $args;
    my $n = scalar @{$args};
    push @call, [ (0) x ( $n + 3 * @{$call[0]->{r}} ) ] if $name =~ /unifac/xms;
    push @call, [ (0) x $n ] if $name =~ /ln_gamma/xms && $name !~ /unifac/xms;
    push @call, [ (0) x $count ] if $name =~ /ln_gamma/xms;
    return @call;
}
# Given reference rows from one Rust core run (the gate fixture_results example),
# when two distinct inputs per precision/function run, then their bits match.
my %ids = ( 4 => 0, 5 => 1, 8 => 2, 9 => 3, 14 => 4, 15 => 5,
    16 => 6, 17 => 7, 18 => 8, 26 => 9 );
my $path = $ENV{RICEMATH_ACTIVITY_RESULTS} // 'target/perl/fixture_results.tsv';
open my $fh, '<', $path or croak "$path: $!";
my @rows = <$fh>;
close $fh or croak "close: $!";
my ( %counts, %seen );
for my $line (@rows) {
    chomp $line;
    my ( $tag, $type, $id, $case, $input, $output, $status ) = split /\t/xms, $line;
    next if $tag ne 'R' || $status || !exists $ids{$id};
    my $name = $names[ $ids{$id} ] . ( $type eq 'f32' ? '_f32' : q{} );
    next if $seen{"$name:$input"}++ || ( $counts{$name} // 0 ) >= 2;
    my @values = map { [ map { unpack 'd>', pack 'H*', $_ } split /,/xms, $_ ] } ($input, $output);
    my @args = arguments( $names[ $ids{$id} ], $values[0], scalar @{$values[1]} );
    my $actual = Math::RiceMath::Activity->can($name)->(@args);
    $actual = [$actual] if ref $actual ne 'ARRAY';
    my $format = $type eq 'f32' ? 'f*' : 'd*';
    is( pack( $format, @{$actual} ), pack( $format, @{$values[1]} ), "$name Rust bits $case" );
    $counts{$name}++;
}
for my $base ( @names[0..9] ) {
    for my $suffix ( q{}, '_f32' ) {
        is( $counts{$base.$suffix}, 2, "$base$suffix has two distinct inputs" );
    }
}
# Given invalid model temperatures, when called, then the C detail fields survive.
my $groups = { n => 1, m => 1, r => [1], q => [1], main => [0], nu => [1] };
my @bad = (
    sub { Math::RiceMath::Activity::wilson_gibbs_excess( { n => 1 }, 0, [1] ) },
    sub { Math::RiceMath::Activity::uniquac_gibbs_excess( [1], [1], { n => 1 }, 0, [1] ) },
    sub { Math::RiceMath::Activity::unifac_gibbs_excess( $groups, { n => 1 }, 0, [1], [(0)x4] ) },
    sub { Math::RiceMath::Activity::unifac_dortmund_gibbs_excess( $groups, { n => 1 }, 0, [1], [(0)x4] ) },
);
for my $call (@bad) {
    my $error = dies { $call->() };
    isa_ok( $error, ['Math::RiceMath::Activity::Error::InvalidInput'] );
    is( [ $error->status, $error->kind, $error->kind_name, $error->field, $error->position ],
        [ 513, 1, 'invalid_input', 't', 1 ], 'temperature C detail' );
    ok( length $error->reason, 'reason retained' );
    is( $error->expected, undef, 'unset numeric detail absent' );
}
# Given every exported name, when examining POD, then each has a signature.
open my $pod, '<', $INC{'Math/RiceMath/Activity.pm'} or croak "POD: $!";
my $text = do { local $/ = undef; <$pod> };
close $pod or croak "close: $!";
for my $name (@Math::RiceMath::Activity::EXPORT_OK) {
    like( $text, qr/\b\Q$name\E\(/xms, "$name has POD" );
}
done_testing;
1;
