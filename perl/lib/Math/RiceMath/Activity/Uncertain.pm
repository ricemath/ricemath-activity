package Math::RiceMath::Activity::Uncertain;
use strict;
use warnings;
use Carp         qw(carp croak);
use Scalar::Util qw(blessed);
use Math::RiceMath::Activity::FFI;

# Numbers with an uncertainty: a plain call that gets a record { value, std_dev } for an
# argument goes through the C function of the _propagate form. The plain path never gets here:
# a call without a reference argument is passed straight to the plain function.

sub is_whole {
    my ($arg) = @_;
    return $arg =~ /\A(?:z_|nu_)/xms;
}

sub reject_object {
    my ( $name, $arg, $v ) = @_;
    return if !blessed $v;
    croak "$name: argument $arg is an object ("
        . ref($v)
        . '); an Uncertain object of the RiceMath uncertain library is not accepted, '
        . 'because its correlations would be lost; pass { value => ..., std_dev => ... }';
}

sub split_args {
    my ( $name, $names, $args ) = @_;
    my ( @value, @std_dev, @ints );
    for my $i ( 0 .. $#{$names} ) {
        my ( $arg, $v ) = ( $names->[$i], $args->[$i] );
        reject_object( $name, $arg, $v );
        if ( ref $v eq 'HASH' ) {
            croak "$name: $arg is a whole number and takes no std_dev" if is_whole($arg);
            croak "$name: $arg needs the fields value and std_dev"
                if !exists $v->{value} || !exists $v->{std_dev};
            push @value,   $v->{value};
            push @std_dev, $v->{std_dev};
        }
        elsif ( is_whole($arg) ) { push @ints, $v }
        else                     { push @value, $v; push @std_dev, 0 }
    }
    return ( \@value, \@std_dev, \@ints );
}

sub check_std_dev {
    my ( $name, $names, $std_dev ) = @_;
    my @real = grep { !is_whole($_) } @{$names};
    for my $i ( 0 .. $#{$std_dev} ) {
        my $s = $std_dev->[$i];
        next if defined $s && $s == $s && $s >= 0 && $s < 9**9**9;
        croak "$name: std_dev of $real[$i] must be finite and not negative";
    }
    return;
}

sub build {
    my ( $base, $names, $outputs, $f32, $plain ) = @_;
    my $fname  = $base . ( $f32 ? '_f32' : q{} );
    my $format = $f32 ? 'f'     : 'd';
    my $type   = $f32 ? 'float' : 'double';
    my $ffi    = 'Math::RiceMath::Activity::FFI';
    my $native;
    return sub {
        my @args = @_;
        return $plain->(@args)                                  if !grep {ref} @args;
        croak "$fname takes " . scalar @{$names} . ' arguments' if @args != @{$names};
        my ( $value, $std_dev, $ints ) = split_args( $fname, $names, \@args );
        check_std_dev( $fname, $names, $std_dev );
        my $n     = @{$value};
        my @types = (
            'opaque', 'opaque',
            ( ($type) x scalar @{$ints} ),
            qw(opaque opaque opaque opaque opaque),
            'record(Math::RiceMath::Activity::FFI::Detail)*'
        );
        $native //= $ffi->can('library')->()
            ->function( 'rm_activity_' . $fname . '_propagate', \@types, 'sint32' );
        my @keep;
        my $zero = [ (0) x $outputs ];
        my $ov   = $ffi->can('buffer')->( $zero, $format, \@keep );
        my $iv   = $#keep;
        my $os   = $ffi->can('buffer')->( $zero, $format, \@keep );
        my $is   = $#keep;
        my $on   = $ffi->can('buffer')->( $zero, 'l', \@keep );
        my $in   = $#keep;
        my $og   = $ffi->can('buffer')->( [ (0) x ( $outputs * $n ) ], $format, \@keep );
        my $ig   = $#keep;
        my @call = (
            $ffi->can('buffer')->( $value,   $format, \@keep ),
            $ffi->can('buffer')->( $std_dev, $format, \@keep ),
            @{$ints}, undef, $ov, $os, $on, $og
        );
        my $detail = Math::RiceMath::Activity::FFI::Detail->new;
        $ffi->can('check')->( $native->call( @call, $detail ), $detail );
        my @v = unpack $format . '*', $keep[$iv];
        my @s = unpack $format . '*', $keep[$is];
        my @k = unpack 'l*', $keep[$in];
        my @g = unpack $format . '*', $keep[$ig];
        return result(
            {   fname   => $fname,
                names   => $names,
                outputs => $outputs,
                n       => $n,
                v       => \@v,
                s       => \@s,
                k       => \@k,
                g       => \@g
            }
        );
    };
}

sub result {
    my ($in) = @_;
    my ( $fname,    $names, $outputs, $n ) = @{$in}{qw(fname names outputs n)};
    my ( $v,        $s,     $k,       $g ) = @{$in}{qw(v s k g)};
    my ( @warnings, %unavailable );
    for my $o ( 0 .. $outputs - 1 ) {
        my $note = $k->[$o];
        next if !$note;
        my $kind = $note % 256;
        my $pos  = int( $note / 256 ) - 1;
        if ( $kind == 1 ) {
            my $w
                = "near_limit: $fname: input $names->[$pos] is within 2 standard deviations of its limit";
            push @warnings, $w if !grep { $_ eq $w } @warnings;
        }
        else {
            $unavailable{$o}
                = "unavailable: the rule of the formula changes near input $names->[$pos]";
        }
    }
    carp $_ for @warnings;
    my @grad = map { [ @{$g}[ $_ * $n .. $_ * $n + $n - 1 ] ] } 0 .. $outputs - 1;
    my $many = $outputs > 1;
    return {
        value       => $many ? [ @{$v} ] : $v->[0],
        std_dev     => $many ? [ @{$s} ] : $s->[0],
        gradient    => $many ? \@grad    : $grad[0],
        warnings    => \@warnings,
        unavailable => \%unavailable,
    };
}

1;
__END__

=head1 NAME

Math::RiceMath::Activity::Uncertain - internal support for records with a standard deviation

=head1 DESCRIPTION

Internal helper; use L<Math::RiceMath::Activity>.

=cut
