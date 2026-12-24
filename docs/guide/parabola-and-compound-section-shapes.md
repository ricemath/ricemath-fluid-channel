# Compute parabola and compound section geometry and conveyance

Compute area (m²), top width (m), wetted perimeter (m) and hydraulic radius (m) of a parabolic section and of a compound section (a trapezoidal main channel with a flat floodplain on each side), and the compound conveyance K = Q/√S (m³/s) by the divided-channel or the single-channel method.

## Compute the geometry and the conveyance

```rust
use ricemath_fluid_channel::Error;
use ricemath_fluid_channel::shapes::{self, Compound};

// Parabola: half width c sqrt(y); c in m^(1/2), depth in m.
let (c, y) = (1.5_f64, 4.0);
let area = shapes::parabola_area(c, y)?;
let width = shapes::parabola_top_width(c, y)?;
let perimeter = shapes::parabola_wetted_perimeter(c, y)?;
let radius = shapes::parabola_hydraulic_radius(c, y)?;
let line = format!("parabola: A={area} m^2, T={width} m, P={perimeter:.4} m, R={radius:.4} m");
println!("{line}");
assert_eq!(line, "parabola: A=16 m^2, T=6 m, P=10.4648 m, R=1.5289 m");
assert!((radius - area / perimeter).abs() < 1e-12);

// Compound: rectangular main channel, flat floodplain on each side at the bank height.
let (b, z, h, left, right) = (4.0_f64, 0.0, 1.0, 10.0, 6.0); // m, H/V, m, m, m
let section = Compound {
    bottom_width: b,
    side_slope: z,
    bank_height: h,
    left_width: left,
    right_width: right,
};
let depth = 1.5; // m above the main-channel invert
let area = shapes::compound_flow_area(&section, depth)?;
let perimeter = shapes::compound_wetted_perimeter(&section, depth)?;
let width = shapes::compound_top_width(&section, depth)?;
let radius = shapes::compound_hydraulic_radius(&section, depth)?;
let line = format!("compound: A={area} m^2, P={perimeter} m, T={width} m, R={radius:.4} m");
println!("{line}");
assert_eq!(line, "compound: A=14 m^2, P=23 m, T=20 m, R=0.6087 m");

// Conveyance K = Q / sqrt(S) in m^3/s; both roughness values are the caller's.
let (n_main, n_plain, k) = (0.03, 0.06, 1.0);
let dcm = shapes::compound_conveyance_dcm(&section, depth, n_main, n_plain, k)?;
let scm = shapes::compound_conveyance_scm(&section, depth, n_main, n_plain, k)?;
let line = format!("K divided={dcm:.3}, K single={scm:.3} m^3/s");
println!("{line}");
assert_eq!(line, "K divided=280.668, K single=189.547 m^3/s");
let by_hand = 6.0 / n_main + 8.0 * (8.0_f64 / 17.0).powf(2.0 / 3.0) / n_plain;
assert!((dcm - by_hand).abs() < 1e-9 * by_hand);
Ok::<(), Error>(())
```

## Inputs and valid ranges

These functions are in `ricemath_fluid_channel::shapes`, not at the crate root. Finite inputs, one consistent unit system. Parabola: half width `c√y`, `c` > 0 m^½, depth ≥ 0 m. `Compound`: `bottom_width` and `bank_height` > 0, `side_slope` (horizontal over vertical), `left_width` and `right_width` ≥ 0; depth is measured from the main-channel invert. The conveyance functions need depth > 0, and `n_main`, `n_plain` and the unit factor `k` (1 for SI) > 0.

## Handle errors

Propagate with `?`. `InvalidInput` names the first bad field (for example `bank_height`). `NoValue` means the result is not finite.

## Accuracy on the validation rows

These functions are not in the [validation report](../validation-report.json). `tests/shapes.rs` compares all ten with mpmath values at 100 digits (40 rows, `tests/data/shapes.tsv`) within a relative error of 1e-13 for `f64` and 2e-5 for `f32`. This does not show that the roughness values fit your channel.

## Pitfalls

The divided-channel method adds the conveyances of the main channel and the floodplains and leaves the vertical cuts between them dry. The single-channel method uses the whole area and perimeter with a composite roughness, so it gives a smaller K when the floodplain is much rougher (above, 189.5 against 280.7). Below the bank height the floodplains are dry (by hand above: main channel A=6, P=6; floodplains A=8, P=17). Horseshoe and egg shapes are not built.

## Related calculations

[Channel geometry](channel-section-geometry.md) covers the four standard sections. [Manning and Chezy discharge](manning-chezy-discharge-and-normal-depth.md) turns a conveyance into discharge with `Q = K√S`.
