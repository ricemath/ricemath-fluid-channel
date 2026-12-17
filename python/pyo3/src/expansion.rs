//! The expansion functions (parabola, compound section, sediment) of the pyo3 module, with the
//! names and parameter order of `pyrmathfluidchannel._expansion`. A compound section is passed as
//! five floats. Each name has an `_f32` twin; the GIL is released around the core call.

use pyo3::prelude::*;
use ricemath_fluid_channel::sediment;
use ricemath_fluid_channel::shapes::{self, Compound};

use crate::to_pyerr;

/// Functions with scalars only, over a core module.
macro_rules! scalar_fn {
    ($($f:ident, $f32:ident = $module:ident::$core:ident($($arg:ident),+);)+) => {$(
        scalar_fn!(@one $f, f64, $module::$core, $($arg),+);
        scalar_fn!(@one $f32, f32, $module::$core, $($arg),+);
    )+};
    (@one $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = concat!("Compute `", stringify!($core), "` in caller-supplied consistent units.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $f(py: Python<'_>, $($arg: $t),+) -> PyResult<$t> {
            py.detach(|| $module::$core($($arg),+))
                .map_err(|e| to_pyerr(py, &e, &[$(stringify!($arg),)+ "out"]))
        }
    };
}

/// Compound-section functions: five section floats, the depth, then the listed scalars.
macro_rules! compound_fn {
    ($($f:ident, $f32:ident = $core:ident($($arg:ident),*);)+) => {$(
        compound_fn!(@one $f, f64, $core, $($arg),*);
        compound_fn!(@one $f32, f32, $core, $($arg),*);
    )+};
    (@one $f:ident, $t:ty, $core:ident, $($arg:ident),*) => {
        #[doc = concat!("Compute `", stringify!($core), "` in caller-supplied consistent units.")]
        #[pyfunction]
        #[pyo3(signature = (*args))]
        fn $f(py: Python<'_>, args: Vec<$t>) -> PyResult<$t> {
            const NAMES: &[&str] = &[
                "bottom_width", "side_slope", "bank_height", "left_width", "right_width",
                "depth", $(stringify!($arg),)* "out",
            ];
            if args.len() + 1 != NAMES.len() {
                return Err(pyo3::exceptions::PyTypeError::new_err(format!(
                    "{} takes {} arguments ({} given)",
                    stringify!($f),
                    NAMES.len() - 1,
                    args.len()
                )));
            }
            let c = Compound {
                bottom_width: args[0],
                side_slope: args[1],
                bank_height: args[2],
                left_width: args[3],
                right_width: args[4],
            };
            let mut rest = args.iter().copied().skip(5);
            let depth = rest.next().unwrap_or_default();
            $(let $arg = rest.next().unwrap_or_default();)*
            py.detach(|| shapes::$core(&c, depth $(, $arg)*))
                .map_err(|e| to_pyerr(py, &e, NAMES))
        }
    };
}

scalar_fn! {
    parabola_area, parabola_area_f32 = shapes::parabola_area(c, depth);
    parabola_wetted_perimeter, parabola_wetted_perimeter_f32 =
        shapes::parabola_wetted_perimeter(c, depth);
    parabola_top_width, parabola_top_width_f32 = shapes::parabola_top_width(c, depth);
    parabola_hydraulic_radius, parabola_hydraulic_radius_f32 =
        shapes::parabola_hydraulic_radius(c, depth);
    shields_parameter, shields_parameter_f32 = sediment::shields_parameter(
        shear_stress, sediment_density, water_density, grain_diameter, g);
    critical_shear_stress, critical_shear_stress_f32 = sediment::critical_shear_stress(
        critical_shields, sediment_density, water_density, grain_diameter, g);
    bedload_mpm, bedload_mpm_f32 = sediment::bedload_mpm(
        shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g);
    bedload_eb, bedload_eb_f32 = sediment::bedload_eb(
        shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g,
        viscosity);
}

compound_fn! {
    compound_flow_area, compound_flow_area_f32 = compound_flow_area();
    compound_wetted_perimeter, compound_wetted_perimeter_f32 = compound_wetted_perimeter();
    compound_top_width, compound_top_width_f32 = compound_top_width();
    compound_hydraulic_radius, compound_hydraulic_radius_f32 = compound_hydraulic_radius();
    compound_conveyance_dcm, compound_conveyance_dcm_f32 =
        compound_conveyance_dcm(n_main, n_plain, k);
    compound_conveyance_scm, compound_conveyance_scm_f32 =
        compound_conveyance_scm(n_main, n_plain, k);
}

/// Add each function to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),+ $(,)?) => {$(
            module.add_function(wrap_pyfunction!($f, module)?)?;
        )+};
    }
    add!(
        parabola_area,
        parabola_area_f32,
        parabola_wetted_perimeter,
        parabola_wetted_perimeter_f32,
        parabola_top_width,
        parabola_top_width_f32,
        parabola_hydraulic_radius,
        parabola_hydraulic_radius_f32,
        shields_parameter,
        shields_parameter_f32,
        critical_shear_stress,
        critical_shear_stress_f32,
        bedload_mpm,
        bedload_mpm_f32,
        bedload_eb,
        bedload_eb_f32,
        compound_flow_area,
        compound_flow_area_f32,
        compound_wetted_perimeter,
        compound_wetted_perimeter_f32,
        compound_top_width,
        compound_top_width_f32,
        compound_hydraulic_radius,
        compound_hydraulic_radius_f32,
        compound_conveyance_dcm,
        compound_conveyance_dcm_f32,
        compound_conveyance_scm,
        compound_conveyance_scm_f32,
    );
    Ok(())
}
