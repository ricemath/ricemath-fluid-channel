//! C exports of the `_propagate` functions (numbers with an uncertainty).
//!
//! They are declared in `include/ricemath_fluid_channel_uncertain.h`. Every call validates its
//! inputs, computes the result with the core `_propagate` function (full gradient, correlation,
//! limit warnings, seam classification) and writes the caller outputs only after the whole call
//! has succeeded, so a failure leaves the output memory unchanged.

use super::{
    Fail, Fault, RM_FLUIDCHANNEL_INVALID_INPUT, RM_FLUIDCHANNEL_NO_VALUE,
    RM_FLUIDCHANNEL_UNKNOWN_ERROR, RmFluidchannelCulvert, RmFluidchannelErrorDetail,
    RmFluidchannelReach, RmFluidchannelSection, code, culvert_of, fault_of, finish, not_null, run,
    section_of,
};
use core::ffi::c_char;
use ricemath_fluid_channel::uncertain::{Propagated, UncertainError, Warning};
use ricemath_fluid_channel::{
    Barrel, Culvert, Float, Section, section, shapes, step, uncertain_flow, uncertain_gvf,
    uncertain_sediment, uniform, weir,
};

/// Note kind: an input interval of two standard deviations leaves its range, or a seam is near.
const NOTE_NEAR_LIMIT: i32 = 1;

/// The caller output pointers, all checked for null before any computation (`grad` may be null).
struct Out<T> {
    value: *mut T,
    std_dev: *mut T,
    note: *mut i32,
    grad: *mut T,
}

impl<T> Out<T> {
    fn new(value: *mut T, std_dev: *mut T, note: *mut i32, grad: *mut T) -> Result<Self, Fail> {
        not_null("out_value", value)?;
        not_null("out_std_dev", std_dev)?;
        not_null("out_note", note)?;
        Ok(Self {
            value,
            std_dev,
            note,
            grad,
        })
    }
}

/// The standard deviations and the optional correlation matrix.
type Inputs<T, const N: usize> = ([T; N], Option<[[T; N]; N]>);

/// Reads the `N` standard deviations and the optional row-major `N * N` correlation matrix.
fn read_inputs<T: Float, const N: usize>(
    std_dev: *const T,
    corr: *const T,
) -> Result<Inputs<T, N>, Fail> {
    not_null("std_dev", std_dev)?;
    // SAFETY: the caller guarantees `N` readable aligned values at `std_dev`; null was checked.
    let sd = unsafe { std_dev.cast::<[T; N]>().read() };
    if corr.is_null() {
        return Ok((sd, None));
    }
    // SAFETY: the caller guarantees `N * N` readable aligned values at a nonnull `corr`.
    let matrix = unsafe { corr.cast::<[[T; N]; N]>().read() };
    Ok((sd, Some(matrix)))
}

fn note_of(warning: Option<Warning>, lead: &[&str], rest: &[&str]) -> i32 {
    let Some(w) = warning else { return 0 };
    let named = lead.iter().chain(rest).position(|n| *n == w.input);
    named.map_or(NOTE_NEAR_LIMIT, |p| {
        i32::try_from(p + 1).map_or(NOTE_NEAR_LIMIT, |k| NOTE_NEAR_LIMIT + 256 * k)
    })
}

fn fault_u(e: UncertainError, params: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => Fault {
            code: code(RM_FLUIDCHANNEL_INVALID_INPUT, "std_dev", params),
            field: "std_dev",
            reason: "is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: code(RM_FLUIDCHANNEL_INVALID_INPUT, "corr", params),
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_FLUIDCHANNEL_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(plain) => fault_of(&plain, params),
        _ => Fault {
            code: RM_FLUIDCHANNEL_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

/// Stages the result, then writes every output; on an error nothing is written.
fn publish<T: Float, const N: usize>(
    result: Result<Propagated<T, N>, UncertainError>,
    names: (&[&str], &[&str]),
    out: &Out<T>,
    params: &[&str],
) -> Result<(), Fail> {
    let p = result.map_err(|e| Fail::Fault(fault_u(e, params)))?;
    let note = note_of(p.output.warning, names.0, names.1);
    // SAFETY: nonnull, aligned, writable by the caller contract; checked before the call.
    unsafe { out.value.write(p.output.value) };
    // SAFETY: nonnull, aligned, writable by the caller contract; checked before the call.
    unsafe { out.std_dev.write(p.output.std_dev) };
    // SAFETY: nonnull, aligned, writable by the caller contract; checked before the call.
    unsafe { out.note.write(note) };
    if !out.grad.is_null() {
        // SAFETY: the caller guarantees `N` writable aligned values at a nonnull `out_grad`.
        unsafe { out.grad.cast::<[T; N]>().write(p.gradient) };
    }
    Ok(())
}

fn section_names<T>(s: &Section<T>) -> [&'static str; 2] {
    match s {
        Section::Rectangular { .. } => ["width", ""],
        Section::Trapezoidal { .. } => ["bottom_width", "side_slope"],
        Section::Triangular { .. } => ["side_slope", ""],
        Section::Circular { .. } => ["diameter", ""],
        _ => ["", ""],
    }
}

fn barrel_names<T>(c: &Culvert<T>) -> [&'static str; 2] {
    match c.barrel {
        Barrel::Circular { .. } => ["diameter", ""],
        Barrel::Box { .. } => ["span", "rise"],
        _ => ["", ""],
    }
}

/// A function of a section and numbers.
macro_rules! sec {
    ($doc:literal, $f:ident, $f32:ident, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        sec! { @one $doc, $f, f64, $m::$c, $n, $($arg),+ }
        sec! { @one $doc, $f32, f32, $m::$c, $n, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid: `section` for one value, `std_dev` for the
        /// input count, `corr` for its square, `out_grad` for the input count, the others for one
        /// value. `detail` is null or valid for one write. Outputs must not overlap other arguments.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            section: *const RmFluidchannelSection<$t>, $($arg: $t,)+
            std_dev: *const $t, corr: *const $t, out_value: *mut $t, out_std_dev: *mut $t,
            out_note: *mut i32, out_grad: *mut $t, detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = ["section", $(stringify!($arg),)+ "std_dev", "corr", "out_value", "out_std_dev", "out_note", "out_grad"];
            finish(run(&params, || {
                not_null("section", section)?;
                let out = Out::new(out_value, out_std_dev, out_note, out_grad)?;
                let (sd, r) = read_inputs::<$t, $n>(std_dev, corr)?;
                // SAFETY: caller guarantees readable aligned storage; null was checked first.
                let s = section_of(unsafe { &*section })?;
                let lead = section_names(&s);
                let result = $m::$c(s, $($arg,)+ sd, r.as_ref());
                publish(result, (&lead, &[$(stringify!($arg)),+]), &out, &params)
            }), detail)
        }
    };
}

/// A function of a culvert and numbers.
macro_rules! cul {
    ($doc:literal, $f:ident, $f32:ident, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        cul! { @one $doc, $f, f64, $m::$c, $n, $($arg),+ }
        cul! { @one $doc, $f32, f32, $m::$c, $n, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// As the section functions, with a culvert pointer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            culvert: *const RmFluidchannelCulvert<$t>, $($arg: $t,)+
            std_dev: *const $t, corr: *const $t, out_value: *mut $t, out_std_dev: *mut $t,
            out_note: *mut i32, out_grad: *mut $t, detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = ["culvert", $(stringify!($arg),)+ "std_dev", "corr", "out_value", "out_std_dev", "out_note", "out_grad"];
            finish(run(&params, || {
                not_null("culvert", culvert)?;
                let out = Out::new(out_value, out_std_dev, out_note, out_grad)?;
                let (sd, r) = read_inputs::<$t, $n>(std_dev, corr)?;
                // SAFETY: caller guarantees readable aligned storage; null was checked first.
                let cv = culvert_of(unsafe { &*culvert })?;
                let lead = barrel_names(&cv);
                let result = $m::$c(cv, $($arg,)+ sd, r.as_ref());
                publish(result, (&lead, &["length", "n", "entrance_loss", $(stringify!($arg)),+]), &out, &params)
            }), detail)
        }
    };
}

/// A function of numbers only; `$n` is the number of inputs.
macro_rules! num {
    ($doc:literal, $f:ident, $f32:ident, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        num! { @one $doc, $f, f64, $m::$c, $n, $($arg),+ }
        num! { @one $doc, $f32, f32, $m::$c, $n, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// As the section functions, without a section pointer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            $($arg: $t,)+
            std_dev: *const $t, corr: *const $t, out_value: *mut $t, out_std_dev: *mut $t,
            out_note: *mut i32, out_grad: *mut $t, detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = [$(stringify!($arg),)+ "std_dev", "corr", "out_value", "out_std_dev", "out_note", "out_grad"];
            finish(run(&params, || {
                let out = Out::new(out_value, out_std_dev, out_note, out_grad)?;
                let (sd, r) = read_inputs::<$t, $n>(std_dev, corr)?;
                let result = $m::$c($($arg,)+ sd, r.as_ref());
                publish(result, (&[], &[$(stringify!($arg)),+]), &out, &params)
            }), detail)
        }
    };
}

/// A compound-section function: five section scalars, `depth`, then more numbers.
macro_rules! cmp {
    ($doc:literal, $f:ident, $f32:ident, $c:ident, $n:literal $(, $extra:ident)*) => {
        cmp! { @one $doc, $f, f64, $c, $n $(, $extra)* }
        cmp! { @one $doc, $f32, f32, $c, $n $(, $extra)* }
    };
    (@one $doc:literal, $f:ident, $t:ty, $c:ident, $n:literal $(, $extra:ident)*) => {
        #[doc = $doc]
        /// # Safety
        /// As the section functions, with five section scalars.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            bottom_width: $t, side_slope: $t, bank_height: $t, left_width: $t, right_width: $t,
            depth: $t, $($extra: $t,)*
            std_dev: *const $t, corr: *const $t, out_value: *mut $t, out_std_dev: *mut $t,
            out_note: *mut i32, out_grad: *mut $t, detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = ["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth", $(stringify!($extra),)*
                "std_dev", "corr", "out_value", "out_std_dev", "out_note", "out_grad"];
            finish(run(&params, || {
                let out = Out::new(out_value, out_std_dev, out_note, out_grad)?;
                let (sd, r) = read_inputs::<$t, $n>(std_dev, corr)?;
                let cs = shapes::Compound { bottom_width, side_slope, bank_height, left_width, right_width };
                let result = shapes::$c(&cs, depth, $($extra,)* sd, r.as_ref());
                publish(result, (&[], &["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth", $(stringify!($extra)),*]), &out, &params)
            }), detail)
        }
    };
}

/// The standard-step function: section, reach, depth and dx.
macro_rules! stp {
    ($doc:literal, $f:ident, $f32:ident) => {
        stp! { @one $doc, $f, f64 }
        stp! { @one $doc, $f32, f32 }
    };
    (@one $doc:literal, $f:ident, $t:ty) => {
        #[doc = $doc]
        /// # Safety
        /// As the section functions, with a reach pointer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            section: *const RmFluidchannelSection<$t>,
            reach: *const RmFluidchannelReach<$t>,
            depth: $t,
            dx: $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = [
                "section",
                "reach",
                "depth",
                "dx",
                "std_dev",
                "corr",
                "out_value",
                "out_std_dev",
                "out_note",
                "out_grad",
            ];
            finish(
                run(&params, || {
                    not_null("section", section)?;
                    not_null("reach", reach)?;
                    let out = Out::new(out_value, out_std_dev, out_note, out_grad)?;
                    let (sd, r) = read_inputs::<$t, 9>(std_dev, corr)?;
                    // SAFETY: caller guarantees readable aligned storage; null was checked first.
                    let s = section_of(unsafe { &*section })?;
                    // SAFETY: caller guarantees readable aligned storage; null was checked first.
                    let rc = unsafe { &*reach };
                    let lead = section_names(&s);
                    let result = step::standard_step_depth_propagate(
                        s,
                        rc.discharge,
                        rc.n,
                        rc.slope,
                        rc.k,
                        rc.g,
                        depth,
                        dx,
                        sd,
                        r.as_ref(),
                    );
                    publish(
                        result,
                        (&lead, &["discharge", "n", "slope", "k", "g", "depth", "dx"]),
                        &out,
                        &params,
                    )
                }),
                detail,
            )
        }
    };
}

#[path = "measured.rs"]
pub mod measured;

/// The static text of a condition for each input position 1 to 10; position 0 names no input.
macro_rules! texts {
    ($name:literal) => {
        [
            concat!($name, "\0"),
            concat!($name, ": input 1\0"),
            concat!($name, ": input 2\0"),
            concat!($name, ": input 3\0"),
            concat!($name, ": input 4\0"),
            concat!($name, ": input 5\0"),
            concat!($name, ": input 6\0"),
            concat!($name, ": input 7\0"),
            concat!($name, ": input 8\0"),
            concat!($name, ": input 9\0"),
            concat!($name, ": input 10\0"),
        ]
    };
}

const NEAR_LIMIT_TEXT: [&str; 11] = texts!("near_limit");
const UNAVAILABLE_TEXT: [&str; 11] = texts!("unavailable");

/// A static text for a note: 0 nothing to report, kind 1 `near_limit`, kind 2 `unavailable`; the
/// text names the input position (1 is the first input of the call) when the note has one.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidchannel_note_text(note: i32) -> *const c_char {
    let position = usize::try_from(note >> 8).unwrap_or(usize::MAX);
    let text: &'static str = match note {
        0 => "no note\0",
        n if n > 0 && n & 255 == 1 => NEAR_LIMIT_TEXT
            .get(position)
            .copied()
            .unwrap_or("near_limit: input\0"),
        n if n > 0 && n & 255 == 2 => UNAVAILABLE_TEXT
            .get(position)
            .copied()
            .unwrap_or("unavailable: input\0"),
        _ => "unknown note\0",
    };
    text.as_ptr().cast()
}

sec! { "Flow area with uncertainty.", rm_fluidchannel_flow_area_propagate, rm_fluidchannel_flow_area_propagate_f32, section::flow_area_propagate, 3, depth }
sec! { "Wetted perimeter with uncertainty.", rm_fluidchannel_wetted_perimeter_propagate, rm_fluidchannel_wetted_perimeter_propagate_f32, section::wetted_perimeter_propagate, 3, depth }
sec! { "Top width with uncertainty.", rm_fluidchannel_top_width_propagate, rm_fluidchannel_top_width_propagate_f32, section::top_width_propagate, 3, depth }
sec! { "Hydraulic radius with uncertainty.", rm_fluidchannel_hydraulic_radius_propagate, rm_fluidchannel_hydraulic_radius_propagate_f32, section::hydraulic_radius_propagate, 3, depth }
sec! { "Centroid depth with uncertainty.", rm_fluidchannel_centroid_depth_propagate, rm_fluidchannel_centroid_depth_propagate_f32, section::centroid_depth_propagate, 3, depth }
sec! { "Specific energy with uncertainty.", rm_fluidchannel_specific_energy_propagate, rm_fluidchannel_specific_energy_propagate_f32, uncertain_flow::specific_energy_propagate, 5, depth, discharge, g }
sec! { "Specific force with uncertainty.", rm_fluidchannel_specific_force_propagate, rm_fluidchannel_specific_force_propagate_f32, uncertain_flow::specific_force_propagate, 5, depth, discharge, g }
sec! { "Froude number with uncertainty.", rm_fluidchannel_froude_number_propagate, rm_fluidchannel_froude_number_propagate_f32, uncertain_flow::froude_number_propagate, 5, depth, discharge, g }
sec! { "Energy discharge with uncertainty.", rm_fluidchannel_energy_discharge_propagate, rm_fluidchannel_energy_discharge_propagate_f32, uncertain_flow::energy_discharge_propagate, 5, depth, energy, g }
sec! { "Alternate depth with uncertainty.", rm_fluidchannel_alternate_depth_propagate, rm_fluidchannel_alternate_depth_propagate_f32, uncertain_flow::alternate_depth_propagate, 5, depth, discharge, g }
sec! { "Sequent depth with uncertainty.", rm_fluidchannel_sequent_depth_propagate, rm_fluidchannel_sequent_depth_propagate_f32, uncertain_flow::sequent_depth_propagate, 5, depth, discharge, g }
sec! { "Jump head loss with uncertainty.", rm_fluidchannel_jump_head_loss_propagate, rm_fluidchannel_jump_head_loss_propagate_f32, uncertain_flow::jump_head_loss_propagate, 5, depth, discharge, g }
sec! { "Critical depth with uncertainty.", rm_fluidchannel_critical_depth_propagate, rm_fluidchannel_critical_depth_propagate_f32, uncertain_flow::critical_depth_propagate, 4, discharge, g }
sec! { "Minimum specific energy with uncertainty.", rm_fluidchannel_minimum_specific_energy_propagate, rm_fluidchannel_minimum_specific_energy_propagate_f32, uncertain_flow::minimum_specific_energy_propagate, 4, discharge, g }
sec! { "Maximum discharge at energy with uncertainty.", rm_fluidchannel_max_discharge_at_energy_propagate, rm_fluidchannel_max_discharge_at_energy_propagate_f32, uncertain_flow::max_discharge_at_energy_propagate, 4, energy, g }
sec! { "Manning discharge with uncertainty.", rm_fluidchannel_manning_discharge_propagate, rm_fluidchannel_manning_discharge_propagate_f32, uniform::manning_discharge_propagate, 6, depth, n, slope, k }
sec! { "Chezy discharge with uncertainty.", rm_fluidchannel_chezy_discharge_propagate, rm_fluidchannel_chezy_discharge_propagate_f32, uniform::chezy_discharge_propagate, 5, depth, c, slope }
sec! { "Critical slope with uncertainty.", rm_fluidchannel_critical_slope_propagate, rm_fluidchannel_critical_slope_propagate_f32, uniform::critical_slope_propagate, 6, discharge, n, k, g }
sec! { "Manning roughness with uncertainty.", rm_fluidchannel_manning_roughness_propagate, rm_fluidchannel_manning_roughness_propagate_f32, uniform::manning_roughness_propagate, 6, depth, discharge, slope, k }
sec! { "Chezy coefficient with uncertainty.", rm_fluidchannel_chezy_coefficient_propagate, rm_fluidchannel_chezy_coefficient_propagate_f32, uniform::chezy_coefficient_propagate, 5, depth, discharge, slope }
sec! { "Mean boundary shear stress with uncertainty.", rm_fluidchannel_mean_boundary_shear_stress_propagate, rm_fluidchannel_mean_boundary_shear_stress_propagate_f32, uniform::mean_boundary_shear_stress_propagate, 6, depth, slope, density, g }
sec! { "Friction slope with uncertainty.", rm_fluidchannel_friction_slope_propagate, rm_fluidchannel_friction_slope_propagate_f32, uncertain_gvf::friction_slope_propagate, 6, depth, discharge, n, k }
sec! { "GVF slope with uncertainty.", rm_fluidchannel_gvf_slope_propagate, rm_fluidchannel_gvf_slope_propagate_f32, uncertain_gvf::gvf_slope_propagate, 8, depth, discharge, n, slope, k, g }
sec! { "Manning normal depth with uncertainty.", rm_fluidchannel_normal_depth_propagate, rm_fluidchannel_normal_depth_propagate_f32, uncertain_gvf::normal_depth_propagate, 6, discharge, n, slope, k }
sec! { "Chezy normal depth with uncertainty.", rm_fluidchannel_chezy_normal_depth_propagate, rm_fluidchannel_chezy_normal_depth_propagate_f32, uncertain_gvf::chezy_normal_depth_propagate, 5, discharge, c, slope }
stp! { "Standard-step depth with uncertainty.", rm_fluidchannel_standard_step_depth_propagate, rm_fluidchannel_standard_step_depth_propagate_f32 }
cul! { "Full-barrel culvert head loss with uncertainty.", rm_fluidchannel_culvert_full_flow_loss_propagate, rm_fluidchannel_culvert_full_flow_loss_propagate_f32, uncertain_flow::culvert_full_flow_loss_propagate, 8, discharge, k, g }
cul! { "Full-barrel culvert discharge with uncertainty.", rm_fluidchannel_culvert_full_flow_discharge_propagate, rm_fluidchannel_culvert_full_flow_discharge_propagate_f32, uncertain_flow::culvert_full_flow_discharge_propagate, 8, loss, k, g }
cul! { "Outlet-control headwater with uncertainty.", rm_fluidchannel_culvert_outlet_control_headwater_propagate, rm_fluidchannel_culvert_outlet_control_headwater_propagate_f32, uncertain_flow::culvert_outlet_control_headwater_propagate, 10, discharge, k, g, outlet_depth, slope }
cul! { "Outlet-control discharge with uncertainty.", rm_fluidchannel_culvert_outlet_control_discharge_propagate, rm_fluidchannel_culvert_outlet_control_discharge_propagate_f32, uncertain_flow::culvert_outlet_control_discharge_propagate, 10, headwater, k, g, outlet_depth, slope }
num! { "Rectangular weir discharge with uncertainty.", rm_fluidchannel_rectangular_weir_discharge_propagate, rm_fluidchannel_rectangular_weir_discharge_propagate_f32, weir::rectangular_weir_discharge_propagate, 4, width, head, cd, g }
num! { "V-notch weir discharge with uncertainty.", rm_fluidchannel_v_notch_weir_discharge_propagate, rm_fluidchannel_v_notch_weir_discharge_propagate_f32, weir::v_notch_weir_discharge_propagate, 4, angle, head, cd, g }
num! { "Broad-crested weir discharge with uncertainty.", rm_fluidchannel_broad_crested_weir_discharge_propagate, rm_fluidchannel_broad_crested_weir_discharge_propagate_f32, weir::broad_crested_weir_discharge_propagate, 4, width, head, cd, g }
num! { "Rectangular weir head with uncertainty.", rm_fluidchannel_rectangular_weir_head_propagate, rm_fluidchannel_rectangular_weir_head_propagate_f32, weir::rectangular_weir_head_propagate, 4, width, discharge, cd, g }
num! { "Trapezoidal weir discharge with uncertainty.", rm_fluidchannel_trapezoidal_weir_discharge_propagate, rm_fluidchannel_trapezoidal_weir_discharge_propagate_f32, weir::trapezoidal_weir_discharge_propagate, 5, width, side_slope, head, cd, g }
num! { "Trapezoidal weir head with uncertainty.", rm_fluidchannel_trapezoidal_weir_head_propagate, rm_fluidchannel_trapezoidal_weir_head_propagate_f32, weir::trapezoidal_weir_head_propagate, 5, width, side_slope, discharge, cd, g }
num! { "V-notch weir head with uncertainty.", rm_fluidchannel_v_notch_weir_head_propagate, rm_fluidchannel_v_notch_weir_head_propagate_f32, weir::v_notch_weir_head_propagate, 4, angle, discharge, cd, g }
num! { "Parabola flow area with uncertainty.", rm_fluidchannel_parabola_area_propagate, rm_fluidchannel_parabola_area_propagate_f32, shapes::parabola_area_propagate, 2, c, depth }
num! { "Parabola wetted perimeter with uncertainty.", rm_fluidchannel_parabola_wetted_perimeter_propagate, rm_fluidchannel_parabola_wetted_perimeter_propagate_f32, shapes::parabola_wetted_perimeter_propagate, 2, c, depth }
num! { "Parabola top width with uncertainty.", rm_fluidchannel_parabola_top_width_propagate, rm_fluidchannel_parabola_top_width_propagate_f32, shapes::parabola_top_width_propagate, 2, c, depth }
num! { "Parabola hydraulic radius with uncertainty.", rm_fluidchannel_parabola_hydraulic_radius_propagate, rm_fluidchannel_parabola_hydraulic_radius_propagate_f32, shapes::parabola_hydraulic_radius_propagate, 2, c, depth }
cmp! { "Compound flow area with uncertainty.", rm_fluidchannel_compound_flow_area_propagate, rm_fluidchannel_compound_flow_area_propagate_f32, compound_flow_area_propagate, 6 }
cmp! { "Compound wetted perimeter with uncertainty.", rm_fluidchannel_compound_wetted_perimeter_propagate, rm_fluidchannel_compound_wetted_perimeter_propagate_f32, compound_wetted_perimeter_propagate, 6 }
cmp! { "Compound top width with uncertainty.", rm_fluidchannel_compound_top_width_propagate, rm_fluidchannel_compound_top_width_propagate_f32, compound_top_width_propagate, 6 }
cmp! { "Compound hydraulic radius with uncertainty.", rm_fluidchannel_compound_hydraulic_radius_propagate, rm_fluidchannel_compound_hydraulic_radius_propagate_f32, compound_hydraulic_radius_propagate, 6 }
cmp! { "Compound conveyance, divided-channel method, with uncertainty.", rm_fluidchannel_compound_conveyance_dcm_propagate, rm_fluidchannel_compound_conveyance_dcm_propagate_f32, compound_conveyance_dcm_propagate, 9, n_main, n_plain, k }
cmp! { "Compound conveyance, single-channel method, with uncertainty.", rm_fluidchannel_compound_conveyance_scm_propagate, rm_fluidchannel_compound_conveyance_scm_propagate_f32, compound_conveyance_scm_propagate, 9, n_main, n_plain, k }
num! { "Shields parameter with uncertainty.", rm_fluidchannel_shields_parameter_propagate, rm_fluidchannel_shields_parameter_propagate_f32, uncertain_sediment::shields_parameter_propagate, 5, shear_stress, sediment_density, water_density, grain_diameter, g }
num! { "Critical shear stress with uncertainty.", rm_fluidchannel_critical_shear_stress_propagate, rm_fluidchannel_critical_shear_stress_propagate_f32, uncertain_sediment::critical_shear_stress_propagate, 5, critical_shields, sediment_density, water_density, grain_diameter, g }
num! { "Bed load, Meyer-Peter Mueller, with uncertainty.", rm_fluidchannel_bedload_mpm_propagate, rm_fluidchannel_bedload_mpm_propagate_f32, uncertain_sediment::bedload_mpm_propagate, 6, shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g }
num! { "Bed load, Einstein-Brown, with uncertainty.", rm_fluidchannel_bedload_eb_propagate, rm_fluidchannel_bedload_eb_propagate_f32, uncertain_sediment::bedload_eb_propagate, 7, shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity }
