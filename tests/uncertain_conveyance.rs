//! Conveyance `_propagate` gradients against central differences (algebra check only).

use ricemath_fluid_channel::shapes::{
    Compound, compound_conveyance_dcm, compound_conveyance_dcm_propagate, compound_conveyance_scm,
    compound_conveyance_scm_propagate,
};

fn comp(x: &[f64; 9]) -> Compound<f64> {
    Compound {
        bottom_width: x[0],
        side_slope: x[1],
        bank_height: x[2],
        left_width: x[3],
        right_width: x[4],
    }
}

fn plain(x: &[f64; 9], scm: bool) -> f64 {
    let c = comp(x);
    if scm {
        compound_conveyance_scm(&c, x[5], x[6], x[7], x[8]).unwrap()
    } else {
        compound_conveyance_dcm(&c, x[5], x[6], x[7], x[8]).unwrap()
    }
}

/// Given a point above the bank, when `_propagate` runs, then the gradient agrees with central
/// differences and the value has the bits of the plain call.
#[test]
fn conveyance_gradient_matches_differences() {
    let x = [4.0, 0.5, 1.0, 10.0, 6.0, 1.7, 0.03, 0.06, 1.0];
    let c = comp(&x);
    for scm in [false, true] {
        let r = if scm {
            compound_conveyance_scm_propagate(&c, x[5], x[6], x[7], x[8], [0.01; 9], None)
        } else {
            compound_conveyance_dcm_propagate(&c, x[5], x[6], x[7], x[8], [0.01; 9], None)
        }
        .unwrap();
        assert_eq!(r.output.value.to_bits(), plain(&x, scm).to_bits());
        for i in 0..9 {
            let h = 1e-6 * x[i];
            let (mut a, mut b) = (x, x);
            a[i] += h;
            b[i] -= h;
            let d = (plain(&a, scm) - plain(&b, scm)) / (2.0 * h);
            assert!(
                (r.gradient[i] - d).abs() <= 2e-6 * d.abs() + 1e-9,
                "scm {scm} slot {i}: {} vs {d}",
                r.gradient[i]
            );
        }
    }
}

/// Given the depth at the bank height, when the `_u` forms run, then the divided method gives a
/// corner with a warning and the single-channel method gives a jump.
#[test]
fn conveyance_seam_at_bank() {
    let x = [4.0, 0.0, 1.0, 10.0, 6.0, 1.0, 0.03, 0.06, 1.0];
    let c = comp(&x);
    let mut sd = [0.0; 9];
    sd[5] = 0.01;
    let d = compound_conveyance_dcm_propagate(&c, x[5], x[6], x[7], x[8], sd, None).unwrap();
    assert!(d.output.warning.is_some());
    assert!(compound_conveyance_scm_propagate(&c, x[5], x[6], x[7], x[8], sd, None).is_err());
}
