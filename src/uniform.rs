//! Uniform flow: the discharge by Manning's and by Chezy's equation at a depth, and the
//! critical slope.
//!
//! Row: `UNIFORM-FLOW`. Spec: `spec/uniform.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `manning_discharge`, `chezy_discharge` and
//! `critical_slope`.
//!
//! ```text
//! Manning:        Q = (k / n) A R^(2/3) sqrt(S),  R^(2/3) = cbrt(R)^2
//! Chezy:          Q = c A sqrt(R S)
//! critical slope: S_c = (n Q / (k A R^(2/3)))^2 at the critical depth
//! ```
//!
//! `n` is Manning's roughness coefficient, `slope` the bed slope (the sine or the tangent of
//! the bed angle: the caller's choice), `k` the unit factor of Manning's equation (1 for SI
//! units; 1.486 for US customary units: the caller gives it, the crate has no unit system),
//! `c` Chezy's coefficient and `g` the gravitational acceleration. One consistent set of units
//! per call (design point C2 of `PLAN.md`). Depth is measured from the invert.
//!
//! `manning_discharge`, in this order: `crate::section::geometry` (it checks the section and
//! the depth), then `check_positive("n", n)`, `check_non_negative("slope", slope)`,
//! `check_positive("k", k)`. Then `c = cbrt(A / P)` and
//! `value(k / n * A * (c * c) * sqrt(slope))` (left to right).
//!
//! `chezy_discharge`: the geometry as above, then `check_positive("c", c)`,
//! `check_non_negative("slope", slope)`; then
//! `value(c * A * sqrt(A / P * slope))`.
//!
//! `critical_slope`: `check_section`, then `check_positive` of `discharge`, `n`, `k`, `g` in
//! this order; the critical depth; `geometry` at that depth; `c = cbrt(A / P)`;
//! `u = n * discharge / (k * A * (c * c))`; then `value(u * u)`.

use crate::critical::critical_depth;
use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::section::{Section, check_section, geometry};

/// The discharge `Q = (k / n) A R^(2/3) sqrt(S)` of uniform flow in `section` at `depth`.
///
/// # Usage
///
/// Use this for uniform-flow discharge (volume/time) from Manning roughness `n`;
/// use [`chezy_discharge`] when a Chezy coefficient is known, or [`crate::normal_depth`] for depth.
/// Dimensions and `depth` use one length unit (for example metres), with positive
/// widths, diameter and depth; circular depth is at most the diameter. Side slope is
/// horizontal/vertical, nonnegative for a trapezoid and positive for a triangle.
/// All inputs are finite; `n` and `k` are positive, and bed `slope` is dimensionless and nonnegative.
/// Match `n` to the unit system: `k = 1` in SI, `1.486` in US customary units.
/// Zero slope is allowed; zero depth is not.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, invalid section dimensions (positive
/// widths and diameter; trapezoid side slope nonnegative, triangle side slope positive),
/// nonpositive depth, circular depth above the diameter, nonpositive `n` or `k`, or negative
/// `slope`. [`Error::NoValue`] if arithmetic produces a nonfinite discharge.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{manning_discharge, Section};
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Rectangular { width: 4.0_f64 };
///     // SI: depth 2 m gives A = 8 m² and R = 1 m.
///     let q = manning_discharge(section, 2.0, 0.013, 0.001, 1.0)?;
///     assert_eq!(q, (1.0 / 0.013) * 8.0 * 0.001_f64.sqrt());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`chezy_discharge`] uses Chezy resistance; [`crate::normal_depth`] inverts Manning discharge.
/// [`critical_slope`] finds the bed slope at critical flow.
///
/// Reading aid: [Manning formula](https://en.wikipedia.org/wiki/Manning_formula).
pub fn manning_discharge<T: Float>(
    section: Section<T>,
    depth: T,
    n: T,
    slope: T,
    k: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_positive("n", n)?;
    check_non_negative("slope", slope)?;
    check_positive("k", k)?;
    let c = (geo.area / geo.perimeter).cbrt();
    value(k / n * geo.area * (c * c) * slope.sqrt())
}

/// The discharge `Q = c A sqrt(R S)` of uniform flow in `section` at `depth`.
///
/// # Usage
///
/// Use this for uniform-flow discharge (volume/time) from Chezy coefficient `c`;
/// use [`manning_discharge`] for Manning roughness, or [`crate::chezy_normal_depth`] for depth.
/// Dimensions and `depth` use one length unit (for example metres), with positive
/// widths, diameter and depth; circular depth is at most the diameter. Side slope is
/// horizontal/vertical, nonnegative for a trapezoid and positive for a triangle.
/// All inputs are finite; `c` is positive with units length^(1/2)/time, and bed `slope`
/// is dimensionless and nonnegative. Match `c` to the length/time units of the call.
/// Zero slope is allowed; zero depth is not.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, invalid section dimensions (positive
/// widths and diameter; trapezoid side slope nonnegative, triangle side slope positive),
/// nonpositive depth, circular depth above the diameter, nonpositive `c`, or negative `slope`.
/// [`Error::NoValue`] if arithmetic produces a nonfinite discharge.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{chezy_discharge, Section};
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Rectangular { width: 4.0_f64 };
///     // SI: depth 2 m gives A = 8 m² and R = 1 m.
///     let q = chezy_discharge(section, 2.0, 32.0, 0.001)?;
///     assert_eq!(q, 32.0 * 8.0 * 0.001_f64.sqrt());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`manning_discharge`] uses Manning roughness.
/// [`crate::chezy_normal_depth`] inverts Chezy discharge; [`hydraulic_radius`](crate::hydraulic_radius)
/// gives the geometric resistance length.
///
/// Reading aid: [Chézy formula](https://en.wikipedia.org/wiki/Ch%C3%A9zy_formula).
pub fn chezy_discharge<T: Float>(
    section: Section<T>,
    depth: T,
    c: T,
    slope: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_positive("c", c)?;
    check_non_negative("slope", slope)?;
    value(c * geo.area * (geo.area / geo.perimeter * slope).sqrt())
}

/// The critical slope `S_c = (n Q / (k A R^(2/3)))^2` of `section` for `discharge`.
///
/// # Usage
///
/// Use this for the dimensionless bed slope where Manning normal depth equals critical depth;
/// use [`crate::critical_depth`] for that depth or [`manning_discharge`] for discharge at a depth.
/// Use one consistent unit system: dimensions are lengths, `discharge` is volume/time,
/// and `g` is length/time². All inputs are finite; widths, diameter, `discharge`, `n`, `k`, `g`
/// are positive. Side slope is horizontal/vertical, nonnegative for a trapezoid and positive
/// for a triangle. Match Manning roughness `n` to `k` (1 in SI, 1.486 in US customary units).
/// Do not pass zero discharge or confuse the returned slope with a depth.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, invalid section dimensions (positive
/// widths and diameter; trapezoid side slope nonnegative, triangle side slope positive),
/// or nonpositive `discharge`, `n`, `k` or `g`. [`Error::NoValue`] if the critical depth
/// cannot be represented as a positive finite value or the slope calculation is nonfinite.
/// [`Error::NoConvergence`] if the critical-depth solver reaches its step limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{critical_slope, Section};
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Rectangular { width: 3.0_f64 };
///     let slope = critical_slope(section, 1.0, 0.013, 1.0, 9.80665)?;
///     assert!(slope > 0.0 && slope.is_finite());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`crate::critical_depth`] finds the critical depth independently of roughness.
/// [`crate::normal_depth`] finds Manning normal depth for a supplied slope.
/// [`manning_discharge`] computes discharge for a supplied depth and slope.
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
pub fn critical_slope<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    k: T,
    g: T,
) -> Result<T, Error> {
    check_section(section)?;
    check_positive("discharge", discharge)?;
    check_positive("n", n)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    let yc = critical_depth(section, discharge, g)?;
    let geo = geometry(section, yc)?;
    let c = (geo.area / geo.perimeter).cbrt();
    let u = n * discharge / (k * geo.area * (c * c));
    value(u * u)
}
/// Manning roughness `n = k A R^(2/3) sqrt(S) / Q` from a measured discharge.
///
/// # Usage
///
/// Supply a positive measured `discharge`, positive bed `slope` and positive unit factor
/// `k` (1 for SI, 1.486 for US customary units). Use consistent length and time units.
/// Section dimensions and depth follow [`manning_discharge`]; all inputs must be finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions or depth, or nonpositive or
/// nonfinite discharge, slope or k. Geometry is checked first, then arguments in order.
/// [`Error::NoValue`] if the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{Section, uniform::{manning_discharge, manning_roughness}};
/// let s = Section::Rectangular { width: 3.0_f64 };
/// let q = manning_discharge(s, 0.5, 0.013, 0.001, 1.0).unwrap();
/// let n = manning_roughness(s, 0.5, q, 0.001, 1.0).unwrap();
/// assert!((n - 0.013).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`manning_discharge`], [`chezy_coefficient`].
///
/// Reading aid: [Manning formula](https://en.wikipedia.org/wiki/Manning_formula).
pub fn manning_roughness<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    slope: T,
    k: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_positive("discharge", discharge)?;
    check_positive("slope", slope)?;
    check_positive("k", k)?;
    let c = (geo.area / geo.perimeter).cbrt();
    value(k * geo.area * (c * c) * slope.sqrt() / discharge)
}

/// Chezy coefficient `C = Q / (A sqrt(R S))` from a measured discharge.
///
/// # Usage
///
/// Supply positive discharge and bed slope in consistent units. Section dimensions and
/// depth follow [`chezy_discharge`]; all inputs must be finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions or depth, or nonpositive or
/// nonfinite discharge or slope. Geometry is checked first, then discharge and slope.
/// [`Error::NoValue`] if the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{Section, uniform::{chezy_discharge, chezy_coefficient}};
/// let s = Section::Rectangular { width: 3.0_f64 };
/// let q = chezy_discharge(s, 0.5, 50.0, 0.001).unwrap();
/// let c = chezy_coefficient(s, 0.5, q, 0.001).unwrap();
/// assert!((c - 50.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`chezy_discharge`], [`manning_roughness`].
///
/// Reading aid: [Chézy formula](https://en.wikipedia.org/wiki/Ch%C3%A9zy_formula).
pub fn chezy_coefficient<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    slope: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_positive("discharge", discharge)?;
    check_positive("slope", slope)?;
    value(discharge / (geo.area * (geo.area / geo.perimeter * slope).sqrt()))
}

/// Mean boundary shear stress `tau = density * g * R * slope` in uniform flow.
///
/// # Usage
///
/// Supply nonnegative bed slope, positive mass density and positive gravitational
/// acceleration in consistent units (SI gives stress in pascals). Zero slope gives zero
/// stress. Section dimensions and depth follow [`manning_discharge`]; all inputs are finite.
/// This is a mean over the wetted perimeter, rather than a local bed stress.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions or depth, negative or nonfinite
/// slope, or nonpositive or nonfinite density or g. Geometry is checked first, then the
/// remaining arguments in order. [`Error::NoValue`] if the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{Section, uniform::mean_boundary_shear_stress};
/// let s = Section::Rectangular { width: 4.0_f64 };
/// let tau = mean_boundary_shear_stress(s, 2.0, 0.001, 1000.0, 9.81).unwrap();
/// assert!((tau - 9.81).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::hydraulic_radius`], [`manning_discharge`], [`chezy_discharge`].
///
/// Reading aid: [Shear stress](https://en.wikipedia.org/wiki/Shear_stress).
pub fn mean_boundary_shear_stress<T: Float>(
    section: Section<T>,
    depth: T,
    slope: T,
    density: T,
    g: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_non_negative("slope", slope)?;
    check_positive("density", density)?;
    check_positive("g", g)?;
    value(density * g * (geo.area / geo.perimeter) * slope)
}
