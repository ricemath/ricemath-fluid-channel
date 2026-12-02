//! Validation of trapezoidal discharge and inverse weir heads.
mod common;
use ricemath_fluid_channel::weir::{trapezoidal_weir_discharge, trapezoidal_weir_head, v_notch_weir_head};
#[test]
fn zero_flow() {
    assert_eq!(trapezoidal_weir_discharge(2.0_f64, 1.0, 0.0, 0.62, 9.81).unwrap(), 0.0);
    assert_eq!(trapezoidal_weir_head(2.0_f64, 1.0, 0.0, 0.62, 9.81).unwrap(), 0.0);
    assert_eq!(v_notch_weir_head(1.0_f64, 0.0, 0.62, 9.81).unwrap(), 0.0);
}
