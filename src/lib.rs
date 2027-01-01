//! Open-channel hydraulics for `f32` and `f64`: section geometry, critical flow, uniform flow
//! and normal depth (Manning, Chezy), specific energy and alternate depths, the hydraulic
//! jump, gradually varied flow (direct step and standard step), weirs and culverts under
//! outlet control.
//!
//! The sections are the rectangle, the symmetric trapezoid, the triangle and the circle (a
//! pipe that flows part full), as [`Section`]. Every function returns a value or an
//! [`Error`]; the inverse functions (critical depth, normal depth, alternate and sequent
//! depths, the standard step) use a small bracketing solver inside the crate. The functions
//! are generic over the sealed trait [`Float`].
//!
//! The crate is unit-neutral: give the inputs of one call in one consistent set of units (for
//! example SI: m, m^2, m^3/s, m/s^2). The gravitational acceleration `g` and the unit factor
//! `k` of Manning's equation (1 in SI, 1.486 in US customary units) are inputs. Roughness
//! coefficients and weir coefficients are inputs of the caller: the crate holds no table.
//!
//! All flow functions and culvert types are available at the crate root and through their
//! modules, for example `ricemath_fluid_channel::critical_depth`.
//!
//! Root imports are available for every flow calculation and culvert type:
//!
//! ```
//! use ricemath_fluid_channel::{
//!     manning_discharge, critical_slope, normal_depth, chezy_normal_depth,
//!     specific_energy, alternate_depth, sequent_depth, jump_head_loss, gvf_slope,
//!     direct_step_length, standard_step_depth, v_notch_weir_discharge,
//!     rectangular_weir_head, Barrel, Culvert, culvert_outlet_control_headwater,
//!     MANNING_MAX_DISCHARGE_DEPTH_RATIO,
//! };
//! assert!(MANNING_MAX_DISCHARGE_DEPTH_RATIO > 0.9);
//! ```
//!
//! # Number types
//!
//! Every plain function accepts `f32` or `f64` (the sealed trait [`Float`]). The
//! `f32` type is supported in full: it has its own fixture file and error bounds, and the same
//! relations run in it. A result is not promised to equal the `f64` result; each function
//! documents its units, its range and its errors, and the fixtures hold the bound. Inputs
//! that are out of range give [`Error`], and a result above the largest value of the type is
//! `NoValue`. Citations are in `spec/*.yaml`; a citation with `read: none` means that no
//! source text was read.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform. The
//! crate also depends on `ricemath-core` for shared measured-number types and traits.
//!
//! ```
//! use ricemath_fluid_channel::{Section, critical_depth, flow_area};
//! let s = Section::Trapezoidal { bottom_width: 2.0_f64, side_slope: 1.5 };
//! assert_eq!(flow_area(s, 1.0), Ok(3.5));
//! // The critical depth of 4 m^3/s in a 2 m wide rectangle, g = 8 m/s^2: 2^(1/3) m.
//! let yc = critical_depth(Section::Rectangular { width: 2.0_f64 }, 8.0, 8.0).unwrap();
//! assert!((yc - 1.259_921_049_894_873).abs() < 1e-14);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

#[cfg(all(test, feature = "simd", feature = "std", target_arch = "x86_64"))]
extern crate self as ricemath_fluid_channel;

mod error;
mod float;
mod number;
mod solve;

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod critical;
pub mod culvert;
pub mod energy;
pub mod gvf;
pub mod jump;
pub mod normal;
mod numeric_slope;
pub mod section;
pub mod sediment;
pub mod shapes;
pub mod step;

pub mod uncertain;
pub mod uncertain_flow;
pub mod uncertain_gvf;
pub mod uncertain_sediment;
pub mod uniform;
pub mod weir;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

pub use batch::{
    BatchError, batch_kernel, broad_crested_weir_discharge_batch, rectangular_weir_discharge_batch,
};
pub use critical::{critical_depth, froude_number};
pub use culvert::{
    Barrel, Culvert, culvert_full_flow_discharge, culvert_full_flow_loss,
    culvert_outlet_control_discharge, culvert_outlet_control_headwater,
};
pub use energy::{
    alternate_depth, energy_discharge, max_discharge_at_energy, minimum_specific_energy,
    specific_energy,
};
pub use gvf::{direct_step_length, friction_slope, gvf_slope, profile_class};
pub use jump::{jump_head_loss, sequent_depth, specific_force};
pub use normal::{
    CHEZY_MAX_DISCHARGE_DEPTH_RATIO, MANNING_MAX_DISCHARGE_DEPTH_RATIO, chezy_normal_depth,
    normal_depth,
};
pub use section::{
    Section, centroid_depth, flow_area, hydraulic_radius, top_width, wetted_perimeter,
};

pub use step::{standard_step_depth, standard_step_profile};
pub use uniform::{
    chezy_coefficient, chezy_discharge, critical_slope, manning_discharge, manning_roughness,
    mean_boundary_shear_stress,
};
pub use weir::{
    broad_crested_weir_discharge, rectangular_weir_discharge, rectangular_weir_head,
    trapezoidal_weir_discharge, trapezoidal_weir_head, v_notch_weir_discharge, v_notch_weir_head,
};

pub use critical::{critical_depth_ratio, froude_number_ratio};

pub use culvert::{
    culvert_full_flow_discharge_ratio, culvert_full_flow_loss_ratio,
    culvert_outlet_control_discharge_ratio, culvert_outlet_control_headwater_ratio,
};

pub use energy::{
    alternate_depth_ratio, energy_discharge_ratio, max_discharge_at_energy_ratio,
    minimum_specific_energy_ratio, specific_energy_ratio,
};

pub use gvf::{
    direct_step_length_ratio, friction_slope_ratio, gvf_slope_ratio, profile_class_ratio,
};

pub use jump::{jump_head_loss_ratio, sequent_depth_ratio, specific_force_ratio};

pub use normal::{chezy_normal_depth_ratio, normal_depth_ratio};

pub use section::{
    centroid_depth_ratio, flow_area_ratio, hydraulic_radius_ratio, top_width_ratio,
    wetted_perimeter_ratio,
};

pub use sediment::{
    bedload_eb_ratio, bedload_mpm_ratio, critical_shear_stress_ratio, shields_parameter_ratio,
};

pub use shapes::{
    compound_conveyance_dcm_ratio, compound_conveyance_scm_ratio, compound_flow_area_ratio,
    compound_hydraulic_radius_ratio, compound_top_width_ratio, compound_wetted_perimeter_ratio,
    parabola_area_ratio, parabola_hydraulic_radius_ratio, parabola_top_width_ratio,
    parabola_wetted_perimeter_ratio,
};

pub use step::standard_step_depth_ratio;

pub use uniform::{
    chezy_coefficient_ratio, chezy_discharge_ratio, critical_slope_ratio, manning_discharge_ratio,
    manning_roughness_ratio, mean_boundary_shear_stress_ratio,
};

pub use weir::{
    broad_crested_weir_discharge_ratio, rectangular_weir_discharge_ratio,
    rectangular_weir_head_ratio, trapezoidal_weir_discharge_ratio, trapezoidal_weir_head_ratio,
    v_notch_weir_discharge_ratio, v_notch_weir_head_ratio,
};

/// The crate version, from `Cargo.toml`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_fluid_channel::VERSION.split('.').count(), 3);
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
