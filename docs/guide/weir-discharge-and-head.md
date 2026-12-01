# Compute rectangular, V-notch, and broad-crested weir flow

Compute sharp-crested rectangular or V-notch (triangular) weir discharge (m³/s), broad-crested weir discharge (m³/s), and rectangular weir head (m) using a caller-supplied discharge coefficient.

## Compute weir discharge and recover rectangular head

```rust
use ricemath_fluid_channel::{
    Error, broad_crested_weir_discharge, rectangular_weir_discharge, rectangular_weir_head,
    v_notch_weir_discharge,
};

let (width, head, cd, g) = (3.0_f64, 0.5, 1.0, 9.80665); // m, m, dimensionless, m/s^2
let rectangular = rectangular_weir_discharge(width, head, cd, g)?;
let broad = broad_crested_weir_discharge(width, head, cd, g)?;
let notch = v_notch_weir_discharge(core::f64::consts::FRAC_PI_2, head, cd, g)?;
let recovered = rectangular_weir_head(width, rectangular, cd, g)?;
assert!(rectangular > 0.0 && broad > 0.0 && notch > 0.0);
assert!((recovered - head).abs() < 1e-12);
assert_eq!(rectangular_weir_discharge(width, 0.0, cd, g)?, 0.0);
Ok::<(), Error>(())
```

## Inputs and valid ranges

All numeric inputs must be finite and use consistent units. Example `cd = 1` is illustrative, not a recommendation.

| Input | Unit (SI) | Valid range |
|---|---|---|
| `width` | m | > 0 for rectangular and broad crests |
| `head` | m above crest or notch vertex | ≥ 0 |
| `discharge` (head inverse) | m³/s | ≥ 0 |
| `cd` | dimensionless | > 0, supplied by caller |
| `g` | m/s² | > 0 |
| `angle` (full V-notch angle) | radians | 0 < angle < π |

See [weir spec](../../spec/weir.yaml) and [API](../../src/weir.rs).

## Handle errors

Propagate errors with `?`. `InvalidInput` names a nonfinite or out-of-domain argument. `NoValue` means arithmetic produced a nonfinite result; check units and magnitudes. Zero head and zero discharge in the inverse are accepted.

## Accuracy on the validation rows

[Validation report](../validation-report.json), `worst` in units of `epsilon * scale`, not percent or ULPs:

| Function | f64 | f32 |
|---|---|---|
| `rectangular_weir_discharge` | 7.284e-1 | 8.136e-1 |
| `v_notch_weir_discharge` | 1.376e0 | 1.170e0 |
| `broad_crested_weir_discharge` | 1.831e0 | 1.415e0 |
| `rectangular_weir_head` | 9.427e-1 | 9.618e-1 |

Bounds vary by fixture row. All four functions have route X rows. Fixture agreement does not validate the chosen coefficient or establish accuracy for all inputs or measured flows.

## Pitfalls

Head is above the crest, not above the channel invert. Use the full V-notch angle in radians, not degrees or the half angle. The inverse applies to sharp-crested rectangular weirs only. No Rehbock or Kindsvater-Carter coefficient correlation or coefficient table is supplied; see [release scope](../../PLAN.md).

## Related calculations

[Critical flow](froude-number-and-critical-depth.md) explains the broad-crest relation. [Channel geometry](channel-section-geometry.md) describes approach sections. [Culvert outlet control](culvert-outlet-control-headwater.md) uses a different headwater balance.
