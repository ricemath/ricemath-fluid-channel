package Math::RiceMath::FluidChannel;
use 5.020;
use strict;
use warnings;
use Exporter                          qw(import);
use Math::RiceMath::FluidChannel::FFI ();
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @functions = (
    [ 'normal_depth',       'rm_fluidchannel_normal_depth', [qw(section discharge n slope k)] ],
    [ 'chezy_normal_depth', 'rm_fluidchannel_chezy_normal_depth', [qw(section discharge c slope)] ],
    [   'culvert_full_flow_loss', 'rm_fluidchannel_culvert_full_flow_loss',
        [qw(culvert discharge k g)]
    ],
    [   'culvert_outlet_control_headwater',
        'rm_fluidchannel_culvert_outlet_control_headwater',
        [qw(culvert discharge k g outlet_depth slope)]
    ],
    [ 'flow_area',        'rm_fluidchannel_flow_area',        [qw(section depth)] ],
    [ 'wetted_perimeter', 'rm_fluidchannel_wetted_perimeter', [qw(section depth)] ],
    [ 'top_width',        'rm_fluidchannel_top_width',        [qw(section depth)] ],
    [ 'hydraulic_radius', 'rm_fluidchannel_hydraulic_radius', [qw(section depth)] ],
    [ 'centroid_depth',   'rm_fluidchannel_centroid_depth',   [qw(section depth)] ],
    [ 'froude_number',    'rm_fluidchannel_froude_number',    [qw(section depth discharge g)] ],
    [ 'critical_depth',   'rm_fluidchannel_critical_depth',   [qw(section discharge g)] ],
    [ 'specific_energy',  'rm_fluidchannel_specific_energy',  [qw(section depth discharge g)] ],
    [ 'alternate_depth',  'rm_fluidchannel_alternate_depth',  [qw(section depth discharge g)] ],
    [ 'specific_force',   'rm_fluidchannel_specific_force',   [qw(section depth discharge g)] ],
    [ 'sequent_depth',    'rm_fluidchannel_sequent_depth',    [qw(section depth discharge g)] ],
    [ 'jump_head_loss',   'rm_fluidchannel_jump_head_loss',   [qw(section depth discharge g)] ],
    [   'culvert_full_flow_discharge', 'rm_fluidchannel_culvert_full_flow_discharge',
        [qw(culvert loss k g)]
    ],
    [   'culvert_outlet_control_discharge',
        'rm_fluidchannel_culvert_outlet_control_discharge',
        [qw(culvert headwater k g outlet_depth slope)]
    ],
    [   'minimum_specific_energy', 'rm_fluidchannel_minimum_specific_energy',
        [qw(section discharge g)]
    ],
    [ 'energy_discharge', 'rm_fluidchannel_energy_discharge', [qw(section depth energy g)] ],
    [   'max_discharge_at_energy', 'rm_fluidchannel_max_discharge_at_energy', [qw(section energy g)]
    ],
);
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only the fixed function table names.
    for my $row (@functions) {
        my ( $base, $cname, $args ) = @{$row};
        for my $suffix ( q{}, '_f32' ) {
            my $name = $base . $suffix;
            push @EXPORT_OK, $name;
            *{ __PACKAGE__ . "::$name" }
                = Math::RiceMath::FluidChannel::FFI::bind( $cname . $suffix, $args, $suffix );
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

Functions take positional arguments and return a scalar. The first argument is
a hash reference with C section or culvert fields. Section kind: 0 rectangle,
1 trapezoid, 2 triangle, 3 circle. Culvert barrel: 0 circle, 1 box. Use consistent
units; g and k are caller inputs. Each _f32 twin uses single precision.
Set RICEMATH_FLUID_CHANNEL_LIB to override the repository release library.

=head1 FUNCTIONS

=over

=item normal_depth(section, discharge, n, slope, k)

normal_depth_f32 takes the same arguments in single precision.

=item chezy_normal_depth(section, discharge, c, slope)

chezy_normal_depth_f32 takes the same arguments in single precision.

=item culvert_full_flow_loss(culvert, discharge, k, g)

culvert_full_flow_loss_f32 takes the same arguments in single precision.

=item culvert_outlet_control_headwater(culvert, discharge, k, g, outlet_depth, slope)

culvert_outlet_control_headwater_f32 takes the same arguments in single precision.

=item flow_area(section, depth)

flow_area_f32 takes the same arguments in single precision.

=item wetted_perimeter(section, depth)

wetted_perimeter_f32 takes the same arguments in single precision.

=item top_width(section, depth)

top_width_f32 takes the same arguments in single precision.

=item hydraulic_radius(section, depth)

hydraulic_radius_f32 takes the same arguments in single precision.

=item centroid_depth(section, depth)

centroid_depth_f32 takes the same arguments in single precision.

=item froude_number(section, depth, discharge, g)

froude_number_f32 takes the same arguments in single precision.

=item critical_depth(section, discharge, g)

critical_depth_f32 takes the same arguments in single precision.

=item specific_energy(section, depth, discharge, g)

specific_energy_f32 takes the same arguments in single precision.

=item alternate_depth(section, depth, discharge, g)

alternate_depth_f32 takes the same arguments in single precision.

=item specific_force(section, depth, discharge, g)

specific_force_f32 takes the same arguments in single precision.

=item sequent_depth(section, depth, discharge, g)

sequent_depth_f32 takes the same arguments in single precision.

=item jump_head_loss(section, depth, discharge, g)

jump_head_loss_f32 takes the same arguments in single precision.

=item culvert_full_flow_discharge(culvert, loss, k, g)

culvert_full_flow_discharge_f32 takes the same arguments in single precision.

=item culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope)

culvert_outlet_control_discharge_f32 takes the same arguments in single precision.

=item minimum_specific_energy(section, discharge, g)

minimum_specific_energy_f32 takes the same arguments in single precision.

=item energy_discharge(section, depth, energy, g)

energy_discharge_f32 takes the same arguments in single precision.

=item max_discharge_at_energy(section, energy, g)

max_discharge_at_energy_f32 takes the same arguments in single precision.

=back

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
