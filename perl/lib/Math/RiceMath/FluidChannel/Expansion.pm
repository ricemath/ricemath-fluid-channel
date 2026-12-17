package Math::RiceMath::FluidChannel::Expansion;
use 5.020;
use strict;
use warnings;
use Exporter                          qw(import);
use Math::RiceMath::FluidChannel      ();
use Math::RiceMath::FluidChannel::FFI ();

our $VERSION = 'v0.1.1';
our @EXPORT_OK;

my @section = qw(bottom_width side_slope bank_height left_width right_width depth);
my @grains  = qw(sediment_density water_density grain_diameter g);
my %args    = (
    ( map { ( "parabola_$_" => [qw(c depth)] ) } qw(area wetted_perimeter top_width) ),
    parabola_hydraulic_radius => [qw(c depth)],
    (   map { ( "compound_$_" => \@section ) }
            qw(flow_area wetted_perimeter top_width hydraulic_radius)
    ),
    ( map { ( "compound_conveyance_$_" => [ @section, qw(n_main n_plain k) ] ) } qw(dcm scm) ),
    shields_parameter     => [ 'shear_stress',                    @grains ],
    critical_shear_stress => [ 'critical_shields',                @grains ],
    bedload_mpm           => [ qw(shear_stress critical_shields), @grains ],
    bedload_eb            => [ qw(shear_stress critical_shields), @grains, 'viscosity' ],
);

for my $base ( sort keys %args ) {
    for my $suffix ( q{}, '_f32' ) {
        push @EXPORT_OK, my $name = $base . $suffix;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only the fixed function table names.
        *{ __PACKAGE__ . "::$name" }
            = Math::RiceMath::FluidChannel::FFI::make_function( "rm_fluidchannel_$name",
            $args{$base}, $suffix );
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::FluidChannel::Expansion - Parabolic and compound sections and bed load

=head1 DESCRIPTION

This module calls the expansion functions of the C library. Arguments are
positional numbers in one consistent unit set (SI for the sediment functions).
C<@s> is bottom width, side slope, bank height, left and right floodplain width.
C<@g> is sediment density, water density, grain diameter and g. Nothing is
exported by default. Each function has a C<_f32> twin. Errors are thrown as the
objects of L<Math::RiceMath::FluidChannel::Error>.

=head1 FUNCTIONS

    parabola_area($c, $depth)              parabola_top_width($c, $depth)
    parabola_wetted_perimeter($c, $depth)  parabola_hydraulic_radius($c, $depth)
    compound_flow_area(@s, $depth)         compound_top_width(@s, $depth)
    compound_wetted_perimeter(@s, $depth)  compound_hydraulic_radius(@s, $depth)
    compound_conveyance_dcm(@s, $depth, $n_main, $n_plain, $k)
    compound_conveyance_scm(@s, $depth, $n_main, $n_plain, $k)
    shields_parameter($shear_stress, @g)
    critical_shear_stress($critical_shields, @g)
    bedload_mpm($shear_stress, $critical_shields, @g)
    bedload_eb($shear_stress, $critical_shields, @g, $viscosity)

=cut
