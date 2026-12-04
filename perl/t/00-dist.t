use 5.020;
use strict;
use warnings;

use English qw(-no_match_vars);
use File::Find qw(find);
use FindBin qw($Bin);
use Test2::V0;

my $dist = "$Bin/..";
chdir $dist or die "Cannot enter $dist: $OS_ERROR";

# Given the distribution, when loaded, then the module is available.
require Math::RiceMath::FluidChannel;
pass('module loads');

# Given the manifest, when compared with the tree, then both list the same files.
open my $manifest, '<', 'MANIFEST' or die "Cannot read MANIFEST: $OS_ERROR";
my @listed;
while ( my $line = <$manifest> ) {
    chomp $line;
    push @listed, $line;
}
close $manifest or die "Cannot close MANIFEST: $OS_ERROR";
my @files;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $name = $File::Find::name;
            $name =~ s{\A[.]/}{}xms;
            push @files, $name;
        },
    },
    '.',
);
is( [ sort @listed ], [ sort @files ], 'MANIFEST lists every file exactly once' );
for my $file (@listed) {
    ok( -f $file, "$file exists" );
}

# Given Cargo.toml, when versions are compared, then the Perl version matches.
open my $cargo, '<', '../Cargo.toml' or die "Cannot read Cargo.toml: $OS_ERROR";
my $version;
while ( my $line = <$cargo> ) {
    if ( $line =~ m{\Aversion\s*=\s*"([^"]+)"}xms ) {
        $version = $1;
        last;
    }
}
close $cargo or die "Cannot close Cargo.toml: $OS_ERROR";
ok( defined $version, 'Cargo version found' );
is( $Math::RiceMath::FluidChannel::VERSION, $version, 'version matches Cargo.toml' );
is( \@Math::RiceMath::FluidChannel::EXPORT_OK, [], 'no function exports yet' );

done_testing;
