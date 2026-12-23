//! Shared compatibility snapshot; this records the implementation, not an accuracy oracle.
use std::collections::BTreeMap;
use std::path::Path;

use ricemath_fluid_channel::{self as fc, Barrel, Culvert, Error, Float, Section};

pub(crate) fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// Source declarations, without rustdoc examples or private-module functions.
pub(crate) fn signatures() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let lib = read("src/lib.rs");
    for module in lib.lines().filter_map(|l| l.strip_prefix("pub mod ")) {
        let module = module.trim_end_matches(';');
        let source = read(&format!("src/{module}.rs"));
        for tail in source.split("\npub fn ").skip(1) {
            let declaration = tail.split('{').next().unwrap();
            let name = declaration.split(['<', '(']).next().unwrap();
            out.insert(
                format!("rust/{module}/{name}"),
                format!(
                    "pub fn {}",
                    declaration.split_whitespace().collect::<Vec<_>>().join(" ")
                ),
            );
        }
    }
    let float = read("src/float.rs");
    for line in float.lines().take_while(|l| !l.starts_with("impl Float")) {
        if let Some(declaration) = line.trim().strip_prefix("fn ") {
            let name = declaration.split('(').next().unwrap();
            out.insert(format!("rust/Float/{name}"), format!("fn {declaration}"));
        }
    }
    for tail in lib.split("\npub use ").skip(1) {
        let declaration = tail.split(';').next().unwrap();
        let (module, names) = declaration.split_once("::").unwrap();
        for name in names
            .trim_matches(['{', '}', '\n', ' '])
            .split(',')
            .map(str::trim)
            .filter(|n| !n.is_empty())
        {
            out.insert(format!("export/{name}"), format!("{module}::{name}"));
        }
    }
    for header in [
        "ricemath_fluidchannel.h",
        "ricemath_fluidchannel_expansion.h",
    ] {
        for line in read(&format!("capi/include/{header}")).lines() {
            if line.ends_with(");") && line.contains("rm_fluidchannel_") {
                let name = line
                    .split('(')
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .last()
                    .unwrap()
                    .trim_start_matches('*');
                out.insert(
                    format!("c/{header}/{name}"),
                    line.split_whitespace().collect::<Vec<_>>().join(" "),
                );
            }
        }
    }
    out
}

macro_rules! record {
    ($out:expr, $label:expr, $value:expr) => {{
        let result = $value.unwrap_or_else(|e| panic!("{}: {e:?}", $label));
        $out.push(($label.to_owned(), result));
    }};
}

/// Three distinct ordinary points for every scalar calculation, including array-input direct steps.
pub(crate) fn samples<T: Float>() -> Vec<(String, T)> {
    let mut out = Vec::new();
    for point in [0.75, 1.25, 2.0] {
        let f = T::from_f64;
        let y = f(point);
        let s = Section::Rectangular { width: f(3.0) };
        let c = fc::shapes::Compound {
            bottom_width: f(3.0),
            side_slope: f(1.0),
            bank_height: f(1.0),
            left_width: f(4.0),
            right_width: f(2.0),
        };
        let culvert = Culvert {
            barrel: Barrel::Circular { diameter: f(2.0) },
            length: f(10.0),
            n: f(0.03),
            entrance_loss: f(0.5),
        };
        macro_rules! call {
            ($module:ident, $name:ident, $($arg:expr),+) => {
                record!(out, &format!("{}/{}@{point}", stringify!($module), stringify!($name)), fc::$module::$name($($arg),+));
            };
        }
        call!(section, flow_area, s, y);
        call!(section, wetted_perimeter, s, y);
        call!(section, top_width, s, y);
        call!(section, hydraulic_radius, s, y);
        call!(section, centroid_depth, s, y);
        call!(critical, froude_number, s, y, f(1.0), f(9.81));
        call!(critical, critical_depth, s, y, f(9.81));
        call!(uniform, manning_discharge, s, y, f(0.03), f(0.001), f(1.0));
        call!(uniform, chezy_discharge, s, y, f(40.0), f(0.001));
        call!(uniform, critical_slope, s, y, f(0.03), f(1.0), f(9.81));
        call!(uniform, manning_roughness, s, y, f(1.0), f(0.001), f(1.0));
        call!(uniform, chezy_coefficient, s, y, f(1.0), f(0.001));
        call!(
            uniform,
            mean_boundary_shear_stress,
            s,
            y,
            f(0.001),
            f(1000.0),
            f(9.81)
        );
        call!(normal, normal_depth, s, y, f(0.03), f(0.001), f(1.0));
        call!(normal, chezy_normal_depth, s, y, f(40.0), f(0.001));
        call!(energy, specific_energy, s, y, f(1.0), f(9.81));
        call!(energy, alternate_depth, s, y, f(1.0), f(9.81));
        call!(energy, minimum_specific_energy, s, y, f(9.81));
        call!(energy, energy_discharge, s, y, y + f(1.0), f(9.81));
        call!(energy, max_discharge_at_energy, s, y, f(9.81));
        call!(jump, specific_force, s, y, f(1.0), f(9.81));
        call!(jump, sequent_depth, s, y, f(1.0), f(9.81));
        call!(jump, jump_head_loss, s, y, f(1.0), f(9.81));
        call!(gvf, friction_slope, s, y, f(1.0), f(0.03), f(1.0));
        call!(
            gvf,
            gvf_slope,
            s,
            y,
            f(1.0),
            f(0.03),
            f(0.001),
            f(1.0),
            f(9.81)
        );
        call!(
            gvf,
            direct_step_length,
            s,
            f(1.0),
            f(0.03),
            f(0.001),
            f(1.0),
            f(9.81),
            [y, y + f(0.1)],
            4
        );
        call!(
            step,
            standard_step_depth,
            s,
            f(1.0),
            f(0.03),
            f(0.001),
            f(1.0),
            f(9.81),
            y,
            f(0.1)
        );
        call!(weir, rectangular_weir_discharge, f(2.0), y, f(0.6), f(9.81));
        call!(
            weir,
            broad_crested_weir_discharge,
            f(2.0),
            y,
            f(0.6),
            f(9.81)
        );
        call!(weir, v_notch_weir_discharge, f(1.2), y, f(0.6), f(9.81));
        call!(weir, rectangular_weir_head, f(2.0), y, f(0.6), f(9.81));
        call!(weir, v_notch_weir_head, f(1.2), y, f(0.6), f(9.81));
        call!(
            weir,
            trapezoidal_weir_discharge,
            f(2.0),
            f(1.0),
            y,
            f(0.6),
            f(9.81)
        );
        call!(
            weir,
            trapezoidal_weir_head,
            f(2.0),
            f(1.0),
            y,
            f(0.6),
            f(9.81)
        );
        call!(culvert, culvert_full_flow_loss, culvert, y, f(1.0), f(9.81));
        call!(
            culvert,
            culvert_full_flow_discharge,
            culvert,
            y,
            f(1.0),
            f(9.81)
        );
        call!(
            culvert,
            culvert_outlet_control_headwater,
            culvert,
            y,
            f(1.0),
            f(9.81),
            f(1.0),
            f(0.001)
        );
        call!(
            culvert,
            culvert_outlet_control_discharge,
            culvert,
            y + f(1.0),
            f(1.0),
            f(9.81),
            f(1.0),
            f(0.001)
        );
        call!(shapes, parabola_area, f(1.5), y);
        call!(shapes, parabola_top_width, f(1.5), y);
        call!(shapes, parabola_wetted_perimeter, f(1.5), y);
        call!(shapes, parabola_hydraulic_radius, f(1.5), y);
        call!(shapes, compound_flow_area, &c, y);
        call!(shapes, compound_wetted_perimeter, &c, y);
        call!(shapes, compound_top_width, &c, y);
        call!(shapes, compound_hydraulic_radius, &c, y);
        call!(
            shapes,
            compound_conveyance_dcm,
            &c,
            y,
            f(0.03),
            f(0.06),
            f(1.0)
        );
        call!(
            shapes,
            compound_conveyance_scm,
            &c,
            y,
            f(0.03),
            f(0.06),
            f(1.0)
        );
        call!(
            sediment,
            shields_parameter,
            y,
            f(2650.0),
            f(1000.0),
            f(0.001),
            f(9.81)
        );
        call!(
            sediment,
            critical_shear_stress,
            y,
            f(2650.0),
            f(1000.0),
            f(0.001),
            f(9.81)
        );
        call!(
            sediment,
            bedload_mpm,
            y,
            f(0.047),
            f(2650.0),
            f(1000.0),
            f(0.001),
            f(9.81)
        );
        call!(
            sediment,
            bedload_eb,
            y,
            f(0.047),
            f(2650.0),
            f(1000.0),
            f(0.001),
            f(9.81),
            f(0.000_001)
        );
    }
    out
}

pub(crate) fn snapshot() -> BTreeMap<String, String> {
    let mut out = signatures();
    for (name, value) in samples::<f64>() {
        out.insert(
            format!("bits/f64/{name}"),
            format!("{:016x}", value.to_bits()),
        );
    }
    for (name, value) in samples::<f32>() {
        out.insert(
            format!("bits/f32/{name}"),
            format!("{:08x}", value.to_bits()),
        );
    }
    out
}

// Keep the error type in this module's explicit public API dependencies.
const _: Option<Error> = None;
