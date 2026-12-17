//! WebAssembly calls for the parabola, compound and sediment functions.
//!
//! These have their own numbers, apart from the main table that the other bindings replay.
//! Arguments, results and errors use the buffers of the main calls.

use super::{Fault, capi, run_with};
use ricemath_fluid_channel::shapes::{self, Compound};
use ricemath_fluid_channel::{Error, Float, sediment};

/// Function names and C parameter names, indexed by expansion function number.
const TABLE: [(&str, &str); 14] = [
    ("parabola_area", "c depth"),
    ("parabola_wetted_perimeter", "c depth"),
    ("parabola_top_width", "c depth"),
    ("parabola_hydraulic_radius", "c depth"),
    (
        "compound_flow_area",
        "bottom_width side_slope bank_height left_width right_width depth",
    ),
    (
        "compound_wetted_perimeter",
        "bottom_width side_slope bank_height left_width right_width depth",
    ),
    (
        "compound_top_width",
        "bottom_width side_slope bank_height left_width right_width depth",
    ),
    (
        "compound_hydraulic_radius",
        "bottom_width side_slope bank_height left_width right_width depth",
    ),
    (
        "compound_conveyance_dcm",
        "bottom_width side_slope bank_height left_width right_width depth n_main n_plain k",
    ),
    (
        "compound_conveyance_scm",
        "bottom_width side_slope bank_height left_width right_width depth n_main n_plain k",
    ),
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

fn compound<T: Float>(
    a: [T; 5],
    f: impl FnOnce(&Compound<T>) -> Result<T, Error>,
) -> Result<T, Error> {
    let [
        bottom_width,
        side_slope,
        bank_height,
        left_width,
        right_width,
    ] = a;
    f(&Compound {
        bottom_width,
        side_slope,
        bank_height,
        left_width,
        right_width,
    })
}

/// `None` if the number is unknown or the argument count is wrong.
fn core_call<T: Float>(function: u32, a: &[T]) -> Option<Result<T, Error>> {
    Some(match (function, a) {
        (0, &[c, y]) => shapes::parabola_area(c, y),
        (1, &[c, y]) => shapes::parabola_wetted_perimeter(c, y),
        (2, &[c, y]) => shapes::parabola_top_width(c, y),
        (3, &[c, y]) => shapes::parabola_hydraulic_radius(c, y),
        (4, &[b, s, h, l, r, y]) => compound([b, s, h, l, r], |c| shapes::compound_flow_area(c, y)),
        (5, &[b, s, h, l, r, y]) => {
            compound([b, s, h, l, r], |c| shapes::compound_wetted_perimeter(c, y))
        }
        (6, &[b, s, h, l, r, y]) => compound([b, s, h, l, r], |c| shapes::compound_top_width(c, y)),
        (7, &[b, s, h, l, r, y]) => {
            compound([b, s, h, l, r], |c| shapes::compound_hydraulic_radius(c, y))
        }
        (8, &[b, s, h, l, r, y, m, p, k]) => compound([b, s, h, l, r], |c| {
            shapes::compound_conveyance_dcm(c, y, m, p, k)
        }),
        (9, &[b, s, h, l, r, y, m, p, k]) => compound([b, s, h, l, r], |c| {
            shapes::compound_conveyance_scm(c, y, m, p, k)
        }),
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

export! { rm_fluidchannel_wasm_expansion_call(function:u32) -> i32 { run_with(function, call::<f64>) } }
export! { rm_fluidchannel_wasm_expansion_call_f32(function:u32) -> i32 { run_with(function, call::<f32>) } }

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
}
