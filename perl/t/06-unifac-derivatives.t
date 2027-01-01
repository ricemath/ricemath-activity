package main;
use strict;
use warnings;
use Carp         qw(croak);
use FindBin      qw($Bin);
use Scalar::Util qw(refaddr);
use Test2::V0;
use Math::RiceMath::Activity;

my $root = "$Bin/../..";
plan( skip_all => "repository reference data required" )
    if !-f "$root/tests/data/unifac_derivatives.tsv";

my @names = qw(unifac_ln_gamma_dt unifac_excess_enthalpy unifac_ln_gamma_dn
    unifac_dortmund_ln_gamma_dt unifac_dortmund_excess_enthalpy unifac_dortmund_ln_gamma_dn
    unifac_dt_work_len unifac_dn_work_len);

# Given the eight UNIFAC derivative functions, when loaded, then each is exportable.
for my $name (@names) {
    ok( Math::RiceMath::Activity->can($name), "$name exists" );
    ok( scalar( grep { $_ eq $name } @Math::RiceMath::Activity::EXPORT_OK ),
        "$name is exportable" );
}
if ( grep { !Math::RiceMath::Activity->can($_) } @names ) {
    done_testing;
    exit 1;
}

sub read_lines {
    my ($path) = @_;
    open my $fh, "<", "$root/$path" or croak "open $path: $!";
    my @lines = <$fh>;
    close $fh or croak "close $path: $!";
    chomp @lines;
    return @lines;
}

sub numbers {
    my ($text) = @_;
    return $text eq q{-} ? [] : [ split /,/xms, $text ];
}

# Given subgroup counts, when sizing either scratch buffer, then the native lengths agree.
for my $g ( 0, 1, 2, 3, 17 ) {
    is( Math::RiceMath::Activity::unifac_dt_work_len($g),
        7 * $g, "temperature scratch for $g subgroups" );
    is( Math::RiceMath::Activity::unifac_dn_work_len($g),
        6 * $g, "composition scratch for $g subgroups" );
}

my %cases;
for my $line ( read_lines("tests/fixtures/cases.tsv") ) {
    next if $line =~ /\A(?:\#|case\t)/xms;
    my ( $id, $field, $values ) = split /\t/xms, $line;
    $cases{$id}{$field} = numbers($values);
}

sub arguments {
    my ( $name, $case, $t, $x ) = @_;
    my $groups = { map { $_ => $case->{$_} } qw(n m main nu) };
    $groups->{n} = $case->{n}[0];
    $groups->{m} = $case->{m}[0];
    $groups->{r} = $case->{R};
    $groups->{q} = $case->{Q};
    my $psi    = { n => $groups->{m}, map { $_ => $case->{$_} // [] } qw(a b e f) };
    my $length = Math::RiceMath::Activity->can(
        $name =~ /_dn\z/xms ? "unifac_dn_work_len" : "unifac_dt_work_len" );
    my $work = [ (0) x $length->( scalar @{ $groups->{r} } ) ];
    my $n    = $groups->{n};
    my $out  = [ (0) x ( $name =~ /_dn\z/xms ? $n * $n : $n ) ];
    return ( $groups, $psi, $t, $x, $work, $out );
}

sub evaluate {
    my ( $name, $args ) = @_;
    my $code = Math::RiceMath::Activity->can($name);
    return [ $code->( @{$args}[ 0 .. 4 ] ) ] if $name =~ /enthalpy\z/xms;
    my $out = $code->( @{$args} );
    is( refaddr($out), refaddr( $args->[-1] ), "$name returns caller output" );
    return $out;
}

# Given generated references, when both UNIFAC models run, then every row agrees.
my %seen;
for my $line ( read_lines("tests/data/unifac_derivatives.tsv") ) {
    next if $line =~ /\A(?:\#|function\t)/xms;
    my ( $name, $id, $t, $x, $expected, $scale, $k ) = split /\t/xms, $line;
    my @args = arguments( $name, $cases{$id}, $t, numbers($x) );
    my $got  = evaluate( $name, \@args );
    my $want = numbers($expected);
    is( scalar @{$got}, scalar @{$want}, "$name case $id output length" );
    my $worst = 0;
    for my $i ( 0 .. $#{$want} ) {
        my $error = abs( $got->[$i] - $want->[$i] );
        $worst = $error if $error > $worst;
    }
    ok( $worst <= $scale * $k * 2.220446049250313e-16,
        "$name case $id x=$x within reference tolerance"
    );
    $seen{$name}++;
}
for my $name ( @names[ 0 .. 5 ] ) {
    ok( $seen{$name}, "$name has reference rows" );

    # Given invalid temperature, scratch or output, when called, then the error names the field.
    for my $field (qw(t work out)) {
        next if $field eq "out" && $name =~ /enthalpy\z/xms;
        my @args = arguments( $name, $cases{301}, 320, [ 1, 2 ] );
        $args[2] = 0 if $field eq "t";
        pop @{ $args[4] } if $field eq "work";
        pop @{ $args[5] } if $field eq "out";
        my $error = dies { evaluate( $name, \@args ) };
        isa_ok( $error, ["Math::RiceMath::Activity::Error::InvalidInput"], "$name rejects $field" );
        is( $error->field, $field, "$name names $field" );
    }
}

done_testing;
1;
