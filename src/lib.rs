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
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`section`] and [`critical`] are written. Each other function module
//! holds the description of the functions that a row writes; functions are called by their
//! module path, for example `ricemath_fluid_channel::critical::critical_depth`.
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
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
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
#![forbid(unsafe_code)]

mod error;
mod float;
mod solve;

pub mod critical;
pub mod culvert;
pub mod energy;
pub mod gvf;
pub mod jump;
pub mod normal;
pub mod section;
pub mod step;
pub mod uniform;
pub mod weir;

pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use critical::{critical_depth, froude_number};
pub use section::{
    Section, centroid_depth, flow_area, hydraulic_radius, top_width, wetted_perimeter,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
