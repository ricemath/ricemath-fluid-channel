//! The public functions of the ctypes package, with the same names, parameter names and f64 and
//! f32 forms. Each function reads its inputs, releases the GIL around the core math, and turns a
//! core error into the exception class of the C status that the ctypes layer raises.
//!
//! The functions are grouped by the C shape of the call (section, culvert, numbers, reach), in the
//! order of the source modules of the core crate.

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PySlice};
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, Section, critical, culvert, energy, gvf, jump, normal, section, step,
    uniform, weir,
};

use crate::to_pyerr;

/// The section of a Python object with the fields of `Section`, read as `$t`. The core conversion
/// result is inside: an unknown kind is a core error, as in the C library.
macro_rules! section_in {
    ($obj:expr, $t:ty) => {{
        let obj = $obj;
        let kind: i32 = obj.getattr("kind")?.extract()?;
        let width: $t = obj.getattr("width")?.extract()?;
        let bottom_width: $t = obj.getattr("bottom_width")?.extract()?;
        let side_slope: $t = obj.getattr("side_slope")?.extract()?;
        let diameter: $t = obj.getattr("diameter")?.extract()?;
        match kind {
            0 => Ok(Section::Rectangular { width }),
            1 => Ok(Section::Trapezoidal {
                bottom_width,
                side_slope,
            }),
            2 => Ok(Section::Triangular { side_slope }),
            3 => Ok(Section::Circular { diameter }),
            _ => Err(Error::InvalidInput {
                name: "kind",
                reason: "must be 0 to 3 (an RM_FLUIDCHANNEL_SECTION_* code)",
            }),
        }
    }};
}

/// The culvert of a Python object with the fields of `Culvert`, read as `$t`.
macro_rules! culvert_in {
    ($obj:expr, $t:ty) => {{
        let obj = $obj;
        let barrel: i32 = obj.getattr("barrel")?.extract()?;
        let diameter: $t = obj.getattr("diameter")?.extract()?;
        let span: $t = obj.getattr("span")?.extract()?;
        let rise: $t = obj.getattr("rise")?.extract()?;
        let length: $t = obj.getattr("length")?.extract()?;
        let n: $t = obj.getattr("n")?.extract()?;
        let entrance_loss: $t = obj.getattr("entrance_loss")?.extract()?;
        match barrel {
            0 => Ok(Barrel::Circular { diameter }),
            1 => Ok(Barrel::Box { span, rise }),
            _ => Err(Error::InvalidInput {
                name: "barrel",
                reason: "must be 0 (circular) or 1 (box)",
            }),
        }
        .map(|barrel| Culvert {
            barrel,
            length,
            n,
            entrance_loss,
        })
    }};
}

/// Functions with a section and scalars: `section_of` then the core call.
macro_rules! section_fn {
    ($($f:ident, $f32:ident = $module:ident::$core:ident($($arg:ident),+);)+) => {$(
        section_fn!(@one $f, f64, $module::$core, $($arg),+);
        section_fn!(@one $f32, f32, $module::$core, $($arg),+);
    )+};
    (@one $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = concat!("Compute `", stringify!($core), "` in caller-supplied consistent units.")]
        #[pyfunction]
        #[pyo3(signature = (section, $($arg),+))]
        fn $f(section: &Bound<'_, PyAny>, $($arg: $t),+) -> PyResult<$t> {
            let py = section.py();
            let shape: Result<Section<$t>, Error> = section_in!(section, $t);
            py.detach(|| shape.and_then(|s| $module::$core(s, $($arg),+)))
                .map_err(|e| to_pyerr(py, &e, &["section", $(stringify!($arg),)+ "out"]))
        }
    };
}

/// Functions with a culvert and scalars.
macro_rules! culvert_fn {
    ($($f:ident, $f32:ident = $module:ident::$core:ident($($arg:ident),+);)+) => {$(
        culvert_fn!(@one $f, f64, $module::$core, $($arg),+);
        culvert_fn!(@one $f32, f32, $module::$core, $($arg),+);
    )+};
    (@one $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = concat!("Compute `", stringify!($core), "` in caller-supplied consistent units.")]
        #[pyfunction]
        #[pyo3(signature = (culvert, $($arg),+))]
        fn $f(culvert: &Bound<'_, PyAny>, $($arg: $t),+) -> PyResult<$t> {
            let py = culvert.py();
            let pipe: Result<Culvert<$t>, Error> = culvert_in!(culvert, $t);
            py.detach(|| pipe.and_then(|c| $module::$core(c, $($arg),+)))
                .map_err(|e| to_pyerr(py, &e, &["culvert", $(stringify!($arg),)+ "out"]))
        }
    };
}

/// Functions with scalars only.
macro_rules! numbers_fn {
    ($($f:ident, $f32:ident = $module:ident::$core:ident($($arg:ident),+);)+) => {$(
        numbers_fn!(@one $f, f64, $module::$core, $($arg),+);
        numbers_fn!(@one $f32, f32, $module::$core, $($arg),+);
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

// Source module order of the core crate: section, critical, energy, jump, uniform, normal, gvf,
// step, weir, culvert.
section_fn! {
    flow_area, flow_area_f32 = section::flow_area(depth);
    wetted_perimeter, wetted_perimeter_f32 = section::wetted_perimeter(depth);
    top_width, top_width_f32 = section::top_width(depth);
    hydraulic_radius, hydraulic_radius_f32 = section::hydraulic_radius(depth);
    centroid_depth, centroid_depth_f32 = section::centroid_depth(depth);
    froude_number, froude_number_f32 = critical::froude_number(depth, discharge, g);
    critical_depth, critical_depth_f32 = critical::critical_depth(discharge, g);
    specific_energy, specific_energy_f32 = energy::specific_energy(depth, discharge, g);
    alternate_depth, alternate_depth_f32 = energy::alternate_depth(depth, discharge, g);
    minimum_specific_energy, minimum_specific_energy_f32 =
        energy::minimum_specific_energy(discharge, g);
    energy_discharge, energy_discharge_f32 = energy::energy_discharge(depth, energy, g);
    max_discharge_at_energy, max_discharge_at_energy_f32 =
        energy::max_discharge_at_energy(energy, g);
    specific_force, specific_force_f32 = jump::specific_force(depth, discharge, g);
    sequent_depth, sequent_depth_f32 = jump::sequent_depth(depth, discharge, g);
    jump_head_loss, jump_head_loss_f32 = jump::jump_head_loss(depth, discharge, g);
    manning_discharge, manning_discharge_f32 = uniform::manning_discharge(depth, n, slope, k);
    chezy_discharge, chezy_discharge_f32 = uniform::chezy_discharge(depth, c, slope);
    critical_slope, critical_slope_f32 = uniform::critical_slope(discharge, n, k, g);
    manning_roughness, manning_roughness_f32 =
        uniform::manning_roughness(depth, discharge, slope, k);
    chezy_coefficient, chezy_coefficient_f32 = uniform::chezy_coefficient(depth, discharge, slope);
    mean_boundary_shear_stress, mean_boundary_shear_stress_f32 =
        uniform::mean_boundary_shear_stress(depth, slope, density, g);
    normal_depth, normal_depth_f32 = normal::normal_depth(discharge, n, slope, k);
    chezy_normal_depth, chezy_normal_depth_f32 = normal::chezy_normal_depth(discharge, c, slope);
    friction_slope, friction_slope_f32 = gvf::friction_slope(depth, discharge, n, k);
    gvf_slope, gvf_slope_f32 = gvf::gvf_slope(depth, discharge, n, slope, k, g);
}

numbers_fn! {
    rectangular_weir_discharge, rectangular_weir_discharge_f32 =
        weir::rectangular_weir_discharge(width, head, cd, g);
    v_notch_weir_discharge, v_notch_weir_discharge_f32 =
        weir::v_notch_weir_discharge(angle, head, cd, g);
    broad_crested_weir_discharge, broad_crested_weir_discharge_f32 =
        weir::broad_crested_weir_discharge(width, head, cd, g);
    rectangular_weir_head, rectangular_weir_head_f32 =
        weir::rectangular_weir_head(width, discharge, cd, g);
    trapezoidal_weir_discharge, trapezoidal_weir_discharge_f32 =
        weir::trapezoidal_weir_discharge(width, side_slope, head, cd, g);
    trapezoidal_weir_head, trapezoidal_weir_head_f32 =
        weir::trapezoidal_weir_head(width, side_slope, discharge, cd, g);
    v_notch_weir_head, v_notch_weir_head_f32 = weir::v_notch_weir_head(angle, discharge, cd, g);
}

culvert_fn! {
    culvert_full_flow_loss, culvert_full_flow_loss_f32 =
        culvert::culvert_full_flow_loss(discharge, k, g);
    culvert_outlet_control_headwater, culvert_outlet_control_headwater_f32 =
        culvert::culvert_outlet_control_headwater(discharge, k, g, outlet_depth, slope);
    culvert_full_flow_discharge, culvert_full_flow_discharge_f32 =
        culvert::culvert_full_flow_discharge(loss, k, g);
    culvert_outlet_control_discharge, culvert_outlet_control_discharge_f32 =
        culvert::culvert_outlet_control_discharge(headwater, k, g, outlet_depth, slope);
}

/// The Python profile index (the C code minus one) of a profile class.
fn profile_index(profile: gvf::Profile) -> Result<f64, Error> {
    use gvf::Profile::{A2, A3, C1, C3, H2, H3, M1, M2, M3, S1, S2, S3};
    [M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3]
        .into_iter()
        .zip(0_u8..)
        .find(|(p, _)| *p == profile)
        .map(|(_, index)| f64::from(index))
        .ok_or(Error::NoValue {
            reason: "profile class has no C code",
        })
}

/// A float slice through the buffer protocol: a buffer of `$t`, a byte buffer of native-endian
/// `$t` values, or else any sequence of numbers.
macro_rules! floats_in {
    ($obj:expr, $t:ty) => {{
        let obj: &Bound<'_, PyAny> = $obj;
        if let Ok(buffer) = PyBuffer::<$t>::get(obj) {
            buffer.to_vec(obj.py())?
        } else if let Ok(buffer) = PyBuffer::<u8>::get(obj) {
            let bytes = buffer.to_vec(obj.py())?;
            let chunks = bytes.chunks_exact(core::mem::size_of::<$t>());
            if !chunks.remainder().is_empty() {
                return Err(PyValueError::new_err(
                    "the byte length is not a multiple of the float size",
                ));
            }
            chunks
                .map(|chunk| chunk.try_into().map(<$t>::from_ne_bytes))
                .collect::<Result<Vec<$t>, _>>()
                .map_err(|_| PyValueError::new_err("bad float bytes"))?
        } else {
            obj.extract::<Vec<$t>>()?
        }
    }};
}

/// The functions of the gvf and step modules that take a reach or a slice, in both forms.
macro_rules! reach_fns {
    ($t:ty, $profile:ident, $step_depth:ident, $direct:ident, $step_profile:ident) => {
        /// Classify the gradually varied flow profile; the result is the profile index.
        #[pyfunction]
        #[pyo3(signature = (section, depth, discharge, n, slope, k, g))]
        fn $profile(
            section: &Bound<'_, PyAny>,
            depth: $t,
            discharge: $t,
            n: $t,
            slope: $t,
            k: $t,
            g: $t,
        ) -> PyResult<f64> {
            let py = section.py();
            let shape: Result<Section<$t>, Error> = section_in!(section, $t);
            py.detach(|| {
                shape
                    .and_then(|s| gvf::profile_class(s, depth, discharge, n, slope, k, g))
                    .and_then(profile_index)
            })
            .map_err(|e| {
                let params = [
                    "section",
                    "depth",
                    "discharge",
                    "n",
                    "slope",
                    "k",
                    "g",
                    "out",
                ];
                to_pyerr(py, &e, &params)
            })
        }

        /// Compute the standard-step depth in length units.
        #[pyfunction]
        #[pyo3(signature = (section, discharge, n, slope, k, g, depth, dx))]
        fn $step_depth(
            section: &Bound<'_, PyAny>,
            discharge: $t,
            n: $t,
            slope: $t,
            k: $t,
            g: $t,
            depth: $t,
            dx: $t,
        ) -> PyResult<$t> {
            let py = section.py();
            let shape: Result<Section<$t>, Error> = section_in!(section, $t);
            py.detach(|| {
                shape.and_then(|s| {
                    step::standard_step_depth(s, discharge, n, slope, k, g, depth, dx)
                })
            })
            .map_err(|e| to_pyerr(py, &e, &["section", "reach", "depth", "dx", "out"]))
        }

        /// Compute the direct-step profile length in length units.
        #[pyfunction]
        #[pyo3(signature = (section, discharge, n, slope, k, g, depths, steps))]
        fn $direct(
            section: &Bound<'_, PyAny>,
            discharge: $t,
            n: $t,
            slope: $t,
            k: $t,
            g: $t,
            depths: [$t; 2],
            steps: u32,
        ) -> PyResult<$t> {
            let py = section.py();
            let shape: Result<Section<$t>, Error> = section_in!(section, $t);
            py.detach(|| {
                shape.and_then(|s| {
                    gvf::direct_step_length(s, discharge, n, slope, k, g, depths, steps)
                })
            })
            .map_err(|e| {
                let params = [
                    "section",
                    "reach",
                    "depth_start",
                    "depth_end",
                    "steps",
                    "out",
                ];
                to_pyerr(py, &e, &params)
            })
        }

        /// Write the depths at the caller stations into `depths`; `stations` is a buffer or a
        /// sequence of numbers. On an error `depths` does not change.
        #[pyfunction]
        #[pyo3(signature = (section, reach, depth, stations, depths))]
        fn $step_profile(
            section: &Bound<'_, PyAny>,
            reach: &Bound<'_, PyAny>,
            depth: $t,
            stations: &Bound<'_, PyAny>,
            depths: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            let py = section.py();
            let shape: Result<Section<$t>, Error> = section_in!(section, $t);
            let flow = step::Reach {
                discharge: reach.getattr("discharge")?.extract::<$t>()?,
                n: reach.getattr("n")?.extract::<$t>()?,
                slope: reach.getattr("slope")?.extract::<$t>()?,
                k: reach.getattr("k")?.extract::<$t>()?,
                g: reach.getattr("g")?.extract::<$t>()?,
            };
            let xs: Vec<$t> = floats_in!(stations, $t);
            let mut out: Vec<$t> = vec![0.0; depths.len()?];
            py.detach(|| {
                shape.and_then(|s| step::standard_step_profile(s, flow, depth, &xs, &mut out))
            })
            .map_err(|e| {
                let params = [
                    "section",
                    "reach",
                    "depth",
                    "stations",
                    "stations_len",
                    "depths_len",
                    "out",
                ];
                to_pyerr(py, &e, &params)
            })?;
            depths.set_item(PySlice::full(py), PyList::new(py, out)?)
        }
    };
}

reach_fns!(
    f64,
    profile_class,
    standard_step_depth,
    direct_step_length,
    standard_step_profile
);
reach_fns!(
    f32,
    profile_class_f32,
    standard_step_depth_f32,
    direct_step_length_f32,
    standard_step_profile_f32
);

/// Add every function to the module, in the order of `FUNCTIONS | PART2_FUNCTIONS` of the
/// ctypes package.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    register_first(module)?;
    register_second(module)
}

/// Add each function to `$module`.
macro_rules! add {
    ($module:ident: $($f:ident),+ $(,)?) => {$(
        $module.add_function(wrap_pyfunction!($f, $module)?)?;
    )+};
}

/// Add the functions of `FUNCTIONS` and the first part of `PART2_FUNCTIONS`.
fn register_first(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module:
        culvert_full_flow_loss,
        culvert_full_flow_loss_f32,
        culvert_outlet_control_headwater,
        culvert_outlet_control_headwater_f32,
        culvert_full_flow_discharge,
        culvert_full_flow_discharge_f32,
        culvert_outlet_control_discharge,
        culvert_outlet_control_discharge_f32,
        flow_area,
        flow_area_f32,
        wetted_perimeter,
        wetted_perimeter_f32,
        top_width,
        top_width_f32,
        hydraulic_radius,
        hydraulic_radius_f32,
        centroid_depth,
        centroid_depth_f32,
        froude_number,
        froude_number_f32,
        critical_depth,
        critical_depth_f32,
        specific_energy,
        specific_energy_f32,
        alternate_depth,
        alternate_depth_f32,
        minimum_specific_energy,
        minimum_specific_energy_f32,
        energy_discharge,
        energy_discharge_f32,
        max_discharge_at_energy,
        max_discharge_at_energy_f32,
        specific_force,
        specific_force_f32,
        sequent_depth,
        sequent_depth_f32,
        jump_head_loss,
        jump_head_loss_f32,
        normal_depth,
        normal_depth_f32,
        chezy_normal_depth,
        chezy_normal_depth_f32,
        friction_slope,
        friction_slope_f32,
        gvf_slope,
        gvf_slope_f32,
        direct_step_length,
        direct_step_length_f32,
        profile_class,
        profile_class_f32,
        standard_step_depth,
        standard_step_depth_f32,
        standard_step_profile,
        standard_step_profile_f32,
    );
    Ok(())
}

/// Add the remaining functions of `PART2_FUNCTIONS`.
fn register_second(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module:
        manning_discharge,
        manning_discharge_f32,
        chezy_discharge,
        chezy_discharge_f32,
        critical_slope,
        critical_slope_f32,
        manning_roughness,
        manning_roughness_f32,
        chezy_coefficient,
        chezy_coefficient_f32,
        mean_boundary_shear_stress,
        mean_boundary_shear_stress_f32,
        rectangular_weir_discharge,
        rectangular_weir_discharge_f32,
        v_notch_weir_discharge,
        v_notch_weir_discharge_f32,
        broad_crested_weir_discharge,
        broad_crested_weir_discharge_f32,
        rectangular_weir_head,
        rectangular_weir_head_f32,
        trapezoidal_weir_discharge,
        trapezoidal_weir_discharge_f32,
        trapezoidal_weir_head,
        trapezoidal_weir_head_f32,
        v_notch_weir_head,
        v_notch_weir_head_f32,
    );
    Ok(())
}
