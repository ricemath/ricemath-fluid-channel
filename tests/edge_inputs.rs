//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//!
//! not here: `error_kind`: gives a small whole number from an error, no number input
//! not here: `error_kind_name`: gives a text from an error kind, no number input
//! not here: `note_text`: gives a text from a note kind, no number input
//! not here: `version`: gives a text, no input
//! not here: `batch_kernel`: gives a text, no input

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_fluid_channel::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// The same sweep on the four section kinds: the section parameters come first.
macro_rules! section_sweeps {
    ($($name:ident($($a:ident = $good:expr),*) => |$s:ident| $call:expr;)+) => {
        $(
            sweep(concat!(stringify!($name), "/rectangular"), [2.0, $($good),*], |[p, $($a),*]| {
                let $s = Section::Rectangular { width: p };
                $call
            });
            sweep(concat!(stringify!($name), "/trapezoidal"), [2.0, 1.5, $($good),*], |[p, q, $($a),*]| {
                let $s = Section::Trapezoidal { bottom_width: p, side_slope: q };
                $call
            });
            sweep(concat!(stringify!($name), "/triangular"), [1.5, $($good),*], |[q, $($a),*]| {
                let $s = Section::Triangular { side_slope: q };
                $call
            });
            sweep(concat!(stringify!($name), "/circular"), [2.0, $($good),*], |[p, $($a),*]| {
                let $s = Section::Circular { diameter: p };
                $call
            });
        )+
    };
}

#[test]
fn section_and_critical_flow() {
    section_sweeps! {
        flow_area(y = 0.5) => |s| flow_area(s, y);
        wetted_perimeter(y = 0.5) => |s| wetted_perimeter(s, y);
        top_width(y = 0.5) => |s| top_width(s, y);
        hydraulic_radius(y = 0.5) => |s| hydraulic_radius(s, y);
        centroid_depth(y = 0.5) => |s| centroid_depth(s, y);
        froude_number(y = 0.5, q = 1.0, g = 9.81) => |s| froude_number(s, y, q, g);
        critical_depth(q = 1.0, g = 9.81) => |s| critical_depth(s, q, g);
    }
}

#[test]
fn uniform_and_normal_flow() {
    section_sweeps! {
        manning_discharge(y = 0.5, n = 0.013, i = 0.001, k = 1.0) => |s| manning_discharge(s, y, n, i, k);
        chezy_discharge(y = 0.5, c = 50.0, i = 0.001) => |s| chezy_discharge(s, y, c, i);
        critical_slope(q = 1.0, n = 0.013, k = 1.0, g = 9.81) => |s| critical_slope(s, q, n, k, g);
        manning_roughness(y = 0.5, q = 1.0, i = 0.001, k = 1.0) => |s| manning_roughness(s, y, q, i, k);
        chezy_coefficient(y = 0.5, q = 1.0, i = 0.001) => |s| chezy_coefficient(s, y, q, i);
        mean_boundary_shear_stress(y = 0.5, i = 0.001, rho = 1000.0, g = 9.81)
            => |s| mean_boundary_shear_stress(s, y, i, rho, g);
        normal_depth(q = 0.5, n = 0.013, i = 0.001, k = 1.0) => |s| normal_depth(s, q, n, i, k);
        chezy_normal_depth(q = 0.5, c = 50.0, i = 0.001) => |s| chezy_normal_depth(s, q, c, i);
    }
}

#[test]
fn energy_and_jump() {
    section_sweeps! {
        specific_energy(y = 0.5, q = 1.0, g = 9.81) => |s| specific_energy(s, y, q, g);
        alternate_depth(y = 0.5, q = 1.0, g = 9.81) => |s| alternate_depth(s, y, q, g);
        minimum_specific_energy(q = 1.0, g = 9.81) => |s| minimum_specific_energy(s, q, g);
        energy_discharge(y = 0.5, e = 1.0, g = 9.81) => |s| energy_discharge(s, y, e, g);
        max_discharge_at_energy(e = 1.0, g = 9.81) => |s| max_discharge_at_energy(s, e, g);
        specific_force(y = 0.5, q = 1.0, g = 9.81) => |s| specific_force(s, y, q, g);
        sequent_depth(y = 0.2, q = 1.0, g = 9.81) => |s| sequent_depth(s, y, q, g);
        jump_head_loss(y = 0.2, q = 1.0, g = 9.81) => |s| jump_head_loss(s, y, q, g);
    }
}

#[test]
fn gradually_varied_flow() {
    section_sweeps! {
        friction_slope(y = 0.5, q = 1.0, n = 0.013, k = 1.0) => |s| friction_slope(s, y, q, n, k);
        gvf_slope(y = 0.5, q = 1.0, n = 0.013, i = 0.001, k = 1.0, g = 9.81)
            => |s| gvf_slope(s, y, q, n, i, k, g);
        direct_step_length(q = 1.0, n = 0.013, i = 0.001, k = 1.0, g = 9.81, y1 = 0.5, y2 = 0.6)
            => |s| direct_step_length(s, q, n, i, k, g, [y1, y2], 4);
        profile_class(y = 0.5, q = 1.0, n = 0.013, i = 0.001, k = 1.0, g = 9.81)
            => |s| profile_class(s, y, q, n, i, k, g);
        standard_step_depth(q = 1.0, n = 0.013, i = 0.001, k = 1.0, g = 9.81, y = 1.0, dx = 10.0)
            => |s| standard_step_depth(s, q, n, i, k, g, y, dx);
        standard_step_profile(q = 1.0, n = 0.013, i = 0.001, k = 1.0, g = 9.81, y = 1.0, x1 = 10.0, x2 = 20.0)
            => |s| {
                let reach = step::Reach { discharge: q, n, slope: i, k, g };
                let mut out = [0.0; 2];
                standard_step_profile(s, reach, y, &[x1, x2], &mut out).map(|()| out)
            };
    }
}

#[test]
fn weirs() {
    sweeps! {
        rectangular_weir_discharge(w = 2.0, h = 0.3, cd = 0.6, g = 9.81) => rectangular_weir_discharge(w, h, cd, g);
        v_notch_weir_discharge(a = 1.5, h = 0.3, cd = 0.6, g = 9.81) => v_notch_weir_discharge(a, h, cd, g);
        broad_crested_weir_discharge(w = 2.0, h = 0.3, cd = 0.6, g = 9.81) => broad_crested_weir_discharge(w, h, cd, g);
        rectangular_weir_head(w = 2.0, q = 0.3, cd = 0.6, g = 9.81) => rectangular_weir_head(w, q, cd, g);
        v_notch_weir_head(a = 1.5, q = 0.3, cd = 0.6, g = 9.81) => v_notch_weir_head(a, q, cd, g);
        trapezoidal_weir_discharge(w = 2.0, z = 0.25, h = 0.3, cd = 0.6, g = 9.81)
            => trapezoidal_weir_discharge(w, z, h, cd, g);
        trapezoidal_weir_head(w = 2.0, z = 0.25, q = 0.3, cd = 0.6, g = 9.81)
            => trapezoidal_weir_head(w, z, q, cd, g);
    }
}

/// The same sweep on the two barrel kinds: the barrel size comes first, then length, roughness and entrance loss.
macro_rules! barrel_sweeps {
    ($($name:ident($($a:ident = $good:expr),*) => |$c:ident| $call:expr;)+) => {
        $(
            sweep(concat!(stringify!($name), "/circular"), [1.5, 30.0, 0.013, 0.5, $($good),*], |[d, l, n, ke, $($a),*]| {
                let $c = Culvert { barrel: Barrel::Circular { diameter: d }, length: l, n, entrance_loss: ke };
                $call
            });
            sweep(concat!(stringify!($name), "/box"), [1.5, 1.0, 30.0, 0.013, 0.5, $($good),*], |[d, r, l, n, ke, $($a),*]| {
                let $c = Culvert { barrel: Barrel::Box { span: d, rise: r }, length: l, n, entrance_loss: ke };
                $call
            });
        )+
    };
}

#[test]
fn culverts() {
    barrel_sweeps! {
        culvert_full_flow_loss(q = 2.0, k = 1.0, g = 9.81) => |c| culvert_full_flow_loss(c, q, k, g);
        culvert_full_flow_discharge(loss = 0.5, k = 1.0, g = 9.81) => |c| culvert_full_flow_discharge(c, loss, k, g);
        culvert_outlet_control_headwater(q = 2.0, k = 1.0, g = 9.81, yo = 0.5, i = 0.01)
            => |c| culvert_outlet_control_headwater(c, q, k, g, yo, i);
        culvert_outlet_control_discharge(hw = 2.0, k = 1.0, g = 9.81, yo = 0.5, i = 0.01)
            => |c| culvert_outlet_control_discharge(c, hw, k, g, yo, i);
    }
}

#[test]
fn sediment_and_shapes() {
    sweeps! {
        shields_parameter(t = 5.0, rs = 2650.0, rw = 1000.0, d = 0.002, g = 9.81)
            => sediment::shields_parameter(t, rs, rw, d, g);
        critical_shear_stress(th = 0.047, rs = 2650.0, rw = 1000.0, d = 0.002, g = 9.81)
            => sediment::critical_shear_stress(th, rs, rw, d, g);
        bedload_mpm(t = 5.0, th = 0.047, rs = 2650.0, rw = 1000.0, d = 0.002, g = 9.81)
            => sediment::bedload_mpm(t, th, rs, rw, d, g);
        bedload_eb(t = 5.0, th = 0.047, rs = 2650.0, rw = 1000.0, d = 0.002, g = 9.81, nu = 1.0e-6)
            => sediment::bedload_eb(t, th, rs, rw, d, g, nu);
        parabola_area(c = 2.0, y = 0.5) => shapes::parabola_area(c, y);
        parabola_top_width(c = 2.0, y = 0.5) => shapes::parabola_top_width(c, y);
        parabola_wetted_perimeter(c = 2.0, y = 0.5) => shapes::parabola_wetted_perimeter(c, y);
        parabola_hydraulic_radius(c = 2.0, y = 0.5) => shapes::parabola_hydraulic_radius(c, y);
        compound_flow_area(b = 4.0, z = 1.0, h = 1.0, l = 5.0, r = 6.0, y = 1.5)
            => shapes::compound_flow_area(&compound(b, z, h, l, r), y);
        compound_wetted_perimeter(b = 4.0, z = 1.0, h = 1.0, l = 5.0, r = 6.0, y = 1.5)
            => shapes::compound_wetted_perimeter(&compound(b, z, h, l, r), y);
        compound_top_width(b = 4.0, z = 1.0, h = 1.0, l = 5.0, r = 6.0, y = 1.5)
            => shapes::compound_top_width(&compound(b, z, h, l, r), y);
        compound_hydraulic_radius(b = 4.0, z = 1.0, h = 1.0, l = 5.0, r = 6.0, y = 1.5)
            => shapes::compound_hydraulic_radius(&compound(b, z, h, l, r), y);
        compound_conveyance_dcm(b = 4.0, z = 1.0, h = 1.0, l = 5.0, r = 6.0, y = 1.5, nm = 0.03, np = 0.05, k = 1.0)
            => shapes::compound_conveyance_dcm(&compound(b, z, h, l, r), y, nm, np, k);
        compound_conveyance_scm(b = 4.0, z = 1.0, h = 1.0, l = 5.0, r = 6.0, y = 1.5, nm = 0.03, np = 0.05, k = 1.0)
            => shapes::compound_conveyance_scm(&compound(b, z, h, l, r), y, nm, np, k);
    }
}

fn compound(b: f64, z: f64, h: f64, l: f64, r: f64) -> shapes::Compound<f64> {
    shapes::Compound {
        bottom_width: b,
        side_slope: z,
        bank_height: h,
        left_width: l,
        right_width: r,
    }
}

#[test]
fn empty_and_wrong_length_lists() {
    let section = Section::Rectangular { width: 2.0_f64 };
    let reach = step::Reach {
        discharge: 1.0,
        n: 0.013,
        slope: 0.001,
        k: 1.0,
        g: 9.81,
    };
    let stations: [&[f64]; 4] = [&[], &[0.0], &[0.0, 10.0, 20.0], &[0.0, 10.0, 20.0, 30.0]];
    let lengths = [0_usize, 1, 2, 3, 5];
    for st in stations {
        for len in lengths {
            let mut depths = vec![0.0_f64; len];
            run("standard_step_profile", &[], || {
                standard_step_profile(section, reach, 0.5, st, &mut depths)
            });
        }
    }
    // The largest count is not run: it is a loop of 4e9 steps by the documented contract.
    for steps in [0_u32, 1, 1000] {
        run("direct_step_length", &[], || {
            direct_step_length(section, 1.0, 0.013, 0.001, 1.0, 9.81, [0.5, 0.6], steps)
        });
    }
}
