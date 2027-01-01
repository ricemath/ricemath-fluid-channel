//! Number-form coverage, successful examples, and exact input boundary checks.

use channel::shapes::Compound;
use channel::step::Reach;
use channel::{Barrel, Culvert, Section};
use ricemath_fluid_channel as channel;

#[test]
fn each_assigned_list_has_examples_and_reasons_for_missing_forms() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !root.is_dir() {
        eprintln!("SKIP: docs/number-forms is absent from the crate package");
        return;
    }
    for module in [
        "critical", "culvert", "energy", "gvf", "jump", "normal", "section", "sediment", "shapes",
        "step", "uniform", "weir",
    ] {
        let text = std::fs::read_to_string(root.join(format!("{module}.tsv"))).unwrap();
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 9, "{module}: {line}");
            assert!(!fields.contains(&"?"), "{module}: {line}");
            assert!(!fields[7].is_empty(), "{module}: missing example");
            if fields[1..6].contains(&"-") {
                assert!(!fields[8].is_empty(), "{module}: missing reason");
            }
        }
    }
}

#[test]
fn critical_examples_succeed() {
    assert!(
        channel::critical::froude_number(Section::Rectangular { width: 3.0 }, 2.0, 4.0, 9.81)
            .is_ok(),
        "froude_number"
    );
    assert!(
        channel::critical::critical_depth(Section::Rectangular { width: 3.0 }, 4.0, 9.81).is_ok(),
        "critical_depth"
    );
}

#[test]
fn culvert_examples_succeed() {
    assert!(
        channel::culvert::culvert_full_flow_loss(
            Culvert {
                barrel: Barrel::Box {
                    span: 2.0,
                    rise: 2.0
                },
                length: 10.0,
                n: 0.013,
                entrance_loss: 0.5
            },
            4.0,
            1.0,
            9.81
        )
        .is_ok(),
        "culvert_full_flow_loss"
    );
    assert!(
        channel::culvert::culvert_outlet_control_headwater(
            Culvert {
                barrel: Barrel::Box {
                    span: 2.0,
                    rise: 2.0
                },
                length: 10.0,
                n: 0.013,
                entrance_loss: 0.5
            },
            4.0,
            1.0,
            9.81,
            2.0,
            0.001
        )
        .is_ok(),
        "culvert_outlet_control_headwater"
    );
    assert!(
        channel::culvert::culvert_full_flow_discharge(
            Culvert {
                barrel: Barrel::Box {
                    span: 2.0,
                    rise: 2.0
                },
                length: 10.0,
                n: 0.013,
                entrance_loss: 0.5
            },
            1.0,
            1.0,
            9.81
        )
        .is_ok(),
        "culvert_full_flow_discharge"
    );
    assert!(
        channel::culvert::culvert_outlet_control_discharge(
            Culvert {
                barrel: Barrel::Box {
                    span: 2.0,
                    rise: 2.0
                },
                length: 10.0,
                n: 0.013,
                entrance_loss: 0.5
            },
            3.0,
            1.0,
            9.81,
            2.0,
            0.001
        )
        .is_ok(),
        "culvert_outlet_control_discharge"
    );
}

#[test]
fn energy_examples_succeed() {
    assert!(
        channel::energy::specific_energy(Section::Rectangular { width: 3.0 }, 2.0, 4.0, 9.81)
            .is_ok(),
        "specific_energy"
    );
    assert!(
        channel::energy::alternate_depth(Section::Rectangular { width: 3.0 }, 2.0, 4.0, 9.81)
            .is_ok(),
        "alternate_depth"
    );
    assert!(
        channel::energy::minimum_specific_energy(Section::Rectangular { width: 3.0 }, 4.0, 9.81)
            .is_ok(),
        "minimum_specific_energy"
    );
    assert!(
        channel::energy::energy_discharge(Section::Rectangular { width: 3.0 }, 2.0, 3.0, 9.81)
            .is_ok(),
        "energy_discharge"
    );
    assert!(
        channel::energy::max_discharge_at_energy(Section::Rectangular { width: 3.0 }, 3.0, 9.81)
            .is_ok(),
        "max_discharge_at_energy"
    );
}

#[test]
fn gvf_examples_succeed() {
    assert!(
        channel::gvf::friction_slope(Section::Rectangular { width: 3.0 }, 2.0, 4.0, 0.03, 1.0)
            .is_ok(),
        "friction_slope"
    );
    assert!(
        channel::gvf::gvf_slope(
            Section::Rectangular { width: 3.0 },
            2.0,
            4.0,
            0.03,
            0.001,
            1.0,
            9.81
        )
        .is_ok(),
        "gvf_slope"
    );
    assert!(
        channel::gvf::direct_step_length(
            Section::Rectangular { width: 3.0 },
            4.0,
            0.03,
            0.001,
            1.0,
            9.81,
            [2.0, 2.1],
            4
        )
        .is_ok(),
        "direct_step_length"
    );
    assert!(
        channel::gvf::profile_class(
            Section::Rectangular { width: 3.0 },
            2.0,
            4.0,
            0.03,
            0.001,
            1.0,
            9.81
        )
        .is_ok(),
        "profile_class"
    );
}

#[test]
fn jump_examples_succeed() {
    assert!(
        channel::jump::specific_force(Section::Rectangular { width: 3.0 }, 2.0, 4.0, 9.81).is_ok(),
        "specific_force"
    );
    assert!(
        channel::jump::sequent_depth(Section::Rectangular { width: 3.0 }, 2.0, 4.0, 9.81).is_ok(),
        "sequent_depth"
    );
    assert!(
        channel::jump::jump_head_loss(Section::Rectangular { width: 3.0 }, 2.0, 4.0, 9.81).is_ok(),
        "jump_head_loss"
    );
}

#[test]
fn normal_examples_succeed() {
    assert!(
        channel::normal::normal_depth(Section::Rectangular { width: 3.0 }, 4.0, 0.03, 0.001, 1.0)
            .is_ok(),
        "normal_depth"
    );
    assert!(
        channel::normal::chezy_normal_depth(Section::Rectangular { width: 3.0 }, 4.0, 50.0, 0.001)
            .is_ok(),
        "chezy_normal_depth"
    );
}

#[test]
fn section_examples_succeed() {
    assert!(
        channel::section::flow_area(Section::Rectangular { width: 3.0 }, 2.0).is_ok(),
        "flow_area"
    );
    assert!(
        channel::section::wetted_perimeter(Section::Rectangular { width: 3.0 }, 2.0).is_ok(),
        "wetted_perimeter"
    );
    assert!(
        channel::section::top_width(Section::Rectangular { width: 3.0 }, 2.0).is_ok(),
        "top_width"
    );
    assert!(
        channel::section::hydraulic_radius(Section::Rectangular { width: 3.0 }, 2.0).is_ok(),
        "hydraulic_radius"
    );
    assert!(
        channel::section::centroid_depth(Section::Rectangular { width: 3.0 }, 2.0).is_ok(),
        "centroid_depth"
    );
}

#[test]
fn sediment_examples_succeed() {
    assert!(
        channel::sediment::shields_parameter(16.5_f64, 2650.0, 1000.0, 0.01, 10.0).is_ok(),
        "shields_parameter"
    );
    assert!(
        channel::sediment::critical_shear_stress(0.05_f64, 2650.0, 1000.0, 0.01, 10.0).is_ok(),
        "critical_shear_stress"
    );
    assert!(
        channel::sediment::bedload_mpm(1.0_f64, 0.047, 2650.0, 1000.0, 0.01, 9.81).is_ok(),
        "bedload_mpm"
    );
    assert!(
        channel::sediment::bedload_eb(25.0_f64, 0.047, 2650.0, 1000.0, 0.01, 9.81, 1e-6).is_ok(),
        "bedload_eb"
    );
}

#[test]
fn shapes_examples_succeed() {
    assert!(
        channel::shapes::parabola_area(1.5_f64, 4.0).is_ok(),
        "parabola_area"
    );
    assert!(
        channel::shapes::parabola_top_width(1.5_f64, 4.0).is_ok(),
        "parabola_top_width"
    );
    assert!(
        channel::shapes::parabola_wetted_perimeter(1.0_f64, 0.0).is_ok(),
        "parabola_wetted_perimeter"
    );
    assert!(
        channel::shapes::parabola_hydraulic_radius(1.5_f64, 4.0).is_ok(),
        "parabola_hydraulic_radius"
    );
}

#[test]
fn compound_examples_succeed() {
    assert!(
        channel::shapes::compound_flow_area(
            &Compound {
                bottom_width: 2.0,
                side_slope: 1.0,
                bank_height: 1.0,
                left_width: 3.0,
                right_width: 3.0
            },
            2.0
        )
        .is_ok(),
        "compound_flow_area"
    );
    assert!(
        channel::shapes::compound_wetted_perimeter(
            &Compound {
                bottom_width: 2.0,
                side_slope: 1.0,
                bank_height: 1.0,
                left_width: 3.0,
                right_width: 3.0
            },
            2.0
        )
        .is_ok(),
        "compound_wetted_perimeter"
    );
    assert!(
        channel::shapes::compound_top_width(
            &Compound {
                bottom_width: 2.0,
                side_slope: 1.0,
                bank_height: 1.0,
                left_width: 3.0,
                right_width: 3.0
            },
            2.0
        )
        .is_ok(),
        "compound_top_width"
    );
    assert!(
        channel::shapes::compound_hydraulic_radius(
            &Compound {
                bottom_width: 2.0,
                side_slope: 1.0,
                bank_height: 1.0,
                left_width: 3.0,
                right_width: 3.0
            },
            2.0
        )
        .is_ok(),
        "compound_hydraulic_radius"
    );
    assert!(
        channel::shapes::compound_conveyance_dcm(
            &Compound {
                bottom_width: 2.0,
                side_slope: 1.0,
                bank_height: 1.0,
                left_width: 3.0,
                right_width: 3.0
            },
            2.0,
            0.03,
            0.04,
            1.0
        )
        .is_ok(),
        "compound_conveyance_dcm"
    );
    assert!(
        channel::shapes::compound_conveyance_scm(
            &Compound {
                bottom_width: 2.0,
                side_slope: 1.0,
                bank_height: 1.0,
                left_width: 3.0,
                right_width: 3.0
            },
            2.0,
            0.03,
            0.04,
            1.0
        )
        .is_ok(),
        "compound_conveyance_scm"
    );
}

#[test]
fn step_examples_succeed() {
    assert!(
        channel::step::standard_step_depth(
            Section::Rectangular { width: 3.0 },
            4.0,
            0.03,
            0.001,
            1.0,
            9.81,
            2.0,
            1.0
        )
        .is_ok(),
        "standard_step_depth"
    );
    assert!(
        channel::step::standard_step_profile(
            Section::Rectangular { width: 3.0 },
            Reach {
                discharge: 4.0,
                n: 0.03,
                slope: 0.001,
                k: 1.0,
                g: 9.81
            },
            2.0,
            &[1.0, 2.0],
            &mut [0.0; 2]
        )
        .is_ok(),
        "standard_step_profile"
    );
}

#[test]
fn uniform_examples_succeed() {
    assert!(
        channel::uniform::manning_discharge(
            Section::Rectangular { width: 3.0 },
            2.0,
            0.03,
            0.001,
            1.0
        )
        .is_ok(),
        "manning_discharge"
    );
    assert!(
        channel::uniform::chezy_discharge(Section::Rectangular { width: 3.0 }, 2.0, 50.0, 0.001)
            .is_ok(),
        "chezy_discharge"
    );
    assert!(
        channel::uniform::critical_slope(Section::Rectangular { width: 3.0 }, 4.0, 0.03, 1.0, 9.81)
            .is_ok(),
        "critical_slope"
    );
    assert!(
        channel::uniform::manning_roughness(
            Section::Rectangular { width: 3.0 },
            2.0,
            4.0,
            0.001,
            1.0
        )
        .is_ok(),
        "manning_roughness"
    );
    assert!(
        channel::uniform::chezy_coefficient(Section::Rectangular { width: 3.0 }, 2.0, 4.0, 0.001)
            .is_ok(),
        "chezy_coefficient"
    );
    assert!(
        channel::uniform::mean_boundary_shear_stress(
            Section::Rectangular { width: 3.0 },
            2.0,
            0.001,
            1000.0,
            9.81
        )
        .is_ok(),
        "mean_boundary_shear_stress"
    );
}

#[test]
fn weir_examples_succeed() {
    assert!(
        channel::weir::rectangular_weir_discharge(3.0_f64, 0.5, 1.0, 9.80665).is_ok(),
        "rectangular_weir_discharge"
    );
    assert!(
        channel::weir::v_notch_weir_discharge(1.0, 0.5, 0.62, 9.81).is_ok(),
        "v_notch_weir_discharge"
    );
    assert!(
        channel::weir::broad_crested_weir_discharge(3.0_f64, 0.5, 1.0, 9.80665).is_ok(),
        "broad_crested_weir_discharge"
    );
    assert!(
        channel::weir::rectangular_weir_head(3.0_f64, 1.0, 1.0, 9.80665).is_ok(),
        "rectangular_weir_head"
    );
    assert!(
        channel::weir::trapezoidal_weir_discharge(2.0_f64, 1.0, 0.5, 0.62, 9.81).is_ok(),
        "trapezoidal_weir_discharge"
    );
    assert!(
        channel::weir::trapezoidal_weir_head(2.0_f64, 1.0, 1.0, 0.62, 9.81).is_ok(),
        "trapezoidal_weir_head"
    );
    assert!(
        channel::weir::v_notch_weir_head(1.0_f64, 1.0, 0.62, 9.81).is_ok(),
        "v_notch_weir_head"
    );
}

#[test]
fn root_forms_accept_integer_widths_and_preserve_errors() {
    let section = Section::Rectangular { width: 3.0 };
    let plain = channel::flow_area(section, 2.0).unwrap();
    assert_eq!(
        channel::flow_area_ratio(section, 2_i32).unwrap().to_bits(),
        plain.to_bits()
    );
    assert_eq!(
        channel::flow_area_ratio(section, 2_i64).unwrap().to_bits(),
        plain.to_bits()
    );
    assert_eq!(
        channel::flow_area_ratio(section, (4_i64, 2_i64))
            .unwrap()
            .to_bits(),
        plain.to_bits()
    );
    assert!(channel::flow_area_ratio(section, (1_i64, 0_i64)).is_err());
    assert!(channel::flow_area_ratio(section, 9_007_199_254_740_993_i64).is_err());
    assert_eq!(
        channel::flow_area_ratio(section, -1_i32),
        channel::flow_area(section, -1.0)
    );
    assert_eq!(
        channel::flow_area(Section::Rectangular { width: 3.0_f32 }, 2.0),
        Ok(6.0)
    );
}
