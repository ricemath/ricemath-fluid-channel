//! The channel sections and their geometry at a flow depth: flow area, wetted perimeter, top
//! width, hydraulic radius and the depth of the centroid of the flow area.
//!
//! Row: seed. Spec: `spec/section.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `flow_area`, `wetted_perimeter`, `top_width`, `hydraulic_radius`
//! and `centroid_depth`.
//!
//! Every length is in one unit of the caller (design point C2 of `PLAN.md`). The depth `y` is
//! measured from the lowest point of the section (the invert) to the free surface.
//!
//! ```text
//! rectangle, width b:                  A = b y        P = b + 2 y            T = b
//! trapezoid, bottom b, side slope z:   A = (b + z y) y P = b + 2 y sqrt(1+z^2) T = b + 2 z y
//! triangle, side slope z:              A = z y^2      P = 2 y sqrt(1+z^2)    T = 2 z y
//! circle, diameter D, half angle phi:  A = (D/2)^2 (phi - sin(phi) cos(phi))
//!                                      P = D phi      T = 2 sqrt(y (D - y))
//! first moment of the area about the free surface: M1 = A * centroid_depth
//! circle: M1 = (D/2)^3 ((2/3) sin(phi)^3 - cos(phi) (phi - sin(phi) cos(phi)))
//! ```
//!
//! The side slope `z` is horizontal over vertical (`z = 2` is a side of 2 horizontal to 1
//! vertical). For the circle `cos(phi) = 1 - 2 y / D`: `phi` is half of the angle at the
//! center that the wetted arc subtends.
//!
//! Stable forms (design point C6): the half angle is `2 asin(sqrt(y / D))` for `y <= D / 2`
//! and `pi - 2 asin(sqrt((D - y) / D))` above, so that no `acos` near 1 loses the small
//! depths; the top width is `2 sqrt(y (D - y))`; for `phi < 1` the two differences
//! `phi - sin(phi) cos(phi)` and `(2/3) sin(phi)^3 - cos(phi) (phi - sin(phi) cos(phi))`
//! cancel, so they come from their Taylor series ([`G_SERIES`] and [`F_SERIES`], summed by
//! Horner's rule in `phi^2`), which hold their relative accuracy down to the smallest depth.

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    check_correlation, std_dev_of,
};

/// The cross section of an open channel (or of a culvert barrel that flows part full).
///
/// Every dimension is finite. A function that takes a section checks it first, before its
/// other inputs: [`Error::InvalidInput`] with the name of the field.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Section<T> {
    /// A rectangle.
    Rectangular {
        /// The width of the bed (greater than 0).
        width: T,
    },
    /// A symmetric trapezoid.
    Trapezoidal {
        /// The width of the bed (greater than 0).
        bottom_width: T,
        /// The side slope, horizontal over vertical (at least 0; 0 is a rectangle).
        side_slope: T,
    },
    /// A symmetric triangle (a V with its point down).
    Triangular {
        /// The side slope, horizontal over vertical (greater than 0).
        side_slope: T,
    },
    /// A circle (a pipe that flows part full). The depth is at most the diameter.
    Circular {
        /// The diameter (greater than 0).
        diameter: T,
    },
}

/// The geometry of a section at a depth (crate-internal: the function rows use it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Geometry<T> {
    /// The flow area `A`.
    pub(crate) area: T,
    /// The wetted perimeter `P`.
    pub(crate) perimeter: T,
    /// The width of the free surface `T`.
    pub(crate) top_width: T,
    /// The first moment of the flow area about the free surface, `A * centroid_depth`.
    pub(crate) first_moment: T,
}

/// The Taylor coefficients of `(phi - sin(phi) cos(phi)) / phi^3` in powers of `phi^2`
/// (`2/3, -2/15, 4/315, ...`, each the nearest `f64` of the rational coefficient). Twelve
/// terms give a relative truncation error below 2e-18 for `phi < 1`.
pub const G_SERIES: [f64; 12] = [
    6.666_666_666_666_666e-1,
    -1.333_333_333_333_333_3e-1,
    1.269_841_269_841_269_8e-2,
    -7.054_673_721_340_388e-4,
    2.565_335_898_669_232e-5,
    -6.577_784_355_562_133e-7,
    1.252_911_305_821_358_7e-8,
    -1.842_516_626_207_880_4e-10,
    2.154_990_206_091_088_2e-12,
    -2.052_371_624_848_655_7e-14,
    1.622_428_161_935_696e-16,
    -1.081_618_774_623_797_4e-18,
];

/// The Taylor coefficients of `((2/3) sin(phi)^3 - cos(phi) (phi - sin(phi) cos(phi))) /
/// phi^5` in powers of `phi^2` (`2/15, -11/315, 17/3780, ...`). Thirteen terms give a relative
/// truncation error below 7e-18 for `phi < 1`.
pub const F_SERIES: [f64; 13] = [
    1.333_333_333_333_333_3e-1,
    -3.492_063_492_063_492e-2,
    4.497_354_497_354_497e-3,
    -3.695_687_029_020_362_4e-4,
    2.133_411_855_634_078e-5,
    -9.143_927_794_721_446e-7,
    3.025_595_832_162_903_4e-8,
    -7.962_104_817_578_651e-10,
    1.706_165_599_902_919_4e-11,
    -3.034_681_958_951_251_4e-13,
    4.552_022_949_773_51e-15,
    -5.835_926_860_447_255e-17,
    6.468_391_840_632_451e-19,
];

/// `sum coef[j] x2^j` by Horner's rule, from the last coefficient.
fn series<T: Float>(coef: &[f64], x2: T) -> T {
    coef.iter()
        .rev()
        .fold(T::ZERO, |acc, &c| acc * x2 + T::from_f64(c))
}

/// Checks the dimensions of a section, in the order of its fields.
pub(crate) fn check_section<T: Float>(section: Section<T>) -> Result<(), Error> {
    match section {
        Section::Rectangular { width } => check_positive("width", width),
        Section::Trapezoidal {
            bottom_width,
            side_slope,
        } => {
            check_positive("bottom_width", bottom_width)?;
            check_non_negative("side_slope", side_slope)
        }
        Section::Triangular { side_slope } => check_positive("side_slope", side_slope),
        Section::Circular { diameter } => check_positive("diameter", diameter),
    }
}

/// The geometry of a circle of diameter `d` at depth `y` (`0 < y <= d`), by the stable forms
/// of the module doc.
fn circle<T: Float>(d: T, y: T) -> Geometry<T> {
    let phi = if y <= d * T::HALF {
        T::TWO * (y / d).sqrt().asin()
    } else {
        T::PI - T::TWO * ((d - y) / d).sqrt().asin()
    };
    let top = T::TWO * (y * (d - y)).sqrt();
    let (g, f) = if phi < T::ONE {
        let p2 = phi * phi;
        (
            phi * p2 * series(&G_SERIES, p2),
            phi * p2 * p2 * series(&F_SERIES, p2),
        )
    } else {
        let s = top / d;
        let c = (d - (y + y)) / d;
        let g = phi - s * c;
        (g, T::TWO / T::from_f64(3.0) * (s * s * s) - c * g)
    };
    let r = d * T::HALF;
    Geometry {
        area: (r * r) * g,
        perimeter: d * phi,
        top_width: top,
        first_moment: (r * r * r) * f,
    }
}

/// The geometry of `section` at `depth`: checks the section, then the depth (finite, greater
/// than 0, and at most the diameter of a circle), then computes by the forms of the module doc.
pub(crate) fn geometry<T: Float>(section: Section<T>, depth: T) -> Result<Geometry<T>, Error> {
    check_section(section)?;
    check_positive("depth", depth)?;
    let y = depth;
    Ok(match section {
        Section::Rectangular { width: b } => {
            let a = b * y;
            Geometry {
                area: a,
                perimeter: b + (y + y),
                top_width: b,
                first_moment: a * (y * T::HALF),
            }
        }
        Section::Trapezoidal {
            bottom_width: b,
            side_slope: z,
        } => {
            let t = z * y;
            let a = (b + t) * y;
            Geometry {
                area: a,
                perimeter: b + (y + y) * T::ONE.hypot(z),
                top_width: b + (t + t),
                first_moment: a * y * (b * T::from_f64(3.0) + t * T::TWO)
                    / ((b + t) * T::from_f64(6.0)),
            }
        }
        Section::Triangular { side_slope: z } => {
            let t = z * y;
            let a = t * y;
            Geometry {
                area: a,
                perimeter: (y + y) * T::ONE.hypot(z),
                top_width: t + t,
                first_moment: a * y / T::from_f64(3.0),
            }
        }
        Section::Circular { diameter: d } => {
            if depth > d {
                return Err(Error::InvalidInput {
                    name: "depth",
                    reason: "must be at most the diameter of a circular section",
                });
            }
            circle(d, y)
        }
    })
}

/// The flow area `A` of `section` at `depth`.
///
/// # Usage
///
/// Use this for wetted area in square length units; use [`top_width`] for surface width.
/// Use one length unit for dimensions and `depth` (for example metres); depth is
/// measured from the invert. All inputs must be finite. Widths and diameter are positive;
/// side slope is horizontal/vertical, nonnegative for a trapezoid and positive for a triangle.
/// Depth must be positive and no greater than the diameter for a circle.
/// Do not pass a dry depth of zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive widths, diameter or depth,
/// a negative trapezoid side slope, a nonpositive triangle side slope, or depth above a
/// circle's diameter. [`Error::NoValue`] if arithmetic produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{flow_area, Section};
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Trapezoidal { bottom_width: 2.0_f64, side_slope: 1.5 };
///     assert_eq!(flow_area(section, 1.0)?, 3.5);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`wetted_perimeter`] measures the wetted boundary; [`top_width`] measures the free surface.
/// [`hydraulic_radius`] returns area divided by wetted perimeter.
///
/// Reading aid: [Cross section (geometry)](https://en.wikipedia.org/wiki/Cross_section_(geometry)).
///
/// # References
///
/// Method: `docs/methods/section.md`, section `flow_area`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn flow_area<T: Float>(section: Section<T>, depth: T) -> Result<T, Error> {
    value(geometry(section, depth)?.area)
}

/// The wetted perimeter `P` of `section` at `depth` (the free surface is not part of it).
///
/// # Usage
///
/// Use this for the length of the wetted boundary; use [`top_width`] for surface width.
/// Use one length unit for dimensions and `depth` (for example metres); depth is
/// measured from the invert. All inputs must be finite. Widths and diameter are positive;
/// side slope is horizontal/vertical, nonnegative for a trapezoid and positive for a triangle.
/// Depth must be positive and no greater than the diameter for a circle.
/// Do not include the free surface in the wetted boundary.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive widths, diameter or depth,
/// a negative trapezoid side slope, a nonpositive triangle side slope, or depth above a
/// circle's diameter. [`Error::NoValue`] if arithmetic produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{wetted_perimeter, Section};
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Rectangular { width: 3.0_f64 };
///     assert_eq!(wetted_perimeter(section, 0.5)?, 4.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`flow_area`] gives the wetted area; [`top_width`] gives the free-surface width.
/// [`hydraulic_radius`] combines area and wetted perimeter.
///
/// Reading aid: [Wetted perimeter](https://en.wikipedia.org/wiki/Wetted_perimeter).
///
/// # References
///
/// Method: `docs/methods/section.md`, section `wetted_perimeter`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn wetted_perimeter<T: Float>(section: Section<T>, depth: T) -> Result<T, Error> {
    value(geometry(section, depth)?.perimeter)
}

/// The top width `T` of `section` at `depth` (the width of the free surface; 0 for a full
/// circle).
///
/// # Usage
///
/// Use this for free-surface width in length units; use [`wetted_perimeter`] for the boundary.
/// Use one length unit for dimensions and `depth` (for example metres); depth is
/// measured from the invert. All inputs must be finite. Widths and diameter are positive;
/// side slope is horizontal/vertical, nonnegative for a trapezoid and positive for a triangle.
/// Depth must be positive and no greater than the diameter for a circle.
/// A full circle is allowed and has zero top width; a dry depth of zero is invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive widths, diameter or depth,
/// a negative trapezoid side slope, a nonpositive triangle side slope, or depth above a
/// circle's diameter. [`Error::NoValue`] if arithmetic produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{top_width, Section};
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Circular { diameter: 1.0_f64 };
///     assert_eq!(top_width(section, 0.5)?, 1.0);
///     assert_eq!(top_width(section, 1.0)?, 0.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`wetted_perimeter`] measures the wetted boundary; [`flow_area`] gives the wetted area.
/// [`crate::froude_number`] uses top width to measure the flow regime.
///
/// Reading aid: [Cross section (geometry)](https://en.wikipedia.org/wiki/Cross_section_(geometry)).
///
/// # References
///
/// Method: `docs/methods/section.md`, section `top_width`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn top_width<T: Float>(section: Section<T>, depth: T) -> Result<T, Error> {
    value(geometry(section, depth)?.top_width)
}

/// The hydraulic radius `R = A / P` of `section` at `depth`.
///
/// # Usage
///
/// Use this for the length ratio of area to wetted perimeter in resistance calculations.
/// Use one length unit for dimensions and `depth` (for example metres); depth is
/// measured from the invert. All inputs must be finite. Widths and diameter are positive;
/// side slope is horizontal/vertical, nonnegative for a trapezoid and positive for a triangle.
/// Depth must be positive and no greater than the diameter for a circle.
/// Use [`flow_area`] for area; hydraulic radius is not the radius of a circular pipe.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive widths, diameter or depth,
/// a negative trapezoid side slope, a nonpositive triangle side slope, or depth above a
/// circle's diameter. [`Error::NoValue`] if arithmetic produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{hydraulic_radius, Section};
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Rectangular { width: 4.0_f64 };
///     assert_eq!(hydraulic_radius(section, 2.0)?, 1.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`flow_area`] supplies the numerator; [`wetted_perimeter`] supplies the denominator.
/// [`crate::manning_discharge`] uses hydraulic radius for uniform flow.
///
/// Reading aid: [Hydraulic radius](https://en.wikipedia.org/wiki/Hydraulic_radius).
///
/// # References
///
/// Method: `docs/methods/section.md`, section `hydraulic_radius`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn hydraulic_radius<T: Float>(section: Section<T>, depth: T) -> Result<T, Error> {
    let g = geometry(section, depth)?;
    value(g.area / g.perimeter)
}

/// The depth of the centroid of the flow area below the free surface, `M1 / A`.
///
/// # Usage
///
/// Use this for centroid depth below the surface in length units, for hydrostatic moments.
/// Use one length unit for dimensions and `depth` (for example metres); depth is
/// measured from the invert. All inputs must be finite. Widths and diameter are positive;
/// side slope is horizontal/vertical, nonnegative for a trapezoid and positive for a triangle.
/// Depth must be positive and no greater than the diameter for a circle.
/// This is measured below the free surface, not from the invert; use [`flow_area`] for area.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive widths, diameter or depth,
/// a negative trapezoid side slope, a nonpositive triangle side slope, or depth above a
/// circle's diameter. [`Error::NoValue`] if arithmetic produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{centroid_depth, Section};
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Rectangular { width: 3.0_f64 };
///     assert_eq!(centroid_depth(section, 1.0)?, 0.5);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`flow_area`] gives the area whose centroid is measured.
/// [`crate::specific_force`] includes the hydrostatic moment about the surface.
///
/// Reading aid: [Centroid](https://en.wikipedia.org/wiki/Centroid).
///
/// # References
///
/// Method: `docs/methods/section.md`, section `centroid_depth`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn centroid_depth<T: Float>(section: Section<T>, depth: T) -> Result<T, Error> {
    let g = geometry(section, depth)?;
    value(g.first_moment / g.area)
}

// ---- Numbers with an uncertainty (`_u` and `_propagate` forms) ----
//
// Input slots of every form below: `[first section dimension, second section dimension,
// depth]` (rectangle: width; trapezoid: bottom width, side slope; triangle: side slope;
// circle: diameter). A slot that the section does not use has gradient 0 and is ignored.

/// The output of a section function.
#[derive(Clone, Copy)]
enum Out {
    Area,
    Perimeter,
    Top,
    Radius,
    Centroid,
}

pub(crate) type Dv = (f64, [f64; 3]);

/// Area, perimeter, top width and first moment, each with its gradient over the slots.
pub(crate) fn geometry_grad(section: Section<f64>, y: f64) -> Result<[Dv; 4], Error> {
    let g = geometry(section, y)?;
    Ok(match section {
        Section::Rectangular { width: b } => [
            (g.area, [y, 0.0, b]),
            (g.perimeter, [1.0, 0.0, 2.0]),
            (g.top_width, [1.0, 0.0, 0.0]),
            (g.first_moment, [y * y / 2.0, 0.0, b * y]),
        ],
        Section::Trapezoidal {
            bottom_width: b,
            side_slope: z,
        } => {
            let h = 1.0_f64.hypot(z);
            [
                (g.area, [y, y * y, b + 2.0 * z * y]),
                (g.perimeter, [1.0, 2.0 * y * z / h, 2.0 * h]),
                (g.top_width, [1.0, 2.0 * y, 2.0 * z]),
                (
                    g.first_moment,
                    [y * y / 2.0, y * y * y / 3.0, b * y + z * y * y],
                ),
            ]
        }
        Section::Triangular { side_slope: z } => {
            let h = 1.0_f64.hypot(z);
            [
                (g.area, [y * y, 0.0, 2.0 * z * y]),
                (g.perimeter, [2.0 * y * z / h, 0.0, 2.0 * h]),
                (g.top_width, [2.0 * y, 0.0, 2.0 * z]),
                (g.first_moment, [y * y * y / 3.0, 0.0, z * y * y]),
            ]
        }
        Section::Circular { diameter: d } => {
            let r = d / 2.0;
            let alpha = g.perimeter / d;
            let top = g.top_width;
            let s = top / d;
            let c = (d - 2.0 * y) / d;
            let gg = g.area / (r * r);
            let f = g.first_moment / (r * r * r);
            [
                (g.area, [r * gg - top * y / d, 0.0, top]),
                (g.perimeter, [alpha - 2.0 * y / top, 0.0, 2.0 * d / top]),
                (g.top_width, [s - 2.0 * y * c / top, 0.0, 2.0 * c * d / top]),
                (
                    g.first_moment,
                    [
                        1.5 * r * r * f - r * r * r * gg * 2.0 * y / (d * d),
                        0.0,
                        r * r * gg,
                    ],
                ),
            ]
        }
    })
}

/// The slot names of a section, for warnings and reasons.
pub(crate) fn slot_names<T>(section: &Section<T>) -> [&'static str; 3] {
    match section {
        Section::Rectangular { .. } => ["width", "", "depth"],
        Section::Trapezoidal { .. } => ["bottom_width", "side_slope", "depth"],
        Section::Triangular { .. } => ["side_slope", "", "depth"],
        Section::Circular { .. } => ["diameter", "", "depth"],
    }
}

pub(crate) fn infinite_slope(name: &'static str) -> Unavailable {
    Unavailable {
        reason: match name {
            "depth" => "the slope with respect to depth is infinite here",
            "diameter" => "the slope with respect to diameter is infinite here",
            _ => "the slope with respect to an input is infinite here",
        },
    }
}

/// True when `v` minus 2 standard deviations leaves the lower limit 0 (open or closed).
fn below_zero(v: f64, sd: f64, open: bool) -> bool {
    let low = v - 2.0 * sd;
    if open { low <= 0.0 } else { low < 0.0 }
}

/// The first input whose nominal value plus or minus 2 standard deviations leaves its range.
pub(crate) fn near_limit(section: Section<f64>, y: f64, sd: [f64; 3]) -> Option<&'static str> {
    let [n0, n1, _] = slot_names(&section);
    let [s0, s1, sy] = sd;
    match section {
        Section::Rectangular { width } if below_zero(width, s0, true) => return Some(n0),
        Section::Trapezoidal {
            bottom_width,
            side_slope,
        } => {
            if below_zero(bottom_width, s0, true) {
                return Some(n0);
            }
            if below_zero(side_slope, s1, false) {
                return Some(n1);
            }
        }
        Section::Triangular { side_slope } if below_zero(side_slope, s0, true) => return Some(n0),
        Section::Circular { diameter } if below_zero(diameter, s0, true) => return Some(n0),
        _ => {}
    }
    if below_zero(y, sy, true) {
        return Some("depth");
    }
    if let Section::Circular { diameter } = section {
        if y + 2.0 * sy > diameter {
            return Some("depth");
        }
        if diameter - 2.0 * s0 < y {
            return Some("diameter");
        }
    }
    None
}

pub(crate) fn section_f64<T: Float>(s: Section<T>) -> Section<f64> {
    match s {
        Section::Rectangular { width } => Section::Rectangular {
            width: width.to_f64(),
        },
        Section::Trapezoidal {
            bottom_width,
            side_slope,
        } => Section::Trapezoidal {
            bottom_width: bottom_width.to_f64(),
            side_slope: side_slope.to_f64(),
        },
        Section::Triangular { side_slope } => Section::Triangular {
            side_slope: side_slope.to_f64(),
        },
        Section::Circular { diameter } => Section::Circular {
            diameter: diameter.to_f64(),
        },
    }
}

/// Splits a section of measured numbers into a plain section and the standard deviations of
/// its dimensions (slots 0 and 1).
pub(crate) fn split<T: Float>(s: Section<Measured<T>>) -> (Section<T>, [T; 2]) {
    let z = T::ZERO;
    match s {
        Section::Rectangular { width } => (
            Section::Rectangular {
                width: width.value(),
            },
            [width.std_dev(), z],
        ),
        Section::Trapezoidal {
            bottom_width,
            side_slope,
        } => (
            Section::Trapezoidal {
                bottom_width: bottom_width.value(),
                side_slope: side_slope.value(),
            },
            [bottom_width.std_dev(), side_slope.std_dev()],
        ),
        Section::Triangular { side_slope } => (
            Section::Triangular {
                side_slope: side_slope.value(),
            },
            [side_slope.std_dev(), z],
        ),
        Section::Circular { diameter } => (
            Section::Circular {
                diameter: diameter.value(),
            },
            [diameter.std_dev(), z],
        ),
    }
}

/// Combines two gradients slot by slot.
fn combine(a: [f64; 3], b: [f64; 3], f: impl Fn(f64, f64) -> f64) -> [f64; 3] {
    let [a0, a1, a2] = a;
    let [b0, b1, b2] = b;
    [f(a0, b0), f(a1, b1), f(a2, b2)]
}

/// The common body. `only_used` is true for `_u` (an exact input's slope is not used) and
/// false for `_propagate` (the full gradient is promised).
fn section_run<T: Float>(
    out: Out,
    section: Section<T>,
    depth: T,
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    only_used: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = match out {
        Out::Area => flow_area(section, depth),
        Out::Perimeter => wetted_perimeter(section, depth),
        Out::Top => top_width(section, depth),
        Out::Radius => hydraulic_radius(section, depth),
        Out::Centroid => centroid_depth(section, depth),
    }?;
    let names = slot_names(&section);
    let sd = std_dev.map(Float::to_f64);
    for (u, name) in sd.iter().zip(names) {
        if !(u.is_finite() && *u >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    let r = corr.map(|m| m.map(|row| row.map(Float::to_f64)));
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    let s64 = section_f64(section);
    let y = depth.to_f64();
    let [(av, ag), (pv, pg), (_, tg), (mv, mg)] = geometry_grad(s64, y)?;
    let mut grad = match out {
        Out::Area => ag,
        Out::Perimeter => pg,
        Out::Top => tg,
        Out::Radius => {
            let v = av / pv;
            combine(ag, pg, |a, p| (a - v * p) / pv)
        }
        Out::Centroid => {
            let v = mv / av;
            combine(mg, ag, |m, a| (m - v * a) / av)
        }
    };
    for ((g, name), u) in grad.iter_mut().zip(names).zip(sd) {
        if name.is_empty() {
            *g = 0.0;
        } else if !g.is_finite() && (!only_used || u > 0.0) {
            return Err(UncertainError::Unavailable(infinite_slope(name)));
        }
    }
    let std = std_dev_of(&grad, &sd, r.as_ref());
    if !std.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite here",
        }));
    }
    let warning = near_limit(s64, y, sd).map(|input| Warning {
        kind: WarningKind::NearLimit,
        input,
    });
    Ok(Propagated {
        output: Uncertain {
            value: plain,
            std_dev: T::from_f64(std),
            warning,
        },
        gradient: grad.map(|g| {
            if g.is_finite() {
                T::from_f64(g)
            } else {
                T::ZERO
            }
        }),
    })
}

macro_rules! section_u {
    ($out:expr, $u:ident, $prop:ident, $plain:literal) => {
        #[doc = concat!("`", $plain, "` with numbers that have an uncertainty.")]
        ///
        /// One [`Measured`] number for each real input, in the order of the plain function
        /// (the dimensions of the section, then the depth). The value has the bits of the
        /// plain result. A warning `near_limit` names an input whose nominal value plus or
        /// minus 2 standard deviations leaves its range. An input with standard deviation 0
        /// is exact.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call refuses its inputs;
        /// [`UncertainError::Unavailable`] when an input with a standard deviation above 0
        /// has an infinite slope (the full circle depth, for an output with a width).
        pub fn $u<T: Float>(
            section: Section<Measured<T>>,
            depth: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let (plain, [s0, s1]) = split(section);
            let std_dev = [s0, s1, depth.std_dev()];
            Ok(section_run($out, plain, depth.value(), std_dev, None, true)?.output)
        }

        #[doc = concat!("`", $plain, "` from arrays: the standard deviations of the three slots")]
        /// (dimension 1, dimension 2, depth; a slot the section does not use is ignored), an
        /// optional correlation matrix over the same slots, and the full gradient (also of an
        /// exact input).
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1 or is not positive semidefinite.
        pub fn $prop<T: Float>(
            section: Section<T>,
            depth: T,
            std_dev: [T; 3],
            correlation: Option<&[[T; 3]; 3]>,
        ) -> Result<Propagated<T, 3>, UncertainError> {
            section_run($out, section, depth, std_dev, correlation, false)
        }
    };
}

section_u!(Out::Area, flow_area_u, flow_area_propagate, "flow_area");
section_u!(
    Out::Perimeter,
    wetted_perimeter_u,
    wetted_perimeter_propagate,
    "wetted_perimeter"
);
section_u!(Out::Top, top_width_u, top_width_propagate, "top_width");
section_u!(
    Out::Radius,
    hydraulic_radius_u,
    hydraulic_radius_propagate,
    "hydraulic_radius"
);
section_u!(
    Out::Centroid,
    centroid_depth_u,
    centroid_depth_propagate,
    "centroid_depth"
);

#[rustfmt::skip]
#[path = "generated/section.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{F_SERIES, G_SERIES, Section, geometry, series};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn series_meet_the_closed_forms_at_one() {
        let p = 1.0_f64;
        let (s, c) = (libm::sin(p), libm::cos(p));
        let g = p - s * c;
        let f = 2.0 / 3.0 * s * s * s - c * g;
        assert!(Float::abs(series(&G_SERIES, p) - g) <= 8.0 * f64::EPSILON * g);
        assert!(Float::abs(series(&F_SERIES, p) - f) <= 32.0 * f64::EPSILON * f);
    }

    #[test]
    fn full_and_half_circle() {
        let full = geometry(Section::Circular { diameter: 2.0_f64 }, 2.0).unwrap();
        assert!(Float::abs(full.area - core::f64::consts::PI) <= 4.0 * f64::EPSILON);
        assert_eq!(full.top_width.to_bits(), 0);
        let half = geometry(Section::Circular { diameter: 2.0_f32 }, 1.0).unwrap();
        assert!(Float::abs(half.top_width - 2.0) <= 4.0 * f32::EPSILON);
        assert!(Float::abs(half.first_moment - 2.0 / 3.0) <= 8.0 * f32::EPSILON);
    }

    #[test]
    fn checks_in_order() {
        assert!(matches!(
            geometry(Section::Rectangular { width: 0.0_f64 }, f64::NAN),
            Err(Error::InvalidInput { name: "width", .. })
        ));
        assert!(matches!(
            geometry(
                Section::Trapezoidal {
                    bottom_width: 1.0_f64,
                    side_slope: -1.0
                },
                1.0
            ),
            Err(Error::InvalidInput {
                name: "side_slope",
                ..
            })
        ));
        assert!(matches!(
            geometry(Section::Circular { diameter: 1.0_f32 }, 1.5),
            Err(Error::InvalidInput { name: "depth", .. })
        ));
    }
}
