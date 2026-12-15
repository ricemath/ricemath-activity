package main;

use strict;
use warnings;
use Carp qw(croak);
use File::Find;
use ExtUtils::Manifest qw(maniread);
use version            ();
use Test2::V0;

my $in_perl = -d 'perl';
my $dir     = $in_perl ? 'perl' : q{.};
my $root    = $in_perl ? q{.}   : q{..};

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            ( my $p = $_ ) =~ s{\A(?:\./)?(?:perl/)?}{}xms;
            return if $p =~ m{\AMETA\.(?:yml|json)\z}xms;
            return if $p =~ m{\AMYMETA\.[^/]+\z}xms;
            return if $p =~ m{\AMakefile(?:\.old)?\z}xms;
            return if $p =~ m{\A(?:pm_to_blib|blib/.*)\z}xms;
            $on_disk{$p} = 1;
            return;
        },
    },
    $dir,
);

my %listed = map { $_ => 1 }
    grep { !m{\A(?:META\.(?:yml|json)|MYMETA\.[^/]+)\z}xms }
    keys %{ maniread("$dir/MANIFEST") };

my @unlisted = grep { !$listed{$_} } sort keys %on_disk;
my @missing  = grep { !$on_disk{$_} } sort keys %listed;
is( \@unlisted, [], 'every file of perl/ is in MANIFEST' );
is( \@missing,  [], 'every MANIFEST line exists' );

my $cargo_version;
if ( -f "$root/Cargo.toml" ) {
    open my $ch, '<', "$root/Cargo.toml" or croak "Cargo.toml: $!";
    while ( my $line = <$ch> ) {
        if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) { $cargo_version = $1; last }
    }
    close $ch or croak "close: $!";
}

# Repo-only: the CPAN workflow file. Skipped when the repository root is not present.
sub check_cpan_workflow {
    my ($wf_path) = @_;
    open my $wf, '<', $wf_path or croak "cpan.yml: $!";
    my $yml = do { local $/ = undef; <$wf> };
    close $wf or croak "close: $!";

    # Given cpan.yml, when read, then it triggers on v*, perl-v* and workflow_dispatch.
    ok( $yml =~ m{tags:\s*\[\s*'v\*',\s*'perl-v\*'\s*\]}xms,
        'cpan.yml triggers on v* and perl-v* tags'
    );
    ok( $yml =~ m{^\s+workflow_dispatch:}xms, 'cpan.yml has workflow_dispatch' );

    # Given cpan.yml, when read, then it builds the C library and tests the unpacked tarball.
    my $build_re
        = qr{cargo\s+build\s+--locked\s+--release}xms . qr{\s+-p\s+ricemath-activity-capi}xms;
    ok( $yml =~ $build_re, 'cpan.yml builds ricemath-activity-capi' );
    ok( $yml =~ m{tar\s+-xzf}xms && $yml =~ m{make\s+test}xms,
        'cpan.yml tests the unpacked tarball' );

    # Given cpan.yml, when read, then it checks MetaCPAN for duplicates.
    ok( $yml =~ m{fastapi\.metacpan\.org/v1/release/Math-RiceMath-Activity-}xms,
        'cpan.yml checks MetaCPAN for duplicates' );

    # Given cpan.yml, when read, then cpan-upload runs in environment cpan, on tag pushes only.
    ok( $yml =~ m{environment:\s*cpan}xms, 'cpan.yml uses environment cpan' );
    my ($publish) = $yml =~ m{^[ ]{2}publish:\n(.*?)(?=^[ ]{2}\S|\z)}xms;
    ok( defined $publish && $publish =~ m{github\.event_name\s*==\s*'push'}xms,
        'publish runs only on push events' );
    ok( defined $publish && $publish =~ m{startsWith\(github\.ref,\s*'refs/tags/v'\)}xms,
        'publish runs only on v tags or perl-v tags' );
    ok( defined $publish && $publish =~ m{cpan-upload\s}xms,
        'cpan-upload runs in the publish job' );
    ok( defined $publish && $publish =~ m{environment:\s*cpan}xms,
        'publish job uses environment cpan' );
    return;
}

if ( -f "$root/.github/workflows/cpan.yml" ) {
    check_cpan_workflow("$root/.github/workflows/cpan.yml");
}

ok( lives { require Math::RiceMath::Activity },             'the module loads' );
ok( version::is_strict($Math::RiceMath::Activity::VERSION), 'VERSION is a strict CPAN version' );
if ( defined $cargo_version ) {
    ( my $bare = $Math::RiceMath::Activity::VERSION ) =~ s{\Av}{}xms;
    is( $bare, $cargo_version, 'VERSION equals Cargo.toml' );
}

done_testing;

1;
