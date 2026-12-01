# Compute specific energy and alternate depth

Compute open-channel specific energy head (m) and the alternate depth (m) with the same energy at a fixed discharge, using depth plus velocity head.
Use `specific_energy` for E = y + V²/(2g), with V = Q/A, and `alternate_depth` for the root across critical depth.

## Compute energy and the other depth

```rust
use ricemath_fluid_channel::{Error, Section, alternate_depth, specific_energy};

let section = Section::Rectangular { width: 1.0_f64 }; // m
let depth = 1.0; // m above the invert
let discharge = 4.0; // m^3/s
let g = 8.0; // m/s^2, caller-selected gravity
let energy = specific_energy(section, depth, discharge, g)?;
let alternate = alternate_depth(section, depth, discharge, g)?;
println!("Specific energy={energy} m, alternate depth={alternate} m");
assert!((specific_energy(section, alternate, discharge, g)? - energy).abs() < 1e-12);
assert!(alternate > depth);
Ok::<(), Error>(())
```

## Inputs and valid ranges

Use one consistent unit system. All inputs must be finite.

| Input | Unit (SI) | Valid range | Outside range |
|---|---|---|---|
| Section widths, diameter | m | > 0 | `InvalidInput` |
| Section side slope | horizontal/vertical | Trapezoid ≥ 0; triangle > 0 | `InvalidInput` |
| `depth` | m | > 0; ≤ circular diameter | `InvalidInput` |
| `discharge` | m³/s | ≥ 0 for energy; > 0 for alternate depth | `InvalidInput` |
| `g` | m/s² | > 0 | `InvalidInput` |

See [energy spec](../../spec/energy.yaml) and [API](../../src/energy.rs).

## Handle errors

Propagate errors with `?` or display them to the caller.
For `InvalidInput`, fix section fields, depth, discharge, then gravity in that check order.
`NoValue` means numeric range failure or no alternate depth within a circular section.
In particular, no circular alternate exists when E(diameter) < E(input depth).
`NoConvergence` means the inverse solver reached its limit; report the failed calculation.

## Accuracy on the validation rows

[Validation report](../validation-report.json), `worst` by function:

| Function | f64 | f32 |
|---|---|---|
| `specific_energy` | 3.870e0 | 3.341e0 |
| `alternate_depth` | 9.588e-1 | 1.238e0 |

`worst` is error in units of `epsilon * scale`, not percent or ULPs; root scales include conditioning.
Alternate depth has zero route X comparisons; energy has them for both types.
Fixtures omit depths within 1e-4 of critical depth; results do not guarantee accuracy there or for all inputs.

## Pitfalls

Specific energy is a length above the channel invert, not energy in joules.
At critical depth the two roots coincide; away from it the alternate is on the opposite flow branch.
Zero discharge gives energy equal to depth but cannot be used for alternate depth.
Use `f64` when `f32` range or precision is insufficient; the spec includes an energy case finite only in `f64`.
Alternate depth is an equal-energy root; a hydraulic jump instead uses equal momentum and loses energy.

## Related calculations

[Geometry](channel-section-geometry.md) supplies area; [critical flow](froude-number-and-critical-depth.md) locates the energy minimum.
[Manning and Chezy](manning-chezy-discharge-and-normal-depth.md) compute uniform-flow depths.
For a hydraulic jump, see [`specific_force`, `sequent_depth`, and `jump_head_loss`](../../src/jump.rs).
