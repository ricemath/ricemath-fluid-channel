//! Gradually varied flow: the friction slope, the slope of the water surface profile and the
//! length of a profile by the direct step method.
//!
//! Row: `GVF-DIRECT-STEP`. Spec: `spec/gvf.yaml`. Tests: `tests/gvf.rs`.
//!
//! Signatures (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn friction_slope<T: Float>(section: Section<T>, depth: T, discharge: T, n: T, k: T) -> Result<T, Error>
//! pub fn gvf_slope<T: Float>(section: Section<T>, depth: T, discharge: T, n: T, slope: T, k: T, g: T) -> Result<T, Error>
//! pub fn direct_step_length<T: Float>(section: Section<T>, discharge: T, n: T, slope: T, k: T, g: T, depths: [T; 2], steps: u32) -> Result<T, Error>
//! ```
//!
//! `Sf = (n Q / (k A R^(2/3)))^2` (Manning), `dy/dx = (S0 - Sf) / (1 - Fr^2)` with `x` along
//! the flow and `S0` the bed slope (`slope`; negative for an adverse bed). The direct step
//! method splits `depths = [start, end]` into `steps` equal depth steps and sums
//! `dx = (E1 - E0) / (S0 - (Sf0 + Sf1) / 2)` (`E` the specific energy): the result is the
//! distance from the start depth to the end depth along the flow (negative when the end is
//! upstream). It is the discrete method with its stated number of steps, not the exact
//! integral.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; the column `variant` names the section (`common::section::<T>(variant)`), for
//! `direct_step_length` followed by `@<steps>` (`common::steps(variant)`); `a1`.. are the
//! numeric arguments after `section` (for `direct_step_length`: `discharge, n, slope, k, g,
//! start, end`). Rows within 1e-4 of `Fr = 1` are not in the fixtures.
//!
//! `friction_slope`: `let geo = crate::section::geometry(section, depth)?;` then
//! `check_non_negative("discharge", ..)`, `check_positive("n", ..)`, `check_positive("k", ..)`
//! (`crate::error`); `let c = (geo.area / geo.perimeter).cbrt();`
//! `let u = n * discharge / (k * geo.area * (c * c));` `value(u * u)`.
//!
//! `gvf_slope`: the geometry, then `check_non_negative("discharge")`, `check_positive("n")`,
//! `check_finite("slope")`, `check_positive("k")`, `check_positive("g")`; `sf` as
//! `friction_slope`; `fr` as `crate::critical::froude_number`; `let den = T::ONE - fr * fr;`
//! a `den` of 0 is `Error::NoValue`; `value((slope - sf) / den)`.
//!
//! `direct_step_length`, in this order:
//!
//! 1. `crate::section::check_section(section)?`; `check_positive("discharge")`,
//!    `check_positive("n")`, `check_finite("slope")`, `check_positive("k")`,
//!    `check_positive("g")`, `check_positive("depth_start", depths[0])`,
//!    `check_positive("depth_end", depths[1])` (use `let [start, end] = depths;`, no
//!    indexing); `steps == 0` is `Error::InvalidInput { name: "steps", .. }`. A depth above
//!    the diameter of a circle gives the `"depth"` error of `crate::section::geometry`.
//! 2. `let nn = T::from_f64(f64::from(steps));` `y0 = start`, `e0 = E(y0)`, `f0 = Sf(y0)`
//!    (`E(y) = y + v * v / (g + g)`, `v = Q / A`; `Sf` as `friction_slope`), `total = 0`.
//! 3. For `i` in `1..=steps`: `y1 = end` when `i == steps`, else
//!    `start + (end - start) * (T::from_f64(f64::from(i)) / nn)`; `e1 = E(y1)`, `f1 = Sf(y1)`;
//!    `let den = slope - (f0 + f1) * T::HALF;` a `den` of 0 is `Error::NoValue`;
//!    `total = total + (e1 - e0) / den;` then `e0 = e1`, `f0 = f1`.
//! 4. `value(total)`. No allocation.

use crate::critical::froude_number;
use crate::error::{Error, check_finite, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::section::{Section, check_section, geometry};

/// Manning friction slope `Sf = (n Q / (k A R^(2/3)))^2` at `depth`.
///
/// # Usage
///
/// Use for Manning friction slope; use [`gvf_slope`] for the actual depth gradient `dy/dx`.
/// Use consistent units: depth and section lengths in m, discharge in m^3/s; the result is dimensionless.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// All inputs must be finite: `depth > 0`, `discharge >= 0`, roughness `n > 0`, unit factor `k > 0`.
/// Use `k = 1` for SI or `1.486` for US customary units, with matching roughness and lengths.
/// Circular depth must not exceed the diameter. Friction slope is not the bed slope.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite inputs, nonpositive
/// depth, `n` or `k`, negative discharge, or circular depth above the diameter.
/// [`Error::NoValue`] if the computed friction slope is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::friction_slope;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 3.0_f64 };
/// let sf = friction_slope(s, 1.0, 0.0, 0.013, 1.0).unwrap();
/// assert!(sf.abs() < f64::EPSILON); // Zero discharge gives exactly zero friction slope.
/// ```
///
/// # See also
///
/// - [`gvf_slope`]: combine friction and bed slope.
/// - [`normal_depth`](crate::normal_depth): find the depth where friction equals bed slope.
///
/// Reading aid: [Manning formula](https://en.wikipedia.org/wiki/Manning_formula).
///
/// # References
///
/// Method: `docs/methods/gvf.md`, section `friction_slope`.
///
/// - U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and p. 2-9 (PDF page 31).
/// - Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator.
pub fn friction_slope<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    n: T,
    k: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_non_negative("discharge", discharge)?;
    check_positive("n", n)?;
    check_positive("k", k)?;
    let c = (geo.area / geo.perimeter).cbrt();
    let u = n * discharge / (k * geo.area * (c * c));
    value(u * u)
}

/// Profile slope `dy/dx = (slope - Sf) / (1 - Fr^2)`, with `x` along the flow.
///
/// # Usage
///
/// Use for the local depth gradient; use [`direct_step_length`] for distance between two depths.
/// Use consistent units: depth and section lengths in m, discharge in m^3/s, `g` in m/s^2.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// All inputs must be finite: `depth > 0`, `discharge >= 0`, `n > 0`, `k > 0`, `g > 0`.
/// Bed `slope` and result are dimensionless; negative bed slope denotes an adverse bed.
/// Use `k = 1` in SI, `1.486` in US customary units; circular depth must not exceed the diameter.
/// Avoid critical flow (`Fr = 1`): the gradient is singular there.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite inputs, nonpositive
/// depth, `n`, `k` or `g`, negative discharge, or circular depth above the diameter.
/// [`Error::NoValue`] when the computed `Fr^2` is exactly 1 or a required result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::gvf_slope;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 3.0_f64 };
/// let dy_dx = gvf_slope(s, 1.0, 0.0, 0.013, 0.001, 1.0, 9.81).unwrap();
/// assert!((dy_dx - 0.001).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`friction_slope`]: evaluate friction alone.
/// - [`direct_step_length`]: sum distances over depth increments.
/// - [`standard_step_depth`](crate::standard_step_depth): advance depth over a given distance.
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/gvf.md`, section `gvf_slope`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn gvf_slope<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
) -> Result<T, Error> {
    geometry(section, depth)?;
    check_non_negative("discharge", discharge)?;
    check_positive("n", n)?;
    check_finite("slope", slope)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    let sf = friction_slope(section, depth, discharge, n, k)?;
    let fr = froude_number(section, depth, discharge, g)?;
    let den = T::ONE - fr * fr;
    if den == T::ZERO {
        return Err(Error::NoValue {
            reason: "the profile slope is singular at critical flow",
        });
    }
    value((slope - sf) / den)
}

/// Direct step length: sum `(E1 - E0) / (slope - (Sf0 + Sf1) / 2)` over equal depth steps.
///
/// # Usage
///
/// Use for signed distance from `depths[0]` to `depths[1]` using exactly `steps` equal depth increments.
/// Use [`crate::standard_step_depth`] when distance is known and the next depth is needed.
/// Use consistent units: section lengths, depths and result in m, discharge in m^3/s, `g` in m/s^2.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// All inputs must be finite: discharge, `n`, `k`, `g` and both depths strictly positive; `steps >= 1`.
/// Bed `slope` is dimensionless and may be negative; use `k = 1` in SI, `1.486` in US customary units.
/// Circular depths must not exceed the diameter. Negative distance means upstream; this is a discrete sum.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite inputs, nonpositive
/// discharge, `n`, `k`, `g` or either depth, zero `steps`, or circular depth above the diameter.
/// [`Error::NoValue`] if bed slope equals a step's mean friction slope, a required friction
/// slope is nonfinite, or the accumulated distance is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::direct_step_length;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 3.0_f64 };
/// let dx = direct_step_length(
///     s, 1.0, 0.013, 0.001, 1.0, 9.81, [1.0, 1.0], 8,
/// ).unwrap();
/// assert!(dx.abs() < f64::EPSILON); // Equal depths give exactly zero here.
/// ```
///
/// # See also
///
/// - [`gvf_slope`]: evaluate the local depth gradient.
/// - [`standard_step_depth`](crate::standard_step_depth): solve depth from distance.
/// - [`specific_energy`](crate::specific_energy): evaluate the energy used in each step.
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/gvf.md`, section `direct_step_length`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn direct_step_length<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
    depths: [T; 2],
    steps: u32,
) -> Result<T, Error> {
    check_section(section)?;
    check_positive("discharge", discharge)?;
    check_positive("n", n)?;
    check_finite("slope", slope)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    let [start, end] = depths;
    check_positive("depth_start", start)?;
    check_positive("depth_end", end)?;
    if steps == 0 {
        return Err(Error::InvalidInput {
            name: "steps",
            reason: "must be at least 1",
        });
    }
    let energy = |y: T| -> Result<T, Error> {
        let geo = geometry(section, y)?;
        let v = discharge / geo.area;
        Ok(y + v * v / (g + g))
    };
    let nn = T::from_f64(f64::from(steps));
    let mut e0 = energy(start)?;
    let mut f0 = friction_slope(section, start, discharge, n, k)?;
    let mut total = T::ZERO;
    for i in 1..=steps {
        let y1 = if i == steps {
            end
        } else {
            start + (end - start) * (T::from_f64(f64::from(i)) / nn)
        };
        let e1 = energy(y1)?;
        let f1 = friction_slope(section, y1, discharge, n, k)?;
        let den = slope - (f0 + f1) * T::HALF;
        if den == T::ZERO {
            return Err(Error::NoValue {
                reason: "the mean friction slope equals the bed slope",
            });
        }
        total = total + (e1 - e0) / den;
        e0 = e1;
        f0 = f1;
    }
    value(total)
}

/// Gradually varied flow classes: mild, steep, critical, horizontal and adverse beds.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// Mild bed, above normal depth.
    M1,
    /// Mild bed, between critical and normal depths.
    M2,
    /// Mild bed, below critical depth.
    M3,
    /// Steep bed, above critical depth.
    S1,
    /// Steep bed, between normal and critical depths.
    S2,
    /// Steep bed, below normal depth.
    S3,
    /// Critical bed, above the common normal and critical depth.
    C1,
    /// Critical bed, below the common normal and critical depth.
    C3,
    /// Horizontal bed, above critical depth.
    H2,
    /// Horizontal bed, below critical depth.
    H3,
    /// Adverse bed, above critical depth.
    A2,
    /// Adverse bed, below critical depth.
    A3,
}

/// Classify a gradually varied flow profile using normal and critical depths.
///
/// # Usage
///
/// Supply consistent units, positive finite depth, discharge, Manning roughness `n`,
/// unit factor `k` and gravity `g`, and any finite bed `slope` (negative is adverse).
/// Section dimensions follow [`Section`]; circular depth cannot exceed its diameter.
/// A positive slope uses the shallower normal root for a circle with two roots.
/// Depth and root comparisons are exact in `T`, including the critical bed test `yn == yc`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid geometry or inputs outside the domains above.
/// [`Error::NoValue`] on either zone boundary, or when a required root has no value
/// (including a circle above its maximum discharge). Root solver errors propagate,
/// including [`Error::NoConvergence`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{Section, gvf::{Profile, profile_class}};
/// let s = Section::Rectangular { width: 3.0_f64 };
/// assert_eq!(profile_class(s, 1.0, 1.0, 0.013, 0.0, 1.0, 9.81).unwrap(), Profile::H2);
/// ```
///
/// # See also
///
/// - [`gvf_slope`]: evaluate the depth gradient.
/// - [`critical_depth`](crate::critical::critical_depth): find the critical boundary.
/// - [`normal_depth`](crate::normal::normal_depth): find the normal boundary.
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/gvf.md`, section `profile_class`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn profile_class<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
) -> Result<Profile, Error> {
    geometry(section, depth)?;
    check_positive("discharge", discharge)?;
    check_positive("n", n)?;
    check_finite("slope", slope)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    let yc = crate::critical::critical_depth(section, discharge, g)?;
    let boundary = Error::NoValue {
        reason: "depth is on a profile zone boundary",
    };
    if depth == yc {
        return Err(boundary);
    }
    if slope <= T::ZERO {
        return Ok(match (slope == T::ZERO, depth > yc) {
            (true, true) => Profile::H2,
            (true, false) => Profile::H3,
            (false, true) => Profile::A2,
            (false, false) => Profile::A3,
        });
    }
    let yn = crate::normal::normal_depth(section, discharge, n, slope, k)?;
    if depth == yn {
        return Err(boundary);
    }
    Ok(if yn > yc {
        if depth > yn {
            Profile::M1
        } else if depth > yc {
            Profile::M2
        } else {
            Profile::M3
        }
    } else if yn < yc {
        if depth > yc {
            Profile::S1
        } else if depth > yn {
            Profile::S2
        } else {
            Profile::S3
        }
    } else if depth > yc {
        Profile::C1
    } else {
        Profile::C3
    })
}

#[rustfmt::skip]
#[path = "generated/gvf.rs"]
mod forms;
pub use forms::*;
