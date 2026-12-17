//! Parabolic and compound channel sections, as free functions.
//!
//! The parabola has the surface half width `c sqrt(y)` at depth `y` (its edge is
//! `x = c sqrt(y)`), where `c` has the unit of `length^(1/2)`. The compound channel is a
//! trapezoidal main channel of bank height `h` with a flat floodplain of one width on each
//! side at the bank height. All lengths use one consistent unit; depth is measured from the
//! invert of the main channel.
//!
//! Compound conveyance has two methods that differ for a wide shallow floodplain:
//!
//! * `dcm`, the divided-channel method: the section is cut by vertical lines on the bank
//!   tops; each part has its own area, wetted perimeter (the cut lines are not wetted) and
//!   roughness, and the conveyances add.
//! * `scm`, the single-channel method: one area, one wetted perimeter, and one equivalent
//!   Manning roughness from `n_e = (sum(P_i n_i^1.5) / P)^(2/3)`.
//!
//! Citations: the relations are the textbook forms (arc length of a parabola, Manning's
//! equation, the divided-channel method and the equivalent roughness of Horton and Einstein).
//! Locator: missing; read: none (no source text was read; the checks are mpmath integrals in
//! `tools/oracle/gen_shapes.py`).
//!
//! Horseshoe and egg sections are not built; see
//! `docs/expansion/x29-compound-sections-parabola-h.md`.

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;

/// A compound channel: a trapezoidal main channel with a flat floodplain on each side.
///
/// All fields are lengths in one unit (the side slope is horizontal over vertical). The
/// widths of the floodplains may be 0 (no floodplain on that side).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compound<T> {
    /// Bottom width of the main channel, greater than 0.
    pub bottom_width: T,
    /// Side slope of the main channel (horizontal over vertical), at least 0.
    pub side_slope: T,
    /// Bank height: the depth at which the floodplains start, greater than 0.
    pub bank_height: T,
    /// Width of the left floodplain, at least 0.
    pub left_width: T,
    /// Width of the right floodplain, at least 0.
    pub right_width: T,
}

fn check_compound<T: Float>(c: &Compound<T>) -> Result<(), Error> {
    check_positive("bottom_width", c.bottom_width)?;
    check_non_negative("side_slope", c.side_slope)?;
    check_positive("bank_height", c.bank_height)?;
    check_non_negative("left_width", c.left_width)?;
    check_non_negative("right_width", c.right_width)
}

/// Area and perimeter of the main part and of the floodplains, and the top width.
struct Parts<T> {
    main: (T, T),
    plain: (T, T),
    top: T,
}

fn parts<T: Float>(c: &Compound<T>, y: T) -> Parts<T> {
    let z = c.side_slope;
    let low = y.min(c.bank_height);
    let over = (y - c.bank_height).max(T::ZERO);
    let slant = (T::ONE + z * z).sqrt();
    let wide = c.bottom_width + T::TWO * z * c.bank_height;
    let main_area = (c.bottom_width + z * low) * low + wide * over;
    let main_perimeter = c.bottom_width + T::TWO * low * slant;
    let mut plain_area = T::ZERO;
    let mut plain_perimeter = T::ZERO;
    let mut top = c.bottom_width + T::TWO * z * low;
    if over > T::ZERO {
        let both = c.left_width + c.right_width;
        plain_area = both * over;
        for w in [c.left_width, c.right_width] {
            if w > T::ZERO {
                plain_perimeter = plain_perimeter + w + over;
            }
        }
        top = wide + both;
    }
    Parts {
        main: (main_area, main_perimeter),
        plain: (plain_area, plain_perimeter),
        top,
    }
}

/// Flow area of a parabolic section, `(4/3) c y^(3/2)`.
///
/// Units: `c` in length^(1/2), `depth` in length; the result is an area. Valid range:
/// `c > 0`, `depth >= 0`, both finite. Citation: textbook form; locator missing; read: none.
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `c` or `depth`; [`Error::NoValue`] for a result that is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::parabola_area;
/// // c = 1.5, depth 4: (4/3) * 1.5 * 8 = 16.
/// assert!((parabola_area(1.5_f64, 4.0).unwrap() - 16.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn parabola_area<T: Float>(c: T, depth: T) -> Result<T, Error> {
    check_positive("c", c)?;
    check_non_negative("depth", depth)?;
    value(T::from_f64(4.0 / 3.0) * c * depth * depth.sqrt())
}

/// Top width of a parabolic section, `2 c sqrt(y)`.
///
/// Units: length. Valid range: `c > 0`, `depth >= 0`. Citation: textbook form; locator
/// missing; read: none.
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `c` or `depth`; [`Error::NoValue`] for a result that is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::parabola_top_width;
/// assert!((parabola_top_width(1.5_f64, 4.0).unwrap() - 6.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn parabola_top_width<T: Float>(c: T, depth: T) -> Result<T, Error> {
    check_positive("c", c)?;
    check_non_negative("depth", depth)?;
    value(T::TWO * c * depth.sqrt())
}

/// Wetted perimeter of a parabolic section, the arc length of `x = c sqrt(y)` on both
/// sides: `X sqrt(1 + u^2) + asinh(u) / k` with `X = c sqrt(y)`, `k = 2 / c^2`, `u = k X`.
///
/// Units: length. Valid range: `c > 0`, `depth >= 0`. The `asinh` is evaluated in `f64`
/// through `libm`. Citation: textbook form; locator missing; read: none.
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `c` or `depth`; [`Error::NoValue`] for a result that is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::parabola_wetted_perimeter;
/// // No depth: no wetted boundary.
/// assert_eq!(parabola_wetted_perimeter(1.0_f64, 0.0).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn parabola_wetted_perimeter<T: Float>(c: T, depth: T) -> Result<T, Error> {
    check_positive("c", c)?;
    check_non_negative("depth", depth)?;
    let half = c * depth.sqrt();
    let k = T::TWO / (c * c);
    let u = k * half;
    let asinh = T::from_f64(libm::asinh(u.to_f64()));
    value(half * (T::ONE + u * u).sqrt() + asinh / k)
}

/// Hydraulic radius of a parabolic section: area over wetted perimeter.
///
/// Units: length. Valid range: `c > 0`, `depth > 0`. Citation: textbook form; locator
/// missing; read: none.
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `c` or a `depth` that is not greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::parabola_hydraulic_radius;
/// assert!(parabola_hydraulic_radius(1.5_f64, 4.0).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn parabola_hydraulic_radius<T: Float>(c: T, depth: T) -> Result<T, Error> {
    check_positive("depth", depth)?;
    let a = parabola_area(c, depth)?;
    let p = parabola_wetted_perimeter(c, depth)?;
    value(a / p)
}

/// Flow area of a compound section at `depth` (floodplains are dry up to the bank height).
///
/// Units: area. Valid range: valid [`Compound`] and `depth >= 0`. Citation: textbook form;
/// locator missing; read: none.
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad field or depth; [`Error::NoValue`] for a result that
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_flow_area};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0,
///     left_width: 10.0, right_width: 6.0 };
/// // 4 * 1 main channel, plus 20 wide for 0.5 above the banks.
/// assert!((compound_flow_area(&c, 1.5).unwrap() - 14.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn compound_flow_area<T: Float>(c: &Compound<T>, depth: T) -> Result<T, Error> {
    check_compound(c)?;
    check_non_negative("depth", depth)?;
    let p = parts(c, depth);
    value(p.main.0 + p.plain.0)
}

/// Wetted perimeter of a compound section: the cut lines between main channel and
/// floodplain are not wetted; each floodplain adds its width and the outer wall of height
/// `depth - h`.
///
/// Units: length. Valid range as [`compound_flow_area`]. Citation: textbook form; locator
/// missing; read: none.
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// As [`compound_flow_area`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_wetted_perimeter};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0,
///     left_width: 10.0, right_width: 6.0 };
/// // main 4 + 2 * 1, floodplains (10 + 0.5) + (6 + 0.5).
/// assert!((compound_wetted_perimeter(&c, 1.5).unwrap() - 23.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn compound_wetted_perimeter<T: Float>(c: &Compound<T>, depth: T) -> Result<T, Error> {
    check_compound(c)?;
    check_non_negative("depth", depth)?;
    let p = parts(c, depth);
    value(p.main.1 + p.plain.1)
}

/// Top width of a compound section.
///
/// Units: length. Valid range as [`compound_flow_area`]. Citation: textbook form; locator
/// missing; read: none.
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// As [`compound_flow_area`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_top_width};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0,
///     left_width: 10.0, right_width: 6.0 };
/// assert!((compound_top_width(&c, 1.5).unwrap() - 20.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn compound_top_width<T: Float>(c: &Compound<T>, depth: T) -> Result<T, Error> {
    check_compound(c)?;
    check_non_negative("depth", depth)?;
    value(parts(c, depth).top)
}

/// Hydraulic radius of a compound section: area over wetted perimeter.
///
/// Units: length. Valid range: valid [`Compound`] and `depth > 0`. Citation: textbook form;
/// locator missing; read: none.
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// As [`compound_flow_area`]; `depth` must be greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_hydraulic_radius};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0,
///     left_width: 10.0, right_width: 6.0 };
/// assert!((compound_hydraulic_radius(&c, 1.5).unwrap() - 14.0 / 23.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn compound_hydraulic_radius<T: Float>(c: &Compound<T>, depth: T) -> Result<T, Error> {
    check_positive("depth", depth)?;
    let a = compound_flow_area(c, depth)?;
    let p = compound_wetted_perimeter(c, depth)?;
    value(a / p)
}

fn manning_part<T: Float>(k: T, n: T, area: T, perimeter: T) -> T {
    if area > T::ZERO {
        k / n * area * (area / perimeter).powf(T::from_f64(2.0 / 3.0))
    } else {
        T::ZERO
    }
}

fn check_conveyance<T: Float>(
    c: &Compound<T>,
    depth: T,
    n_main: T,
    n_plain: T,
    k: T,
) -> Result<(), Error> {
    check_compound(c)?;
    check_positive("depth", depth)?;
    check_positive("n_main", n_main)?;
    check_positive("n_plain", n_plain)?;
    check_positive("k", k)
}

/// Conveyance `K = Q / sqrt(S)` of a compound section by the divided-channel method (DCM):
/// the sum of the Manning conveyances of the main channel (roughness `n_main`) and of the
/// floodplains (roughness `n_plain`), each part with its own area and wetted perimeter.
///
/// Units: `k` is the Manning unit factor (1 in SI, 1.486 US customary); `K` is
/// length^3/time in that unit set. Valid range: valid [`Compound`], `depth > 0`,
/// `n_main > 0`, `n_plain > 0`, `k > 0`. Citation: textbook divided-channel method; locator
/// missing; read: none.
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad input; [`Error::NoValue`] for a result that is not
/// finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_conveyance_dcm};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0,
///     left_width: 10.0, right_width: 6.0 };
/// let k = compound_conveyance_dcm(&c, 1.5, 0.03, 0.06, 1.0).unwrap();
/// assert!(k > 0.0);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn compound_conveyance_dcm<T: Float>(
    c: &Compound<T>,
    depth: T,
    n_main: T,
    n_plain: T,
    k: T,
) -> Result<T, Error> {
    check_conveyance(c, depth, n_main, n_plain, k)?;
    let p = parts(c, depth);
    let main = manning_part(k, n_main, p.main.0, p.main.1);
    let plain = manning_part(k, n_plain, p.plain.0, p.plain.1);
    value(main + plain)
}

/// Conveyance `K = Q / sqrt(S)` of a compound section by the single-channel method (SCM):
/// the whole area and wetted perimeter with the equivalent roughness
/// `n_e = (sum(P_i n_i^1.5) / P)^(2/3)` over the main and floodplain perimeters.
///
/// Units, valid range and citation as [`compound_conveyance_dcm`].
///
/// # Usage
///
/// Call it with finite inputs in one consistent unit set; see the valid range above.
///
/// # Errors
///
/// As [`compound_conveyance_dcm`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_conveyance_scm};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0,
///     left_width: 10.0, right_width: 6.0 };
/// let k = compound_conveyance_scm(&c, 1.5, 0.03, 0.06, 1.0).unwrap();
/// assert!(k > 0.0);
/// ```
///
/// # See also
///
/// The other functions of [`crate::shapes`] for the same section.
pub fn compound_conveyance_scm<T: Float>(
    c: &Compound<T>,
    depth: T,
    n_main: T,
    n_plain: T,
    k: T,
) -> Result<T, Error> {
    check_conveyance(c, depth, n_main, n_plain, k)?;
    let p = parts(c, depth);
    let area = p.main.0 + p.plain.0;
    let perimeter = p.main.1 + p.plain.1;
    let h = T::from_f64(1.5);
    let ne = ((p.main.1 * n_main.powf(h) + p.plain.1 * n_plain.powf(h)) / perimeter)
        .powf(T::from_f64(2.0 / 3.0));
    value(manning_part(k, ne, area, perimeter))
}
