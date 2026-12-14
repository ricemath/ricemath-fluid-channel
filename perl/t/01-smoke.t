package main;
use 5.020;
use strict;
use warnings;
use File::Spec                   ();
use File::Temp                   qw(tempdir);
use version                      ();
use Math::RiceMath::FluidChannel ();
require Test2::V0;
Test2::V0->import;

# Given the CPAN release, when parsed, then its version uses strict dotted syntax.
ok( version::is_strict($Math::RiceMath::FluidChannel::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::FluidChannel::VERSION, 'v0.1.1', 'release version' );

# Given each supported system, when named, then the native suffix and DLL alternatives match.
for my $case (
    [ 'linux',   ['libricemath_fluid_channel_capi.so'] ],
    [ 'darwin',  ['libricemath_fluid_channel_capi.dylib'] ],
    [ 'MSWin32', [ 'ricemath_fluid_channel_capi.dll', 'libricemath_fluid_channel_capi.dll' ] ],
    )
{
    is( [ Math::RiceMath::FluidChannel::library_names( $case->[0] ) ], $case->[1], $case->[0] );
}

# Given a missing explicit override, when resolved, then discovery fails immediately with help.
my $temp = tempdir( CLEANUP => 1 );
{
    local $ENV{RICEMATH_FLUID_CHANNEL_LIB} = File::Spec->catfile( $temp, 'missing' );
    my $error = dies( sub { Math::RiceMath::FluidChannel::FFI::library_path() } );
    isa_ok( $error, ['Math::RiceMath::FluidChannel::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_FLUID_CHANNEL_LIB/xms, 'override named' );
    like( "$error", qr{https://github.com/ricemath/ricemath-fluid-channel/releases}xms,
        'archive URL' );
}

# Given an available library, when core public functions run, then geometry agrees with a rectangle.
SKIP: {
    my $path = eval { Math::RiceMath::FluidChannel::FFI::library_path() };
    if ( !$path ) {
        diag('Native library is not installed; loader tests still ran.');
        skip( 'native library is not installed', 3 );
    }
    my $section = { kind => 0, width => 3 };
    is( Math::RiceMath::FluidChannel::flow_area( $section, 2 ),        6, 'flow area' );
    is( Math::RiceMath::FluidChannel::wetted_perimeter( $section, 2 ), 7, 'wetted perimeter' );
    is( Math::RiceMath::FluidChannel::top_width( $section, 2 ),        3, 'top width' );
}
done_testing();
1;
