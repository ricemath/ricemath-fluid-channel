//! Specific energy and the alternate depth (the other depth with the same specific energy).
//!
//! Row `SPECIFIC-ENERGY`. Spec: `spec/energy.yaml`. Tests: `tests/energy.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn specific_energy<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! pub fn alternate_depth<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! ```
//!
//! `E(y) = y + V^2 / (2 g)` with `V = Q / A`. `E` falls from infinity to its least value at
//! the critical depth `yc`, then rises. The alternate depth of a subcritical depth
//! (`depth > yc`) is the supercritical depth with the same `E`, and the other way round. A
//! circle has no alternate depth when `E(D)` is below `E(depth)`: `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; the column `variant` names the section (`common::section::<T>(variant)`); `a1`..
//! are the arguments after `section`. Rows within 1e-4 of the critical depth are not in the
//! fixtures.
//!
//! `specific_energy`: `let geo = crate::section::geometry(section, depth)?;` then
//! `crate::error::check_non_negative("discharge", discharge)`,
//! `crate::error::check_positive("g", g)`; `let v = discharge / geo.area;`
//! `crate::error::value(depth + v * v / (g + g))`. Do not form `Q * Q`: it overflows in `f32`
//! where the result is finite (a fixture row checks this).
//!
//! `alternate_depth`, in this order:
//!
//! 1. The checks as `specific_energy`, but `check_positive("discharge", discharge)`.
//! 2. `let e1 = <E at depth>;` `let yc = crate::critical::critical_depth(section, discharge,
//!    g)?;` a closure `e(y)` gives `E(y)` as in `specific_energy`.
//! 3. `depth > yc`: `crate::solve::solve_monotone(e, yc * T::HALF, yc, Grow::Down, e1)`.
//! 4. `depth <= yc`, open sections: `solve_monotone(e, yc, yc * T::TWO, Grow::Up, e1)`;
//!    circle of diameter `d`: `e(d)? < e1` is `Error::NoValue`, else
//!    `solve_monotone(e, yc, d, Grow::No, e1)`.
//! 5. The result goes through `crate::error::value`.

use crate::critical::critical_depth;
use crate::error::{Error, check_finite, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::section::{Section, check_section, geometry};
use crate::solve::{Grow, solve_monotone};

/// The specific energy `E = depth + V^2 / (2 g)`, where `V = discharge / area`.
///
/// # Usage
///
/// Use to compare energy above the invert; use [`alternate_depth`] for the other equal-energy depth.
/// Use consistent units: depth and section lengths in m, discharge in m^3/s, `g` in m/s^2;
/// the result is in m. Section dimensions must satisfy [`Section`] (side slopes horizontal/vertical).
/// All inputs must be finite: `depth > 0`, `discharge >= 0`, `g > 0`.
/// Circular depth must not exceed the diameter; zero discharge returns the depth.
/// Do not confuse energy with the momentum function [`crate::specific_force`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite inputs, nonpositive
/// depth or `g`, negative discharge, or circular depth above the diameter.
/// [`Error::NoValue`] if the computed energy is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::specific_energy;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 2.0_f64 };
/// // A = 2 m^2, V = 2 m/s, g = 8 m/s^2: E = 1.25 m exactly.
/// let e = specific_energy(s, 1.0, 4.0, 8.0).unwrap();
/// assert_eq!(e, 1.25);
/// ```
///
/// # See also
///
/// - [`alternate_depth`]: invert equal specific energy.
/// - [`specific_force`](crate::specific_force): evaluate momentum instead of energy.
///
/// Reading aid: [Hydraulic head](https://en.wikipedia.org/wiki/Hydraulic_head).
///
/// # References
///
/// Method: `docs/methods/energy.md`, section `specific_energy`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn specific_energy<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_non_negative("discharge", discharge)?;
    check_positive("g", g)?;
    let v = discharge / geo.area;
    value(depth + v * v / (g + g))
}

/// The other depth satisfying `E(y) = E(depth)`, with `E = y + (Q / A)^2 / (2 g)`.
///
/// # Usage
///
/// Use to find the other depth with equal energy, across the critical depth; the result is a length.
/// For a hydraulic jump, use [`crate::sequent_depth`] instead: it conserves momentum.
/// Use consistent units: depth and section lengths in m, discharge in m^3/s, `g` in m/s^2.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// All inputs must be finite: `depth > 0`, `discharge > 0`, `g > 0`.
/// Circular depth must not exceed the diameter; the other root must also fit in the circle.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite or nonpositive depth,
/// discharge or `g`, or circular depth above the diameter.
/// [`Error::NoValue`] if a circular upper root needs `E(depth) > E(diameter)`, a required
/// value is nonfinite, or the solver cannot bracket a representable root.
/// [`Error::NoConvergence`] if the bracketing solver reaches its refinement limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::alternate_depth;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 1.0_f64 };
/// let y = alternate_depth(s, 1.0, 4.0, 8.0).unwrap();
/// // E(1) = 2; the other positive root is (1 + sqrt(5)) / 2.
/// assert!((y - (1.0 + 5.0_f64.sqrt()) / 2.0).abs() < 2e-14);
/// ```
///
/// # See also
///
/// - [`specific_energy`]: evaluate energy at a known depth.
/// - [`critical_depth`]: find the minimum-energy depth.
/// - [`sequent_depth`](crate::sequent_depth): find an equal-momentum depth.
///
/// Reading aid: [Hydraulic head](https://en.wikipedia.org/wiki/Hydraulic_head).
///
/// # References
///
/// Method: `docs/methods/energy.md`, section `alternate_depth`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn alternate_depth<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_positive("discharge", discharge)?;
    check_positive("g", g)?;
    let v = discharge / geo.area;
    let e1 = value(depth + v * v / (g + g))?;
    let yc = critical_depth(section, discharge, g)?;
    let e = |y| specific_energy(section, y, discharge, g);
    let y = if depth > yc {
        solve_monotone(e, yc * T::HALF, yc, Grow::Down, e1)?
    } else if let Section::Circular { diameter } = section {
        if e(diameter)? < e1 {
            return Err(Error::NoValue {
                reason: "the full circle has less energy than the requested depth",
            });
        }
        solve_monotone(e, yc, diameter, Grow::No, e1)?
    } else {
        solve_monotone(e, yc, yc * T::TWO, Grow::Up, e1)?
    };
    value(y)
}

/// The least specific energy of `section` at `discharge`: `E` at the critical depth.
///
/// # Usage
///
/// Use to find the energy below which the discharge cannot pass the section.
/// Use consistent units: lengths in m, discharge in m^3/s, `g` in m/s^2; the result is in m.
/// Inputs must be finite: `discharge > 0`, `g > 0`; the section must satisfy [`Section`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid section, or a nonfinite or nonpositive discharge or
/// `g`. [`Error::NoValue`] if the critical depth or the result is not a finite value, or the
/// critical depth solver fails (see [`critical_depth`]).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::Section;
/// use ricemath_fluid_channel::energy::minimum_specific_energy;
/// let s = Section::Rectangular { width: 1.0_f64 };
/// // q = 2, g = 8: yc = (4 / 8)^(1/3), Emin = 1.5 yc.
/// let e = minimum_specific_energy(s, 2.0, 8.0).unwrap();
/// assert!((e - 1.5 * 0.5_f64.cbrt()).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`specific_energy`]: energy at any depth.
/// - [`max_discharge_at_energy`]: the inverse, the largest discharge at an energy.
///
/// Reading aid: [Hydraulic head](https://en.wikipedia.org/wiki/Hydraulic_head).
///
/// # References
///
/// Method: `docs/methods/energy.md`, section `minimum_specific_energy`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn minimum_specific_energy<T: Float>(
    section: Section<T>,
    discharge: T,
    g: T,
) -> Result<T, Error> {
    check_section(section)?;
    check_positive("discharge", discharge)?;
    check_positive("g", g)?;
    let yc = critical_depth(section, discharge, g)?;
    let geo = geometry(section, yc)?;
    let v = discharge / geo.area;
    value(yc + v * v / (g + g))
}

/// The discharge that has specific energy `energy` at `depth`: `Q = A sqrt(2 g (E - y))`.
///
/// # Usage
///
/// Use to draw the discharge diagram: discharge against depth at a fixed energy.
/// Use consistent units: lengths and energy in m, discharge in m^3/s, `g` in m/s^2.
/// Inputs must be finite: `depth > 0`, `energy >= depth`, `g > 0`.
/// Circular depth must not exceed the diameter. Energy equal to the depth gives 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid section or depth, a nonfinite energy, an energy
/// below the depth (name `energy`), or a nonpositive `g`.
/// [`Error::NoValue`] if the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::Section;
/// use ricemath_fluid_channel::energy::energy_discharge;
/// let s = Section::Rectangular { width: 2.0_f64 };
/// // A = 2, 2 g (E - y) = 16 (E - y) = 4: Q = 2 * 2 = 4 exactly.
/// let q = energy_discharge(s, 1.0, 1.25, 8.0).unwrap();
/// assert_eq!(q, 4.0);
/// ```
///
/// # See also
///
/// - [`specific_energy`]: the energy at a known discharge.
/// - [`max_discharge_at_energy`]: the largest discharge over all depths.
///
/// Reading aid: [Hydraulic head](https://en.wikipedia.org/wiki/Hydraulic_head).
///
/// # References
///
/// Method: `docs/methods/energy.md`, section `energy_discharge`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn energy_discharge<T: Float>(
    section: Section<T>,
    depth: T,
    energy: T,
    g: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_finite("energy", energy)?;
    if energy < depth {
        return Err(Error::InvalidInput {
            name: "energy",
            reason: "must be at least the depth",
        });
    }
    check_positive("g", g)?;
    value(geo.area * ((g + g) * (energy - depth)).sqrt())
}

/// The largest discharge that `section` carries at specific energy `energy`.
///
/// # Usage
///
/// Use for the top of the discharge diagram: the discharge at critical flow.
/// Use consistent units: lengths and energy in m, discharge in m^3/s, `g` in m/s^2.
/// Inputs must be finite: `energy > 0`, `g > 0`; the section must satisfy [`Section`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid section, or a nonfinite or nonpositive energy or `g`.
/// [`Error::NoValue`] if the solver cannot bracket the critical depth or the result is not
/// finite. [`Error::NoConvergence`] if the solver reaches its refinement limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::Section;
/// use ricemath_fluid_channel::energy::max_discharge_at_energy;
/// let s = Section::Rectangular { width: 1.0_f64 };
/// // yc = 2E/3 = 1, so Q = sqrt(g) = 2 for g = 4.
/// let q = max_discharge_at_energy(s, 1.5, 4.0).unwrap();
/// assert!((q - 2.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`minimum_specific_energy`]: the inverse.
/// - [`energy_discharge`]: the discharge at a chosen depth.
///
/// Reading aid: [Hydraulic head](https://en.wikipedia.org/wiki/Hydraulic_head).
///
/// # References
///
/// Method: `docs/methods/energy.md`, section `max_discharge_at_energy`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn max_discharge_at_energy<T: Float>(section: Section<T>, energy: T, g: T) -> Result<T, Error> {
    check_section(section)?;
    check_positive("energy", energy)?;
    check_positive("g", g)?;
    let f = |y| {
        let geo = geometry(section, y)?;
        let t = geo.top_width;
        let half_depth = if t > T::ZERO {
            geo.area / (t + t)
        } else {
            T::MAX
        };
        Ok(y + half_depth)
    };
    let y = if let Section::Circular { diameter } = section {
        let h = diameter * T::HALF;
        if f(h)? >= energy {
            solve_monotone(f, h * T::HALF, h, Grow::Down, energy)?
        } else {
            solve_monotone(f, h, diameter, Grow::No, energy)?
        }
    } else {
        let lo = (energy + energy) / T::from_f64(3.0);
        // The exact lower bound satisfies f(lo) <= energy. Rounding can put
        // the rectangular root just outside the bracket; retain that endpoint.
        if f(lo)? > energy {
            lo
        } else {
            solve_monotone(f, lo, energy, Grow::No, energy)?
        }
    };
    let geo = geometry(section, y)?;
    value(geo.area * (g * geo.area / geo.top_width).sqrt())
}

#[rustfmt::skip]
#[path = "generated/energy.rs"]
mod forms;
pub use forms::*;
