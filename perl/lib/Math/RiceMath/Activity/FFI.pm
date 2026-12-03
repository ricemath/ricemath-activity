package Math::RiceMath::Activity::FFI;
## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to this internal loader.
package Math::RiceMath::Activity::FFI::Detail;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
        double expected_value double found_value),
    'string(32)'  => 'field',
    'string(128)' => 'reason'
);

package Math::RiceMath::Activity::FFI::Nrtl;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    qw(size_t n opaque a size_t a_len opaque b size_t b_len
        opaque e size_t e_len opaque f size_t f_len opaque alpha size_t alpha_len)
);

package Math::RiceMath::Activity::FFI::Regular;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(qw(opaque v size_t v_len opaque delta size_t delta_len));

package Math::RiceMath::Activity::FFI;
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Activity::Error;
my $ffi;
my @classes = qw(UnknownError InvalidInput NoValue NotConverged NullPointer Panic UnknownError);

sub library {
    return $ffi if $ffi;
    my $suffix   = $^O eq 'darwin' ? 'dylib' : 'so';
    my $fallback = File::Spec->rel2abs(
        File::Spec->catfile(
            dirname(__FILE__), ('..') x 5,
            'target', 'release',
            "libricemath_activity_capi.$suffix"
        )
    );
    my $override = $ENV{RICEMATH_ACTIVITY_LIB};
    my $path     = defined $override ? $override : $fallback;
    if ( !-f $path ) {
        Math::RiceMath::Activity::Error::LibraryNotFound->throw(
                  message => 'Library not found: RICEMATH_ACTIVITY_LIB='
                . ( defined $override ? $override : '(unset)' )
                . "; fallback=$fallback" );
    }
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $ffi = $loaded;
    return $ffi;
}

sub buffer {
    my ( $values, $format, $keep ) = @_;
    push @{$keep}, pack( $format . '*', @{$values} );

    # Even empty C slices require a nonnull address.
    $keep->[-1] = "\0" if !length $keep->[-1];
    my ($pointer) = scalar_to_buffer( $keep->[-1] );
    return $pointer;
}

sub check {
    my ( $status, $detail ) = @_;
    return if !$status;
    my $kind = $status % 256;
    my $name
        = library()->function( 'rm_activity_error_kind_name', ['sint32'], 'string' )->call($kind);
    my %fields = (
        status    => $status,
        kind      => $kind,
        kind_name => $name,
        position  => $status >= 256 ? int( $status / 256 ) - 1 : undef,
        field     => unpack( 'Z*', $detail->field ),
        reason    => unpack( 'Z*', $detail->reason )
    );
    my $bit = 1;
    for my $key (qw(expected found index expected_value found_value)) {
        $fields{$key} = $detail->set & $bit ? $detail->$key : undef;
        $bit *= 2;
    }
    $fields{message} = "$name: $fields{field}: $fields{reason}";
    my $class = $classes[$kind] // 'UnknownError';
    "Math::RiceMath::Activity::Error::$class"->throw(%fields);
    return;
}

sub model_record {
    my ( $family, $first, $parameters, $format, $keep ) = @_;
    if ( $family eq 'regular' ) {
        return Math::RiceMath::Activity::FFI::Regular->new(
            v         => buffer( $first, $format, $keep ),
            v_len     => scalar @{$first},
            delta     => buffer( $parameters, $format, $keep ),
            delta_len => scalar @{$parameters}
        );
    }
    my $model = Math::RiceMath::Activity::FFI::Nrtl->new( n => $first->{n} );
    for my $key (qw(a b e f alpha)) {
        my $v = $key eq 'alpha' ? $parameters : ( $first->{$key} // [] );
        $model->$key( buffer( $v, $format, $keep ) );
        my $len = "${key}_len";
        $model->$len( scalar @{$v} );
    }
    return $model;
}

sub binding {
    my ( $name, $family, $scalar, $pair, $f32 ) = @_;
    my $type  = $f32                ? 'float'         : 'double';
    my @types = $family eq 'binary' ? ( ($type) x 3 ) : ( 'opaque', $type, 'opaque', 'size_t' );
    push @types, 'opaque', 'size_t' if $family eq 'nrtl' && !$scalar;
    push @types, 'opaque';
    push @types, 'size_t' if $family ne 'binary' && !$scalar;
    push @types, 'record(Math::RiceMath::Activity::FFI::Detail)*';
    my $native;
    return sub {
        $native //= library()->function( "rm_activity_$name", \@types, 'sint32' );
        my @args = @_;
        my ( @keep, @call );
        my $format = $f32 ? 'f' : 'd';
        my ( $out, $work, $work_buffer );
        if ( $family eq 'binary' ) { @call = @args; $out = [ (0) x ( $pair ? 2 : 1 ) ] }
        else {
            my ( $first, $parameters, $t, $x, @tail ) = @args;
            my $model = model_record( $family, $first, $parameters, $format, \@keep );
            $work = shift @tail if $family eq 'nrtl' && !$scalar;
            @call = ( 0, $t, buffer( $x, $format, \@keep ), scalar @{$x} );

            # Keep the record alive until the native call returns.
            push @keep, ${$model};
            ( $call[0] ) = scalar_to_buffer( $keep[-1] );
            if ( defined $work ) {
                push @call, buffer( $work, 'd', \@keep ), scalar @{$work};
                $work_buffer = $#keep;
            }
            $out = $scalar ? [0] : shift @tail;
        }
        push @call, buffer( $out, $format, \@keep );
        my $output_buffer = $#keep;
        push @call, scalar @{$out} if $family ne 'binary' && !$scalar;
        my $detail = Math::RiceMath::Activity::FFI::Detail->new;
        check( $native->call( @call, $detail ), $detail );
        @{$out}  = unpack( $format . '*', $keep[$output_buffer] );
        @{$work} = unpack( 'd*',          $keep[$work_buffer] ) if defined $work;
        return $scalar ? $out->[0] : $out;
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Activity::FFI - internal native loader and ABI records

=head1 DESCRIPTION

Uses RICEMATH_ACTIVITY_LIB when set; otherwise the repository release library.
Records follow the C header, with a separate detail record for every call.
This module is internal. Use L<Math::RiceMath::Activity>.

=cut
