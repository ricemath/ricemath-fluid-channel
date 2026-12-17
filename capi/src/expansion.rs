//! C exports of the parabola, compound and sediment functions.
//!
//! They are declared in `include/ricemath_fluidchannel_expansion.h`, apart from the main header,
//! so the function set that the other bindings mirror is unchanged. Errors follow the main header.
//! A compound section is given as five scalars, so no new C struct is needed.

use super::{Fail, RmFluidchannelErrorDetail, finish, not_null, run};
use ricemath_fluid_channel::{sediment, shapes};

/// The compound functions with the section given as scalars.
mod flat {
    use ricemath_fluid_channel::shapes::{self, Compound};
    use ricemath_fluid_channel::{Error, Float};

    macro_rules! geometry {
        ($($name:ident),+) => {$(
            pub(super) fn $name<T: Float>(
                bottom_width: T, side_slope: T, bank_height: T, left_width: T, right_width: T, depth: T,
            ) -> Result<T, Error> {
                let c = Compound { bottom_width, side_slope, bank_height, left_width, right_width };
                shapes::$name(&c, depth)
            }
        )+};
    }
    macro_rules! conveyance {
        ($($name:ident),+) => {$(
            pub(super) fn $name<T: Float>(
                bottom_width: T, side_slope: T, bank_height: T, left_width: T, right_width: T,
                depth: T, n_main: T, n_plain: T, k: T,
            ) -> Result<T, Error> {
                let c = Compound { bottom_width, side_slope, bank_height, left_width, right_width };
                shapes::$name(&c, depth, n_main, n_plain, k)
            }
        )+};
    }
    geometry!(
        compound_flow_area,
        compound_wetted_perimeter,
        compound_top_width,
        compound_hydraulic_radius
    );
    conveyance!(compound_conveyance_dcm, compound_conveyance_scm);
}

numbers! { "Parabola flow area.", rm_fluidchannel_parabola_area, rm_fluidchannel_parabola_area_f32, shapes::parabola_area, c, depth }
numbers! { "Parabola wetted perimeter.", rm_fluidchannel_parabola_wetted_perimeter, rm_fluidchannel_parabola_wetted_perimeter_f32, shapes::parabola_wetted_perimeter, c, depth }
numbers! { "Parabola top width.", rm_fluidchannel_parabola_top_width, rm_fluidchannel_parabola_top_width_f32, shapes::parabola_top_width, c, depth }
numbers! { "Parabola hydraulic radius.", rm_fluidchannel_parabola_hydraulic_radius, rm_fluidchannel_parabola_hydraulic_radius_f32, shapes::parabola_hydraulic_radius, c, depth }
numbers! { "Compound flow area.", rm_fluidchannel_compound_flow_area, rm_fluidchannel_compound_flow_area_f32, flat::compound_flow_area, bottom_width, side_slope, bank_height, left_width, right_width, depth }
numbers! { "Compound wetted perimeter.", rm_fluidchannel_compound_wetted_perimeter, rm_fluidchannel_compound_wetted_perimeter_f32, flat::compound_wetted_perimeter, bottom_width, side_slope, bank_height, left_width, right_width, depth }
numbers! { "Compound top width.", rm_fluidchannel_compound_top_width, rm_fluidchannel_compound_top_width_f32, flat::compound_top_width, bottom_width, side_slope, bank_height, left_width, right_width, depth }
numbers! { "Compound hydraulic radius.", rm_fluidchannel_compound_hydraulic_radius, rm_fluidchannel_compound_hydraulic_radius_f32, flat::compound_hydraulic_radius, bottom_width, side_slope, bank_height, left_width, right_width, depth }
numbers! { "Compound conveyance, divided-channel method.", rm_fluidchannel_compound_conveyance_dcm, rm_fluidchannel_compound_conveyance_dcm_f32, flat::compound_conveyance_dcm, bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k }
numbers! { "Compound conveyance, single-channel method.", rm_fluidchannel_compound_conveyance_scm, rm_fluidchannel_compound_conveyance_scm_f32, flat::compound_conveyance_scm, bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k }
numbers! { "Shields parameter.", rm_fluidchannel_shields_parameter, rm_fluidchannel_shields_parameter_f32, sediment::shields_parameter, shear_stress, sediment_density, water_density, grain_diameter, g }
numbers! { "Shear stress at incipient motion.", rm_fluidchannel_critical_shear_stress, rm_fluidchannel_critical_shear_stress_f32, sediment::critical_shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g }
numbers! { "Bed load, Meyer-Peter Mueller.", rm_fluidchannel_bedload_mpm, rm_fluidchannel_bedload_mpm_f32, sediment::bedload_mpm, shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g }
numbers! { "Bed load, Einstein-Brown.", rm_fluidchannel_bedload_eb, rm_fluidchannel_bedload_eb_f32, sediment::bedload_eb, shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity }
