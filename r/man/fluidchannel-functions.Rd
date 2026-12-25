\name{fluidchannel-functions}
\alias{fluidchannel-functions}
\alias{manning_discharge}
\alias{chezy_discharge}
\alias{critical_slope}
\alias{normal_depth}
\alias{chezy_normal_depth}
\alias{friction_slope}
\alias{gvf_slope}
\alias{standard_step_depth}
\alias{direct_step_length}
\alias{culvert_full_flow_loss}
\alias{culvert_outlet_control_headwater}
\alias{flow_area}
\alias{wetted_perimeter}
\alias{top_width}
\alias{hydraulic_radius}
\alias{centroid_depth}
\alias{froude_number}
\alias{critical_depth}
\alias{specific_energy}
\alias{alternate_depth}
\alias{specific_force}
\alias{sequent_depth}
\alias{jump_head_loss}
\alias{rectangular_weir_discharge}
\alias{v_notch_weir_discharge}
\alias{broad_crested_weir_discharge}
\alias{rectangular_weir_head}
\alias{culvert_full_flow_discharge}
\alias{culvert_outlet_control_discharge}
\alias{minimum_specific_energy}
\alias{energy_discharge}
\alias{max_discharge_at_energy}
\alias{profile_class}
\alias{standard_step_profile}
\alias{manning_roughness}
\alias{chezy_coefficient}
\alias{mean_boundary_shear_stress}
\alias{trapezoidal_weir_discharge}
\alias{trapezoidal_weir_head}
\alias{v_notch_weir_head}
\alias{parabola_area}
\alias{parabola_wetted_perimeter}
\alias{parabola_top_width}
\alias{parabola_hydraulic_radius}
\alias{compound_flow_area}
\alias{compound_wetted_perimeter}
\alias{compound_top_width}
\alias{compound_hydraulic_radius}
\alias{compound_conveyance_dcm}
\alias{compound_conveyance_scm}
\alias{shields_parameter}
\alias{critical_shear_stress}
\alias{bedload_mpm}
\alias{bedload_eb}
\title{Open-channel water functions}
\description{Each function calls the ricemath fluid channel C library. Every function takes the argument \code{single}: when \code{TRUE} the C library works in single precision. The plain words, inputs, units and result of each function are on the R page of the library.}
\usage{
manning_discharge(section, depth, n, slope, k, single = FALSE)
chezy_discharge(section, depth, c, slope, single = FALSE)
critical_slope(section, discharge, n, k, g, single = FALSE)
normal_depth(section, discharge, n, slope, k, single = FALSE)
chezy_normal_depth(section, discharge, c, slope, single = FALSE)
friction_slope(section, depth, discharge, n, k, single = FALSE)
gvf_slope(section, depth, discharge, n, slope, k, g, single = FALSE)
standard_step_depth(section, reach, depth, dx, single = FALSE)
direct_step_length(section, reach, depth_start, depth_end, steps, single = FALSE)
culvert_full_flow_loss(culvert, discharge, k, g, single = FALSE)
culvert_outlet_control_headwater(culvert, discharge, k, g, outlet_depth, slope, single = FALSE)
flow_area(section, depth, single = FALSE)
wetted_perimeter(section, depth, single = FALSE)
top_width(section, depth, single = FALSE)
hydraulic_radius(section, depth, single = FALSE)
centroid_depth(section, depth, single = FALSE)
froude_number(section, depth, discharge, g, single = FALSE)
critical_depth(section, discharge, g, single = FALSE)
specific_energy(section, depth, discharge, g, single = FALSE)
alternate_depth(section, depth, discharge, g, single = FALSE)
specific_force(section, depth, discharge, g, single = FALSE)
sequent_depth(section, depth, discharge, g, single = FALSE)
jump_head_loss(section, depth, discharge, g, single = FALSE)
rectangular_weir_discharge(width, head, cd, g, single = FALSE)
v_notch_weir_discharge(angle, head, cd, g, single = FALSE)
broad_crested_weir_discharge(width, head, cd, g, single = FALSE)
rectangular_weir_head(width, discharge, cd, g, single = FALSE)
culvert_full_flow_discharge(culvert, loss, k, g, single = FALSE)
culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope, single = FALSE)
minimum_specific_energy(section, discharge, g, single = FALSE)
energy_discharge(section, depth, energy, g, single = FALSE)
max_discharge_at_energy(section, energy, g, single = FALSE)
profile_class(section, depth, discharge, n, slope, k, g, single = FALSE)
standard_step_profile(section, reach, depth, stations, single = FALSE)
manning_roughness(section, depth, discharge, slope, k, single = FALSE)
chezy_coefficient(section, depth, discharge, slope, single = FALSE)
mean_boundary_shear_stress(section, depth, slope, density, g, single = FALSE)
trapezoidal_weir_discharge(width, side_slope, head, cd, g, single = FALSE)
trapezoidal_weir_head(width, side_slope, discharge, cd, g, single = FALSE)
v_notch_weir_head(angle, discharge, cd, g, single = FALSE)
parabola_area(c, depth, single = FALSE)
parabola_wetted_perimeter(c, depth, single = FALSE)
parabola_top_width(c, depth, single = FALSE)
parabola_hydraulic_radius(c, depth, single = FALSE)
compound_flow_area(bottom_width, side_slope, bank_height, left_width, right_width, depth, single = FALSE)
compound_wetted_perimeter(bottom_width, side_slope, bank_height, left_width, right_width, depth, single = FALSE)
compound_top_width(bottom_width, side_slope, bank_height, left_width, right_width, depth, single = FALSE)
compound_hydraulic_radius(bottom_width, side_slope, bank_height, left_width, right_width, depth, single = FALSE)
compound_conveyance_dcm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, single = FALSE)
compound_conveyance_scm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, single = FALSE)
shields_parameter(shear_stress, sediment_density, water_density, grain_diameter, g, single = FALSE)
critical_shear_stress(critical_shields, sediment_density, water_density, grain_diameter, g, single = FALSE)
bedload_mpm(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, single = FALSE)
bedload_eb(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity, single = FALSE)
}
\arguments{
  \item{angle}{A number; see the R page of the library for its unit.}
  \item{bank_height}{A number; see the R page of the library for its unit.}
  \item{bottom_width}{A number; see the R page of the library for its unit.}
  \item{c}{A number; see the R page of the library for its unit.}
  \item{cd}{A number; see the R page of the library for its unit.}
  \item{critical_shields}{A number; see the R page of the library for its unit.}
  \item{culvert}{A list made by the \code{culvert} helper functions of this package.}
  \item{density}{A number; see the R page of the library for its unit.}
  \item{depth}{A number; see the R page of the library for its unit.}
  \item{depth_end}{A number; see the R page of the library for its unit.}
  \item{depth_start}{A number; see the R page of the library for its unit.}
  \item{discharge}{A number; see the R page of the library for its unit.}
  \item{dx}{A number; see the R page of the library for its unit.}
  \item{energy}{A number; see the R page of the library for its unit.}
  \item{g}{A number; see the R page of the library for its unit.}
  \item{grain_diameter}{A number; see the R page of the library for its unit.}
  \item{head}{A number; see the R page of the library for its unit.}
  \item{headwater}{A number; see the R page of the library for its unit.}
  \item{k}{A number; see the R page of the library for its unit.}
  \item{left_width}{A number; see the R page of the library for its unit.}
  \item{loss}{A number; see the R page of the library for its unit.}
  \item{n}{A number; see the R page of the library for its unit.}
  \item{n_main}{A number; see the R page of the library for its unit.}
  \item{n_plain}{A number; see the R page of the library for its unit.}
  \item{outlet_depth}{A number; see the R page of the library for its unit.}
  \item{reach}{A list made by the \code{reach} helper functions of this package.}
  \item{right_width}{A number; see the R page of the library for its unit.}
  \item{section}{A list made by the \code{section} helper functions of this package.}
  \item{sediment_density}{A number; see the R page of the library for its unit.}
  \item{shear_stress}{A number; see the R page of the library for its unit.}
  \item{side_slope}{A number; see the R page of the library for its unit.}
  \item{single}{\code{TRUE} to compute in single precision.}
  \item{slope}{A number; see the R page of the library for its unit.}
  \item{stations}{Numeric vector of distances along the channel.}
  \item{steps}{A number; see the R page of the library for its unit.}
  \item{viscosity}{A number; see the R page of the library for its unit.}
  \item{water_density}{A number; see the R page of the library for its unit.}
  \item{width}{A number; see the R page of the library for its unit.}
}
\value{A number (a vector for \code{standard_step_profile}). A function stops with an error of class \code{fluidchannel_error} when the C library rejects the input.}
\examples{
flow_area(section_rectangular(width = 3), depth = 1)
}
