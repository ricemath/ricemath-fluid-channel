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
/// Use consistent units, with Manning's unit factor `k` and roughness `n` supplied by the
/// caller. The slope is dimensionless. Checks the section and depth, then finite discharge
/// at least zero, and finite positive `n` and `k`, in that order.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs, including depth above a circle's diameter;
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 3.0_f64 };
/// let sf = ricemath_fluid_channel::gvf::friction_slope(s, 1.0, 0.0, 0.013, 1.0).unwrap();
/// assert!(sf.abs() < f64::EPSILON); // Zero discharge gives exactly zero friction slope.
/// ```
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
/// Use consistent units for depth, discharge, roughness `n`, Manning's factor `k` and gravity
/// `g`. Both slopes are dimensionless; the bed slope may be negative. Checks section and
/// depth, finite nonnegative discharge, finite positive `n`, finite `slope`, then finite
/// positive `k` and `g`, in that order.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs; [`Error::NoValue`] when `Fr^2` equals one
/// or an intermediate or final result is nonfinite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 3.0_f64 };
/// let dy_dx = ricemath_fluid_channel::gvf::gvf_slope(s, 1.0, 0.0, 0.013, 0.001, 1.0, 9.81).unwrap();
/// assert!((dy_dx - 0.001).abs() < 1e-15);
/// ```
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
/// `E = y + (Q / A)^2 / (2 g)`. The result is a signed distance along the flow from
/// `depths[0]` to `depths[1]`, in the caller's consistent length units. Supply roughness `n`,
/// Manning's factor `k` and gravity `g` in that same unit system. This is a discrete sum
/// with exactly `steps` steps, as described in the module documentation.
///
/// Checks section, finite positive discharge and `n`, finite bed `slope`, finite positive
/// `k`, `g`, start depth and end depth, then nonzero `steps`, in that order. Geometry checks
/// each evaluated depth against the section's domain.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs, including zero steps or depth above a circle's
/// diameter; [`Error::NoValue`] for a zero step denominator or nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 3.0_f64 };
/// let dx = ricemath_fluid_channel::gvf::direct_step_length(
///     s, 1.0, 0.013, 0.001, 1.0, 9.81, [1.0, 1.0], 8,
/// ).unwrap();
/// assert!(dx.abs() < f64::EPSILON); // Equal depths give exactly zero here.
/// ```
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
