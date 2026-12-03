package Math::RiceMath::Activity;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Activity - activity coefficient models over the ricemath C library

=head1 SYNOPSIS

    use Math::RiceMath::Activity;
    print $Math::RiceMath::Activity::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath activity crate with
L<FFI::Platypus>. Later releases add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
