package Math::RiceMath::FluidChannel;
use 5.020;
use strict;
use warnings;
use Exporter                          qw(import);
use Math::RiceMath::FluidChannel::FFI ();
our $VERSION = '0.1.0';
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
);
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only the fixed function table names.
    for my $row (@functions) {
        my ( $base, @args ) = @{$row};
        my $cname = "rm_fluidchannel_$base";
        for my $suffix ( q{}, '_f32' ) {
            my $name = $base . $suffix;
            push @EXPORT_OK, $name;
            *{ __PACKAGE__ . "::$name" }
                = Math::RiceMath::FluidChannel::FFI::make_function( $cname . $suffix,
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

Functions take positional arguments and return a scalar. The first argument is
a hash reference with C section or culvert fields. Section kind: 0 rectangle,
1 trapezoid, 2 triangle, 3 circle. Culvert barrel: 0 circle, 1 box. Use consistent
units; g and k are caller inputs. Each _f32 twin uses single precision.
Set RICEMATH_FLUID_CHANNEL_LIB to override the repository release library.

=head1 FUNCTIONS

=over

=item normal_depth / normal_depth_f32 (section, discharge, n, slope, k)

=item chezy_normal_depth / chezy_normal_depth_f32 (section, discharge, c, slope)

=item culvert_full_flow_loss / culvert_full_flow_loss_f32 (culvert, discharge, k, g)

=item culvert_outlet_control_headwater / culvert_outlet_control_headwater_f32 (culvert, discharge, k, g, outlet_depth, slope)

=item flow_area / flow_area_f32 (section, depth)

=item wetted_perimeter / wetted_perimeter_f32 (section, depth)

=item top_width / top_width_f32 (section, depth)

=item hydraulic_radius / hydraulic_radius_f32 (section, depth)

=item centroid_depth / centroid_depth_f32 (section, depth)

=item froude_number / froude_number_f32 (section, depth, discharge, g)

=item critical_depth / critical_depth_f32 (section, discharge, g)

=item specific_energy / specific_energy_f32 (section, depth, discharge, g)

=item alternate_depth / alternate_depth_f32 (section, depth, discharge, g)

=item specific_force / specific_force_f32 (section, depth, discharge, g)

=item sequent_depth / sequent_depth_f32 (section, depth, discharge, g)

=item jump_head_loss / jump_head_loss_f32 (section, depth, discharge, g)

=item culvert_full_flow_discharge / culvert_full_flow_discharge_f32 (culvert, loss, k, g)

=item culvert_outlet_control_discharge / culvert_outlet_control_discharge_f32 (culvert, headwater, k, g, outlet_depth, slope)

=item minimum_specific_energy / minimum_specific_energy_f32 (section, discharge, g)

=item energy_discharge / energy_discharge_f32 (section, depth, energy, g)

=item max_discharge_at_energy / max_discharge_at_energy_f32 (section, energy, g)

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
