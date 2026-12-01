# Compute Froude number and critical depth

Compute open-channel Froude number (dimensionless) and critical depth (m), where the Froude number is one, from section geometry, discharge, and gravity.
The Froude relation uses hydraulic depth, area/top width; inputs may use any consistent unit system.

## Compute flow regime and critical depth

```rust
use ricemath_fluid_channel::{Error, Section, critical_depth, froude_number};

let section = Section::Rectangular { width: 1.0_f64 }; // m
let depth = 0.4; // m above the invert
let discharge = 1.6; // m^3/s
let g = 10.0; // m/s^2, caller-selected gravity
let fr = froude_number(section, depth, discharge, g)?;
let critical = critical_depth(section, discharge, g)?;
println!("Fr={fr}, critical depth={critical} m");
assert!((fr - 2.0).abs() < 1e-12);
assert!((froude_number(section, critical, discharge, g)? - 1.0).abs() < 1e-12);
Ok::<(), Error>(())
```

## Inputs and valid ranges

All inputs must be finite; violations return `Error::InvalidInput` with the input name.

| Input | Unit (SI) | Valid range | Outside range |
|---|---|---|---|
| Section widths, diameter | m | > 0 | `InvalidInput` |
| Section side slope | horizontal/vertical | Trapezoid ≥ 0; triangle > 0 | `InvalidInput` |
| `depth` (Froude only) | m | > 0; ≤ circular diameter | `InvalidInput` |
| `discharge` | m³/s | ≥ 0 for Froude; > 0 for critical depth | `InvalidInput` |
| `g` | m/s² | > 0 | `InvalidInput` |

See [critical-flow spec](../../spec/critical.yaml) and [API](../../src/critical.rs).

## Handle errors

Use `?` to propagate errors or display the error to the caller.
Correct `InvalidInput` in order: section, depth if used, discharge, then gravity.
`NoValue` means a required value is outside the type's range; check units and magnitudes.
`NoConvergence` means the critical-depth solver reached its limit; report the failed calculation.

## Accuracy on the validation rows

[Validation report](../validation-report.json), `worst` by function:

| Function | f64 | f32 |
|---|---|---|
| `froude_number` | 2.780e0 | 2.640e0 |
| `critical_depth` | 1.270e0 | 1.359e0 |

`worst` is error in units of `epsilon * scale`, not percent or ULPs; root scales include conditioning.
Both functions have zero route X comparisons in this report; see [validation routes](../../PLAN.md).
Fixture agreement does not establish accuracy for all inputs or measured flow.

## Pitfalls

Fr > 1 is supercritical and Fr < 1 is subcritical for an open free surface.
A full circle returns Fr = 0 because top width is zero; this does not model pressurized pipe flow.
Critical depth is below the diameter for a circle; rectangle and triangle use closed forms.
Use a discharge magnitude, not signed flow; gravity must use the same length units as the section.
`f32` has less range and precision; extreme inputs can return `NoValue` even when `f64` succeeds.

## Related calculations

[Section geometry](channel-section-geometry.md) supplies area and top width.
[Manning and Chezy](manning-chezy-discharge-and-normal-depth.md) provide `critical_slope`.
[Alternate depth](specific-energy-and-alternate-depth.md) lies across critical depth.
