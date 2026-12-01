# Compute full-barrel culvert outlet-control headwater

Compute culvert outlet-control headwater depth (m) and full-barrel head loss (m) for a circular or box culvert using the entrance, Manning friction, and exit energy balance.

## Compute barrel loss and headwater above the inlet invert

```rust
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, culvert_full_flow_loss, culvert_outlet_control_headwater,
};

let culvert = Culvert {
    barrel: Barrel::Box {
        span: 2.0_f64,
        rise: 2.0,
    }, // m
    length: 8.0,        // m
    n: 0.013,           // illustrative caller-supplied Manning roughness, SI convention
    entrance_loss: 0.5, // illustrative dimensionless coefficient
};
let (q, k, g, outlet_depth, slope) = (4.0, 1.0, 10.0, 2.0, 0.001); // SI
let loss = culvert_full_flow_loss(culvert, q, k, g)?;
let headwater = culvert_outlet_control_headwater(culvert, q, k, g, outlet_depth, slope)?;
assert!(loss > 0.0);
assert!((headwater - (outlet_depth + loss - culvert.length * slope)).abs() < 1e-12);
Ok::<(), Error>(())
```

## Inputs and valid ranges

Use consistent units. All numeric inputs must be finite; coefficients are caller inputs.

| Input | Unit (SI) | Valid range |
|---|---|---|
| Circular `diameter`; box `span`, `rise` | m | > 0 |
| `length`, `outlet_depth` | m | ≥ 0; outlet depth above outlet invert |
| `n` | s/m⅓ with SI `k = 1` | > 0 |
| `k` | dimensionless unit factor | > 0 |
| `g` | m/s² | > 0 |
| `entrance_loss` | dimensionless | ≥ 0 |
| `discharge` | m³/s | ≥ 0 |
| Bed `slope` | dimensionless | Any finite value; positive downhill |

Use `k = 1` in SI or `1.486` in US customary units with matching roughness. Use `Barrel::Circular { diameter }` for a circular barrel. See [culvert spec](../../spec/culvert.yaml) and [API](../../src/culvert.rs).

## Handle errors

Propagate with `?`. `InvalidInput` names a nonfinite or out-of-domain input, checking the barrel first. `NoValue` means the computed loss or headwater is nonfinite; check units and magnitudes. Negative computed headwater is allowed by the energy equation.

## Accuracy on the validation rows

[Validation report](../validation-report.json), `worst` in units of `epsilon * scale`, not percent or ULPs:

| Function | f64 | f32 |
|---|---|---|
| `culvert_full_flow_loss` | 1.338e0 | 9.282e-1 |
| `culvert_outlet_control_headwater` | 6.690e-1 | 4.704e-1 |

Bounds vary by row; both functions have route X rows. Fixture agreement does not validate chosen coefficients, full-barrel assumptions, or accuracy for all inputs or measured culverts.

## Pitfalls

The box crown is wetted; its perimeter differs from an open rectangular channel. Loss includes the exit velocity head with exit coefficient 1. Headwater equals outlet depth plus loss minus barrel fall. The caller must establish full-barrel outlet control. Part-full flow, inlet control, and FHWA HDS-5 inlet-control equations and coefficient tables are outside this release.

## Related calculations

[Manning flow](manning-chezy-discharge-and-normal-depth.md) describes open-channel uniform flow. [GVF steps](gradually-varied-flow-direct-and-standard-step.md) describe free-surface profiles. [Weir flow](weir-discharge-and-head.md) computes discharge over a crest.
