# Compute trapezoidal weir flow and the head of a trapezoidal or V-notch weir

Compute sharp-crested trapezoidal weir discharge (m³/s), and recover the head (m) above the crest from a known discharge for a trapezoidal or a V-notch weir, using a caller-supplied discharge coefficient.

## Compute trapezoidal discharge and recover the heads

```rust
use ricemath_fluid_channel::Error;
use ricemath_fluid_channel::weir::{
    rectangular_weir_discharge, trapezoidal_weir_discharge, trapezoidal_weir_head,
    v_notch_weir_discharge, v_notch_weir_head,
};

let (width, side_slope, head, cd, g) = (2.0_f64, 0.25, 0.4, 0.6, 9.80665); // m, H/V, m, -, m/s^2
let q = trapezoidal_weir_discharge(width, side_slope, head, cd, g)?;
let recovered = trapezoidal_weir_head(width, side_slope, q, cd, g)?;
let line = format!("trapezoidal: Q={q:.5} m^3/s, head={recovered:.6} m");
println!("{line}");
assert_eq!(line, "trapezoidal: Q=0.93216 m^3/s, head=0.400000 m");
// Zero side slope is the rectangular weir; side slopes add flow at the same head.
let rectangular = rectangular_weir_discharge(width, head, cd, g)?;
assert!((trapezoidal_weir_discharge(width, 0.0, head, cd, g)? - rectangular).abs() < 1e-12);
assert!(q > rectangular);

let angle = core::f64::consts::FRAC_PI_2; // full notch angle, rad
let notch_q = v_notch_weir_discharge(angle, head, cd, g)?;
let notch_head = v_notch_weir_head(angle, notch_q, cd, g)?;
let line = format!("V-notch: Q={notch_q:.5} m^3/s, head={notch_head:.6} m");
println!("{line}");
assert_eq!(line, "V-notch: Q=0.14341 m^3/s, head=0.400000 m");
assert_eq!(v_notch_weir_head(angle, 0.0, cd, g)?, 0.0);
Ok::<(), Error>(())
```

## Inputs and valid ranges

Finite inputs, one consistent unit system. These functions are in `ricemath_fluid_channel::weir`. Crest width > 0 m; side slope (horizontal over vertical, each side) ≥ 0, where 0 is a rectangular weir; head and discharge ≥ 0. The coefficient `cd` (dimensionless) and `g` (m/s²) are > 0; `cd = 0.6` above is illustrative. The full V-notch angle is in radians, strictly between 0 and π.

## Handle errors

Propagate with `?`. `InvalidInput` names the first bad argument. `NoValue` means a nonfinite result. The trapezoidal head is a root search and can return `NoConvergence`. Zero discharge gives zero head.

## Accuracy on the validation rows

These functions are not in the [validation report](../validation-report.json). `tests/weir_heads.rs` replays 11 rows of each of the three (8 values and 3 error rows) from `tests/data/weir_heads.tsv` and the `f32` file, each within its bound of a multiple of epsilon. This does not validate the coefficient you choose.

## Pitfalls

The head is above the crest or the notch vertex. The trapezoidal formula takes one side slope for both sides and one coefficient for the whole crest. Use the full angle, not the half angle.

## Related calculations

[Rectangular, V-notch and broad-crested weirs](weir-discharge-and-head.md) gives the forward discharge for the other shapes. [Critical flow](froude-number-and-critical-depth.md) explains the energy basis.
