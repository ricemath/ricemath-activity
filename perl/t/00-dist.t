package main;

use strict;
use warnings;
use Carp qw(croak);
use File::Find;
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
            $on_disk{$p} = 1;
            return;
        },
    },
    $dir,
);

open my $mh, '<', "$dir/MANIFEST" or croak "MANIFEST: $!";
my @lines = grep {/\S/xms} <$mh>;
close $mh or croak "close: $!";
chomp @lines;
my %listed = map { $_ => 1 } @lines;

my @unlisted = grep { !$listed{$_} } sort keys %on_disk;
my @missing  = grep { !$on_disk{$_} } sort keys %listed;
is( \@unlisted, [], 'every file of perl/ is in MANIFEST' );
is( \@missing,  [], 'every MANIFEST line exists' );

open my $ch, '<', "$root/Cargo.toml" or croak "Cargo.toml: $!";
my $cargo_version;
while ( my $line = <$ch> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) { $cargo_version = $1; last }
}
close $ch or croak "close: $!";

ok( lives { require Math::RiceMath::Activity }, 'the module loads' );
is( $Math::RiceMath::Activity::VERSION, $cargo_version, 'VERSION equals Cargo.toml' );

done_testing;

1;
