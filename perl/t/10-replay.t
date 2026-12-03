package main;
use strict;
use warnings;
use Carp qw(croak);

use Test2::V0;
use lib 'perl/t/lib';
use Replay;

croak 'RICEMATH_ACTIVITY_RESULTS must name the Rust fixture_results.tsv'
    if !$ENV{RICEMATH_ACTIVITY_RESULTS};

# Given Rust fixture results, when replayed through public subs, then all bits,
# status kinds and detail fields match; report only the first ten differences.
my ( $rows, $end ) = Replay::read_results();
my ( @differences, %seen );
for my $row ( @{$rows} ) {
    $seen{ $row->[1] }{ $row->[2] }++;
    my $difference = Replay::compare_call($row);
    push @differences, $difference if defined $difference;
}
note $_ for @differences[ 0 .. ( @differences < 10 ? $#differences : 9 ) ];
note scalar @{$rows} . ' replayed lines; ' . scalar @differences . ' differences';
is( scalar @differences, 0, 'every R line has equal status, bits and detail field' );

# Given the complete file, when counted, then END and both precisions cover all functions.
is( scalar @{$rows}, $end, 'R count equals END' );
for my $type (qw(f64 f32)) {
    is( [ sort { $a <=> $b } keys %{ $seen{$type} // {} } ],
        [ 0 .. Replay::function_count() - 1 ],
        "$type covers every function"
    );
}

# Given no results variable, when the test starts, then it fails naming that variable.
{
    local $ENV{RICEMATH_ACTIVITY_RESULTS} = undef;
    like(
        dies { Replay::read_results() },
        qr/RICEMATH_ACTIVITY_RESULTS/xms,
        'missing reference variable fails explicitly'
    );
}
done_testing;
1;
