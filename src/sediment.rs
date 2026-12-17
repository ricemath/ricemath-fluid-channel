//! Incipient motion (Shields parameter) and bed-load transport, as free functions.
//!
//! Shields parameter `theta = tau / ((rho_s - rho) g d)`. Motion starts above a critical value
//! `theta_c`, which the caller gives: the crate holds no Shields curve and no table. Two
//! bed-load methods that differ significantly are given, each as the volume of solids (without
//! pores) per unit width and time:
//!
//! - MPM (Meyer-Peter and Mueller, 1948): `Phi = 8 (theta - theta_c)^(3/2)`;
//! - EB (Einstein-Brown, Brown 1950): `Phi = 40 K theta^3`, with the fall velocity factor of
//!   Rubey `K = sqrt(2/3 + a) - sqrt(a)`, `a = 36 nu^2 / (g d^3 (s - 1))`;
//!
//! where `q = Phi sqrt((s - 1) g d^3)` and `s = rho_s / rho`.
//!
//! Citation: textbook forms of the published methods; locator missing; read: none (checks are
//! mpmath evaluations in `tools/oracle/gen_sediment.py`).

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;

fn check_grains<T: Float>(rho_s: T, rho: T, d: T, g: T) -> Result<(), Error> {
    check_positive("sediment_density", rho_s)?;
    check_positive("water_density", rho)?;
    if rho_s <= rho {
        return Err(Error::InvalidInput {
            name: "sediment_density",
            reason: "must be greater than the water density",
        });
    }
    check_positive("grain_diameter", d)?;
    check_positive("g", g)
}

/// `theta` of checked inputs; the divisions are one by one so that no product overflows.
fn theta<T: Float>(tau: T, rho_s: T, rho: T, d: T, g: T) -> T {
    tau / (rho_s - rho) / g / d
}

/// The volume rate of the dimensionless rate `phi`.
fn rate<T: Float>(phi: T, rho_s: T, rho: T, d: T, g: T) -> Result<T, Error> {
    value(phi * d * ((rho_s - rho) / rho * g * d).sqrt())
}

/// Shields parameter `tau / ((rho_s - rho) g d)`, dimensionless.
///
/// Units: `shear_stress` in Pa, densities in kg/m^3, `grain_diameter` in m, `g` in m/s^2 (or
/// another consistent set). Valid range: `shear_stress >= 0`, `sediment_density >
/// water_density > 0`, `grain_diameter > 0`, `g > 0`.
/// Citation: Shields (1936), textbook form; locator missing; read: none.
///
/// # Usage
///
/// Compare the result with a critical value of the caller.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad input; [`Error::NoValue`] for a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::sediment::shields_parameter;
/// let t = shields_parameter(16.5_f64, 2650.0, 1000.0, 0.01, 10.0).unwrap();
/// assert!((t - 0.1).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`critical_shear_stress`].
pub fn shields_parameter<T: Float>(
    shear_stress: T,
    sediment_density: T,
    water_density: T,
    grain_diameter: T,
    g: T,
) -> Result<T, Error> {
    check_non_negative("shear_stress", shear_stress)?;
    check_grains(sediment_density, water_density, grain_diameter, g)?;
    value(theta(
        shear_stress,
        sediment_density,
        water_density,
        grain_diameter,
        g,
    ))
}

/// Bed shear stress at incipient motion, `theta_c (rho_s - rho) g d`.
///
/// Units: Pa for densities in kg/m^3, `grain_diameter` in m and `g` in m/s^2. Valid range:
/// `critical_shields >= 0` (dimensionless, chosen by the caller for the grain and flow),
/// `sediment_density > water_density > 0`, `grain_diameter > 0`, `g > 0`.
/// Citation: Shields (1936), textbook form; locator missing; read: none.
///
/// # Usage
///
/// The bed moves when the shear stress is above the result.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad input; [`Error::NoValue`] for a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::sediment::critical_shear_stress;
/// let tau = critical_shear_stress(0.05_f64, 2650.0, 1000.0, 0.01, 10.0).unwrap();
/// assert!((tau - 8.25).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`shields_parameter`].
pub fn critical_shear_stress<T: Float>(
    critical_shields: T,
    sediment_density: T,
    water_density: T,
    grain_diameter: T,
    g: T,
) -> Result<T, Error> {
    check_non_negative("critical_shields", critical_shields)?;
    check_grains(sediment_density, water_density, grain_diameter, g)?;
    value(critical_shields * (sediment_density - water_density) * g * grain_diameter)
}

/// Bed load by Meyer-Peter and Mueller (MPM), volume of solids per unit width and time.
///
/// Units: m^2/s for `shear_stress` in Pa, densities in kg/m^3, `grain_diameter` in m and `g`
/// in m/s^2. The result is 0 when the Shields parameter is at most `critical_shields` (0.047
/// in the original method). Valid range: inputs as [`shields_parameter`] with
/// `critical_shields >= 0`; the method is an empirical fit for coarse, nearly uniform grains
/// (coarse sand and gravel), and `shear_stress` is the part that acts on the grains.
/// Citation: Meyer-Peter and Mueller (1948), textbook form; locator missing; read: none.
///
/// # Usage
///
/// Finite inputs in one consistent unit set.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad input; [`Error::NoValue`] for a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::sediment::bedload_mpm;
/// assert_eq!(bedload_mpm(1.0_f64, 0.047, 2650.0, 1000.0, 0.01, 9.81), Ok(0.0));
/// assert!(bedload_mpm(25.0_f64, 0.047, 2650.0, 1000.0, 0.01, 9.81).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// [`bedload_eb`].
pub fn bedload_mpm<T: Float>(
    shear_stress: T,
    critical_shields: T,
    sediment_density: T,
    water_density: T,
    grain_diameter: T,
    g: T,
) -> Result<T, Error> {
    check_non_negative("shear_stress", shear_stress)?;
    check_non_negative("critical_shields", critical_shields)?;
    check_grains(sediment_density, water_density, grain_diameter, g)?;
    let (rs, r, d) = (sediment_density, water_density, grain_diameter);
    let excess = theta(shear_stress, rs, r, d, g) - critical_shields;
    if excess <= T::ZERO {
        return Ok(T::ZERO);
    }
    rate(T::from_f64(8.0) * excess * excess.sqrt(), rs, r, d, g)
}

/// Bed load by Einstein-Brown (EB), volume of solids per unit width and time.
///
/// Units: m^2/s for `shear_stress` in Pa, densities in kg/m^3, `grain_diameter` in m, `g` in
/// m/s^2 and the kinematic `viscosity` in m^2/s. Valid range: inputs as
/// [`shields_parameter`] with `viscosity > 0` and `critical_shields >= 0`. This is the cubic
/// relation of Brown for strong transport (Shields parameter of about 0.2 and above); the
/// curve of Einstein for weak transport is not modelled. The original relation has no
/// threshold: give `critical_shields = 0` for it. With a positive value the result is 0 when
/// the Shields parameter is at most that value (a cut-off of this function, not of the method).
/// Citation: Brown (1950), textbook form; locator missing; read: none.
///
/// # Usage
///
/// Finite inputs in one consistent unit set.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad input; [`Error::NoValue`] for a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::sediment::bedload_eb;
/// let q = bedload_eb(25.0_f64, 0.047, 2650.0, 1000.0, 0.01, 9.81, 1e-6).unwrap();
/// assert!(q > 0.0);
/// assert_eq!(bedload_eb(0.0_f64, 0.0, 2650.0, 1000.0, 0.01, 9.81, 1e-6), Ok(0.0));
/// ```
///
/// # See also
///
/// [`bedload_mpm`].
pub fn bedload_eb<T: Float>(
    shear_stress: T,
    critical_shields: T,
    sediment_density: T,
    water_density: T,
    grain_diameter: T,
    g: T,
    viscosity: T,
) -> Result<T, Error> {
    check_non_negative("shear_stress", shear_stress)?;
    check_non_negative("critical_shields", critical_shields)?;
    check_grains(sediment_density, water_density, grain_diameter, g)?;
    check_positive("viscosity", viscosity)?;
    let (rs, r, d) = (sediment_density, water_density, grain_diameter);
    let t = theta(shear_stress, rs, r, d, g);
    if t <= critical_shields {
        return Ok(T::ZERO);
    }
    let nu_d = viscosity / d;
    let a = T::from_f64(36.0) * nu_d * nu_d / (g * d * ((rs - r) / r));
    let two_thirds = T::TWO / T::from_f64(3.0);
    // Rubey's factor, written without the difference of two near-equal roots.
    let fall = two_thirds / ((two_thirds + a).sqrt() + a.sqrt());
    rate(T::from_f64(40.0) * fall * t * t * t, rs, r, d, g)
}
