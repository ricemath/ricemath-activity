package main;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use File::Spec;
use Test2::V0;
use Math::RiceMath::Activity;

# Given the repository reference files, when the seven derivative functions run,
# then each result is within the tolerance of the Rust test.
my $root = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
plan( skip_all => 'repository reference data required' )
    if !-e File::Spec->catfile( $root, 'tests', 'data', 'derivatives_t.tsv' );

my @names = qw(wilson_ln_gamma_dt wilson_excess_enthalpy wilson_ln_gamma_dn
    nrtl_ln_gamma_dt nrtl_excess_enthalpy uniquac_ln_gamma_dt uniquac_excess_enthalpy);
my $eps = 2.220446049250313e-16;

sub read_lines {
    my (@path) = @_;
    my $file = File::Spec->catfile( $root, @path );
    open my $fh, '<', $file or croak "$file: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";
    chomp @lines;
    return @lines;
}

sub numbers {
    my ($text) = @_;
    return $text eq q{-} ? [] : [ split /,/xms, $text ];
}

my %cases;
for my $line ( read_lines(qw(tests fixtures cases.tsv)) ) {
    next if $line =~ /\A(?:\#|case\t)/xms;
    my ( $id, $field, $values ) = split /\t/xms, $line;
    $cases{$id}{$field} = numbers($values);
}

sub call_function {
    my ( $name, $case, $t, $x ) = @_;
    my $n     = $case->{n}[0];
    my $tau   = { n => $n, map { $_ => $case->{$_} // [] } qw(a b e f) };
    my $alpha = $case->{alpha} // [];
    my $dt    = [ map { $_ / 1024 } @{$alpha} ];
    my $work  = [ (0) x ( 4 * $n ) ];
    my $out   = [ (0) x ( $name =~ /_dn\z/xms ? $n * $n : $n ) ];
    my $code  = Math::RiceMath::Activity->can($name);
    my @args
        = $name =~ /\Awilson/xms ? ( $tau, $t, $x, $work )
        : $name =~ /\Anrtl/xms   ? ( $tau, $alpha, $t, $x, $dt, $work )
        :                          ( $case->{r}, $case->{q}, $tau, $t, $x, $work );
    my $result = $name =~ /enthalpy\z/xms ? $code->(@args) : $code->( @args, $out );
    return ref $result ? $result : [$result];
}

my %seen;
for my $file (qw(derivatives_t.tsv derivatives_n.tsv)) {
    for my $line ( read_lines( 'tests', 'data', $file ) ) {
        next if $line =~ /\A(?:\#|function\t)/xms;
        my ( $name, $id, $t, $x, $expected, $scale, $k ) = split /\t/xms, $line;
        next if !grep { $_ eq $name } @names;
        my $got   = call_function( $name, $cases{$id}, $t, numbers($x) );
        my $want  = numbers($expected);
        my $bound = $scale * $k * $eps;
        is( scalar @{$got}, scalar @{$want}, "$name $id length" );
        my $worst = 0;

        for my $i ( 0 .. $#{$want} ) {
            my $d = abs( $got->[$i] - $want->[$i] );
            $worst = $d if $d > $worst;
        }
        ok( $worst <= $bound, "$name case $id x=$x within tolerance" );
        $seen{$name}++;
    }
}
for my $name (@names) {
    ok( $seen{$name},                                    "$name has reference rows" );
    ok( Math::RiceMath::Activity->can( $name . '_f32' ), "${name}_f32 exists" );
}

# Given a zero temperature, when each function is called, then InvalidInput is thrown.
for my $name (@names) {
    my $id = 2;
    $id = 101 if $name =~ /nrtl/xms;
    $id = 201 if $name =~ /uniquac/xms;
    my $case  = $cases{$id} // $cases{1};
    my $error = dies { call_function( $name, $case, 0, [ 1, 2 ] ) };
    isa_ok( $error, ['Math::RiceMath::Activity::Error::InvalidInput'], "$name invalid input" );
}

done_testing;

1;
