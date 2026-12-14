package main;
use 5.020;
use strict;
use warnings;
use Carp                         qw(croak);
use English                      qw(-no_match_vars);
use File::Path                   qw(make_path);
use File::Spec                   ();
use File::Temp                   qw(tempdir);
use version                      ();
use Math::RiceMath::FluidChannel ();
require Test2::V0;
Test2::V0->import;

# Given the CPAN release, when parsed, then its version uses strict dotted syntax.
ok( version::is_strict($Math::RiceMath::FluidChannel::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::FluidChannel::VERSION, 'v0.1.1', 'release version' );

sub check_platform_names {

    # Given each supported system, when named, then the native suffix and DLL alternatives match.
    for my $case (
        [ 'linux',   ['libricemath_fluid_channel_capi.so'] ],
        [ 'darwin',  ['libricemath_fluid_channel_capi.dylib'] ],
        [ 'MSWin32', [ 'ricemath_fluid_channel_capi.dll', 'libricemath_fluid_channel_capi.dll' ] ],
        )
    {
        is( [ Math::RiceMath::FluidChannel::library_names( $case->[0] ) ], $case->[1], $case->[0] );
    }

    return;
}
check_platform_names();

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

# Given installed discovery routes, when resolved, then the first available route wins.
sub check_discovery_order {
    my @names = Math::RiceMath::FluidChannel::library_names($^O);
    my @dirs  = map { File::Spec->catdir( $temp, $_ ) } qw(alien share system);
    $dirs[1] = File::Spec->catdir( $dirs[1], qw(auto share dist Math-RiceMath-FluidChannel) );
    my @paths;
    for my $dir (@dirs) {
        make_path($dir);
        my $path = File::Spec->catfile( $dir, $names[0] );
        open my $file, '>', $path or croak $OS_ERROR;
        close $file or croak $OS_ERROR;
        push @paths, $path;
    }
    my $alien = mock( 'Alien::RiceMath',
        add => [ dist_dir => sub { return $dirs[0] }, dynamic_libs => sub {return} ] );
    my $check = mock( 'FFI::CheckLib', add => [ find_lib => sub { return $paths[2] } ] );
    local $INC{'Alien/RiceMath.pm'}        = __FILE__;
    local $INC{'FFI/CheckLib.pm'}          = __FILE__;
    local @INC                             = ( File::Spec->catdir( $temp, 'share' ), @INC );
    local $ENV{RICEMATH_FLUID_CHANNEL_LIB} = $paths[2];
    is( Math::RiceMath::FluidChannel::library_path(), $paths[2], 'override before Alien' );
    local $ENV{RICEMATH_FLUID_CHANNEL_LIB} = q{};
    is( Math::RiceMath::FluidChannel::library_path(), $paths[0],
        'empty override uses Alien first' );
    $alien->override( dynamic_libs => sub { return $paths[2] } );
    is( Math::RiceMath::FluidChannel::library_path(), $paths[2], 'Alien dynamic library path' );
    $alien->override( dynamic_libs => sub {return} );
    $alien->override( dist_dir     => sub { return File::Spec->catdir( $temp, 'absent' ) } );
    is( Math::RiceMath::FluidChannel::library_path(), $paths[1], 'share before CheckLib' );
    local @INC = ();
    is( Math::RiceMath::FluidChannel::library_path(), $paths[2], 'CheckLib after share' );
    $check->override( find_lib => sub {return} );
    local $ENV{LD_LIBRARY_PATH}   = $dirs[2];
    local $ENV{DYLD_LIBRARY_PATH} = $dirs[2];
    local $ENV{PATH}              = $dirs[2];
    is( Math::RiceMath::FluidChannel::library_path(), $paths[2], 'core system path scan' );
    $alien->override( dist_dir => sub { croak 'optional Alien failure' } );
    $check->override( find_lib => sub { croak 'optional CheckLib failure' } );
    is( Math::RiceMath::FluidChannel::library_path(),
        $paths[2], 'optional errors permit core scan' );
    return;
}
check_discovery_order();

# Given an available library, when core public functions run, then geometry agrees with a rectangle.
sub check_live_calls {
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
    return;
}
check_live_calls();
done_testing();
1;
