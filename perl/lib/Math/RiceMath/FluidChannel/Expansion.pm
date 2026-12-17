package Math::RiceMath::FluidChannel::Expansion;
use 5.020;
use strict;
use warnings;
use Exporter                          qw(import);
use Math::RiceMath::FluidChannel      ();
use Math::RiceMath::FluidChannel::FFI ();

our $VERSION = 'v0.1.1';
our @EXPORT_OK;

my @functions = (
    [qw(parabola_area c depth)],
    [qw(parabola_wetted_perimeter c depth)],
    [qw(parabola_top_width c depth)],
    [qw(parabola_hydraulic_radius c depth)],
    [qw(compound_flow_area bottom_width side_slope bank_height left_width right_width depth)],
    [   qw(compound_wetted_perimeter bottom_width side_slope bank_height left_width right_width depth)
    ],
    [qw(compound_top_width bottom_width side_slope bank_height left_width right_width depth)],
    [   qw(compound_hydraulic_radius bottom_width side_slope bank_height left_width right_width depth)
    ],
    [   qw(compound_conveyance_dcm bottom_width side_slope bank_height left_width right_width depth n_main n_plain k)
    ],
    [   qw(compound_conveyance_scm bottom_width side_slope bank_height left_width right_width depth n_main n_plain k)
    ],
    [qw(shields_parameter shear_stress sediment_density water_density grain_diameter g)],
    [qw(critical_shear_stress critical_shields sediment_density water_density grain_diameter g)],
    [qw(bedload_mpm shear_stress critical_shields sediment_density water_density grain_diameter g)],
    [   qw(bedload_eb shear_stress critical_shields sediment_density water_density grain_diameter g viscosity)
    ],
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

Math::RiceMath::FluidChannel::Expansion - Parabolic and compound sections and bed load

=head1 SYNOPSIS

    use Math::RiceMath::FluidChannel::Expansion qw(parabola_area);
    my $area = parabola_area( 1.5, 4 );

=head1 DESCRIPTION

This module calls the expansion functions of the C library. Arguments are
positional numbers in one consistent unit set (SI for the sediment functions).
A compound section is five numbers: bottom width, side slope, bank height, left
and right floodplain width. The module exports nothing by default. Each function
has a single precision twin with the suffix C<_f32>. Errors are thrown as the
objects of L<Math::RiceMath::FluidChannel::Error>.

=head1 FUNCTIONS

=head2 parabola_area

    my $value = parabola_area($c, $depth);

=head2 parabola_wetted_perimeter

    my $value = parabola_wetted_perimeter($c, $depth);

=head2 parabola_top_width

    my $value = parabola_top_width($c, $depth);

=head2 parabola_hydraulic_radius

    my $value = parabola_hydraulic_radius($c, $depth);

=head2 compound_flow_area

    my $value = compound_flow_area($bottom_width, $side_slope, $bank_height, $left_width, $right_width, $depth);

=head2 compound_wetted_perimeter

    my $value = compound_wetted_perimeter($bottom_width, $side_slope, $bank_height, $left_width, $right_width, $depth);

=head2 compound_top_width

    my $value = compound_top_width($bottom_width, $side_slope, $bank_height, $left_width, $right_width, $depth);

=head2 compound_hydraulic_radius

    my $value = compound_hydraulic_radius($bottom_width, $side_slope, $bank_height, $left_width, $right_width, $depth);

=head2 compound_conveyance_dcm

    my $value = compound_conveyance_dcm($bottom_width, $side_slope, $bank_height, $left_width, $right_width, $depth, $n_main, $n_plain, $k);

=head2 compound_conveyance_scm

    my $value = compound_conveyance_scm($bottom_width, $side_slope, $bank_height, $left_width, $right_width, $depth, $n_main, $n_plain, $k);

=head2 shields_parameter

    my $value = shields_parameter($shear_stress, $sediment_density, $water_density, $grain_diameter, $g);

=head2 critical_shear_stress

    my $value = critical_shear_stress($critical_shields, $sediment_density, $water_density, $grain_diameter, $g);

=head2 bedload_mpm

    my $value = bedload_mpm($shear_stress, $critical_shields, $sediment_density, $water_density, $grain_diameter, $g);

=head2 bedload_eb

    my $value = bedload_eb($shear_stress, $critical_shields, $sediment_density, $water_density, $grain_diameter, $g, $viscosity);

=head1 SEE ALSO

L<Math::RiceMath::FluidChannel>

=cut
