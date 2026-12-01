# Compute channel area, wetted perimeter, and hydraulic radius

Compute open-channel flow area (m²), wetted perimeter (m), top width (m), hydraulic radius (m), and centroid depth (m) for rectangles, symmetric trapezoids, triangles, and part-full circles. Use `Section` with one consistent unit system; the crate does not convert units.

## Compute geometry at a flow depth

```rust
use ricemath_fluid_channel::{
    Error, Section, centroid_depth, flow_area, hydraulic_radius, top_width, wetted_perimeter,
};

let section = Section::Rectangular { width: 3.0_f64 }; // m
let depth = 1.0; // m above the invert
let area = flow_area(section, depth)?;
let perimeter = wetted_perimeter(section, depth)?;
let width = top_width(section, depth)?;
let radius = hydraulic_radius(section, depth)?;
let centroid = centroid_depth(section, depth)?;
println!("A={area} m^2, P={perimeter} m, T={width} m, R={radius} m, centroid={centroid} m");
assert_eq!(area, 3.0);
assert_eq!(radius, area / perimeter);
Ok::<(), Error>(())
```

## Inputs and valid ranges

All inputs must be finite. Invalid ranges return `Error::InvalidInput` with the field name.

| Input | Unit (SI) | Valid range | Outside range |
|---|---|---|---|
| `width`, `bottom_width`, `diameter` | m | > 0 | `InvalidInput` |
| Trapezoid `side_slope` | horizontal/vertical | ≥ 0 | `InvalidInput` |
| Triangle `side_slope` | horizontal/vertical | > 0 | `InvalidInput` |
| `depth` | m | > 0; ≤ diameter for a circle | `InvalidInput`, name `depth` |

See [section spec](../../spec/section.yaml) and [geometry API](../../src/section.rs).

## Handle errors

Propagate errors with `?`, as above, or display them with `Error`'s `Display` implementation. Fix the named dimension or depth for `InvalidInput`; section fields are checked before depth. `NoValue` means the result is outside the finite range of the type; check magnitudes and unit consistency.

## Accuracy on the validation rows

[Validation report](../validation-report.json), `worst` by function:

| Function | f64 | f32 |
|---|---|---|
| `flow_area` | 1.908e0 | 1.820e0 |
| `wetted_perimeter` | 9.476e-1 | 7.138e-1 |
| `top_width` | 9.904e-1 | 4.858e-1 |
| `hydraulic_radius` | 1.717e0 | 1.636e0 |
| `centroid_depth` | 1.328e1 | 7.424e0 |

`worst` is error in units of `epsilon * scale`, not percent or ULPs; bounds vary by fixture row. These are fixture results, not a guarantee for all inputs or measured channels.

## Pitfalls

Hydraulic radius is area/perimeter, not hydraulic depth (area/top width). Wetted perimeter excludes the free surface; centroid depth is below that surface, not above the invert. A full circle is accepted and has zero top width; a dry section is rejected. Use one float type throughout; `f32` has less range and precision, and extreme magnitudes can give `NoValue`.

## Related calculations

[Froude number and critical depth](froude-number-and-critical-depth.md) use area and top width. [Manning and Chezy](manning-chezy-discharge-and-normal-depth.md) use hydraulic radius. [Specific energy](specific-energy-and-alternate-depth.md) uses discharge/area for velocity.
