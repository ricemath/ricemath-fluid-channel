//! Parabolic and compound channel sections, as free functions.
//!
//! Parabola: half width `c sqrt(y)` at depth `y` (`c` in length^(1/2)). Compound: a trapezoidal
//! main channel of bank height `h` with a flat floodplain on each side at the bank height; depth
//! is from the main-channel invert. Conveyance by `dcm` (divided-channel: parts split by
//! vertical cuts that are not wetted, conveyances added) and `scm` (single-channel: whole area
//! and perimeter, `n_e = (sum(P_i n_i^1.5) / P)^(2/3)`).
//!
//! Citation: textbook forms; locator missing; read: none (checks are mpmath integrals in
//! `tools/oracle/gen_shapes.py`). Horseshoe and egg are not built; see
//! `docs/expansion/x29-compound-sections-parabola-h.md`.

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    check_correlation, std_dev_of,
};

/// A compound channel: trapezoidal main channel plus a flat floodplain on each side.
///
/// Lengths in one unit; side slope is horizontal over vertical.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compound<T> {
    /// Bottom width of the main channel, greater than 0.
    pub bottom_width: T,
    /// Side slope of the main channel, at least 0.
    pub side_slope: T,
    /// Bank height (depth where floodplains start), greater than 0.
    pub bank_height: T,
    /// Left floodplain width, at least 0.
    pub left_width: T,
    /// Right floodplain width, at least 0.
    pub right_width: T,
}

fn check_compound<T: Float>(c: &Compound<T>, depth: T) -> Result<(), Error> {
    check_positive("bottom_width", c.bottom_width)?;
    check_non_negative("side_slope", c.side_slope)?;
    check_positive("bank_height", c.bank_height)?;
    check_non_negative("left_width", c.left_width)?;
    check_non_negative("right_width", c.right_width)?;
    check_non_negative("depth", depth)
}

/// (area, perimeter) of the main part and of the floodplains, and the top width.
struct Parts<T> {
    main: (T, T),
    plain: (T, T),
    top: T,
}

fn parts<T: Float>(c: &Compound<T>, y: T) -> Parts<T> {
    let z = c.side_slope;
    let low = y.min(c.bank_height);
    let over = (y - c.bank_height).max(T::ZERO);
    let wide = c.bottom_width + T::TWO * z * c.bank_height;
    let main = (
        (c.bottom_width + z * low) * low + wide * over,
        c.bottom_width + T::TWO * low * (T::ONE + z * z).sqrt(),
    );
    let mut plain = (T::ZERO, T::ZERO);
    let mut top = c.bottom_width + T::TWO * z * low;
    if over > T::ZERO {
        plain.0 = (c.left_width + c.right_width) * over;
        for w in [c.left_width, c.right_width] {
            if w > T::ZERO {
                plain.1 = plain.1 + w + over;
            }
        }
        top = wide + c.left_width + c.right_width;
    }
    Parts { main, plain, top }
}

/// Flow area of a parabolic section, `(4/3) c y^(3/2)`.
///
/// Units: area (`c` in length^(1/2), `depth` in length). Valid range: `c > 0`, `depth >= 0`.
/// Citation: textbook; locator missing; read: none.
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
/// use ricemath_fluid_channel::shapes::parabola_area;
/// assert!((parabola_area(1.5_f64, 4.0).unwrap() - 16.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::shapes`].
///
/// Reading aid: [Parabola](https://en.wikipedia.org/wiki/Parabola).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `parabola_area`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn parabola_area<T: Float>(c: T, depth: T) -> Result<T, Error> {
    check_positive("c", c)?;
    check_non_negative("depth", depth)?;
    value(T::from_f64(4.0 / 3.0) * c * depth * depth.sqrt())
}

/// Top width of a parabolic section, `2 c sqrt(y)`.
///
/// Units: length. Valid range: `c > 0`, `depth >= 0`. Citation: textbook; locator missing;
/// read: none.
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
/// use ricemath_fluid_channel::shapes::parabola_top_width;
/// assert!((parabola_top_width(1.5_f64, 4.0).unwrap() - 6.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::shapes`].
///
/// Reading aid: [Parabola](https://en.wikipedia.org/wiki/Parabola).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `parabola_top_width`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn parabola_top_width<T: Float>(c: T, depth: T) -> Result<T, Error> {
    check_positive("c", c)?;
    check_non_negative("depth", depth)?;
    value(T::TWO * c * depth.sqrt())
}

/// Wetted perimeter of a parabolic section: arc length of `x = c sqrt(y)` on both sides,
/// `X sqrt(1 + u^2) + asinh(u) / k` with `X = c sqrt(y)`, `k = 2 / c^2`, `u = k X`.
///
/// Units: length. Valid range: `c > 0`, `depth >= 0`. The `asinh` runs in `f64` via `libm`.
/// Citation: textbook; locator missing; read: none.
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
/// use ricemath_fluid_channel::shapes::parabola_wetted_perimeter;
/// assert_eq!(parabola_wetted_perimeter(1.0_f64, 0.0).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`crate::shapes`].
///
/// Reading aid: [Parabola](https://en.wikipedia.org/wiki/Parabola).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `parabola_wetted_perimeter`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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
/// Units: length. Valid range: `c > 0`, `depth > 0`. Citation: textbook; locator missing;
/// read: none.
///
/// # Usage
///
/// Finite inputs in one consistent unit set.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad input.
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
/// [`crate::shapes`].
///
/// Reading aid: [Hydraulic radius](https://en.wikipedia.org/wiki/Hydraulic_radius).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `parabola_hydraulic_radius`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn parabola_hydraulic_radius<T: Float>(c: T, depth: T) -> Result<T, Error> {
    check_positive("depth", depth)?;
    value(parabola_area(c, depth)? / parabola_wetted_perimeter(c, depth)?)
}

/// Flow area of a compound section (floodplains dry below the bank height).
///
/// Units: area. Valid range: valid [`Compound`], `depth >= 0`. Citation: textbook; locator
/// missing; read: none.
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
/// use ricemath_fluid_channel::shapes::{Compound, compound_flow_area};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0, left_width: 10.0, right_width: 6.0 };
/// assert!((compound_flow_area(&c, 1.5).unwrap() - 14.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::shapes`].
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `compound_flow_area`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn compound_flow_area<T: Float>(c: &Compound<T>, depth: T) -> Result<T, Error> {
    check_compound(c, depth)?;
    let p = parts(c, depth);
    value(p.main.0 + p.plain.0)
}

/// Wetted perimeter of a compound section; the cuts between main channel and floodplain are
/// not wetted, each floodplain adds its width and the outer wall `depth - h`.
///
/// Units: length. Valid range as [`compound_flow_area`]. Citation: textbook; locator
/// missing; read: none.
///
/// # Usage
///
/// Finite inputs in one consistent unit set.
///
/// # Errors
///
/// As [`compound_flow_area`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_wetted_perimeter};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0, left_width: 10.0, right_width: 6.0 };
/// assert!((compound_wetted_perimeter(&c, 1.5).unwrap() - 23.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::shapes`].
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `compound_wetted_perimeter`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn compound_wetted_perimeter<T: Float>(c: &Compound<T>, depth: T) -> Result<T, Error> {
    check_compound(c, depth)?;
    let p = parts(c, depth);
    value(p.main.1 + p.plain.1)
}

/// Top width of a compound section.
///
/// Units: length. Valid range as [`compound_flow_area`]. Citation: textbook; locator
/// missing; read: none.
///
/// # Usage
///
/// Finite inputs in one consistent unit set.
///
/// # Errors
///
/// As [`compound_flow_area`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_top_width};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0, left_width: 10.0, right_width: 6.0 };
/// assert!((compound_top_width(&c, 1.5).unwrap() - 20.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::shapes`].
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `compound_top_width`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn compound_top_width<T: Float>(c: &Compound<T>, depth: T) -> Result<T, Error> {
    check_compound(c, depth)?;
    value(parts(c, depth).top)
}

/// Hydraulic radius of a compound section: area over wetted perimeter.
///
/// Units: length. Valid range: valid [`Compound`], `depth > 0`. Citation: textbook; locator
/// missing; read: none.
///
/// # Usage
///
/// Finite inputs in one consistent unit set.
///
/// # Errors
///
/// As [`compound_flow_area`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_hydraulic_radius};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0, left_width: 10.0, right_width: 6.0 };
/// assert!((compound_hydraulic_radius(&c, 1.5).unwrap() - 14.0 / 23.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::shapes`].
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `compound_hydraulic_radius`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn compound_hydraulic_radius<T: Float>(c: &Compound<T>, depth: T) -> Result<T, Error> {
    check_positive("depth", depth)?;
    value(compound_flow_area(c, depth)? / compound_wetted_perimeter(c, depth)?)
}

fn manning_part<T: Float>(k: T, n: T, area: T, perimeter: T) -> T {
    if area > T::ZERO {
        k / n * area * (area / perimeter).powf(T::from_f64(2.0 / 3.0))
    } else {
        T::ZERO
    }
}

fn check_conveyance<T: Float>(c: &Compound<T>, depth: T, n: (T, T), k: T) -> Result<(), Error> {
    check_compound(c, depth)?;
    check_positive("depth", depth)?;
    check_positive("n_main", n.0)?;
    check_positive("n_plain", n.1)?;
    check_positive("k", k)
}

/// Conveyance `K = Q / sqrt(S)` of a compound section by the divided-channel method (DCM):
/// the Manning conveyances of main channel (`n_main`) and floodplains (`n_plain`) added, each
/// with its own area and wetted perimeter.
///
/// Units: `k` is the Manning unit factor (1 SI, 1.486 US); `K` in length^3/time. Valid range:
/// valid [`Compound`], `depth > 0`, `n_main`, `n_plain`, `k` > 0. Citation: textbook DCM;
/// locator missing; read: none.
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
/// use ricemath_fluid_channel::shapes::{Compound, compound_conveyance_dcm};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0, left_width: 10.0, right_width: 6.0 };
/// assert!(compound_conveyance_dcm(&c, 1.5, 0.03, 0.06, 1.0).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// [`crate::shapes`].
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `compound_conveyance_dcm`.
///
/// - U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and p. 2-9 (PDF page 31).
/// - Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator.
pub fn compound_conveyance_dcm<T: Float>(
    c: &Compound<T>,
    depth: T,
    n_main: T,
    n_plain: T,
    k: T,
) -> Result<T, Error> {
    check_conveyance(c, depth, (n_main, n_plain), k)?;
    let p = parts(c, depth);
    let main = manning_part(k, n_main, p.main.0, p.main.1);
    value(main + manning_part(k, n_plain, p.plain.0, p.plain.1))
}

/// Conveyance `K = Q / sqrt(S)` of a compound section by the single-channel method (SCM):
/// whole area and perimeter with `n_e = (sum(P_i n_i^1.5) / P)^(2/3)`.
///
/// Units, valid range and citation as [`compound_conveyance_dcm`].
///
/// # Usage
///
/// Finite inputs in one consistent unit set.
///
/// # Errors
///
/// As [`compound_conveyance_dcm`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::shapes::{Compound, compound_conveyance_scm};
/// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0, left_width: 10.0, right_width: 6.0 };
/// assert!(compound_conveyance_scm(&c, 1.5, 0.03, 0.06, 1.0).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// [`crate::shapes`].
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/shapes.md`, section `compound_conveyance_scm`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn compound_conveyance_scm<T: Float>(
    c: &Compound<T>,
    depth: T,
    n_main: T,
    n_plain: T,
    k: T,
) -> Result<T, Error> {
    check_conveyance(c, depth, (n_main, n_plain), k)?;
    let p = parts(c, depth);
    let perimeter = p.main.1 + p.plain.1;
    let h = T::from_f64(1.5);
    let ne = ((p.main.1 * n_main.powf(h) + p.plain.1 * n_plain.powf(h)) / perimeter)
        .powf(T::from_f64(2.0 / 3.0));
    value(manning_part(k, ne, p.main.0 + p.plain.0, perimeter))
}

// ---- Numbers with an uncertainty (`_u` and `_propagate` forms) ----

/// A value with its gradient over `N` input slots (a private forward-mode helper).
#[derive(Clone, Copy)]
struct Dv<const N: usize> {
    v: f64,
    g: [f64; N],
}

impl<const N: usize> Dv<N> {
    fn var(v: f64, slot: usize) -> Self {
        Self {
            v,
            g: core::array::from_fn(|i| if i == slot { 1.0 } else { 0.0 }),
        }
    }
    fn cst(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }
    fn zip(self, o: Self, v: f64, f: impl Fn(f64, f64) -> f64) -> Self {
        let mut g = [0.0; N];
        for ((x, a), b) in g.iter_mut().zip(self.g).zip(o.g) {
            *x = f(a, b);
        }
        Self { v, g }
    }
    fn add(self, o: Self) -> Self {
        self.zip(o, self.v + o.v, |a, b| a + b)
    }
    fn sub(self, o: Self) -> Self {
        self.zip(o, self.v - o.v, |a, b| a - b)
    }
    fn mul(self, o: Self) -> Self {
        let (p, q) = (self.v, o.v);
        self.zip(o, p * q, |a, b| a * q + p * b)
    }
    fn div(self, o: Self) -> Self {
        let (p, q) = (self.v, o.v);
        self.zip(o, p / q, |a, b| (a - p / q * b) / q)
    }
    fn powc(self, e: f64) -> Self {
        let r = libm::pow(self.v, e);
        let d = e * libm::pow(self.v, e - 1.0);
        Self {
            v: r,
            g: self.g.map(|x| x * d),
        }
    }
    fn sqrt(self) -> Self {
        let r = libm::sqrt(self.v);
        let mut g = self.g;
        for x in &mut g {
            *x /= 2.0 * r;
        }
        Self { v: r, g }
    }
}

pub(crate) fn bad_sd<const N: usize>(
    sd: &[f64; N],
    names: [&'static str; N],
) -> Result<(), UncertainError> {
    for (u, name) in sd.iter().zip(names) {
        if !(u.is_finite() && *u >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    Ok(())
}

pub(crate) fn to_f64_matrix<T: Float, const N: usize>(
    m: Option<&[[T; N]; N]>,
) -> Option<[[f64; N]; N]> {
    m.map(|m| m.map(|row| row.map(Float::to_f64)))
}

pub(crate) fn finish<T: Float, const N: usize>(
    plain: T,
    grad: [f64; N],
    std: f64,
    warning: Option<&'static str>,
) -> Result<Propagated<T, N>, UncertainError> {
    if !std.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite here",
        }));
    }
    Ok(Propagated {
        output: Uncertain {
            value: plain,
            std_dev: T::from_f64(std),
            warning: warning.map(|input| Warning {
                kind: WarningKind::NearLimit,
                input,
            }),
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

#[derive(Clone, Copy)]
enum ParOut {
    Area,
    Top,
    Perimeter,
    Radius,
}

fn parabola_run<T: Float>(
    out: ParOut,
    c: T,
    depth: T,
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    only_used: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = match out {
        ParOut::Area => parabola_area(c, depth),
        ParOut::Top => parabola_top_width(c, depth),
        ParOut::Perimeter => parabola_wetted_perimeter(c, depth),
        ParOut::Radius => parabola_hydraulic_radius(c, depth),
    }?;
    let names = ["c", "depth"];
    let sd = std_dev.map(Float::to_f64);
    bad_sd(&sd, names)?;
    let r = to_f64_matrix(corr);
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    let (cv, y) = (c.to_f64(), depth.to_f64());
    let sy = libm::sqrt(y);
    let u = 2.0 * sy / cv;
    let s = libm::sqrt(1.0 + u * u);
    let area = [4.0 / 3.0 * y * sy, 2.0 * cv * sy];
    let top = [2.0 * sy, cv / sy];
    let per = [cv * libm::asinh(u), 2.0 * s / u];
    let grad = match out {
        ParOut::Area => area,
        ParOut::Top => top,
        ParOut::Perimeter => per,
        ParOut::Radius => {
            let a = 4.0 / 3.0 * cv * y * sy;
            let p = cv * sy * s + cv * cv / 2.0 * libm::asinh(u);
            let rr = a / p;
            [(area[0] - rr * per[0]) / p, (area[1] - rr * per[1]) / p]
        }
    };
    for ((g, name), u) in grad.iter().zip(names).zip(sd) {
        if !g.is_finite() && (!only_used || u > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: if name == "c" {
                    "the slope with respect to c is infinite here"
                } else {
                    "the slope with respect to depth is infinite here"
                },
            }));
        }
    }
    let gs = grad.map(|g| if g.is_finite() { g } else { 0.0 });
    let std = std_dev_of(&gs, &sd, r.as_ref());
    let low = |v: f64, s: f64, open: bool| {
        let l = v - 2.0 * s;
        if open { l <= 0.0 } else { l < 0.0 }
    };
    let warn = if low(cv, sd[0], true) {
        Some("c")
    } else if low(y, sd[1], matches!(out, ParOut::Radius)) {
        Some("depth")
    } else {
        None
    };
    finish(plain, gs, std, warn)
}

macro_rules! parabola_u {
    ($out:expr, $u:ident, $prop:ident, $plain:literal) => {
        #[doc = concat!("`", $plain, "` with numbers that have an uncertainty.")]
        ///
        /// One [`Measured`] number for each real input (`c`, then `depth`). The value has the
        /// bits of the plain result. A warning `near_limit` names an input whose nominal value
        /// plus or minus 2 standard deviations leaves its range.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call refuses its inputs;
        /// [`UncertainError::Unavailable`] when the depth has a standard deviation above 0 and
        /// the slope with respect to it is infinite (depth 0).
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_fluid_channel::shapes::", stringify!($u), ";")]
        /// use ricemath_fluid_channel::uncertain::Measured;
        #[doc = concat!(" let r = ", stringify!($u), "(Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(4.0, 0.05).unwrap()).unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        pub fn $u<T: Float>(
            c: Measured<T>,
            depth: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let sd = [c.std_dev(), depth.std_dev()];
            Ok(parabola_run($out, c.value(), depth.value(), sd, None, true)?.output)
        }

        #[doc = concat!("`", $plain, "` from arrays: standard deviations of `[c, depth]`, an")]
        /// optional correlation matrix, and the full gradient (also of an exact input).
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1 or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_fluid_channel::shapes::", stringify!($prop), ";")]
        #[doc = concat!(" let r = ", stringify!($prop), "(1.5_f64, 4.0, [0.01, 0.05], None).unwrap();")]
        /// assert!(r.gradient[0].is_finite());
        /// ```
        pub fn $prop<T: Float>(
            c: T,
            depth: T,
            std_dev: [T; 2],
            correlation: Option<&[[T; 2]; 2]>,
        ) -> Result<Propagated<T, 2>, UncertainError> {
            parabola_run($out, c, depth, std_dev, correlation, false)
        }
    };
}

parabola_u!(
    ParOut::Area,
    parabola_area_u,
    parabola_area_propagate,
    "parabola_area"
);
parabola_u!(
    ParOut::Top,
    parabola_top_width_u,
    parabola_top_width_propagate,
    "parabola_top_width"
);
parabola_u!(
    ParOut::Perimeter,
    parabola_wetted_perimeter_u,
    parabola_wetted_perimeter_propagate,
    "parabola_wetted_perimeter"
);
parabola_u!(
    ParOut::Radius,
    parabola_hydraulic_radius_u,
    parabola_hydraulic_radius_propagate,
    "parabola_hydraulic_radius"
);

/// Value and gradient of a compound output over `[bottom_width, side_slope, bank_height,
/// left_width, right_width, depth]` with the branches fixed: `over` (depth above the bank),
/// `lf` and `rf` (a floodplain width above 0).
fn compound_eval(out: ParOut, p: [f64; 6], over_on: bool, lf: bool, rf: bool) -> Dv<6> {
    let d: [Dv<6>; 6] = core::array::from_fn(|i| Dv::var(p.get(i).copied().unwrap_or(0.0), i));
    let [b, z, h, l, r, y] = d;
    let two = Dv::cst(2.0);
    let wide = b.add(two.mul(z).mul(h));
    let (low, over) = if over_on {
        (h, y.sub(h))
    } else {
        (y, Dv::cst(0.0))
    };
    let k = Dv::cst(1.0).add(z.mul(z)).sqrt();
    let mut area = b.add(z.mul(low)).mul(low).add(wide.mul(over));
    let mut per = b.add(two.mul(low).mul(k));
    let mut top = b.add(two.mul(z).mul(low));
    if over_on {
        area = area.add(l.add(r).mul(over));
        if lf {
            per = per.add(l.add(over));
        }
        if rf {
            per = per.add(r.add(over));
        }
        top = wide.add(l).add(r);
    }
    match out {
        ParOut::Area => area,
        ParOut::Top => top,
        ParOut::Perimeter => per,
        ParOut::Radius => area.div(per),
    }
}

const COMPOUND_NAMES: [&str; 6] = [
    "bottom_width",
    "side_slope",
    "bank_height",
    "left_width",
    "right_width",
    "depth",
];

fn compound_warning(
    p: &[f64; 6],
    sd: &[f64; 6],
    radius: bool,
    near: [bool; 3],
) -> Option<&'static str> {
    let at = |i: usize| p.get(i).copied().unwrap_or(f64::NAN);
    let sdv = |i: usize| sd.get(i).copied().unwrap_or(f64::NAN);
    let low = |v: f64, s: f64, open: bool| {
        let l = v - 2.0 * s;
        if open { l <= 0.0 } else { l < 0.0 }
    };
    let mut warn = None;
    for (i, open) in [(0, true), (2, true), (3, false), (4, false), (5, radius)] {
        if low(at(i), sdv(i), open) {
            warn = COMPOUND_NAMES.get(i).copied();
            break;
        }
    }
    if warn.is_none() && low(at(1), sdv(1), false) {
        warn = Some("side_slope");
    }
    if warn.is_none() && near[0] {
        warn = Some("depth");
    }
    if warn.is_none() && near[1] {
        warn = Some("left_width");
    }
    if warn.is_none() && near[2] {
        warn = Some("right_width");
    }
    warn
}

fn compound_run<T: Float>(
    out: ParOut,
    c: &Compound<T>,
    depth: T,
    std_dev: [T; 6],
    corr: Option<&[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let plain = match out {
        ParOut::Area => compound_flow_area(c, depth),
        ParOut::Top => compound_top_width(c, depth),
        ParOut::Perimeter => compound_wetted_perimeter(c, depth),
        ParOut::Radius => compound_hydraulic_radius(c, depth),
    }?;
    let sd = std_dev.map(Float::to_f64);
    bad_sd(&sd, COMPOUND_NAMES)?;
    let r = to_f64_matrix(corr);
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    let p = [
        c.bottom_width.to_f64(),
        c.side_slope.to_f64(),
        c.bank_height.to_f64(),
        c.left_width.to_f64(),
        c.right_width.to_f64(),
        depth.to_f64(),
    ];
    let at = |i: usize| p.get(i).copied().unwrap_or(f64::NAN);
    let sdv = |i: usize| sd.get(i).copied().unwrap_or(f64::NAN);
    let rho = |i: usize, j: usize| {
        r.as_ref()
            .and_then(|m| m.get(i))
            .and_then(|row| row.get(j))
            .copied()
            .unwrap_or(0.0)
    };
    let nominal = (at(5) > at(2), at(3) > 0.0, at(4) > 0.0);
    // Seams: depth at the bank height, and each floodplain width at 0.
    let var_q = sdv(5) * sdv(5) + sdv(2) * sdv(2) - 2.0 * rho(5, 2) * sdv(5) * sdv(2);
    let sd_q = libm::sqrt(var_q.max(0.0));
    let near = [
        sd_q > 0.0 && (at(5) - at(2)).abs() <= 2.0 * sd_q,
        sdv(3) > 0.0 && at(3) <= 2.0 * sdv(3),
        sdv(4) > 0.0 && at(4) <= 2.0 * sdv(4),
    ];
    let base = compound_eval(out, p, nominal.0, nominal.1, nominal.2);
    let (mut best_std, mut best_grad, mut step) = (f64::NAN, base.g, 0.0_f64);
    let mut worst = -1.0_f64;
    for mask in 0..8_u8 {
        let flip = |k: usize, bit: u8| near.get(k).copied().unwrap_or(false) && mask & bit != 0;
        if (mask & 1 != 0 && !near[0]) || (mask & 2 != 0 && !near[1]) || (mask & 4 != 0 && !near[2])
        {
            continue;
        }
        let f = compound_eval(
            out,
            p,
            nominal.0 != flip(0, 1),
            nominal.1 != flip(1, 2),
            nominal.2 != flip(2, 4),
        );
        let s = std_dev_of(&f.g, &sd, r.as_ref());
        step = step.max((f.v - base.v).abs());
        if s > worst {
            worst = s;
            best_std = s;
            best_grad = f.g;
        }
    }
    let (std, grad) = if near.iter().any(|n| *n) {
        if step > 0.01 * best_std || best_std == 0.0 && step > 0.0 {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "a jump of the output lies within 2 standard deviations of the nominal point",
            }));
        }
        let scale = if best_std > 0.0 {
            (best_std + step) / best_std
        } else {
            1.0
        };
        (best_std + step, best_grad.map(|g| g * scale))
    } else {
        (best_std, best_grad)
    };
    let warn = compound_warning(&p, &sd, matches!(out, ParOut::Radius), near);
    finish(plain, grad, std, warn)
}

macro_rules! compound_u {
    ($out:expr, $u:ident, $prop:ident, $plain:literal) => {
        #[doc = concat!("`", $plain, "` with numbers that have an uncertainty.")]
        ///
        /// One [`Measured`] number for each real input: the five fields of the compound
        /// section, then the depth. The value has the bits of the plain result. A warning
        /// `near_limit` names an input near its limit, or the depth or floodplain width near
        /// a corner (the bank height, or a width of 0). At a corner the standard deviation is
        /// the larger one of both sides plus the step of the value. A step larger than 1
        /// percent of that gives an error.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call refuses its inputs;
        /// [`UncertainError::Unavailable`] at a jump.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_fluid_channel::shapes::{Compound, ", stringify!($u), "};")]
        /// use ricemath_fluid_channel::uncertain::Measured;
        /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
        /// let c = Compound { bottom_width: m(4.0), side_slope: m(0.0), bank_height: m(1.0), left_width: m(10.0), right_width: m(6.0) };
        #[doc = concat!(" let r = ", stringify!($u), "(&c, m(1.5)).unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        pub fn $u<T: Float>(
            c: &Compound<Measured<T>>,
            depth: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let plain = Compound {
                bottom_width: c.bottom_width.value(),
                side_slope: c.side_slope.value(),
                bank_height: c.bank_height.value(),
                left_width: c.left_width.value(),
                right_width: c.right_width.value(),
            };
            let sd = [
                c.bottom_width.std_dev(),
                c.side_slope.std_dev(),
                c.bank_height.std_dev(),
                c.left_width.std_dev(),
                c.right_width.std_dev(),
                depth.std_dev(),
            ];
            Ok(compound_run($out, &plain, depth.value(), sd, None)?.output)
        }

        #[doc = concat!("`", $plain, "` from arrays: standard deviations of `[bottom_width,")]
        /// side_slope, bank_height, left_width, right_width, depth]`, an optional correlation
        /// matrix, and the full gradient (also of an exact input).
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1 or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_fluid_channel::shapes::{Compound, ", stringify!($prop), "};")]
        /// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0, left_width: 10.0, right_width: 6.0 };
        #[doc = concat!(" let r = ", stringify!($prop), "(&c, 1.5, [0.01; 6], None).unwrap();")]
        /// assert!(r.output.std_dev > 0.0);
        /// ```
        pub fn $prop<T: Float>(
            c: &Compound<T>,
            depth: T,
            std_dev: [T; 6],
            correlation: Option<&[[T; 6]; 6]>,
        ) -> Result<Propagated<T, 6>, UncertainError> {
            compound_run($out, c, depth, std_dev, correlation)
        }
    };
}

compound_u!(
    ParOut::Area,
    compound_flow_area_u,
    compound_flow_area_propagate,
    "compound_flow_area"
);
compound_u!(
    ParOut::Perimeter,
    compound_wetted_perimeter_u,
    compound_wetted_perimeter_propagate,
    "compound_wetted_perimeter"
);
compound_u!(
    ParOut::Top,
    compound_top_width_u,
    compound_top_width_propagate,
    "compound_top_width"
);
compound_u!(
    ParOut::Radius,
    compound_hydraulic_radius_u,
    compound_hydraulic_radius_propagate,
    "compound_hydraulic_radius"
);

/// The branch flags of a conveyance: the flow is over the bank, and each floodplain is wet.
#[derive(Clone, Copy)]
struct Seams {
    over: bool,
    left: bool,
    right: bool,
}

/// Value and gradient of a conveyance over `[bottom_width, side_slope, bank_height, left_width,
/// right_width, depth, n_main, n_plain, k]` with the branches fixed.
fn conveyance_eval(scm: bool, p: [f64; 9], seams: Seams) -> Dv<9> {
    let Seams {
        over: over_on,
        left: lf,
        right: rf,
    } = seams;
    let d: [Dv<9>; 9] = core::array::from_fn(|i| Dv::var(p.get(i).copied().unwrap_or(0.0), i));
    let [b, z, h, l, r, y, nm, np, k] = d;
    let two = Dv::cst(2.0);
    let wide = b.add(two.mul(z).mul(h));
    let (low, over) = if over_on {
        (h, y.sub(h))
    } else {
        (y, Dv::cst(0.0))
    };
    let kk = Dv::cst(1.0).add(z.mul(z)).sqrt();
    let am = b.add(z.mul(low)).mul(low).add(wide.mul(over));
    let pm = b.add(two.mul(low).mul(kk));
    let mut ap = Dv::cst(0.0);
    let mut pp = Dv::cst(0.0);
    if over_on {
        ap = l.add(r).mul(over);
        if lf {
            pp = pp.add(l.add(over));
        }
        if rf {
            pp = pp.add(r.add(over));
        }
    }
    let zero = Dv::cst(0.0);
    let part = |n: Dv<9>, a: Dv<9>, per: Dv<9>| {
        if a.v > 0.0 && per.v > 0.0 {
            k.div(n).mul(a).mul(a.div(per).powc(2.0 / 3.0))
        } else {
            zero
        }
    };
    if scm {
        let per = pm.add(pp);
        let ne = pm
            .mul(nm.powc(1.5))
            .add(pp.mul(np.powc(1.5)))
            .div(per)
            .powc(2.0 / 3.0);
        part(ne, am.add(ap), per)
    } else {
        part(nm, am, pm).add(part(np, ap, pp))
    }
}

const CONVEYANCE_NAMES: [&str; 9] = [
    "bottom_width",
    "side_slope",
    "bank_height",
    "left_width",
    "right_width",
    "depth",
    "n_main",
    "n_plain",
    "k",
];

/// Over the corner combinations that lie within 2 standard deviations: the largest standard
/// deviation with its gradient, and the largest step of the value from the nominal point.
fn corner_search(
    scm: bool,
    p: [f64; 9],
    nominal: Seams,
    near: [bool; 3],
    spread: (&[f64; 9], Option<&[[f64; 9]; 9]>),
    base: Dv<9>,
) -> (f64, [f64; 9], f64) {
    let (sd, r) = spread;
    let (mut best_std, mut best_grad, mut step) = (f64::NAN, base.g, 0.0_f64);
    let mut worst = -1.0_f64;
    for mask in 0..8_u8 {
        if (mask & 1 != 0 && !near[0]) || (mask & 2 != 0 && !near[1]) || (mask & 4 != 0 && !near[2])
        {
            continue;
        }
        let flip = |k: usize, bit: u8| near.get(k).copied().unwrap_or(false) && mask & bit != 0;
        let f = conveyance_eval(
            scm,
            p,
            Seams {
                over: nominal.over != flip(0, 1),
                left: nominal.left != flip(1, 2),
                right: nominal.right != flip(2, 4),
            },
        );
        let s = std_dev_of(&f.g, sd, r);
        step = step.max((f.v - base.v).abs());
        if s > worst {
            worst = s;
            best_std = s;
            best_grad = f.g;
        }
    }
    (best_std, best_grad, step)
}

fn conveyance_run<T: Float>(
    scm: bool,
    c: &Compound<T>,
    depth: T,
    n: (T, T),
    k: T,
    std_dev: [T; 9],
    corr: Option<&[[T; 9]; 9]>,
) -> Result<Propagated<T, 9>, UncertainError> {
    let plain = if scm {
        compound_conveyance_scm(c, depth, n.0, n.1, k)
    } else {
        compound_conveyance_dcm(c, depth, n.0, n.1, k)
    }?;
    let sd = std_dev.map(Float::to_f64);
    bad_sd(&sd, CONVEYANCE_NAMES)?;
    let r = to_f64_matrix(corr);
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    let p = [
        c.bottom_width.to_f64(),
        c.side_slope.to_f64(),
        c.bank_height.to_f64(),
        c.left_width.to_f64(),
        c.right_width.to_f64(),
        depth.to_f64(),
        n.0.to_f64(),
        n.1.to_f64(),
        k.to_f64(),
    ];
    let at = |i: usize| p.get(i).copied().unwrap_or(f64::NAN);
    let sdv = |i: usize| sd.get(i).copied().unwrap_or(f64::NAN);
    let rho = |i: usize, j: usize| {
        r.as_ref()
            .and_then(|m| m.get(i))
            .and_then(|row| row.get(j))
            .copied()
            .unwrap_or(0.0)
    };
    let nominal = Seams {
        over: at(5) > at(2),
        left: at(3) > 0.0,
        right: at(4) > 0.0,
    };
    let var_q = sdv(5) * sdv(5) + sdv(2) * sdv(2) - 2.0 * rho(5, 2) * sdv(5) * sdv(2);
    let sd_q = libm::sqrt(var_q.max(0.0));
    let near = [
        sd_q > 0.0 && (at(5) - at(2)).abs() <= 2.0 * sd_q,
        sdv(3) > 0.0 && at(3) <= 2.0 * sdv(3),
        sdv(4) > 0.0 && at(4) <= 2.0 * sdv(4),
    ];
    let base = conveyance_eval(scm, p, nominal);
    let (best_std, best_grad, step) = corner_search(scm, p, nominal, near, (&sd, r.as_ref()), base);
    let (std, grad) = if near.iter().any(|x| *x) {
        if step > 0.01 * best_std || best_std == 0.0 && step > 0.0 {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "a jump of the output lies within 2 standard deviations of the nominal point",
            }));
        }
        let scale = if best_std > 0.0 {
            (best_std + step) / best_std
        } else {
            1.0
        };
        (best_std + step, best_grad.map(|g| g * scale))
    } else {
        (best_std, best_grad)
    };
    let p6: [f64; 6] = core::array::from_fn(at);
    let s6: [f64; 6] = core::array::from_fn(sdv);
    let mut warn = compound_warning(&p6, &s6, true, near);
    for i in 6..9 {
        if warn.is_none() && sdv(i) > 0.0 && at(i) - 2.0 * sdv(i) <= 0.0 {
            warn = CONVEYANCE_NAMES.get(i).copied();
        }
    }
    finish(plain, grad, std, warn)
}

macro_rules! conveyance_u {
    ($scm:expr, $u:ident, $prop:ident, $plain:literal) => {
        #[doc = concat!("`", $plain, "` with numbers that have an uncertainty.")]
        ///
        /// One [`Measured`] number for each real input: the five fields of the compound
        /// section, then the depth, `n_main`, `n_plain` and `k`. The value has the bits of the
        /// plain result. A warning `near_limit` names an input near its limit, or the depth or
        /// a floodplain width near a corner. At a corner the standard deviation is the larger
        /// one of both sides plus the step of the value; a step larger than 1 percent of that
        /// gives an error.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call refuses its inputs;
        /// [`UncertainError::Unavailable`] at a jump.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_fluid_channel::shapes::{Compound, ", stringify!($u), "};")]
        /// use ricemath_fluid_channel::uncertain::Measured;
        /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
        /// let c = Compound { bottom_width: m(4.0), side_slope: m(0.0), bank_height: m(1.0), left_width: m(10.0), right_width: m(6.0) };
        #[doc = concat!(" let r = ", stringify!($u), "(&c, m(1.5), m(0.03), m(0.06), Measured::exact(1.0)).unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        pub fn $u<T: Float>(
            c: &Compound<Measured<T>>,
            depth: Measured<T>,
            n_main: Measured<T>,
            n_plain: Measured<T>,
            k: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let plain = Compound {
                bottom_width: c.bottom_width.value(),
                side_slope: c.side_slope.value(),
                bank_height: c.bank_height.value(),
                left_width: c.left_width.value(),
                right_width: c.right_width.value(),
            };
            let sd = [
                c.bottom_width.std_dev(),
                c.side_slope.std_dev(),
                c.bank_height.std_dev(),
                c.left_width.std_dev(),
                c.right_width.std_dev(),
                depth.std_dev(),
                n_main.std_dev(),
                n_plain.std_dev(),
                k.std_dev(),
            ];
            Ok(conveyance_run(
                $scm,
                &plain,
                depth.value(),
                (n_main.value(), n_plain.value()),
                k.value(),
                sd,
                None,
            )?
            .output)
        }

        #[doc = concat!("`", $plain, "` from arrays: standard deviations of `[bottom_width,")]
        /// side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k]`, an
        /// optional correlation matrix, and the full gradient (also of an exact input).
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1 or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_fluid_channel::shapes::{Compound, ", stringify!($prop), "};")]
        /// let c = Compound { bottom_width: 4.0_f64, side_slope: 0.0, bank_height: 1.0, left_width: 10.0, right_width: 6.0 };
        #[doc = concat!(" let r = ", stringify!($prop), "(&c, 1.5, 0.03, 0.06, 1.0, [0.01; 9], None).unwrap();")]
        /// assert!(r.output.std_dev > 0.0);
        /// ```
        pub fn $prop<T: Float>(
            c: &Compound<T>,
            depth: T,
            n_main: T,
            n_plain: T,
            k: T,
            std_dev: [T; 9],
            correlation: Option<&[[T; 9]; 9]>,
        ) -> Result<Propagated<T, 9>, UncertainError> {
            conveyance_run($scm, c, depth, (n_main, n_plain), k, std_dev, correlation)
        }
    };
}

conveyance_u!(
    false,
    compound_conveyance_dcm_u,
    compound_conveyance_dcm_propagate,
    "compound_conveyance_dcm"
);
conveyance_u!(
    true,
    compound_conveyance_scm_u,
    compound_conveyance_scm_propagate,
    "compound_conveyance_scm"
);

#[rustfmt::skip]
#[path = "generated/shapes.rs"]
mod forms;
pub use forms::*;
