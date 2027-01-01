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
use crate::section::{
    Dv, Section, check_section, geometry, geometry_grad, infinite_slope, near_limit, section_f64,
    slot_names, split,
};
use crate::shapes::{bad_sd, finish, to_f64_matrix};
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, check_correlation, std_dev_of,
};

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
///
/// # References
///
/// Method: `docs/methods/uniform.md`, section `manning_discharge`.
///
/// - U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and p. 2-9 (PDF page 31).
/// - Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator.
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
///
/// # References
///
/// Method: `docs/methods/uniform.md`, section `chezy_discharge`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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
///
/// # References
///
/// Method: `docs/methods/uniform.md`, section `critical_slope`.
///
/// - U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and p. 2-9 (PDF page 31).
/// - Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator.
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
///
/// # References
///
/// Method: `docs/methods/uniform.md`, section `manning_roughness`.
///
/// - U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and p. 2-9 (PDF page 31).
/// - Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator.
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
///
/// # References
///
/// Method: `docs/methods/uniform.md`, section `chezy_coefficient`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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
///
/// # References
///
/// Method: `docs/methods/uniform.md`, section `mean_boundary_shear_stress`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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

// ---- Numbers with an uncertainty (`_u` and `_propagate` forms) ----
//
// Input slots of every form below: `[first section dimension, second section dimension,
// then the other real inputs in the order of the plain call]`. A slot that the section does
// not use has gradient 0 and is ignored. `critical_slope` solves the critical depth by the
// implicit rule: the derivative of `F(y) = Q^2 T / (g A^3) - 1 = 0`.

#[derive(Clone, Copy)]
enum Rng {
    Pos,
    NonNeg,
}

type Geo = [Dv; 4];

/// Element `i` of a fixed array; `NAN` for an index out of range (no caller passes one).
fn at<const K: usize>(x: &[f64; K], i: usize) -> f64 {
    x.get(i).copied().unwrap_or(f64::NAN)
}

/// The shape of one form: whether slot 2 is a depth, the names and ranges of slots 2 and up.
struct Setup {
    has_depth: bool,
    only_used: bool,
    tail: &'static [(&'static str, Rng)],
}

/// `A`, its gradient, `R = A / P` and its gradient over the three section slots.
fn area_radius(g: &Geo) -> (f64, [f64; 3], f64, [f64; 3]) {
    let ((a, ag), (p, pg)) = (g[0], g[1]);
    let r = a / p;
    (
        a,
        ag,
        r,
        [0, 1, 2].map(|i| (at(&ag, i) - r * at(&pg, i)) / p),
    )
}

/// The slope of a result `p` that has `sqrt(S)` as a factor; infinite at `S = 0`.
fn d_sqrt(p: f64, s: f64) -> f64 {
    if s == 0.0 {
        f64::INFINITY
    } else {
        p / (2.0 * s)
    }
}

fn manning_q_grad(v: &[f64; 6], p: f64, g: &Geo) -> [f64; 6] {
    let (a, ag, r, rg) = area_radius(g);
    let s = |i: usize| p * (at(&ag, i) / a + 2.0 / 3.0 * at(&rg, i) / r);
    [s(0), s(1), s(2), -p / v[3], d_sqrt(p, v[4]), p / v[5]]
}

fn chezy_q_grad(v: &[f64; 5], p: f64, g: &Geo) -> [f64; 5] {
    let (a, ag, r, rg) = area_radius(g);
    let s = |i: usize| p * (at(&ag, i) / a + 0.5 * at(&rg, i) / r);
    [s(0), s(1), s(2), p / v[3], d_sqrt(p, v[4])]
}

/// Slots: section, depth, discharge, slope, k.
fn manning_n_grad(v: &[f64; 6], p: f64, g: &Geo) -> [f64; 6] {
    let (a, ag, r, rg) = area_radius(g);
    let s = |i: usize| p * (at(&ag, i) / a + 2.0 / 3.0 * at(&rg, i) / r);
    [s(0), s(1), s(2), -p / v[3], d_sqrt(p, v[4]), p / v[5]]
}

/// Slots: section, depth, discharge, slope.
fn chezy_c_grad(v: &[f64; 5], p: f64, g: &Geo) -> [f64; 5] {
    let (a, ag, r, rg) = area_radius(g);
    let s = |i: usize| -p * (at(&ag, i) / a + 0.5 * at(&rg, i) / r);
    [s(0), s(1), s(2), p / v[3], -d_sqrt(p, v[4])]
}

/// Slots: section, depth, slope, density, g.
fn shear_grad(v: &[f64; 6], _p: f64, g: &Geo) -> [f64; 6] {
    let (_, _, r, rg) = area_radius(g);
    let (s, rho, gr) = (v[3], v[4], v[5]);
    let k = rho * gr * s;
    [
        k * rg[0],
        k * rg[1],
        k * rg[2],
        rho * gr * r,
        gr * r * s,
        rho * r * s,
    ]
}

/// Slots: section, discharge, n, k, g. `y` is the critical depth.
fn critical_slope_grad(v: &[f64; 6], p: f64, g: &Geo) -> [f64; 6] {
    let (a, ag, r, rg) = area_radius(g);
    let (t, tg) = g[2];
    let (q, gg) = (v[2], v[5]);
    let part = |i: usize| -2.0 * p * (at(&ag, i) / a + 2.0 / 3.0 * at(&rg, i) / r);
    let sy = part(2);
    let gy = tg[2] / t - 3.0 * ag[2] / a;
    let dy = |i: usize| -(at(&tg, i) / t - 3.0 * at(&ag, i) / a) / gy;
    [
        part(0) + sy * dy(0),
        part(1) + sy * dy(1),
        2.0 * p / q + sy * (-(2.0 / q) / gy),
        2.0 * p / v[3],
        -2.0 * p / v[4],
        sy * ((1.0 / gg) / gy),
    ]
}

/// The two dimensions of a section (a slot that it does not use is 0).
fn dims(s: Section<f64>) -> (f64, f64) {
    match s {
        Section::Rectangular { width } => (width, 0.0),
        Section::Trapezoidal {
            bottom_width,
            side_slope,
        } => (bottom_width, side_slope),
        Section::Triangular { side_slope } => (side_slope, 0.0),
        Section::Circular { diameter } => (diameter, 0.0),
    }
}

fn uni_run<T: Float, const N: usize>(
    plain: Result<T, Error>,
    section: Section<f64>,
    v: [f64; N],
    setup: &Setup,
    std_dev: [T; N],
    corr: Option<&[[T; N]; N]>,
    grad: fn(&[f64; N], f64, &Geo) -> [f64; N],
) -> Result<Propagated<T, N>, UncertainError> {
    let plain = plain?;
    let (has_depth, tail) = (setup.has_depth, setup.tail);
    let sn = slot_names(&section);
    let names: [&'static str; N] = core::array::from_fn(|i| {
        if i < 2 {
            sn.get(i).copied()
        } else {
            tail.get(i - 2).map(|t| t.0)
        }
        .unwrap_or("")
    });
    let sd = std_dev.map(Float::to_f64);
    bad_sd(&sd, names)?;
    let r = to_f64_matrix(corr);
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    let y = if has_depth {
        at(&v, 2)
    } else {
        // The critical depth in f64 (the plain call has accepted the inputs).
        critical_depth(section, at(&v, 2), at(&v, N - 1)).unwrap_or(1.0)
    };
    let geo = geometry_grad(section, y)?;
    let mut gr = grad(&v, plain.to_f64(), &geo);
    for ((x, name), u) in gr.iter_mut().zip(names).zip(sd) {
        if name.is_empty() {
            *x = 0.0;
        } else if !x.is_finite() && (!setup.only_used || u > 0.0) {
            return Err(UncertainError::Unavailable(infinite_slope(name)));
        }
    }
    let gs = gr.map(|x| if x.is_finite() { x } else { 0.0 });
    let std = std_dev_of(&gs, &sd, r.as_ref());
    let ysd = if has_depth { at(&sd, 2) } else { 0.0 };
    let mut warn = near_limit(section, y, [at(&sd, 0), at(&sd, 1), ysd]);
    if warn.is_none() {
        let first = if has_depth { 3 } else { 2 };
        for i in first..N {
            let lo = at(&v, i) - 2.0 * at(&sd, i);
            let Some(&(_, range)) = tail.get(i - 2) else {
                continue;
            };
            let hit = match range {
                Rng::Pos => lo <= 0.0,
                Rng::NonNeg => lo < 0.0,
            };
            if hit {
                warn = names.get(i).copied();
                break;
            }
        }
    }
    finish(plain, gs, std, warn)
}

macro_rules! uniform_u {
    (
        $u:ident, $prop:ident, $plain:ident, $n:literal, $depth:literal, $grad:ident,
        [$($tail:expr),+], ($($x:ident),+), $inputs:literal, $ex_u:literal, $ex_p:literal
    ) => {
        #[doc = concat!("`", stringify!($plain), "` with numbers that have an uncertainty.")]
        ///
        /// # Usage
        ///
        #[doc = concat!("One [`Measured`] number for each real input (the dimensions of the section, then `", $inputs, "`), in the order of the plain call. The value has the bits of the")]
        /// plain result. The warning `near_limit` names the first input whose nominal value
        /// plus or minus 2 standard deviations leaves its range. An output whose slope is
        /// infinite for an input with a standard deviation above 0 is unavailable.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call refuses its inputs;
        /// [`UncertainError::Unavailable`] at a point with no slope (a slope of 0).
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_fluid_channel::uncertain::Measured;
        #[doc = concat!("use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uniform::", stringify!($u), ";")]
        #[doc = $ex_u]
        /// assert!(r.std_dev > 0.0);
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("[`", stringify!($plain), "`] is the plain call; [`", stringify!($prop), "`] gives the gradient.")]
        pub fn $u<T: Float>(
            section: Section<Measured<T>>,
            $($x: Measured<T>),+
        ) -> Result<Uncertain<T>, UncertainError> {
            let (plain_section, [s0, s1]) = split(section);
            let s64 = section_f64(plain_section);
            let (d0, d1) = dims(s64);
            let v = [d0, d1, $($x.value().to_f64()),+];
            let std_dev = [s0, s1, $($x.std_dev()),+];
            let setup = Setup {
                has_depth: $depth,
                only_used: true,
                tail: &[$($tail),+],
            };
            Ok(uni_run(
                $plain(plain_section, $($x.value()),+),
                s64,
                v,
                &setup,
                std_dev,
                None,
                $grad,
            )?
            .output)
        }

        #[doc = concat!("`", stringify!($plain), "` from arrays: the standard deviations of `[dimension 1, dimension 2, ", $inputs, "]`,")]
        /// an optional correlation matrix over the same slots, and the full gradient (also of an
        /// exact input).
        ///
        /// # Usage
        ///
        #[doc = concat!("The lower-level form of [`", stringify!($u), "`]. The gradient holds the partial derivative of every")]
        /// slot. An infinite slope of any input gives an unavailable result, also for an exact input.
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
        /// has a diagonal other than 1 or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uniform::", stringify!($prop), ";")]
        #[doc = $ex_p]
        /// assert!(r.gradient[0].is_finite());
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("[`", stringify!($u), "`] takes one measured number for each input.")]
        pub fn $prop<T: Float>(
            section: Section<T>,
            $($x: T,)+
            std_dev: [T; $n],
            correlation: Option<&[[T; $n]; $n]>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            let s64 = section_f64(section);
            let (d0, d1) = dims(s64);
            let v = [d0, d1, $($x.to_f64()),+];
            let setup = Setup {
                has_depth: $depth,
                only_used: false,
                tail: &[$($tail),+],
            };
            uni_run(
                $plain(section, $($x),+),
                s64,
                v,
                &setup,
                std_dev,
                correlation,
                $grad,
            )
        }
    };
}

uniform_u!(
    manning_discharge_u,
    manning_discharge_propagate,
    manning_discharge,
    6,
    true,
    manning_q_grad,
    [
        ("depth", Rng::Pos),
        ("n", Rng::Pos),
        ("slope", Rng::NonNeg),
        ("k", Rng::Pos)
    ],
    (depth, n, slope, k),
    "depth, n, slope, k",
    "let r = manning_discharge_u(Section::Rectangular { width: Measured::new(4.0_f64, 0.04).unwrap() }, Measured::new(2.0, 0.02).unwrap(), Measured::new(0.013, 0.0013).unwrap(), Measured::new(0.001, 0.0001).unwrap(), Measured::exact(1.0)).unwrap();",
    "let r = manning_discharge_propagate(Section::Rectangular { width: 4.0_f64 }, 2.0, 0.013, 0.001, 1.0, [0.04, 0.0, 0.02, 0.0013, 0.0001, 0.0], None).unwrap();"
);

uniform_u!(
    chezy_discharge_u,
    chezy_discharge_propagate,
    chezy_discharge,
    5,
    true,
    chezy_q_grad,
    [("depth", Rng::Pos), ("c", Rng::Pos), ("slope", Rng::NonNeg)],
    (depth, c, slope),
    "depth, c, slope",
    "let r = chezy_discharge_u(Section::Rectangular { width: Measured::new(4.0_f64, 0.04).unwrap() }, Measured::new(2.0, 0.02).unwrap(), Measured::new(60.0, 3.0).unwrap(), Measured::new(0.001, 0.0001).unwrap()).unwrap();",
    "let r = chezy_discharge_propagate(Section::Rectangular { width: 4.0_f64 }, 2.0, 60.0, 0.001, [0.04, 0.0, 0.02, 3.0, 0.0001], None).unwrap();"
);

uniform_u!(
    critical_slope_u,
    critical_slope_propagate,
    critical_slope,
    6,
    false,
    critical_slope_grad,
    [
        ("discharge", Rng::Pos),
        ("n", Rng::Pos),
        ("k", Rng::Pos),
        ("g", Rng::Pos)
    ],
    (discharge, n, k, g),
    "discharge, n, k, g",
    "let r = critical_slope_u(Section::Rectangular { width: Measured::new(4.0_f64, 0.04).unwrap() }, Measured::new(10.0, 0.1).unwrap(), Measured::new(0.013, 0.0013).unwrap(), Measured::exact(1.0), Measured::new(9.81, 0.0981).unwrap()).unwrap();",
    "let r = critical_slope_propagate(Section::Rectangular { width: 4.0_f64 }, 10.0, 0.013, 1.0, 9.81, [0.04, 0.0, 0.1, 0.0013, 0.0, 0.0981], None).unwrap();"
);

uniform_u!(
    manning_roughness_u,
    manning_roughness_propagate,
    manning_roughness,
    6,
    true,
    manning_n_grad,
    [
        ("depth", Rng::Pos),
        ("discharge", Rng::Pos),
        ("slope", Rng::Pos),
        ("k", Rng::Pos)
    ],
    (depth, discharge, slope, k),
    "depth, discharge, slope, k",
    "let r = manning_roughness_u(Section::Rectangular { width: Measured::new(4.0_f64, 0.04).unwrap() }, Measured::new(2.0, 0.02).unwrap(), Measured::new(30.0, 0.3).unwrap(), Measured::new(0.001, 0.0001).unwrap(), Measured::exact(1.0)).unwrap();",
    "let r = manning_roughness_propagate(Section::Rectangular { width: 4.0_f64 }, 2.0, 30.0, 0.001, 1.0, [0.04, 0.0, 0.02, 0.3, 0.0001, 0.0], None).unwrap();"
);

uniform_u!(
    chezy_coefficient_u,
    chezy_coefficient_propagate,
    chezy_coefficient,
    5,
    true,
    chezy_c_grad,
    [
        ("depth", Rng::Pos),
        ("discharge", Rng::Pos),
        ("slope", Rng::Pos)
    ],
    (depth, discharge, slope),
    "depth, discharge, slope",
    "let r = chezy_coefficient_u(Section::Rectangular { width: Measured::new(4.0_f64, 0.04).unwrap() }, Measured::new(2.0, 0.02).unwrap(), Measured::new(30.0, 0.3).unwrap(), Measured::new(0.001, 0.0001).unwrap()).unwrap();",
    "let r = chezy_coefficient_propagate(Section::Rectangular { width: 4.0_f64 }, 2.0, 30.0, 0.001, [0.04, 0.0, 0.02, 0.3, 0.0001], None).unwrap();"
);

uniform_u!(
    mean_boundary_shear_stress_u,
    mean_boundary_shear_stress_propagate,
    mean_boundary_shear_stress,
    6,
    true,
    shear_grad,
    [
        ("depth", Rng::Pos),
        ("slope", Rng::NonNeg),
        ("density", Rng::Pos),
        ("g", Rng::Pos)
    ],
    (depth, slope, density, g),
    "depth, slope, density, g",
    "let r = mean_boundary_shear_stress_u(Section::Rectangular { width: Measured::new(4.0_f64, 0.04).unwrap() }, Measured::new(2.0, 0.02).unwrap(), Measured::new(0.001, 0.0001).unwrap(), Measured::new(1000.0, 5.0).unwrap(), Measured::new(9.81, 0.0981).unwrap()).unwrap();",
    "let r = mean_boundary_shear_stress_propagate(Section::Rectangular { width: 4.0_f64 }, 2.0, 0.001, 1000.0, 9.81, [0.04, 0.0, 0.02, 0.0001, 5.0, 0.0981], None).unwrap();"
);

#[rustfmt::skip]
#[path = "generated/uniform.rs"]
mod forms;
pub use forms::*;
