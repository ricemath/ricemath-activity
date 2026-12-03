package Math::RiceMath::Activity::Error;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => sub { return $_[0]->{message} }, fallback => 1;

sub throw {
    my ( $class, %fields ) = @_;
    croak bless \%fields, $class;
}

for my $field (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install fixed accessors.
    *{$field} = sub { return $_[0]->{$field} };
}
for my $kind (qw(InvalidInput NoValue NotConverged NullPointer Panic UnknownError LibraryNotFound))
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install fixed exception classes.
    @{ __PACKAGE__ . "::${kind}::ISA" } = (__PACKAGE__);
}
1;
__END__
=head1 NAME

Math::RiceMath::Activity::Error - caller-owned C error details

=head1 DESCRIPTION

Exceptions stringify to their message. Accessors are C status, kind, kind_name,
field, reason, and zero-based C parameter position (undef if absent).
Numeric accessors expected, found, index, expected_value and found_value return
undef unless their detail mask bit is set. C kinds map to subclasses InvalidInput,
NoValue, NotConverged, NullPointer, Panic and UnknownError. LibraryNotFound names
both the environment override and repository fallback. C<throw> accepts named fields.

=cut
