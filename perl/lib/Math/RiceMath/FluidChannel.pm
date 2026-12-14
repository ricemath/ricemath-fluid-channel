package Math::RiceMath::FluidChannel;
use 5.020;
use strict;
use warnings;
use Exporter                          qw(import);
use Math::RiceMath::FluidChannel::FFI ();
our $VERSION = 'v0.1.1';
use File::Basename qw(dirname);
use File::Spec     ();
my $root = File::Spec->rel2abs(__FILE__);
$root = dirname($root) for 1 .. 5;

sub library_names {
    my ($os) = @_;
    return qw(ricemath_fluid_channel_capi.dll libricemath_fluid_channel_capi.dll)
        if $os eq 'MSWin32';
    return 'libricemath_fluid_channel_capi.dylib' if $os eq 'darwin';
    return 'libricemath_fluid_channel_capi.so';
}

sub _first_library {
    my ( $names, @dirs ) = @_;
    for my $dir (@dirs) {
        next if !defined $dir || ref $dir || $dir eq q{};
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return File::Spec->rel2abs($path) if -f $path;
        }
    }
    return;
}

sub _alien_library {
    my ($names) = @_;
    my $path = eval {
        require Alien::RiceMath;
        my @paths = Alien::RiceMath->can('dynamic_libs') ? Alien::RiceMath->dynamic_libs() : ();
        my ($file) = grep { defined $_ && !ref $_ && -f $_ } @paths;
        if ( defined $file ) { File::Spec->rel2abs($file) }
        else {
            my $dir = Alien::RiceMath->dist_dir();
            _first_library( $names, $dir, File::Spec->catdir( $dir, 'lib' ) );
        }
    };
    return $path;
}

sub _check_library {
    my $path = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_fluid_channel_capi' );
    };
    return defined $path && -f $path ? File::Spec->rel2abs($path) : undef;
}

sub library_path {
    my @names    = library_names($^O);
    my $override = $ENV{RICEMATH_FLUID_CHANNEL_LIB};
    if ( defined $override && length $override ) {
        return File::Spec->rel2abs($override) if -f $override;
        return _missing_library( \@names, $override );
    }
    my $path = _alien_library( \@names );
    return $path if defined $path;
    $path = _first_library(
        \@names,
        map {
            ref $_ ? () : File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-FluidChannel) )
        } @INC
    );
    return $path if defined $path;
    $path = _check_library();
    return $path if defined $path;
    my @vars      = $^O eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    my $separator = $^O eq 'MSWin32' ? qr/;/xms : qr/:/xms;
    my @dirs      = map { split $separator, $ENV{$_} // q{} } @vars;
    $path = _first_library( \@names, @dirs, qw(/usr/local/lib /usr/lib /opt/homebrew/lib) );
    return $path if defined $path;
    $path = _first_library( \@names, File::Spec->catdir( $root, qw(target release) ) );
    return $path if defined $path;
    return _missing_library( \@names, '(unset)' );
}

sub _missing_library {
    my ( $names, $override ) = @_;
    return Math::RiceMath::FluidChannel::Error::LibraryNotFound->throw(
              message => 'Library not found: RICEMATH_FLUID_CHANNEL_LIB='
            . $override
            . '; expected '
            . join( ', ', @{$names} )
            . '; repository fallback target/release; get the C library from '
            . 'https://github.com/ricemath/ricemath-fluid-channel/releases' );
}

our @EXPORT_OK;
my @functions = (
    [qw(normal_depth section discharge n slope k)],
    [qw(chezy_normal_depth section discharge c slope)],
    [qw(culvert_full_flow_loss culvert discharge k g)],
    [qw(culvert_outlet_control_headwater culvert discharge k g outlet_depth slope)],
    [qw(flow_area section depth)],
    [qw(wetted_perimeter section depth)],
    [qw(top_width section depth)],
    [qw(hydraulic_radius section depth)],
    [qw(centroid_depth section depth)],
    [qw(froude_number section depth discharge g)],
    [qw(critical_depth section discharge g)],
    [qw(specific_energy section depth discharge g)],
    [qw(alternate_depth section depth discharge g)],
    [qw(specific_force section depth discharge g)],
    [qw(sequent_depth section depth discharge g)],
    [qw(jump_head_loss section depth discharge g)],
    [qw(culvert_full_flow_discharge culvert loss k g)],
    [qw(culvert_outlet_control_discharge culvert headwater k g outlet_depth slope)],
    [qw(minimum_specific_energy section discharge g)],
    [qw(energy_discharge section depth energy g)],
    [qw(max_discharge_at_energy section energy g)],
    [qw(friction_slope section depth discharge n k)],
    [qw(gvf_slope section depth discharge n slope k g)],
    [qw(direct_step_length section discharge n slope k g depths steps)],
    [qw(profile_class section depth discharge n slope k g)],
    [qw(standard_step_depth section discharge n slope k g depth dx)],
    [qw(standard_step_profile section reach depth stations depths)],
    [qw(manning_discharge section depth n slope k)],
    [qw(chezy_discharge section depth c slope)],
    [qw(critical_slope section discharge n k g)],
    [qw(manning_roughness section depth discharge slope k)],
    [qw(chezy_coefficient section depth discharge slope)],
    [qw(mean_boundary_shear_stress section depth slope density g)],
    [qw(rectangular_weir_discharge width head cd g)],
    [qw(v_notch_weir_discharge angle head cd g)],
    [qw(broad_crested_weir_discharge width head cd g)],
    [qw(rectangular_weir_head width discharge cd g)],
    [qw(trapezoidal_weir_discharge width side_slope head cd g)],
    [qw(trapezoidal_weir_head width side_slope discharge cd g)],
    [qw(v_notch_weir_head angle discharge cd g)],
);
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only the fixed function table names.
    for my $row (@functions) {
        my ( $base, @args ) = @{$row};
        for my $suffix ( q{}, '_f32' ) {
            push @EXPORT_OK, my $name = $base . $suffix;
            *{ __PACKAGE__ . "::$name" }
                = Math::RiceMath::FluidChannel::FFI::make_function( "rm_fluidchannel_$base$suffix",
                \@args, $suffix );
        }
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::FluidChannel - Open-channel hydraulics through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidChannel qw(flow_area);
    my $area = flow_area({ kind => 0, width => 3 }, 1);

=head1 DESCRIPTION

Functions take positional arguments. Section and culvert arguments are hash
references with C fields. Scalar functions return a scalar. Section kind: 0 rectangle,
1 trapezoid, 2 triangle, 3 circle. Culvert barrel: 0 circle, 1 box. Use consistent
units; g and k are caller inputs. Each _f32 twin uses single precision.
Set RICEMATH_FLUID_CHANNEL_LIB to the native library file to select it explicitly.
A missing explicit file raises LibraryNotFound. An empty override uses discovery.
The loader then checks optional Alien::RiceMath (dynamic_libs or dist_dir), installed distribution
share directories under each entry in @INC, optional FFI::CheckLib, system search
paths, and the repository target/release directory, in that order.
Linux uses .so, macOS uses .dylib, and Windows uses .dll.
Get the C library from L<https://github.com/ricemath/ricemath-fluid-channel/releases>.
Neither optional discovery module is required.

=head1 FUNCTIONS

    normal_depth / normal_depth_f32 (section, discharge, n, slope, k)
    chezy_normal_depth / chezy_normal_depth_f32 (section, discharge, c, slope)
    culvert_full_flow_loss / culvert_full_flow_loss_f32 (culvert, discharge, k, g)
    culvert_outlet_control_headwater / culvert_outlet_control_headwater_f32 (culvert, discharge, k, g, outlet_depth, slope)
    flow_area / flow_area_f32 (section, depth)
    wetted_perimeter / wetted_perimeter_f32 (section, depth)
    top_width / top_width_f32 (section, depth)
    hydraulic_radius / hydraulic_radius_f32 (section, depth)
    centroid_depth / centroid_depth_f32 (section, depth)
    froude_number / froude_number_f32 (section, depth, discharge, g)
    critical_depth / critical_depth_f32 (section, discharge, g)
    specific_energy / specific_energy_f32 (section, depth, discharge, g)
    alternate_depth / alternate_depth_f32 (section, depth, discharge, g)
    specific_force / specific_force_f32 (section, depth, discharge, g)
    sequent_depth / sequent_depth_f32 (section, depth, discharge, g)
    jump_head_loss / jump_head_loss_f32 (section, depth, discharge, g)
    culvert_full_flow_discharge / culvert_full_flow_discharge_f32 (culvert, loss, k, g)
    culvert_outlet_control_discharge / culvert_outlet_control_discharge_f32 (culvert, headwater, k, g, outlet_depth, slope)
    minimum_specific_energy / minimum_specific_energy_f32 (section, discharge, g)
    energy_discharge / energy_discharge_f32 (section, depth, energy, g)
    max_discharge_at_energy / max_discharge_at_energy_f32 (section, energy, g)

    friction_slope / friction_slope_f32 (section, depth, discharge, n, k)
    gvf_slope / gvf_slope_f32 (section, depth, discharge, n, slope, k, g)
    direct_step_length / direct_step_length_f32 (section, discharge, n, slope, k, g, depths, steps)
    profile_class / profile_class_f32 (section, depth, discharge, n, slope, k, g)
    standard_step_depth / standard_step_depth_f32 (section, discharge, n, slope, k, g, depth, dx)
    standard_step_profile / standard_step_profile_f32 (section, reach, depth, stations, depths)
    manning_discharge / manning_discharge_f32 (section, depth, n, slope, k)
    chezy_discharge / chezy_discharge_f32 (section, depth, c, slope)
    critical_slope / critical_slope_f32 (section, discharge, n, k, g)
    manning_roughness / manning_roughness_f32 (section, depth, discharge, slope, k)
    chezy_coefficient / chezy_coefficient_f32 (section, depth, discharge, slope)
    mean_boundary_shear_stress / mean_boundary_shear_stress_f32 (section, depth, slope, density, g)
    rectangular_weir_discharge / rectangular_weir_discharge_f32 (width, head, cd, g)
    v_notch_weir_discharge / v_notch_weir_discharge_f32 (angle, head, cd, g)
    broad_crested_weir_discharge / broad_crested_weir_discharge_f32 (width, head, cd, g)
    rectangular_weir_head / rectangular_weir_head_f32 (width, discharge, cd, g)
    trapezoidal_weir_discharge / trapezoidal_weir_discharge_f32 (width, side_slope, head, cd, g)
    trapezoidal_weir_head / trapezoidal_weir_head_f32 (width, side_slope, discharge, cd, g)
    v_notch_weir_head / v_notch_weir_head_f32 (angle, discharge, cd, g)

Direct-step depths is a two-element array reference; steps is an unsigned 32-bit integer.
Standard-step depth takes the scalar Rust arguments and packs the C reach internally.
Standard-step profile takes a reach hash (discharge, n, slope, k, g), a start depth,
a stations array reference and a mutable depths array reference of the same length.
It writes depths in place and returns 1; on an error earlier depths remain written.
Profile class returns 0..11 for M1 M2 M3 S1 S2 S3 C1 C3 H2 H3 A2 A3 respectively.

=head1 ERRORS

Nonzero C status throws a Math::RiceMath::FluidChannel::Error subclass:
InvalidInput, OutOfRange, NoValue, NoConvergence, NullPointer, Panic or
UnknownError. LibraryNotFound names the override and default library paths.
See L<Math::RiceMath::FluidChannel::Error> for detail accessors. Each call owns
its error detail; a later call cannot overwrite an earlier exception.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
