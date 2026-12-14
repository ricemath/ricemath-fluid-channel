package main;

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use English    qw(-no_match_vars);
use File::Find qw(find);
use FindBin    qw($Bin);

# Load at run time so perl -c works when this optional test dependency is absent.
require Test2::V0;
Test2::V0->import;

my $dist = "$Bin/..";
chdir $dist or croak "Cannot enter $dist: $OS_ERROR";

# Given the distribution, when loaded, then the module is available.
require Math::RiceMath::FluidChannel;
pass('module loads');

# Given the manifest, when compared with the tree, then both list the same files.
sub check_manifest {
    open my $manifest, '<', 'MANIFEST' or croak "Cannot read MANIFEST: $OS_ERROR";
    my @listed;
    while ( my $line = <$manifest> ) {
        chomp $line;
        my ($name) = split /\s+/xms, $line;
        next if !defined $name || $name =~ m{\A(?:MY)?META[.](?:yml|json)\z}xms;
        push @listed, $name;
    }
    close $manifest or croak "Cannot close MANIFEST: $OS_ERROR";
    my @files;
    find(
        {   no_chdir => 1,
            wanted   => sub {
                return if !-f $File::Find::name;
                my $name = $File::Find::name;
                $name =~ s{\A[.]/}{}xms;
                return if $name =~ m{\A(?:blib/|Math-RiceMath-FluidChannel-[^/]+/)}xms;
                return if $name =~ m{\A(?:MY)?META[.](?:yml|json)\z}xms;
                return if $name =~ m{\AMakefile(?:[.]old)?\z}xms;
                return if $name eq 'pm_to_blib';
                return if $name =~ m{\AMath-RiceMath-FluidChannel-[^/]+[.]tar[.]gz\z}xms;
                push @files, $name;
            },
        },
        '.',
    );
    is( [ sort @listed ], [ sort @files ], 'MANIFEST lists every file exactly once' );
    for my $file (@listed) {
        ok( -f $file, "$file exists" );
    }

    return;
}
check_manifest();

# Given Cargo.toml, when versions are compared, then the Perl version matches.
sub check_cargo_version {
    return if !-f '../Cargo.toml';
    open my $cargo, '<', '../Cargo.toml' or croak "Cannot read Cargo.toml: $OS_ERROR";
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ m{\Aversion\s*=\s*"([^"]+)"}xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo or croak "Cannot close Cargo.toml: $OS_ERROR";
    ok( defined $version, 'Cargo version found' );
    my $perl_version = $Math::RiceMath::FluidChannel::VERSION;
    $perl_version =~ s/\Av//xms;
    is( $perl_version, $version, 'version matches Cargo.toml' );
    return;
}
check_cargo_version();
is( scalar @Math::RiceMath::FluidChannel::EXPORT_OK, 80, 'part 3 function exports' );

done_testing();

1;
