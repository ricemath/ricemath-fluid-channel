//! Exact full-barrel and boundary regressions for the fourth mutation group.

use ricemath_fluid_channel::culvert::{culvert_full_flow_discharge, culvert_full_flow_loss};
use ricemath_fluid_channel::step::{Reach, standard_step_profile};
use ricemath_fluid_channel::{Barrel, Culvert, Error, Float, Section, standard_step_depth};

fn full_barrel<T: Float>() {
    // A square of side 32 has A = 1024, P = 128, R = 8 and cbrt(R) = 2.
    // With unit n, L, g and V and k = 2, friction head is 1/64 and exit head is 1/2.
    let c = Culvert {
        barrel: Barrel::Box {
            span: T::from_f64(32.0),
            rise: T::from_f64(32.0),
        },
        length: T::ONE,
        n: T::ONE,
        entrance_loss: T::ZERO,
    };
    assert_eq!(
        culvert_full_flow_loss(c, T::from_f64(1024.0), T::TWO, T::ONE),
        Ok(T::from_f64(0.515_625))
    );
    // Independent exact head, rather than a round trip through the forward function.
    assert_eq!(
        culvert_full_flow_discharge(c, T::from_f64(0.515_625), T::TWO, T::ONE),
        Ok(T::from_f64(1024.0))
    );
}

#[test]
fn nonunit_manning_factor_has_exact_loss_and_discharge() {
    full_barrel::<f32>();
    full_barrel::<f64>();
}

fn zero_distances<T: Float>() {
    let s = Section::Rectangular { width: T::ONE };
    let reach = Reach {
        discharge: T::ONE,
        n: T::ONE,
        slope: T::ZERO,
        k: T::ONE,
        g: T::ONE,
    };
    for zero in [T::ZERO, -T::ZERO] {
        assert!(matches!(
            standard_step_depth(s, T::ONE, T::ONE, T::ZERO, T::ONE, T::ONE, T::ONE, zero),
            Err(Error::InvalidInput { name: "dx", .. })
        ));
        // Zero must be rejected both as the first station and after a valid station.
        for stations in [[zero, T::ONE], [T::ONE, zero]] {
            let mut depths = [T::from_f64(7.0); 2];
            assert!(matches!(
                standard_step_profile(s, reach, T::ONE, &stations, &mut depths),
                Err(Error::InvalidInput {
                    name: "stations",
                    ..
                })
            ));
            assert_eq!(depths, [T::from_f64(7.0); 2]);
        }
    }
}

#[test]
fn signed_zero_distances_fail_before_sign_comparisons() {
    zero_distances::<f32>();
    zero_distances::<f64>();
}
