# Compute hydraulic jump sequent depth and head loss

Compute hydraulic jump sequent (conjugate) depth (m), specific force or momentum function (m³), and head loss (m) using momentum balance and the rectangular Belanger relation.

## Compute the equal-momentum depth and energy loss

```rust
use ricemath_fluid_channel::{Error, Section, jump_head_loss, sequent_depth, specific_force};

let section = Section::Rectangular { width: 1.0_f64 }; // m
let (depth, discharge, g) = (1.0, 2.0, 1.0); // m, m^3/s, m/s^2; illustrative gravity
let sequent = sequent_depth(section, depth, discharge, g)?;
let loss = jump_head_loss(section, depth, discharge, g)?;
let momentum = specific_force(section, depth, discharge, g)?;
assert!(sequent > depth && loss > 0.0);
assert!((specific_force(section, sequent, discharge, g)? - momentum).abs() < 1e-12);
Ok::<(), Error>(())
```

## Inputs and valid ranges

Use consistent units. All numeric inputs must be finite.

Section widths and diameters must be > 0 m; depth must be > 0 m and ≤ a circle's diameter. Trapezoid side slopes are ≥ 0; triangle side slopes are > 0 (horizontal/vertical).
Discharge is ≥ 0 m³/s for specific force and > 0 m³/s for sequent depth and loss. Gravity `g` is > 0 m/s².

## Handle errors

Propagate errors with `?`. Correct the named input for `InvalidInput`. `NoValue` means numeric range failure or no paired depth within a circle. `NoConvergence` means the inverse solver reached its limit; report the inputs.

## Accuracy on the validation rows

[Validation report](../validation-report.json), `worst` in units of `epsilon * scale`, not percent or ULPs:

| Function | f64 | f32 |
|---|---|---|
| `specific_force` | 1.127e1 | 5.734e0 |
| `sequent_depth` | 1.555e0 | 1.845e0 |
| `jump_head_loss` | 1.241e0 | 1.065e0 |

Bounds vary by row; root scales include conditioning. Only specific force has route X rows here. Fixture results do not guarantee accuracy for all inputs or measured channels.

## Pitfalls

Specific force is a volume, not force in newtons. Sequent depths have equal momentum; alternate depths have equal energy. For a physical jump, start with the lower, supercritical depth. The loss function returns a nonnegative loss for the paired depths in either order.

## Related calculations

[Critical flow](froude-number-and-critical-depth.md) identifies the flow branch. [Specific energy and alternate depth](specific-energy-and-alternate-depth.md) use energy balance. [GVF steps](gradually-varied-flow-direct-and-standard-step.md) describe gradually varied flow.
