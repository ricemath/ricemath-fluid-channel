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
/// `n` is Manning's roughness, `slope` the bed slope and `k` the unit factor. `R = A / P` is
/// the hydraulic radius and `R^(2/3)` is `cbrt(R)^2`. Units are one consistent set per call
/// (design point C2 of `PLAN.md`): `k` is 1 in SI and 1.486 in US customary units, and the
/// caller gives it. `slope` is the sine or the tangent of the bed angle, as the caller
/// chooses. The function checks the section and `depth` (as [`crate::section::flow_area`]),
/// then `n` (finite and greater than 0), `slope` (finite and at least 0) and `k` (finite and
/// greater than 0), in this order.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] when the result
/// is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 4.0_f64 };
/// // A = 8, P = 8, R = 1, sqrt(S) = 1/2: Q = 4 exactly.
/// let q = ricemath_fluid_channel::uniform::manning_discharge(s, 2.0, 1.0, 0.25, 1.0).unwrap();
/// assert!((q - 4.0).abs() < 1e-15);
/// ```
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
/// `c` is Chezy's coefficient and `slope` the bed slope. `R = A / P` is the hydraulic radius.
/// Units are one consistent set per call (design point C2 of `PLAN.md`). `slope` is the sine
/// or the tangent of the bed angle, as the caller chooses. The function checks the section and
/// `depth` (as [`crate::section::flow_area`]), then `c` (finite and greater than 0) and
/// `slope` (finite and at least 0), in this order.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] when the result
/// is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 4.0_f64 };
/// // A = 8, R = 1, sqrt(R S) = 1/2: Q = 4 exactly.
/// let q = ricemath_fluid_channel::uniform::chezy_discharge(s, 2.0, 1.0, 0.25).unwrap();
/// assert!((q - 4.0).abs() < 1e-15);
/// ```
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
/// This is the bed slope at which the normal depth equals the critical depth. `A` and `R` are
/// the area and the hydraulic radius at that depth, and `R^(2/3)` is `cbrt(R)^2`. `n` is
/// Manning's roughness, `k` the unit factor (1 in SI, 1.486 in US customary units) and `g` the
/// gravitational acceleration. Units are one consistent set per call (design point C2 of
/// `PLAN.md`). The function checks the section, then `discharge`, `n`, `k` and `g` (each finite
/// and greater than 0), in this order.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] when the
/// critical depth or the slope is outside the range of the type; [`Error::NoConvergence`] when
/// the critical-depth solver reaches its step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 32.0_f64 };
/// // Critical depth 16, A = 512, R = 8, R^(2/3) = 4: S_c = (2048 / 2048)^2 = 1.
/// let sc = ricemath_fluid_channel::uniform::critical_slope(s, 2048.0, 1.0, 1.0, 1.0).unwrap();
/// assert!((sc - 1.0).abs() < 1e-15);
/// ```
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
