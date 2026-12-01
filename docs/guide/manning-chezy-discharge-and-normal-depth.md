# Compute Manning and Chezy discharge and normal depth

Compute uniform open-channel discharge (m³/s) and normal depth (m) with Manning's or Chezy's equation, using caller-supplied roughness or Chezy coefficient and bed slope.
The crate supplies no roughness tables; use one consistent unit system per call.

## Compute discharge and recover normal depth

```rust
use ricemath_fluid_channel::{
    Error, Section, chezy_discharge, chezy_normal_depth, manning_discharge, normal_depth,
};

let section = Section::Rectangular { width: 3.0_f64 }; // m
let depth = 1.0; // m
let n = 0.03; // caller's Manning roughness, SI convention
let slope = 0.001; // dimensionless bed slope
let k = 1.0; // SI unit factor
let c = 1.0; // caller's Chezy coefficient, m^(1/2)/s; illustrative only
let qm = manning_discharge(section, depth, n, slope, k)?;
let qc = chezy_discharge(section, depth, c, slope)?;
let ym = normal_depth(section, qm, n, slope, k)?;
let yc = chezy_normal_depth(section, qc, c, slope)?;
println!("Manning Q={qm} m^3/s, y={ym} m; Chezy Q={qc} m^3/s, y={yc} m");
assert!((ym - depth).abs() < 1e-12);
assert!((yc - depth).abs() < 1e-12);
Ok::<(), Error>(())
```

## Inputs and valid ranges

All numeric inputs must be finite; invalid ranges return `Error::InvalidInput`.

| Input | Unit (SI) | Valid range | Outside range |
|---|---|---|---|
| Section widths, diameter | m | > 0 | `InvalidInput` |
| Section side slope | horizontal/vertical | Trapezoid ≥ 0; triangle > 0 | `InvalidInput` |
| `depth` (discharge calls) | m | > 0; ≤ circular diameter | `InvalidInput` |
| `n`, `k` (Manning) | Roughness convention; unit factor | > 0 | `InvalidInput` |
| `c` (Chezy) | m½/s | > 0 | `InvalidInput` |
| `slope` | dimensionless | ≥ 0 for discharge; > 0 for normal depth | `InvalidInput` |
| `discharge` (normal depth) | m³/s | > 0 | `InvalidInput` |

Use `k = 1` in SI or `1.486` in US customary units, with the corresponding roughness convention.
See [uniform spec](../../spec/uniform.yaml), [normal-depth spec](../../spec/normal.yaml), and [API](../../src/normal.rs).

## Handle errors

Propagate with `?` or display the error; correct the named input for `InvalidInput`.
`NoValue` means numeric range failure or circular discharge above the attainable maximum.
`NoConvergence` means an inverse solver reached its limit; report the failed calculation.

## Accuracy on the validation rows

[Validation report](../validation-report.json), `worst` in units of `epsilon * scale` (not percent or ULPs):

| Function | f64 | f32 |
|---|---|---|
| `manning_discharge` | 2.975e0 | 2.973e0 |
| `chezy_discharge` | 2.812e0 | 2.822e0 |
| `normal_depth` | 1.278e0 | 1.167e0 |
| `chezy_normal_depth` | 5.938e-1 | 6.656e-1 |

Bounds vary by row; root scales include conditioning. Only Manning discharge has route X rows here.
Fixture results do not guarantee all-input accuracy or suitability of chosen roughness.

## Pitfalls

Zero slope gives zero discharge but is invalid for normal depth; slope is not a percentage.
Circular discharge decreases past its maximum; normal-depth calls return the smaller root.
The public `MANNING_MAX_DISCHARGE_DEPTH_RATIO` and `CHEZY_MAX_DISCHARGE_DEPTH_RATIO` mark those maxima.
`f32` has less range and precision; unit consistency still matters when using `f64`.

## Related calculations

[Geometry](channel-section-geometry.md) supplies hydraulic radius; [critical flow](froude-number-and-critical-depth.md) explains critical depth.
Use [`critical_slope`](../../src/uniform.rs) for the Manning slope at critical depth; [specific energy](specific-energy-and-alternate-depth.md) compares alternate depths.
