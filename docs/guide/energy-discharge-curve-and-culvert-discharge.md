# Compute the discharge at a given energy and the discharge of a full culvert barrel

Find the smallest specific energy (m) that passes a discharge, the discharge (m³/s) at a given depth and energy, the largest discharge at an energy, and the discharge of a full culvert barrel from its head loss or its headwater.

## Compute energy limits and invert the culvert balance

```rust
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, Section, culvert_full_flow_discharge, culvert_full_flow_loss,
    culvert_outlet_control_discharge, culvert_outlet_control_headwater, energy_discharge,
    max_discharge_at_energy, minimum_specific_energy,
};

let section = Section::Rectangular { width: 3.0_f64 }; // m
let (q, g) = (6.0, 9.80665); // m^3/s, m/s^2
let e_min = minimum_specific_energy(section, q, g)?;
let q_max = max_discharge_at_energy(section, e_min, g)?;
let q_deep = energy_discharge(section, 1.0, e_min, g)?; // depth 1 m, subcritical
let line = format!("Emin={e_min:.5} m, Qmax={q_max:.5} m^3/s, Q(1 m)={q_deep:.5} m^3/s");
println!("{line}");
assert_eq!(
    line,
    "Emin=1.11243 m, Qmax=6.00000 m^3/s, Q(1 m)=4.45481 m^3/s"
);
assert!((q_max - q).abs() < 1e-9 && q_deep < q_max);

let culvert = Culvert {
    barrel: Barrel::Box {
        span: 2.0_f64,
        rise: 2.0,
    }, // m
    length: 8.0,        // m
    n: 0.013,           // illustrative caller-supplied Manning roughness, SI convention
    entrance_loss: 0.5, // illustrative dimensionless coefficient
};
let (flow, k, g, outlet_depth, slope) = (4.0, 1.0, 10.0, 2.0, 0.001); // SI
let loss = culvert_full_flow_loss(culvert, flow, k, g)?;
let headwater = culvert_outlet_control_headwater(culvert, flow, k, g, outlet_depth, slope)?;
let by_loss = culvert_full_flow_discharge(culvert, loss, k, g)?;
let by_head = culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope)?;
let line =
    format!("loss={loss:.5} m, headwater={headwater:.5} m, Q={by_loss:.4} / {by_head:.4}");
println!("{line}");
assert_eq!(
    line,
    "loss=0.07841 m, headwater=2.07041 m, Q=4.0000 / 4.0000"
);
Ok::<(), Error>(())
```

## Inputs and valid ranges

Finite inputs, one consistent unit system. Section dimensions are > 0; discharge > 0 for the minimum energy; energy ≥ depth for `energy_discharge` and > 0 for the maximum; `g` > 0. A circle depth cannot exceed its diameter. For the culvert, the barrel and the other inputs are as in the [culvert guide](culvert-outlet-control-headwater.md); loss ≥ 0 and `headwater - outlet_depth + length * slope` ≥ 0.

## Handle errors

Propagate with `?`. `InvalidInput` names the first bad input (for example `energy` below the depth). `NoValue` is a nonfinite result, or a headwater below zero flow. `max_discharge_at_energy` is a root search and can return `NoConvergence`.

## Accuracy on the validation rows

These functions are not in the [validation report](../validation-report.json). `tests/energy_curve.rs` replays `tests/data/energy_curve.tsv` (85 rows over four sections), and `tests/culvert_inverse.rs` replays `tests/data/culvert_inverse.tsv` (12 rows of each culvert function), each within a bound of a multiple of epsilon, in both types.

## Pitfalls

At one energy, two depths (subcritical and supercritical) pass the same discharge below the maximum; `energy_discharge` evaluates the one you give. The culvert inverses keep the full-barrel assumption and the caller's coefficients; a headwater too low for flow is `NoValue`, not zero.

## Related calculations

[Specific energy and alternate depth](specific-energy-and-alternate-depth.md) gives the energy at a known discharge. [Culvert headwater](culvert-outlet-control-headwater.md) is the forward balance.
