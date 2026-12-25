//! WebAssembly calls for the parabola, compound and sediment functions.
//!
//! These have their own numbers, apart from the main table that the other bindings replay.
//! Arguments, results and errors use the buffers of the main calls.

use super::{Fault, capi, run_with};
use ricemath_fluid_channel::shapes::{self, Compound};
use ricemath_fluid_channel::uncertain::{Propagated, UncertainError};
use ricemath_fluid_channel::{Error, Float, sediment, uncertain_sediment};

/// The parameter names of a compound function.
macro_rules! section {
    ($rest:literal) => {
        concat!(
            "bottom_width side_slope bank_height left_width right_width depth",
            $rest
        )
    };
}

/// Function names and C parameter names, indexed by expansion function number.
const TABLE: [(&str, &str); 14] = [
    ("parabola_area", "c depth"),
    ("parabola_wetted_perimeter", "c depth"),
    ("parabola_top_width", "c depth"),
    ("parabola_hydraulic_radius", "c depth"),
    ("compound_flow_area", section!("")),
    ("compound_wetted_perimeter", section!("")),
    ("compound_top_width", section!("")),
    ("compound_hydraulic_radius", section!("")),
    ("compound_conveyance_dcm", section!(" n_main n_plain k")),
    ("compound_conveyance_scm", section!(" n_main n_plain k")),
    (
        "shields_parameter",
        "shear_stress sediment_density water_density grain_diameter g",
    ),
    (
        "critical_shear_stress",
        "critical_shields sediment_density water_density grain_diameter g",
    ),
    (
        "bedload_mpm",
        "shear_stress critical_shields sediment_density water_density grain_diameter g",
    ),
    (
        "bedload_eb",
        "shear_stress critical_shields sediment_density water_density grain_diameter g viscosity",
    ),
];

/// Functions 4 to 9: five section values, the depth, then the rest.
fn compound<T: Float>(function: u32, a: &[T]) -> Option<Result<T, Error>> {
    let &[b, s, h, l, r, y, ref rest @ ..] = a else {
        return None;
    };
    let c = Compound {
        bottom_width: b,
        side_slope: s,
        bank_height: h,
        left_width: l,
        right_width: r,
    };
    Some(match (function, rest) {
        (4, &[]) => shapes::compound_flow_area(&c, y),
        (5, &[]) => shapes::compound_wetted_perimeter(&c, y),
        (6, &[]) => shapes::compound_top_width(&c, y),
        (7, &[]) => shapes::compound_hydraulic_radius(&c, y),
        (8, &[m, p, k]) => shapes::compound_conveyance_dcm(&c, y, m, p, k),
        (9, &[m, p, k]) => shapes::compound_conveyance_scm(&c, y, m, p, k),
        _ => return None,
    })
}

/// `None` if the number is unknown or the argument count is wrong.
fn core_call<T: Float>(function: u32, a: &[T]) -> Option<Result<T, Error>> {
    Some(match (function, a) {
        (0, &[c, y]) => shapes::parabola_area(c, y),
        (1, &[c, y]) => shapes::parabola_wetted_perimeter(c, y),
        (2, &[c, y]) => shapes::parabola_top_width(c, y),
        (3, &[c, y]) => shapes::parabola_hydraulic_radius(c, y),
        (4..=9, _) => return compound(function, a),
        (10, &[t, rs, rw, d, g]) => sediment::shields_parameter(t, rs, rw, d, g),
        (11, &[th, rs, rw, d, g]) => sediment::critical_shear_stress(th, rs, rw, d, g),
        (12, &[t, th, rs, rw, d, g]) => sediment::bedload_mpm(t, th, rs, rw, d, g),
        (13, &[t, th, rs, rw, d, g, v]) => sediment::bedload_eb(t, th, rs, rw, d, g, v),
        _ => return None,
    })
}

/// Call an expansion function, rounding the inputs to `T`; no result on an error.
/// # Errors
/// Returns `BadCall` for an unknown number or a wrong count, otherwise the C fault of the core error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    // The longest list has 9 values; do not copy a longer one.
    if args.len() > 9 {
        return Err(Fault::BadCall("wrong count"));
    }
    let values: Vec<T> = args.iter().copied().map(T::from_f64).collect();
    let (_, names) = usize::try_from(function)
        .ok()
        .and_then(|i| TABLE.get(i))
        .ok_or(Fault::BadCall("unknown function"))?;
    let result = core_call(function, &values).ok_or(Fault::BadCall("wrong count"))?;
    let params: Vec<&str> = names.split(' ').collect();
    let value = result.map_err(|e| Fault::Core(capi::fault_of(&e, &params)))?;
    out.push(value.to_f64());
    Ok(())
}

/// Writes `[value, std_dev, note, gradient...]`; `note` is 0 or the 1-based slot of the warning.
fn finish_u<T: Float, const N: usize>(
    result: Result<Propagated<T, N>, UncertainError>,
    params: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let r = result.map_err(|e| super::uncertain::fault_of(e, params))?;
    let note = r.output.warning.map_or(0.0, |w| {
        params
            .iter()
            .position(|n| *n == w.input)
            .map_or(-1.0, |p| f64::from(u32::try_from(p + 1).unwrap_or(0)))
    });
    out.extend([r.output.value.to_f64(), r.output.std_dev.to_f64(), note]);
    out.extend(r.gradient.iter().map(|g| g.to_f64()));
    Ok(())
}

/// The first `N` values of `a` as an array (the caller has checked the count).
fn head<T: Float, const N: usize>(a: &[T]) -> Result<[T; N], Fault> {
    a.get(..N)
        .and_then(|s| <[T; N]>::try_from(s).ok())
        .ok_or(Fault::BadCall("wrong count"))
}

/// The uncertainty form of functions 4 to 9 (the compound sections).
fn compound_u<T: Float>(
    function: u32,
    a: &[T],
    sd: &[T],
    params: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let &[b, s, h, l, rt, y, ref rest @ ..] = a else {
        return Err(Fault::BadCall("wrong count"));
    };
    let c = Compound {
        bottom_width: b,
        side_slope: s,
        bank_height: h,
        left_width: l,
        right_width: rt,
    };
    if function <= 7 {
        let sd = head::<T, 6>(sd)?;
        let r = match function {
            4 => shapes::compound_flow_area_propagate(&c, y, sd, None),
            5 => shapes::compound_wetted_perimeter_propagate(&c, y, sd, None),
            6 => shapes::compound_top_width_propagate(&c, y, sd, None),
            _ => shapes::compound_hydraulic_radius_propagate(&c, y, sd, None),
        };
        return finish_u(r, params, out);
    }
    let &[m, p, k] = rest else {
        return Err(Fault::BadCall("wrong count"));
    };
    let sd = head::<T, 9>(sd)?;
    let r = if function == 8 {
        shapes::compound_conveyance_dcm_propagate(&c, y, m, p, k, sd, None)
    } else {
        shapes::compound_conveyance_scm_propagate(&c, y, m, p, k, sd, None)
    };
    finish_u(r, params, out)
}

/// Call the uncertainty form of an expansion function. The list holds the plain arguments, then
/// one standard deviation for each; the inputs are independent. The result list is
/// `[value, std_dev, note, gradient...]`.
/// # Errors
/// `BadCall` for an unknown number or a wrong count, otherwise the C fault of the core error.
pub fn call_u<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > 18 {
        return Err(Fault::BadCall("wrong count"));
    }
    let (_, names) = usize::try_from(function)
        .ok()
        .and_then(|i| TABLE.get(i))
        .ok_or(Fault::BadCall("unknown function"))?;
    let params: Vec<&str> = names.split(' ').collect();
    let n = params.len();
    if args.len() != 2 * n {
        return Err(Fault::BadCall("wrong count"));
    }
    let all: Vec<T> = args.iter().copied().map(T::from_f64).collect();
    let (a, sd) = all.split_at(n);
    match function {
        0..=3 => {
            let [c, y] = head::<T, 2>(a)?;
            let sd = head::<T, 2>(sd)?;
            let r = match function {
                0 => shapes::parabola_area_propagate(c, y, sd, None),
                1 => shapes::parabola_wetted_perimeter_propagate(c, y, sd, None),
                2 => shapes::parabola_top_width_propagate(c, y, sd, None),
                _ => shapes::parabola_hydraulic_radius_propagate(c, y, sd, None),
            };
            finish_u(r, &params, out)
        }
        4..=9 => compound_u(function, a, sd, &params, out),
        10 | 11 => {
            let [a0, a1, a2, a3, a4] = head::<T, 5>(a)?;
            let sd = head::<T, 5>(sd)?;
            let r = if function == 10 {
                uncertain_sediment::shields_parameter_propagate(a0, a1, a2, a3, a4, sd, None)
            } else {
                uncertain_sediment::critical_shear_stress_propagate(a0, a1, a2, a3, a4, sd, None)
            };
            finish_u(r, &params, out)
        }
        12 => {
            let [a0, a1, a2, a3, a4, a5] = head::<T, 6>(a)?;
            let r = uncertain_sediment::bedload_mpm_propagate(
                a0,
                a1,
                a2,
                a3,
                a4,
                a5,
                head::<T, 6>(sd)?,
                None,
            );
            finish_u(r, &params, out)
        }
        _ => {
            let [a0, a1, a2, a3, a4, a5, a6] = head::<T, 7>(a)?;
            let r = uncertain_sediment::bedload_eb_propagate(
                a0,
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                head::<T, 7>(sd)?,
                None,
            );
            finish_u(r, &params, out)
        }
    }
}

export! { rm_fluidchannel_wasm_expansion_call(function:u32) -> i32 { run_with(function, call::<f64>) } }
export! { rm_fluidchannel_wasm_expansion_call_f32(function:u32) -> i32 { run_with(function, call::<f32>) } }
export! { rm_fluidchannel_wasm_expansion_call_u(function:u32) -> i32 { run_with(function, call_u::<f64>) } }
export! { rm_fluidchannel_wasm_expansion_call_u_f32(function:u32) -> i32 { run_with(function, call_u::<f32>) } }

#[cfg(test)]
mod tests {
    use super::*;

    /// Arguments that every function accepts, in the order of `TABLE`.
    fn sample(names: &str) -> Vec<f64> {
        names
            .split(' ')
            .map(|name| match name {
                "sediment_density" => 2650.0,
                "water_density" => 1000.0,
                "grain_diameter" => 0.002,
                "g" => 9.81,
                "shear_stress" => 5.0,
                "critical_shields" => 0.047,
                "viscosity" => 1.0e-6,
                "n_main" => 0.03,
                "n_plain" => 0.06,
                _ => 1.5,
            })
            .collect()
    }

    fn agrees<T: Float>() {
        for (function, (name, names)) in (0_u32..).zip(TABLE) {
            let args = sample(names);
            let typed: Vec<T> = args.iter().copied().map(T::from_f64).collect();
            let core = core_call(function, &typed)
                .and_then(Result::ok)
                .map(|v| v.to_f64().to_bits());
            let mut out = Vec::new();
            assert!(call::<T>(function, &args, &mut out).is_ok(), "{name}");
            assert_eq!(out.first().map(|v| v.to_bits()), core, "{name}");
            assert!(
                matches!(call::<T>(function, &[], &mut out), Err(Fault::BadCall(_))),
                "{name}"
            );
            assert!(out.is_empty(), "{name}");
        }
    }

    #[test]
    fn results_equal_the_core() {
        agrees::<f64>();
        agrees::<f32>();
    }

    #[test]
    fn errors_are_reported() {
        let mut out = Vec::new();
        assert!(matches!(
            call::<f64>(0, &[0.0, 1.0], &mut out),
            Err(Fault::Core(_))
        ));
        assert!(matches!(
            call::<f64>(14, &[1.0], &mut out),
            Err(Fault::BadCall(_))
        ));
    }

    #[test]
    fn uncertainty_forms_keep_the_plain_value() {
        for (function, (name, names)) in (0_u32..).zip(TABLE) {
            let mut plain = sample(names);
            // A depth that is not at the bank height, where the compound functions have a seam.
            if let Some(i) = names.split(' ').position(|p| p == "depth") {
                plain[i] = 2.1;
            }
            let mut args = plain.clone();
            args.extend(plain.iter().map(|_| 0.001));
            let (mut base, mut out) = (Vec::new(), Vec::new());
            assert!(call::<f64>(function, &plain, &mut base).is_ok(), "{name}");
            assert!(call_u::<f64>(function, &args, &mut out).is_ok(), "{name}");
            assert_eq!(out.first(), base.first(), "{name}");
            assert_eq!(out.len(), 3 + plain.len(), "{name}");
            assert!(out.get(1).is_some_and(|u| *u >= 0.0), "{name}");
            assert!(call_u::<f32>(function, &args, &mut out).is_ok(), "{name}");
            // One invalid input, a negative deviation.
            args[plain.len()] = -1.0;
            assert!(call_u::<f64>(function, &args, &mut out).is_err(), "{name}");
            assert!(out.is_empty(), "{name}");
            assert!(matches!(
                call_u::<f64>(function, &plain, &mut out),
                Err(Fault::BadCall(_))
            ));
        }
        let mut out = Vec::new();
        assert!(matches!(
            call_u::<f64>(14, &[], &mut out),
            Err(Fault::BadCall(_))
        ));
    }
}
