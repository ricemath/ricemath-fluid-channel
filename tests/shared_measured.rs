//! The measured-value types are the shared types of `ricemath-core`.

use num_core::Fraction;
use num_core::measured::Measured;
use ricemath_fluid_channel::uncertain::UncertainError;
use ricemath_fluid_channel::weir::rectangular_weir_discharge_u;

#[test]
fn shared_measured_goes_into_a_u_function_with_no_conversion() {
    let m = |v: f64| Measured::new(v, 0.01).unwrap();
    let r =
        rectangular_weir_discharge_u(m(2.0), m(0.3), Measured::exact(0.62), Measured::exact(9.81))
            .unwrap();
    assert!(r.value > 0.0);
    assert!(r.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_an_input_with_no_uncertainty() {
    let half = Fraction::new(1, 2).unwrap();
    let m = Measured::<f64>::from_fraction(half).unwrap();
    assert_eq!((m.value(), m.std_dev()), (0.5, 0.0));
    let r = rectangular_weir_discharge_u(
        Measured::exact(2.0),
        Measured::from_fraction(Fraction::new(3, 10).unwrap()).unwrap(),
        Measured::exact(0.62),
        Measured::exact(9.81),
    )
    .unwrap();
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn shared_error_becomes_the_local_error_with_the_same_text() {
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
