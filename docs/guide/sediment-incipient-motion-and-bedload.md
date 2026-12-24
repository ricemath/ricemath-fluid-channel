# Compute sediment incipient motion and bed-load transport

Find the Shields parameter of a bed shear stress, the shear stress at which grains start to move, and the bed-load rate (m²/s of solid volume per metre of width) by the Meyer-Peter and Mueller or the Einstein-Brown relation.

## Compute the Shields parameter, the threshold and the bed load

```rust
use ricemath_fluid_channel::Error;
use ricemath_fluid_channel::sediment::{
    bedload_eb, bedload_mpm, critical_shear_stress, shields_parameter,
};

// Pa, kg/m^3, kg/m^3, m, m/s^2, m^2/s; 0.047 is a value that you choose, not a table lookup.
let (tau, rho_s, rho, d, g, nu) = (5.0_f64, 2650.0, 1000.0, 0.002, 9.81, 1e-6);
let theta_c = 0.047;
let theta = shields_parameter(tau, rho_s, rho, d, g)?;
let tau_c = critical_shear_stress(theta_c, rho_s, rho, d, g)?;
let mpm = bedload_mpm(tau, theta_c, rho_s, rho, d, g)?;
let eb = bedload_eb(tau, 0.0, rho_s, rho, d, g, nu)?;
assert!(theta > theta_c && tau > tau_c);
assert!(mpm > 0.0 && eb > 0.0);
assert_eq!(bedload_mpm(0.5 * tau_c, theta_c, rho_s, rho, d, g)?, 0.0);
Ok::<(), Error>(())
```

## Inputs and valid ranges

Use consistent units and finite numbers. Shear stress is ≥ 0 Pa (for bed load, the part that acts on the grains). The grain density must exceed the water density, and both are > 0 kg/m³. Grain diameter is > 0 m, gravity is > 0 m/s², and kinematic viscosity (Einstein-Brown only) is > 0 m²/s.
The critical Shields parameter is dimensionless and ≥ 0. You supply it; no curve or table is built in.

## Handle errors

Propagate with `?`. `InvalidInput` names the first bad input (for example `sediment_density` when it is not above the water density). `NoValue` means the result is not finite. Both bed-load functions return 0 when the Shields parameter is at or below the critical value.

## Accuracy on the validation rows

These functions are not in the [validation report](../validation-report.json). `tests/sediment.rs` compares all four with mpmath values at 100 digits (24 rows, `tests/data/sediment.tsv`), within a relative error of 1e-13 for `f64` and 2e-5 for `f32`. This does not show that either relation fits your river.

## Pitfalls

Meyer-Peter and Mueller is a fit for coarse, nearly uniform sand and gravel; Einstein-Brown is the cubic form for strong transport (Shields parameter near 0.2 and above). With a positive critical value, Einstein-Brown returns 0 below it, which is a cut-off of this function and not of the original method; pass 0 for the original. Using a total shear stress where the grain shear stress belongs overstates the load.

## Related calculations

[Manning and Chezy discharge](manning-chezy-discharge-and-normal-depth.md) gives the flow whose shear stress you may need. [Channel geometry](channel-section-geometry.md) gives the hydraulic radius for `tau = rho g R S`.
