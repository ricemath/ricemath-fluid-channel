//! Numbered uncertainty calls: the plain function numbers, with a standard deviation per input.
//!
//! The argument list holds the plain arguments, then the same list again with each value
//! replaced by its standard deviation (0 for an exact input; tags are ignored). The result list
//! is `[value, std_dev, note, gradient...]`. `note` is 0, or the 1-based core input slot whose
//! two-standard-deviation interval leaves its range (-1 when the slot has no name). The inputs
//! are independent: the core runs with no correlation matrix.
use super::{EMPTY, Fault, Input, Section, capi};
use ricemath_fluid_channel::uncertain::UncertainError;
use ricemath_fluid_channel::{
    Barrel, Float, section, step, uncertain_flow, uncertain_gvf, uniform, weir,
};

/// Fault code of an invalid input (as the C boundary).
const INVALID_INPUT: i32 = 1;
/// Fault code of an output with no value (as the C boundary).
const NO_VALUE: i32 = 3;
/// Fault code of an unknown core error.
const UNKNOWN: i32 = 7;

fn text<const N: usize>(from: &str, to: &mut [core::ffi::c_char; N]) {
    for (slot, byte) in to.iter_mut().zip(from.bytes().take(N.saturating_sub(1))) {
        *slot = core::ffi::c_char::from_ne_bytes([byte]);
    }
}

fn fault(code: i32, field: &str, reason: &str) -> Fault {
    let mut d = EMPTY;
    d.code = code;
    text(field, &mut d.field);
    text(reason, &mut d.reason);
    Fault::Detail(Box::new(d))
}

fn fault_of(e: UncertainError, params: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => fault(
            INVALID_INPUT,
            "std_dev",
            "is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => fault(INVALID_INPUT, "corr", reason),
        UncertainError::Unavailable(u) => fault(NO_VALUE, "", u.reason),
        UncertainError::Plain(plain) => Fault::Core(capi::fault_of(&plain, params)),
        _ => fault(UNKNOWN, "", ""),
    }
}

/// Reads the five slots of a section deviation record; returns the two core slots and names.
fn section_sd<T: Float>(
    s: &Section<T>,
    sd: &mut Input<'_>,
    slots: &mut Vec<T>,
    names: &mut Vec<&'static str>,
) -> Result<(), Fault> {
    let r: [f64; 5] = [sd.next()?, sd.next()?, sd.next()?, sd.next()?, sd.next()?];
    let (a, b, na, nb) = match s {
        Section::Rectangular { .. } => (r[0], 0.0, "width", ""),
        Section::Trapezoidal { .. } => (r[1], r[2], "bottom_width", "side_slope"),
        Section::Triangular { .. } => (r[2], 0.0, "side_slope", ""),
        Section::Circular { .. } => (r[3], 0.0, "diameter", ""),
        _ => (0.0, 0.0, "", ""),
    };
    slots.extend([T::from_f64(a), T::from_f64(b)]);
    names.extend([na, nb]);
    Ok(())
}

/// Reads the seven slots of a culvert deviation record; returns the five core slots and names.
fn culvert_sd<T: Float>(
    barrel: &Barrel<T>,
    sd: &mut Input<'_>,
    slots: &mut Vec<T>,
    names: &mut Vec<&'static str>,
) -> Result<(), Fault> {
    let r: [f64; 7] = [
        sd.next()?, sd.next()?, sd.next()?, sd.next()?, sd.next()?, sd.next()?, sd.next()?,
    ];
    let (a, b, na, nb) = match barrel {
        Barrel::Box { .. } => (r[1], r[2], "span", "rise"),
        _ => (r[0], 0.0, "diameter", ""),
    };
    slots.extend([a, b, r[3], r[4], r[5]].map(T::from_f64));
    names.extend([na, nb, "length", "n", "entrance_loss"]);
    Ok(())
}

macro_rules! sd_of {
    (section, $v:ident, $sd:ident, $slots:ident, $names:ident, $n:expr) => {
        section_sd(&$v, &mut $sd, &mut $slots, &mut $names)?
    };
    (culvert, $v:ident, $sd:ident, $slots:ident, $names:ident, $n:expr) => {
        culvert_sd(&$v.barrel, &mut $sd, &mut $slots, &mut $names)?
    };
    (float, $v:ident, $sd:ident, $slots:ident, $names:ident, $n:expr) => {{
        $slots.push(read!(float, $sd)?);
        $names.push($n);
    }};
}

macro_rules! ucalls {
    ($($i:literal, $m:ident::$f:ident, $count:literal, [$($p:literal),*], $($a:ident:$kind:ident),*;)*) => {
        /// Call the core `_propagate` function of function number `function`.
        /// # Errors
        /// `BadCall` for a wrong list, otherwise the fault of the core error.
        pub fn call_u<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            if args.len() > super::LIMIT { return Err(Fault::BadCall("list too long")); }
            match function { $($i => {
                let plain_len: usize = [$(match stringify!($kind) { "section" => 5, "culvert" => 7, _ => 1 }),*].into_iter().sum::<usize>()
                    + [$(match stringify!($kind) { "section" | "culvert" => 1, _ => 0 }),*].into_iter().sum::<usize>();
                if args.len() != 2 * plain_len { return Err(Fault::BadCall("wrong count")); }
                let (plain, sds) = args.split_at(plain_len);
                let mut input = Input(plain);
                let mut sdin = Input(sds);
                let mut slots: Vec<T> = Vec::new();
                let mut names: Vec<&'static str> = Vec::new();
                $(let $a = read!($kind, input)?; sd_of!($kind, $a, sdin, slots, names, stringify!($a));)*
                let sd: [T; $count] = <[T; $count]>::try_from(slots).map_err(|_| Fault::BadCall("wrong count"))?;
                let r = $m::$f($($a,)* sd, None)
                    .map_err(|e| fault_of(e, &[$($p),*]))?;
                let note = r.output.warning.map_or(0.0, |w| {
                    names.iter().position(|n| *n == w.input).map_or(-1.0, |p| f64::from(u32::try_from(p + 1).unwrap_or(0)))
                });
                out.extend([r.output.value.to_f64(), r.output.std_dev.to_f64(), note]);
                out.extend(r.gradient.iter().map(|g| g.to_f64()));
                Ok(())
            },)* _ => Err(Fault::BadCall("no uncertainty call")) }
        }
    };
}

ucalls! {
    0, uniform::manning_discharge_propagate, 6, ["section", "depth", "n", "slope", "k"], section:section, depth:float, n:float, slope:float, k:float;
    1, uniform::chezy_discharge_propagate, 5, ["section", "depth", "c", "slope"], section:section, depth:float, c:float, slope:float;
    2, uniform::critical_slope_propagate, 6, ["section", "discharge", "n", "k", "g"], section:section, discharge:float, n:float, k:float, g:float;
    3, uncertain_gvf::normal_depth_propagate, 6, ["section", "discharge", "n", "slope", "k"], section:section, discharge:float, n:float, slope:float, k:float;
    4, uncertain_gvf::chezy_normal_depth_propagate, 5, ["section", "discharge", "c", "slope"], section:section, discharge:float, c:float, slope:float;
    5, uncertain_gvf::friction_slope_propagate, 6, ["section", "depth", "discharge", "n", "k"], section:section, depth:float, discharge:float, n:float, k:float;
    6, uncertain_gvf::gvf_slope_propagate, 8, ["section", "depth", "discharge", "n", "slope", "k", "g"], section:section, depth:float, discharge:float, n:float, slope:float, k:float, g:float;
    7, step::standard_step_depth_propagate, 9, ["section", "reach", "depth", "dx"], section:section, discharge:float, n:float, slope:float, k:float, g:float, depth:float, dx:float;
    9, uncertain_flow::culvert_full_flow_loss_propagate, 8, ["culvert", "discharge", "k", "g"], culvert:culvert, discharge:float, k:float, g:float;
    10, uncertain_flow::culvert_outlet_control_headwater_propagate, 10, ["culvert", "discharge", "k", "g", "outlet_depth", "slope"], culvert:culvert, discharge:float, k:float, g:float, outlet_depth:float, slope:float;
    11, section::flow_area_propagate, 3, ["section", "depth"], section:section, depth:float;
    12, section::wetted_perimeter_propagate, 3, ["section", "depth"], section:section, depth:float;
    13, section::top_width_propagate, 3, ["section", "depth"], section:section, depth:float;
    14, section::hydraulic_radius_propagate, 3, ["section", "depth"], section:section, depth:float;
    15, section::centroid_depth_propagate, 3, ["section", "depth"], section:section, depth:float;
    16, uncertain_flow::froude_number_propagate, 5, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float;
    17, uncertain_flow::critical_depth_propagate, 4, ["section", "discharge", "g"], section:section, discharge:float, g:float;
    18, uncertain_flow::specific_energy_propagate, 5, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float;
    19, uncertain_flow::alternate_depth_propagate, 5, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float;
    20, uncertain_flow::specific_force_propagate, 5, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float;
    21, uncertain_flow::sequent_depth_propagate, 5, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float;
    22, uncertain_flow::jump_head_loss_propagate, 5, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float;
    23, weir::rectangular_weir_discharge_propagate, 4, ["width", "head", "cd", "g"], width:float, head:float, cd:float, g:float;
    24, weir::v_notch_weir_discharge_propagate, 4, ["angle", "head", "cd", "g"], angle:float, head:float, cd:float, g:float;
    25, weir::broad_crested_weir_discharge_propagate, 4, ["width", "head", "cd", "g"], width:float, head:float, cd:float, g:float;
    26, weir::rectangular_weir_head_propagate, 4, ["width", "discharge", "cd", "g"], width:float, discharge:float, cd:float, g:float;
    27, uncertain_flow::culvert_full_flow_discharge_propagate, 8, ["culvert", "loss", "k", "g"], culvert:culvert, loss:float, k:float, g:float;
    28, uncertain_flow::culvert_outlet_control_discharge_propagate, 10, ["culvert", "headwater", "k", "g", "outlet_depth", "slope"], culvert:culvert, headwater:float, k:float, g:float, outlet_depth:float, slope:float;
    29, uncertain_flow::minimum_specific_energy_propagate, 4, ["section", "discharge", "g"], section:section, discharge:float, g:float;
    30, uncertain_flow::energy_discharge_propagate, 5, ["section", "depth", "energy", "g"], section:section, depth:float, energy:float, g:float;
    31, uncertain_flow::max_discharge_at_energy_propagate, 4, ["section", "energy", "g"], section:section, energy:float, g:float;
    34, uniform::manning_roughness_propagate, 6, ["section", "depth", "discharge", "slope", "k"], section:section, depth:float, discharge:float, slope:float, k:float;
    35, uniform::chezy_coefficient_propagate, 5, ["section", "depth", "discharge", "slope"], section:section, depth:float, discharge:float, slope:float;
    36, uniform::mean_boundary_shear_stress_propagate, 6, ["section", "depth", "slope", "density", "g"], section:section, depth:float, slope:float, density:float, g:float;
    37, weir::trapezoidal_weir_discharge_propagate, 5, ["width", "side_slope", "head", "cd", "g"], width:float, side_slope:float, head:float, cd:float, g:float;
    38, weir::trapezoidal_weir_head_propagate, 5, ["width", "side_slope", "discharge", "cd", "g"], width:float, side_slope:float, discharge:float, cd:float, g:float;
    39, weir::v_notch_weir_head_propagate, 4, ["angle", "discharge", "cd", "g"], angle:float, discharge:float, cd:float, g:float;
}
