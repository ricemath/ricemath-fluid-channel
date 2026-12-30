//! Checks of the supplied source equations and the documented derivations.

use ricemath_fluid_channel::*;

fn close(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs().max(1.0),
        "actual={actual}, expected={expected}"
    );
}

#[test]
fn named_records_are_closed() {
    // The published package does not contain the repository's citation register.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").is_file() {
        return;
    }
    // The register is joined from docs/missing-citations.d/: ask the tool for the text.
    let shown = std::process::Command::new("python3")
        .args([
            "-I",
            "tools/parts.py",
            "--show",
            "docs/missing-citations.txt",
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(shown.status.success(), "tools/parts.py --show failed");
    let gaps = String::from_utf8(shown.stdout).unwrap();
    for line in gaps.lines() {
        let name = line.split('\t').next().unwrap();
        let target = [
            "rectangular_weir_discharge",
            "v_notch_weir_discharge",
            "trapezoidal_weir_discharge",
            "broad_crested_weir_discharge",
            "manning_discharge",
            "manning_roughness",
            "friction_slope",
            "critical_slope",
            "compound_conveyance_dcm",
            "normal_depth",
            "chezy_discharge",
            "chezy_coefficient",
            "chezy_normal_depth",
            "compound_conveyance_scm",
            "standard_step_depth",
            "standard_step_profile",
            "culvert_full_flow_loss",
            "culvert_full_flow_discharge",
            "culvert_outlet_control_headwater",
            "culvert_outlet_control_discharge",
        ]
        .iter()
        .any(|base| name == *base || name.strip_prefix(base).is_some_and(|s| s.starts_with('_')));
        assert!(!target, "citation still open: {line}");
    }
}

#[test]
fn rectangular_strips_and_broad_crest_source_equations() {
    // Given caller coefficients and SI inputs, the printed USBR equations give Q.
    let (cd, g, b, h) = (0.61, 9.81_f64, 2.3, 0.7_f64);
    let rectangular = cd * (2.0 / 3.0) * (2.0 * g).sqrt() * b * h.powf(1.5);
    close(
        rectangular_weir_discharge(b, h, cd, g).unwrap(),
        rectangular,
        2e-14,
    );
    // Eq. (2-40), Cv = 1; the unit coefficient remains a caller input.
    let broad = cd * (2.0 / 3.0) * (2.0 * g / 3.0).sqrt() * b * h.powf(1.5);
    close(
        broad_crested_weir_discharge(b, h, cd, g).unwrap(),
        broad,
        2e-14,
    );
    close(rectangular_weir_discharge(b, 0.0, cd, g).unwrap(), 0.0, 0.0);
    close(
        broad_crested_weir_discharge(b, 0.0, cd, g).unwrap(),
        0.0,
        0.0,
    );
}

#[test]
fn notch_derivatives_recover_strip_integrals() {
    // Q(H) differentiates to the integral of the width derivative times strip speed.
    let (cd, g, angle, b, z) = (0.62, 9.81_f64, 1.2_f64, 1.7, 0.8);
    for h in [0.2_f64, 1.3] {
        let delta = h * 1e-5;
        let v = |head| v_notch_weir_discharge(angle, head, cd, g).unwrap();
        let t = |head| trapezoidal_weir_discharge(b, z, head, cd, g).unwrap();
        let v_prime = cd * (2.0 * g).sqrt() * (4.0 / 3.0) * (angle / 2.0).tan() * h.powf(1.5);
        let t_prime = cd * (2.0 * g).sqrt() * (b * h.sqrt() + (4.0 / 3.0) * z * h.powf(1.5));
        close((v(h + delta) - v(h - delta)) / (2.0 * delta), v_prime, 2e-9);
        close((t(h + delta) - t(h - delta)) / (2.0 * delta), t_prime, 2e-9);
    }
    close(v_notch_weir_discharge(angle, 0.0, cd, g).unwrap(), 0.0, 0.0);
    assert!(v_notch_weir_discharge(0.0, 1.0, cd, g).is_err());
}

#[test]
fn manning_source_equation_and_rearrangements() {
    // A = 8, P = 8, R = 1, independent rectangular geometry.
    let section = Section::Rectangular { width: 4.0_f64 };
    let (n, slope, g) = (0.025, 0.003_f64, 9.81);
    for k in [1.0, 1.486] {
        let q = k / n * 8.0 * slope.sqrt();
        close(
            manning_discharge(section, 2.0, n, slope, k).unwrap(),
            q,
            2e-14,
        );
        close(
            manning_roughness(section, 2.0, q, slope, k).unwrap(),
            n,
            2e-14,
        );
        close(friction_slope(section, 2.0, q, n, k).unwrap(), slope, 2e-14);
        let yc = (q * q / (g * 16.0)).cbrt();
        let area = 4.0 * yc;
        let radius = area / (4.0 + 2.0 * yc);
        let sc = (q * n / (k * area * radius.powf(2.0 / 3.0))).powi(2);
        close(critical_slope(section, q, n, k, g).unwrap(), sc, 2e-12);
    }
    close(
        manning_discharge(section, 2.0, n, 0.0, 1.0).unwrap(),
        0.0,
        0.0,
    );
}

#[test]
fn uniform_derivation_satisfies_force_balance_and_normal_roots() {
    let section = Section::Rectangular { width: 4.0_f64 };
    let (c, slope, rho, g) = (40.0, 0.003_f64, 1000.0, 9.81);
    let q = chezy_discharge(section, 2.0, c, slope).unwrap();
    let velocity = q / 8.0;
    // tau = rho*g/C^2 * V^2 and tau*P = rho*g*A*S.
    let tau = rho * g / (c * c) * velocity * velocity;
    close(tau * 8.0, rho * g * 8.0 * slope, 2e-14);
    close(chezy_coefficient(section, 2.0, q, slope).unwrap(), c, 2e-14);
    close(
        chezy_normal_depth(section, q, c, slope).unwrap(),
        2.0,
        2e-12,
    );
    let manning_q = 8.0 / 0.025 * slope.sqrt();
    close(
        normal_depth(section, manning_q, 0.025, slope, 1.0).unwrap(),
        2.0,
        2e-12,
    );
    assert!(normal_depth(section, manning_q, 0.025, 0.0, 1.0).is_err());
}

fn compound() -> shapes::Compound<f64> {
    shapes::Compound {
        bottom_width: 4.0,
        side_slope: 0.0,
        bank_height: 1.0,
        left_width: 2.0,
        right_width: 3.0,
    }
}

#[test]
fn divided_channel_source_sums_selected_subdivisions() {
    let channel = compound();
    // At y=2: main (A,P)=(8,6); combined plains (A,P)=(5,7).
    let expected = 8.0 / 0.025 * (8.0_f64 / 6.0).powf(2.0 / 3.0)
        + 5.0 / 0.04 * (5.0_f64 / 7.0).powf(2.0 / 3.0);
    close(
        shapes::compound_conveyance_dcm(&channel, 2.0, 0.025, 0.04, 1.0).unwrap(),
        expected,
        2e-14,
    );
}

#[test]
fn single_channel_derivation_preserves_area_at_common_velocity() {
    let (area, perimeter, slope) = (13.0, 13.0, 0.002_f64);
    let conveyance = shapes::compound_conveyance_scm(&compound(), 2.0, 0.025, 0.04, 1.0).unwrap();
    let velocity = conveyance * slope.sqrt() / area;
    // Common V and S in Manning's equation give each effective R_i and A_i = P_i R_i.
    let main_radius = (velocity * 0.025 / slope.sqrt()).powf(1.5);
    let plain_radius = (velocity * 0.04 / slope.sqrt()).powf(1.5);
    close(6.0 * main_radius + 7.0 * plain_radius, area, 2e-14);
    let weighted = 6.0 * 0.025_f64.powf(1.5) + 7.0 * 0.04_f64.powf(1.5);
    let ne = (weighted / perimeter).powf(2.0 / 3.0);
    close(
        conveyance,
        area / ne * (area / perimeter).powf(2.0 / 3.0),
        2e-14,
    );
}

#[test]
fn standard_steps_satisfy_signed_energy_equation() {
    let section = Section::Rectangular { width: 4.0_f64 };
    let reach = step::Reach {
        discharge: 2.0,
        n: 0.025,
        slope: 0.002,
        k: 1.0,
        g: 9.81,
    };
    let energy = |y: f64| y + (reach.discharge / (4.0 * y)).powi(2) / (2.0 * reach.g);
    let friction = |y: f64| {
        let a = 4.0 * y;
        (reach.n * reach.discharge / (a * (a / (4.0 + 2.0 * y)).powf(2.0 / 3.0))).powi(2)
    };
    for (start, stations) in [(1.5, [2.0, 5.0]), (0.15, [-2.0, -5.0])] {
        let mut depths = [0.0; 2];
        standard_step_profile(section, reach, start, &stations, &mut depths).unwrap();
        let (mut previous, mut x) = (start, 0.0);
        for (next_x, y) in stations.into_iter().zip(depths) {
            let dx = next_x - x;
            let rhs =
                energy(previous) + dx * (friction(previous) + friction(y)) / 2.0 - reach.slope * dx;
            close(energy(y), rhs, 2e-11);
            close(
                standard_step_depth(
                    section,
                    reach.discharge,
                    reach.n,
                    reach.slope,
                    reach.k,
                    reach.g,
                    previous,
                    dx,
                )
                .unwrap(),
                y,
                2e-12,
            );
            (previous, x) = (y, next_x);
        }
    }
}

#[test]
fn culvert_derivation_sums_losses_and_inverts_headwater() {
    let culvert = Culvert {
        barrel: Barrel::Box {
            span: 2.0_f64,
            rise: 1.0,
        },
        length: 30.0,
        n: 0.025,
        entrance_loss: 0.5,
    };
    let (q, g, k, outlet, slope) = (3.0_f64, 9.81, 1.0, 1.2, 0.01);
    let v = q / 2.0;
    let speed_head = v * v / (2.0 * g);
    let sf = (culvert.n * v / (k * (2.0_f64 / 6.0).powf(2.0 / 3.0))).powi(2);
    let loss = (1.0 + culvert.entrance_loss) * speed_head + sf * culvert.length;
    close(
        culvert_full_flow_loss(culvert, q, k, g).unwrap(),
        loss,
        2e-14,
    );
    close(
        culvert_full_flow_discharge(culvert, loss, k, g).unwrap(),
        q,
        2e-14,
    );
    let hw = outlet + loss - culvert.length * slope;
    close(
        culvert_outlet_control_headwater(culvert, q, k, g, outlet, slope).unwrap(),
        hw,
        2e-14,
    );
    close(
        culvert_outlet_control_discharge(culvert, hw, k, g, outlet, slope).unwrap(),
        q,
        2e-14,
    );
    close(
        culvert_full_flow_discharge(culvert, 0.0, k, g).unwrap(),
        0.0,
        0.0,
    );
    assert!(culvert_outlet_control_discharge(culvert, -10.0, k, g, outlet, slope).is_err());
}
