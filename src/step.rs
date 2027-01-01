//! The standard step method: the depth at a station a distance `dx` from a station of known
//! depth (one step of a water surface profile).
//!
//! Row `STANDARD-STEP`. Spec: `spec/step.yaml`. Tests: `tests/step.rs`.
//!
//! Signature (the spec file holds the formula, input rules, citations and routes):
//!
//! ```text
//! pub fn standard_step_depth<T: Float>(section: Section<T>, discharge: T, n: T, slope: T, k: T, g: T, depth: T, dx: T) -> Result<T, Error>
//! ```
//!
//! The energy equation between station 1 (depth `depth`) and station 2 at the distance `dx`
//! upstream (`dx > 0`) or downstream (`dx < 0`), with the bed `S0 dx` higher upstream and the
//! mean friction slope: `E2 - dx Sf2 / 2 = E1 + dx Sf1 / 2 - S0 dx`, `E` the specific energy,
//! `Sf` the Manning friction slope. A subcritical depth (above the critical depth `yc`) is
//! stepped upstream (`dx > 0`), a supercritical depth downstream (`dx < 0`); the other
//! direction is `Error::OutOfRange { name: "dx", .. }`. The result is the root on the same
//! side of `yc`; when there is none (the profile reaches the critical depth within `dx`), the
//! result is `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `standard_step_depth`; the column `variant` names the section
//! (`common::section::<T>(variant)`); `a1`..`a7` are `discharge, n, slope, k, g, depth, dx`.
//! Rows within 1e-4 of the critical depth or of the end of the branch are not in the
//! fixtures.
//!
//! In this order:
//!
//! 1. `crate::section::check_section(section)?`; `check_positive` of `discharge`, `n`;
//!    `check_finite("slope")`; `check_positive` of `k`, `g`; `crate::section::geometry(section,
//!    depth)?` (it checks `depth`); `check_finite("dx")` and `dx == 0` is
//!    `Error::InvalidInput { name: "dx", .. }`.
//! 2. `let yc = crate::critical::critical_depth(section, discharge, g)?;` `let sub = depth >
//!    yc;` `sub != (dx > 0)` is `Error::OutOfRange { name: "dx", .. }`.
//! 3. `E(y) = y + v * v / (g + g)` (`v = Q / A`); `Sf(y) = u * u` with `c = (A / P).cbrt()`,
//!    `u = n * Q / (k * A * (c * c))`; `let rhs = E(depth) + dx * Sf(depth) * T::HALF - slope *
//!    dx;` the closure `f(y) = E(y) - dx * Sf(y) * T::HALF`. `f(yc) > rhs` is `Error::NoValue`.
//! 4. Supercritical: `crate::solve::solve_monotone(f, yc * T::HALF, yc, Grow::Down, rhs)`.
//!    Subcritical, open sections: `solve_monotone(f, yc, yc * T::TWO, Grow::Up, rhs)`; circle
//!    of diameter `d`: `f(d)? < rhs` is `Error::NoValue`, else `solve_monotone(f, yc, d,
//!    Grow::No, rhs)`.
//! 5. The result goes through `crate::error::value`.

use crate::critical::critical_depth;
use crate::error::{Error, check_finite, check_positive, value};
use crate::float::Float;
use crate::section::{
    Section, check_section, geometry, geometry_grad, infinite_slope, near_limit, section_f64,
    slot_names, split,
};
use crate::shapes::{bad_sd, finish, to_f64_matrix};
use crate::solve::{Grow, solve_monotone};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, check_correlation, std_dev_of,
};

/// The depth one standard step from `depth`, solving
/// `E2 - dx Sf2 / 2 = E1 + dx Sf1 / 2 - slope dx` on the same critical-flow branch.
/// Here `E = y + (Q / A)^2 / (2 g)` and `Sf = (n Q / (k A R^(2/3)))^2`.
///
/// # Usage
///
/// Use this for one profile station's depth; use [`crate::direct_step_length`] for distance
/// between known depths. Use consistent units: dimensions, `depth`, `dx` are lengths,
/// `discharge` is volume/time, `g` is length/time²; `slope` is dimensionless and may be negative.
/// All inputs are finite; widths, diameter, depth, discharge, `n`, `k`, `g` are positive;
/// side slope is horizontal/vertical, nonnegative for a trapezoid and positive for a triangle.
/// Circular depth is at most the diameter. Match roughness `n` to `k` (1 SI, 1.486 US customary).
/// `dx` must be nonzero: positive upstream for subcritical flow, negative downstream for
/// supercritical flow. Do not reverse this sign convention when looping over stations.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive widths, diameter, depth,
/// discharge, `n`, `k` or `g`, invalid side slopes, circular depth above the diameter, or zero `dx`.
/// [`Error::OutOfRange`] naming `dx` for the wrong direction for the critical-flow branch.
/// [`Error::NoValue`] for no root on that branch (including a root above a circle's diameter),
/// a critical depth outside the type's range, or nonfinite arithmetic in the solve.
/// [`Error::NoConvergence`] if either bracketing solver reaches its step limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{standard_step_depth, Section};
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Rectangular { width: 3.0_f64 };
///     // SI: step 10 m upstream from a known depth of 1 m.
///     let depth = standard_step_depth(section, 1.0, 0.013, 0.001, 1.0, 9.80665, 1.0, 10.0)?;
///     assert!(depth > 0.98 && depth < 1.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`crate::direct_step_length`] finds distance between two depths.
/// [`crate::gvf_slope`] gives the local depth gradient; [`crate::normal_depth`] finds uniform depth.
/// [`critical_depth`] locates the boundary between the two flow branches.
///
/// Reading aid: [Standard step method](https://en.wikipedia.org/wiki/Standard_step_method).
///
/// # References
///
/// Method: `docs/methods/step.md`, section `standard_step_depth`.
///
/// - U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, energy equation, p. 2-2, and friction loss, p. 2-9 (PDF page 31).
/// - Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator.
pub fn standard_step_depth<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
    depth: T,
    dx: T,
) -> Result<T, Error> {
    check_section(section)?;
    check_positive("discharge", discharge)?;
    check_positive("n", n)?;
    check_finite("slope", slope)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    geometry(section, depth)?;
    check_finite("dx", dx)?;
    if dx == T::ZERO {
        return Err(Error::InvalidInput {
            name: "dx",
            reason: "must not be zero",
        });
    }
    let yc = critical_depth(section, discharge, g)?;
    let sub = depth > yc;
    if sub != (dx > T::ZERO) {
        return Err(Error::OutOfRange {
            name: "dx",
            reason: "must be positive for subcritical flow and negative for supercritical flow",
        });
    }
    let energy_and_friction = |y: T| -> Result<(T, T), Error> {
        let geo = geometry(section, y)?;
        let v = discharge / geo.area;
        let c = (geo.area / geo.perimeter).cbrt();
        let u = n * discharge / (k * geo.area * (c * c));
        Ok((y + v * v / (g + g), u * u))
    };
    let (e, sf) = energy_and_friction(depth)?;
    let rhs = e + dx * sf * T::HALF - slope * dx;
    let f = |y: T| -> Result<T, Error> {
        let (e, sf) = energy_and_friction(y)?;
        Ok(e - dx * sf * T::HALF)
    };
    if f(yc)? > rhs {
        return Err(Error::NoValue {
            reason: "there is no root on the given critical-flow branch",
        });
    }
    let result = if sub {
        if let Section::Circular { diameter } = section {
            if f(diameter)? < rhs {
                return Err(Error::NoValue {
                    reason: "the root would exceed the circular section diameter",
                });
            }
            solve_monotone(f, yc, diameter, Grow::No, rhs)?
        } else {
            solve_monotone(f, yc, yc * T::TWO, Grow::Up, rhs)?
        }
    } else {
        solve_monotone(f, yc * T::HALF, yc, Grow::Down, rhs)?
    };
    value(result)
}

/// The reach constants of a profile: the same for every station.
///
/// `discharge` is volume/time, `n` the Manning roughness, `slope` the bed slope (dimensionless,
/// may be negative), `k` the unit constant of the Manning equation, `g` the gravity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach<T> {
    /// The discharge.
    pub discharge: T,
    /// The Manning roughness.
    pub n: T,
    /// The bed slope.
    pub slope: T,
    /// The unit constant of the Manning equation (1 SI, 1.486 US customary).
    pub k: T,
    /// The gravity.
    pub g: T,
}

/// The water surface depths at caller stations, by repeated [`standard_step_depth`] from a known
/// start depth at station 0.
///
/// # Usage
///
/// `stations[i]` is the distance from the start of station `i`: positive upstream (subcritical
/// flow), negative downstream (supercritical flow). All have one sign, are not 0 and grow in
/// size. `depths[i]` receives the depth at `stations[i]`. Nothing is allocated.
/// On an error the depths written before it keep their values; the others are not changed.
///
/// # Errors
///
/// As [`standard_step_depth`]. [`Error::InvalidInput`] naming `stations` for no station, a
/// nonfinite or zero station, a mixed sign, or stations that do not grow in size, and naming
/// `depths` when its length differs from that of `stations`. An error of a step ends the
/// profile.
///
/// # f32
///
/// The function is generic over [`Float`], so `f32` is supported with its own fixture bounds. The
/// stations and constants reach `T` through `from_f64`, which rounds once. A result of `f32`
/// is not promised to equal that of `f64`.
///
/// # Citation status
///
/// The method is the textbook standard step method of open-channel hydraulics. Every citation of
/// the spec is `read: none` with locator `missing`: no source text was read.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::step::{standard_step_profile, Reach};
/// use ricemath_fluid_channel::Section;
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     let section = Section::Rectangular { width: 3.0_f64 };
///     let reach = Reach { discharge: 1.0, n: 0.013, slope: 0.001, k: 1.0, g: 9.80665 };
///     let mut depths = [0.0; 2];
///     standard_step_profile(section, reach, 1.0, &[10.0, 20.0], &mut depths)?;
///     assert!(depths[1] < depths[0] && depths[0] < 1.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`standard_step_depth`] is one step. [`crate::direct_step_length`] gives the distance
/// between known depths.
///
/// Reading aid: [Standard step method](https://en.wikipedia.org/wiki/Standard_step_method).
///
/// # References
///
/// Method: `docs/methods/step.md`, section `standard_step_profile`.
///
/// - U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, energy equation, p. 2-2, and friction loss, p. 2-9 (PDF page 31).
/// - Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator.
pub fn standard_step_profile<T: Float>(
    section: Section<T>,
    reach: Reach<T>,
    depth: T,
    stations: &[T],
    depths: &mut [T],
) -> Result<(), Error> {
    let Reach {
        discharge,
        n,
        slope,
        k,
        g,
    } = reach;
    check_section(section)?;
    check_positive("discharge", discharge)?;
    check_positive("n", n)?;
    check_finite("slope", slope)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    geometry(section, depth)?;
    let bad_stations = Error::InvalidInput {
        name: "stations",
        reason: "must be finite, not empty, not zero, of one sign and growing in size",
    };
    let Some(&first) = stations.first() else {
        return Err(bad_stations);
    };
    let mut previous = T::ZERO;
    for &x in stations {
        let ok = x.is_finite()
            && x != T::ZERO
            && (x > T::ZERO) == (first > T::ZERO)
            && x.abs() > previous.abs();
        if !ok {
            return Err(bad_stations);
        }
        previous = x;
    }
    if depths.len() != stations.len() {
        return Err(Error::InvalidInput {
            name: "depths",
            reason: "must have the length of stations",
        });
    }
    let mut previous = T::ZERO;
    let mut y = depth;
    for (&x, out) in stations.iter().zip(depths.iter_mut()) {
        y = standard_step_depth(section, discharge, n, slope, k, g, y, x - previous)?;
        *out = y;
        previous = x;
    }
    Ok(())
}

// ---- Numbers with an uncertainty (`_u` and `_propagate` forms) ----
//
// The solved depth `y` satisfies `G(y; p) = f(y) - rhs(p) = 0` with `f = E - dx Sf / 2` and
// `rhs = E(y0) + dx Sf(y0) / 2 - slope dx`. The slope of `y` with respect to an input `p` is the
// implicit derivative `-G_p / G_y`, never a derivative of the solver loop.

/// Energy `E` and friction slope `Sf` at one depth with their partials over the slots
/// `[d0, d1, Q, n, slope, k, g, y0, dx]` (a slot that does not occur is 0); the partials with
/// respect to the depth itself are apart.
struct EnergyFriction {
    sf: f64,
    e_slot: [f64; 9],
    sf_slot: [f64; 9],
    e_y: f64,
    sf_y: f64,
}

/// Element `i` of a fixed array; `NAN` for an index out of range (no caller passes one).
fn at<const K: usize>(x: &[f64; K], i: usize) -> f64 {
    x.get(i).copied().unwrap_or(f64::NAN)
}

/// Set element `i` of a fixed array; an index out of range changes nothing (no caller passes one).
fn put<const K: usize>(x: &mut [f64; K], i: usize, value: f64) {
    if let Some(slot) = x.get_mut(i) {
        *slot = value;
    }
}

fn energy_friction(section: Section<f64>, yy: f64, p: [f64; 4]) -> Result<EnergyFriction, Error> {
    let [q, n, k, g] = p;
    let geo = geometry_grad(section, yy)?;
    let [(a, ag), (per, pg), _, _] = geo;
    let r = a / per;
    let rg = [0, 1, 2].map(|i| (at(&ag, i) - r * at(&pg, i)) / per);
    let e = yy + q * q / (2.0 * g * a * a);
    let sq = n * q / (k * a * libm::cbrt(r * r));
    let sf = sq * sq;
    let de = |i: usize| -q * q / (g * a * a * a) * at(&ag, i);
    let ds = |i: usize| sf * (-2.0 * at(&ag, i) / a - 4.0 / 3.0 * at(&rg, i) / r);
    let e_slot = [
        de(0),
        de(1),
        q / (g * a * a),
        0.0,
        0.0,
        0.0,
        -(e - yy) / g,
        0.0,
        0.0,
    ];
    let sf_slot = [
        ds(0),
        ds(1),
        2.0 * sf / q,
        2.0 * sf / n,
        0.0,
        -2.0 * sf / k,
        0.0,
        0.0,
        0.0,
    ];
    Ok(EnergyFriction {
        sf,
        e_slot,
        sf_slot,
        e_y: 1.0 + de(2),
        sf_y: ds(2),
    })
}

/// The critical depth with its slopes over the slots (`d0`, `d1`, `Q` and `g` only).
fn critical_with_slopes(section: Section<f64>, q: f64, g: f64) -> Result<(f64, [f64; 9]), Error> {
    let yc = critical_depth(section, q, g)?;
    let geo = geometry_grad(section, yc)?;
    let [(a, ag), _, (t, tg), _] = geo;
    let gy = at(&tg, 2) / t - 3.0 * at(&ag, 2) / a;
    let d = |i: usize| -(at(&tg, i) / t - 3.0 * at(&ag, i) / a) / gy;
    let s = [
        d(0),
        d(1),
        -(2.0 / q) / gy,
        0.0,
        0.0,
        0.0,
        (1.0 / g) / gy,
        0.0,
        0.0,
    ];
    Ok((yc, s))
}

fn step_run<T: Float>(
    plain: Result<T, Error>,
    section: Section<f64>,
    v: [f64; 9],
    std_dev: [T; 9],
    corr: Option<&[[T; 9]; 9]>,
    only_used: bool,
) -> Result<Propagated<T, 9>, UncertainError> {
    let plain = plain?;
    let [sn0, sn1, _] = slot_names(&section);
    let names: [&'static str; 9] = [sn0, sn1, "discharge", "n", "slope", "k", "g", "depth", "dx"];
    let sd = std_dev.map(Float::to_f64);
    bad_sd(&sd, names)?;
    let r = to_f64_matrix(corr);
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    let [_, _, q, n, slope, k, g, y0, dx] = v;
    let y = plain.to_f64();
    let at_y = energy_friction(section, y, [q, n, k, g])?;
    let at_0 = energy_friction(section, y0, [q, n, k, g])?;
    let gy = at_y.e_y - dx * at_y.sf_y / 2.0;
    let mut gr = [0.0; 9];
    let slots = at_y.e_slot.into_iter().zip(at_y.sf_slot);
    let slots_0 = at_0.e_slot.into_iter().zip(at_0.sf_slot);
    for (x, ((ey, sy), (e0, s0))) in gr.iter_mut().zip(slots.zip(slots_0)) {
        let gp = ey - dx * sy / 2.0 - (e0 + dx * s0 / 2.0);
        *x = -gp / gy;
    }
    put(&mut gr, 4, -dx / gy);
    put(&mut gr, 7, (at_0.e_y + dx * at_0.sf_y / 2.0) / gy);
    put(&mut gr, 8, -(slope - at_y.sf / 2.0 - at_0.sf / 2.0) / gy);
    for ((x, name), u) in gr.iter_mut().zip(names).zip(sd) {
        if name.is_empty() {
            *x = 0.0;
        } else if !x.is_finite() && (!only_used || u > 0.0) {
            return Err(UncertainError::Unavailable(infinite_slope(name)));
        }
    }
    let gs = gr.map(|x| if x.is_finite() { x } else { 0.0 });
    let std = std_dev_of(&gs, &sd, r.as_ref());
    // The branch seam: the start depth within 2 standard deviations of the critical depth.
    let (yc, ycs) = critical_with_slopes(section, q, g)?;
    let mut dg = ycs.map(|x| if x.is_finite() { -x } else { 0.0 });
    put(&mut dg, 7, 1.0);
    let sd_branch = std_dev_of(&dg, &sd, r.as_ref());
    if sd_branch > 0.0 && (y0 - yc).abs() <= 2.0 * sd_branch {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the start depth lies within 2 standard deviations of the critical depth, where the branch changes",
        }));
    }
    let mut warn = near_limit(section, y0, [at(&sd, 0), at(&sd, 1), at(&sd, 7)]);
    if warn.is_none() {
        for i in [2, 3, 5, 6] {
            if at(&v, i) - 2.0 * at(&sd, i) <= 0.0 {
                warn = names.get(i).copied();
                break;
            }
        }
    }
    if warn.is_none() && dx.abs() - 2.0 * at(&sd, 8) <= 0.0 {
        warn = Some("dx");
    }
    finish(plain, gs, std, warn)
}

fn step_dims(s: Section<f64>) -> (f64, f64) {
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

/// [`standard_step_depth`] with numbers that have an uncertainty.
///
/// One [`Measured`] number for each real input, in the order of the plain call; the section
/// dimensions are measured too. The value has the bits of the plain result. The slope of the
/// depth is the implicit derivative of the energy equation that is solved.
///
/// # Usage
///
/// A warning `near_limit` names an input whose nominal value plus or minus 2 standard
/// deviations leaves its range (`dx` near 0 included).
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its inputs;
/// [`UncertainError::Unavailable`] when the start depth lies within 2 standard deviations of the
/// critical depth (the branch changes: a jump), or a slope is infinite for an input with a
/// standard deviation above 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::step::standard_step_depth_u;
/// use ricemath_fluid_channel::uncertain::Measured;
/// use ricemath_fluid_channel::Section;
/// let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
/// let r = standard_step_depth_u(Section::Rectangular { width: m(3.0) }, m(1.0), m(0.013), m(0.001), Measured::exact(1.0), Measured::exact(9.80665), m(1.0), Measured::exact(10.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`standard_step_depth`] is the plain call; [`standard_step_depth_propagate`] gives the gradient.
///
/// # References
///
/// Same method as [`standard_step_depth`]; see its record.
pub fn standard_step_depth_u<T: Float>(
    section: Section<Measured<T>>,
    discharge: Measured<T>,
    n: Measured<T>,
    slope: Measured<T>,
    k: Measured<T>,
    g: Measured<T>,
    depth: Measured<T>,
    dx: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (ps, [s0, s1]) = split(section);
    let s64 = section_f64(ps);
    let (d0, d1) = step_dims(s64);
    let v = [
        d0,
        d1,
        discharge.value().to_f64(),
        n.value().to_f64(),
        slope.value().to_f64(),
        k.value().to_f64(),
        g.value().to_f64(),
        depth.value().to_f64(),
        dx.value().to_f64(),
    ];
    let sd = [
        s0,
        s1,
        discharge.std_dev(),
        n.std_dev(),
        slope.std_dev(),
        k.std_dev(),
        g.std_dev(),
        depth.std_dev(),
        dx.std_dev(),
    ];
    let plain = standard_step_depth(
        ps,
        discharge.value(),
        n.value(),
        slope.value(),
        k.value(),
        g.value(),
        depth.value(),
        dx.value(),
    );
    Ok(step_run(plain, s64, v, sd, None, true)?.output)
}

/// [`standard_step_depth`] from arrays: the standard deviations of `[dimension 1, dimension 2,
/// discharge, n, slope, k, g, depth, dx]`, an optional correlation matrix over the same slots,
/// and the full gradient (also of an exact input).
///
/// # Usage
///
/// The gradient has one slot for each input of the list above, in that order.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::step::standard_step_depth_propagate;
/// use ricemath_fluid_channel::Section;
/// let r = standard_step_depth_propagate(Section::Rectangular { width: 3.0_f64 }, 1.0, 0.013, 0.001, 1.0, 9.80665, 1.0, 10.0, [0.03, 0.0, 0.01, 0.0001, 0.0, 0.0, 0.0, 0.01, 0.0], None).unwrap();
/// assert!(r.gradient[7].is_finite());
/// ```
///
/// # See also
///
/// [`standard_step_depth_u`] takes one measured number for each input.
#[expect(
    clippy::too_many_arguments,
    reason = "public signature: one argument for each of the 8 inputs of the plain call, then the deviations and the matrix; this exception stays: fewer arguments would change the public signature and break the API"
)]
/// # References
///
/// Same method as [`standard_step_depth`]; see its record.
pub fn standard_step_depth_propagate<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
    depth: T,
    dx: T,
    std_dev: [T; 9],
    correlation: Option<&[[T; 9]; 9]>,
) -> Result<Propagated<T, 9>, UncertainError> {
    let s64 = section_f64(section);
    let (d0, d1) = step_dims(s64);
    let v = [
        d0,
        d1,
        discharge.to_f64(),
        n.to_f64(),
        slope.to_f64(),
        k.to_f64(),
        g.to_f64(),
        depth.to_f64(),
        dx.to_f64(),
    ];
    let plain = standard_step_depth(section, discharge, n, slope, k, g, depth, dx);
    step_run(plain, s64, v, std_dev, correlation, false)
}

#[rustfmt::skip]
#[path = "generated/step.rs"]
mod forms;
pub use forms::*;
