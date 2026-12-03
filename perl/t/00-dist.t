use strict;
use warnings;
use Test2::V0;
use File::Find;

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            ( my $p = $_ ) =~ s{\A(?:\./)?(?:perl/)?}{}xms;
            $on_disk{$p} = 1;
        },
    },
    -d 'perl' ? 'perl' : '.',
);
open my $mh, '<', ( -d 'perl' ? 'perl/MANIFEST' : 'MANIFEST' ) or die "MANIFEST: $!";
my %listed = map { chomp; ( $_ => 1 ) } grep { /\S/xms } <$mh>;
close $mh or die "close: $!";

my @unlisted = grep { !$listed{$_} } sort keys %on_disk;
my @missing  = grep { !$on_disk{$_} } sort keys %listed;
is( \@unlisted, [], 'every file of perl/ is in MANIFEST' );
is( \@missing,  [], 'every MANIFEST line exists' );

my $root = -d 'perl' ? '.' : '..';
open my $ch, '<', "$root/Cargo.toml" or die "Cargo.toml: $!";
my $cargo_version;
while ( my $line = <$ch> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) { $cargo_version = $1; last }
}
close $ch or die "close: $!";

require_ok('Math::RiceMath::Activity');
is( $Math::RiceMath::Activity::VERSION, $cargo_version, 'VERSION equals Cargo.toml' );

done_testing;
