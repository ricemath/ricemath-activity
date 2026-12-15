package main;

use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use File::Find;
use File::Spec;
use File::Temp qw(tempfile);
use Pod::Checker;
use Test2::V0;
use lib "$Bin/../lib";
use Math::RiceMath::Activity;

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "open $path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "close $path: $!";
    return $text;
}

my $dist = File::Spec->rel2abs("$Bin/..");
my $lib  = "$dist/lib";
my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub { push @modules, $File::Find::name if -f && /[.]pm\z/xms; return; },
    },
    $lib,
);

# Given all modules, when Pod::Checker parses them, then no errors or warnings occur.
ok( scalar @modules, 'found modules under lib/' );
for my $path ( sort @modules ) {
    my $messages = q{};
    open my $sink, '>', \$messages or croak "POD diagnostics: $!";
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $path, $sink );
    close $sink or croak "close diagnostics: $!";
    is( $checker->num_errors,   0, "$path has no POD errors" );
    is( $checker->num_warnings, 0, "$path has no POD warnings" );
    diag($messages) if $checker->num_errors || $checker->num_warnings;
}

# Given the main POD, when checked, then standard sections and all exports have text.
my $text = read_text("$lib/Math/RiceMath/Activity.pm");
my ($pod) = $text =~ / ^__END__ \s* \n (.*) /xms;
$pod //= q{};
my @required = (
    qw(NAME VERSION SYNOPSIS DESCRIPTION INSTALLATION EXPORTS FUNCTIONS ERRORS),
    'NUMBER TYPES AND ACCURACY',
    'SEE ALSO', 'SUPPORT', 'AUTHOR', 'COPYRIGHT AND LICENSE'
);
my @headings = $pod =~ /^=head1[ ]([^\n]+)$/xmsg;
is( \@headings, \@required, '13 CPAN sections in order' );
like( $pod, qr{https://justanyone[.]com}xms, 'copyright holder home page' );

for my $name (@Math::RiceMath::Activity::EXPORT_OK) {
    my ($body) = $pod =~ /^=head2[ ]\Q$name\E\n(.*?)(?=^=head[12]|^=cut|\z)/xms;
    ok( defined $body && $body =~ /\S/xms, "$name has a non-empty head2 section" );
}

# Given the release history, when read, then it includes the module version.
my $changes = "$dist/Changes";
ok( -f $changes, 'Changes is included' );
( my $version = $Math::RiceMath::Activity::VERSION ) =~ s/\Av//xms;
like(
    -f $changes ? read_text($changes) : q{},
    qr{(?<![\d.])v?\Q$version\E(?![\d.])}xms,
    'Changes names the current version'
);

# Given the SYNOPSIS, when executed with Perl, then it prints calculation results.
my ($synopsis) = $pod =~ /^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1|\z)/xms;
my $code       = join "\n", map {s/^[ ]{4}//xmsr}
    grep {/^[ ]{4}/xms} split /\n/xms, $synopsis // q{};
like( $code, qr/use[ ]strict;/xms,                         'SYNOPSIS enables strict' );
like( $code, qr/use[ ]warnings;/xms,                       'SYNOPSIS enables warnings' );
like( $code, qr/use[ ]Math::RiceMath::Activity[ ]qw\(/xms, 'SYNOPSIS imports functions' );
unlike(
    $code,
    qr/\$ (?:Math::RiceMath::Activity::)? VERSION\b/xms,
    'SYNOPSIS does not just print VERSION'
);
my $native = eval { Math::RiceMath::Activity::FFI::find_library() };
my $error  = $@;
my $bare
    = !defined $native
    && !length( $ENV{RICEMATH_ACTIVITY_LIB} // q{} )
    && ref $error
    && $error->isa('Math::RiceMath::Activity::Error::LibraryNotFound');
ok( defined $native || $bare, 'library discovered or absent on a bare machine' );
SKIP: {
    skip 'no native library on this machine', 2 if $bare;
    my ( $script, $path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$script} $code, "\n" or croak "write SYNOPSIS: $!";
    close $script or croak "close SYNOPSIS: $!";
    open my $child, '-|', $^X, "-I$lib", $path or croak "execute SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$child> };
    my $closed = close $child;
    ok( $closed, 'SYNOPSIS exits zero' );
    like( $output // q{}, qr/\d/xms, 'SYNOPSIS prints numeric results' );
}

done_testing;

1;
