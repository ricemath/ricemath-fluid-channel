# Compute gradually varied flow with direct and standard steps

Compute gradually varied flow (GVF) depth gradient dy/dx, Manning friction slope, direct step distance (m), and standard step depth (m) for a water surface profile.

## Compute a gradient, distance, and next station depth

```rust
use ricemath_fluid_channel::{
    Error, Section, direct_step_length, friction_slope, gvf_slope, standard_step_depth,
};

let section = Section::Rectangular { width: 3.0_f64 }; // m
let (q, n, slope, k, g) = (1.0, 0.013, 0.001, 1.0, 9.80665); // SI
let sf = friction_slope(section, 1.0, q, n, k)?;
let gradient = gvf_slope(section, 1.0, q, n, slope, k, g)?;
let distance = direct_step_length(section, q, n, slope, k, g, [1.0, 1.1], 64)?;
let upstream = standard_step_depth(section, q, n, slope, k, g, 1.0, 10.0)?;
assert!(sf > 0.0 && gradient > 0.0 && distance > 0.0);
assert!(upstream > 0.0 && upstream < 1.0);
Ok::<(), Error>(())
```

## Inputs and valid ranges

All numeric inputs must be finite; use consistent units and caller-supplied Manning roughness.

| Input | Unit (SI) | Valid range |
|---|---|---|
| Section widths, diameter; depth(s) | m | > 0; circular depth ≤ diameter |
| Section side slope | horizontal/vertical | Trapezoid ≥ 0; triangle > 0 |
| `discharge` | m³/s | ≥ 0 for slopes; > 0 for steps |
| `n` | s/m⅓ with SI `k = 1` | > 0 |
| `k` | dimensionless unit factor | > 0 |
| `g` | m/s² | > 0; used for GVF and steps |
| Bed `slope` | dimensionless | Any finite value; unused by friction slope |
| `steps` | count | ≥ 1 for direct step |
| `dx` | m | > 0 upstream if subcritical; < 0 downstream if supercritical |

Use `k = 1` in SI or `1.486` in US customary units with matching roughness. See [GVF spec](../../spec/gvf.yaml), [step spec](../../spec/step.yaml), and [step API](../../src/step.rs).

## Handle errors

Propagate with `?`. `InvalidInput` names an invalid domain or zero `dx`. `OutOfRange` names `dx` when its direction disagrees with the flow branch. `NoValue` includes critical-flow singularities, zero direct-step denominators, numeric range failure, or no standard-step root on the branch. `NoConvergence` means an inverse solver reached its limit.

## Accuracy on the validation rows

[Validation report](../validation-report.json), `worst` in units of `epsilon * scale`, not percent or ULPs:

| Function | f64 | f32 |
|---|---|---|
| `friction_slope` | 3.968e0 | 5.523e0 |
| `gvf_slope` | 1.607e0 | 2.721e0 |
| `direct_step_length` | 2.340e0 | 3.067e0 |
| `standard_step_depth` | 7.391e-1 | 7.071e-1 |

Bounds vary by row. Standard step has no route X rows; its tests also check energy balance. Direct-step fixtures validate the discrete sum at the stated step count, not an adaptive integral. Fixture agreement does not establish all-input or measured-profile accuracy.

## Pitfalls

Direct-step distance is positive downstream; standard-step `dx` is positive upstream. Do not reuse their signs without conversion. Friction slope is not bed slope. Avoid crossing critical depth with a step. The crate computes one standard step; loop over stations yourself.

## Related calculations

[Normal depth](manning-chezy-discharge-and-normal-depth.md) gives uniform-flow depth. [Critical flow](froude-number-and-critical-depth.md) separates branches. [Specific energy](specific-energy-and-alternate-depth.md) supplies the step energy balance.
