//! `_u` and `_propagate` forms of the energy, critical-depth, force and culvert functions.
//!
//! Input slots of a section function: `[first dimension, second dimension, depth or
//! discharge, ...]` (see `section.rs`); of a culvert function: `[barrel dimension 1,
//! barrel dimension 2, length, n, entrance_loss, then the plain arguments in order]`.
//! A slot that does not exist for the shape has gradient 0 and is ignored. Derivatives are
//! exact; a result of a root search uses the implicit derivative of the equation solved.

use crate::critical::{critical_depth, froude_number};
use crate::culvert::{
    Barrel, Culvert, culvert_full_flow_discharge, culvert_full_flow_loss,
    culvert_outlet_control_discharge, culvert_outlet_control_headwater,
};
use crate::energy::{
    alternate_depth, energy_discharge, max_discharge_at_energy, minimum_specific_energy,
    specific_energy,
};
use crate::error::Error;
use crate::float::Float;
use crate::jump::{jump_head_loss, sequent_depth, specific_force};
use crate::section::{Section, geometry_grad, near_limit, section_f64, slot_names, split};
use crate::solve::{Grow, solve_monotone};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    check_correlation, std_dev_of,
};

/// The reason of an unavailable output, naming the input.
fn slope_reason(name: &'static str) -> &'static str {
    match name {
        "depth" => "the slope with respect to depth is infinite or has no single value here",
        "discharge" => {
            "the slope with respect to discharge is infinite or has no single value here"
        }
        "energy" => "the slope with respect to energy is infinite or has no single value here",
        "g" => "the slope with respect to g is infinite or has no single value here",
        "loss" => "the slope with respect to loss is infinite or has no single value here",
        "headwater" => {
            "the slope with respect to headwater is infinite or has no single value here"
        }
        "outlet_depth" => {
            "the slope with respect to outlet_depth is infinite or has no single value here"
        }
        "slope" => "the slope with respect to slope is infinite or has no single value here",
        "length" => "the slope with respect to length is infinite or has no single value here",
        "n" => "the slope with respect to n is infinite or has no single value here",
        "k" => "the slope with respect to k is infinite or has no single value here",
        "entrance_loss" => {
            "the slope with respect to entrance_loss is infinite or has no single value here"
        }
        "diameter" => "the slope with respect to diameter is infinite or has no single value here",
        "width" => "the slope with respect to width is infinite or has no single value here",
        "bottom_width" => {
            "the slope with respect to bottom_width is infinite or has no single value here"
        }
        "side_slope" => {
            "the slope with respect to side_slope is infinite or has no single value here"
        }
        "span" => "the slope with respect to span is infinite or has no single value here",
        "rise" => "the slope with respect to rise is infinite or has no single value here",
        _ => "the slope with respect to an input is infinite or has no single value here",
    }
}

/// The first input of `kinds` 1 (open lower limit 0) or 2 (closed lower limit 0) whose
/// nominal value minus 2 standard deviations leaves its range.
pub(crate) fn lower_warn<const N: usize>(
    vals: &[f64; N],
    sd: &[f64; N],
    names: &[&'static str; N],
    kinds: &[u8; N],
) -> Option<&'static str> {
    for (((v, u), name), kind) in vals.iter().zip(sd).zip(names).zip(kinds) {
        if name.is_empty() {
            continue;
        }
        let low = v - 2.0 * u;
        if (*kind == 1 && low <= 0.0) || (*kind == 2 && low < 0.0) {
            return Some(name);
        }
    }
    None
}

/// Validates, combines and packs one result.
pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    mut grad: [f64; N],
    names: [&'static str; N],
    sd: [f64; N],
    corr: Option<&[[T; N]; N]>,
    only_used: bool,
    warning: Option<&'static str>,
) -> Result<Propagated<T, N>, UncertainError> {
    for (u, name) in sd.iter().zip(names) {
        if !(u.is_finite() && *u >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    let r = corr.map(|m| m.map(|row| row.map(Float::to_f64)));
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    for ((g, name), u) in grad.iter_mut().zip(names).zip(sd) {
        if name.is_empty() {
            *g = 0.0;
        } else if !g.is_finite() && (!only_used || u > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: slope_reason(name),
            }));
        }
    }
    let std = std_dev_of(&grad, &sd, r.as_ref());
    if !std.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite here",
        }));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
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

/// Area, top width and first moment with their gradients over the three section slots.
struct Geo {
    a: f64,
    ga: [f64; 3],
    t: f64,
    gt: [f64; 3],
    gm: [f64; 3],
}

fn geo(s: Section<f64>, y: f64) -> Result<Geo, Error> {
    let [(a, ga), _, (t, gt), (_, gm)] = geometry_grad(s, y)?;
    Ok(Geo { a, ga, t, gt, gm })
}

/// Partial derivatives of the specific energy `y + q^2/(2 g A^2)` over `(slots, q, g)`.
fn energy_parts(h: &Geo, q: f64, g: f64) -> ([f64; 3], f64, f64) {
    let k = -q * q / (g * h.a * h.a * h.a);
    let [a0, a1, a2] = h.ga;
    (
        [k * a0, k * a1, 1.0 + k * a2],
        q / (g * h.a * h.a),
        -q * q / (2.0 * g * g * h.a * h.a),
    )
}

/// The standard deviations as f64.
pub(crate) fn sd_f64<T: Float, const N: usize>(sd: [T; N]) -> [f64; N] {
    sd.map(Float::to_f64)
}

/// The warning of the dimensions of a section (no depth).
pub(crate) fn dims_warn(section: &Section<f64>, sd0: f64, sd1: f64) -> Option<&'static str> {
    let [n0, n1, _] = slot_names(section);
    match section {
        Section::Trapezoidal {
            bottom_width,
            side_slope,
        } => {
            if bottom_width - 2.0 * sd0 <= 0.0 {
                Some(n0)
            } else if side_slope - 2.0 * sd1 < 0.0 {
                Some(n1)
            } else {
                None
            }
        }
        Section::Rectangular { width: v }
        | Section::Triangular { side_slope: v }
        | Section::Circular { diameter: v } => (v - 2.0 * sd0 <= 0.0).then_some(n0),
    }
}

// ---- section functions with a depth: [s0, s1, depth, a, g] -------------------------------

type Run5<T> = fn(
    Section<T>,
    T,
    T,
    T,
    [T; 5],
    Option<&[[T; 5]; 5]>,
    bool,
) -> Result<Propagated<T, 5>, UncertainError>;

fn names5(section: &Section<f64>, a: &'static str) -> [&'static str; 5] {
    let [n0, n1, n2] = slot_names(section);
    [n0, n1, n2, a, "g"]
}

/// Warning of a depth function: the section and depth, then the two extra inputs.
fn warn5(
    s64: Section<f64>,
    y: f64,
    sd: [f64; 5],
    extra: [f64; 2],
    names: [&'static str; 2],
    kinds: [u8; 2],
) -> Option<&'static str> {
    let [s0, s1, sy, sa, sg] = sd;
    near_limit(s64, y, [s0, s1, sy]).or_else(|| lower_warn(&extra, &[sa, sg], &names, &kinds))
}

fn se_run<T: Float>(
    section: Section<T>,
    depth: T,
    q: T,
    g: T,
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = specific_energy(section, depth, q, g)?;
    let s64 = section_f64(section);
    let (y, qf, gf) = (depth.to_f64(), q.to_f64(), g.to_f64());
    let ([d0, d1, d2], dq, dg) = energy_parts(&geo(s64, y)?, qf, gf);
    let sdf = sd_f64(sd);
    let names = names5(&s64, "discharge");
    let w = warn5(s64, y, sdf, [qf, gf], ["discharge", "g"], [2, 1]);
    finish(v, [d0, d1, d2, dq, dg], names, sdf, corr, only_used, w)
}

fn sf_run<T: Float>(
    section: Section<T>,
    depth: T,
    q: T,
    g: T,
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = specific_force(section, depth, q, g)?;
    let s64 = section_f64(section);
    let (y, qf, gf) = (depth.to_f64(), q.to_f64(), g.to_f64());
    let h = geo(s64, y)?;
    let k = -qf * qf / (gf * h.a * h.a);
    let [a0, a1, a2] = h.ga;
    let [m0, m1, m2] = h.gm;
    let grad = [
        k * a0 + m0,
        k * a1 + m1,
        k * a2 + m2,
        2.0 * qf / (gf * h.a),
        -qf * qf / (gf * gf * h.a),
    ];
    let sdf = sd_f64(sd);
    let names = names5(&s64, "discharge");
    let w = warn5(s64, y, sdf, [qf, gf], ["discharge", "g"], [2, 1]);
    finish(v, grad, names, sdf, corr, only_used, w)
}

fn fr_run<T: Float>(
    section: Section<T>,
    depth: T,
    q: T,
    g: T,
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = froude_number(section, depth, q, g)?;
    let s64 = section_f64(section);
    let (y, qf, gf) = (depth.to_f64(), q.to_f64(), g.to_f64());
    let h = geo(s64, y)?;
    let fr = v.to_f64();
    let f = |ga: f64, gt: f64| fr * (gt / (2.0 * h.t) - 1.5 * ga / h.a);
    let [a0, a1, a2] = h.ga;
    let [t0, t1, t2] = h.gt;
    let grad = [
        f(a0, t0),
        f(a1, t1),
        f(a2, t2),
        (h.t / (gf * h.a)).sqrt() / h.a,
        -fr / (2.0 * gf),
    ];
    let sdf = sd_f64(sd);
    let names = names5(&s64, "discharge");
    let w = warn5(s64, y, sdf, [qf, gf], ["discharge", "g"], [2, 1]);
    finish(v, grad, names, sdf, corr, only_used, w)
}

fn ed_run<T: Float>(
    section: Section<T>,
    depth: T,
    energy: T,
    g: T,
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = energy_discharge(section, depth, energy, g)?;
    let s64 = section_f64(section);
    let (y, ef, gf) = (depth.to_f64(), energy.to_f64(), g.to_f64());
    let h = geo(s64, y)?;
    let r = (2.0 * gf * (ef - y)).sqrt();
    let [a0, a1, a2] = h.ga;
    let grad = [
        r * a0,
        r * a1,
        r * a2 - h.a * gf / r,
        h.a * gf / r,
        h.a * (ef - y) / r,
    ];
    let sdf = sd_f64(sd);
    let names = names5(&s64, "energy");
    let [s0, s1, sy, se, sg] = sdf;
    let mut w = near_limit(s64, y, [s0, s1, sy]).or_else(|| lower_warn(&[gf], &[sg], &["g"], &[1]));
    if w.is_none() && ef - y - 2.0 * se.hypot(sy) < 0.0 {
        w = Some("energy");
    }
    finish(v, grad, names, sdf, corr, only_used, w)
}

fn alt_run<T: Float>(
    section: Section<T>,
    depth: T,
    q: T,
    g: T,
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = alternate_depth(section, depth, q, g)?;
    let s64 = section_f64(section);
    let (y1, qf, gf) = (depth.to_f64(), q.to_f64(), g.to_f64());
    let y2 = v.to_f64();
    let h1 = geo(s64, y1)?;
    let h2 = geo(s64, y2)?;
    let (p1, q1, g1) = energy_parts(&h1, qf, gf);
    let (p2, q2, g2) = energy_parts(&h2, qf, gf);
    let [a1, b1, c1] = p1;
    let [a2, b2, c2] = p2;
    let sdf = sd_f64(sd);
    let names = names5(&s64, "discharge");
    let yc = critical_depth(s64, qf, gf)?;
    if (y1 - yc).abs() <= 2.0 * sdf[2] || c2 == 0.0 {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the alternate depth has no single slope near the critical depth",
        }));
    }
    let grad = [
        -(a2 - a1) / c2,
        -(b2 - b1) / c2,
        c1 / c2,
        -(q2 - q1) / c2,
        -(g2 - g1) / c2,
    ];
    let w = warn5(s64, y1, sdf, [qf, gf], ["discharge", "g"], [1, 1]);
    finish(v, grad, names, sdf, corr, only_used, w)
}

/// Partial derivatives of the specific force over `(slots, q, g)`.
fn force_parts(h: &Geo, q: f64, g: f64) -> ([f64; 3], f64, f64) {
    let k = -q * q / (g * h.a * h.a);
    let [a0, a1, a2] = h.ga;
    let [m0, m1, m2] = h.gm;
    (
        [k * a0 + m0, k * a1 + m1, k * a2 + m2],
        2.0 * q / (g * h.a),
        -q * q / (g * g * h.a),
    )
}

fn jh_run<T: Float>(
    section: Section<T>,
    depth: T,
    q: T,
    g: T,
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = jump_head_loss(section, depth, q, g)?;
    let y2 = sequent_depth(section, depth, q, g)?.to_f64();
    let s64 = section_f64(section);
    let (y1, qf, gf) = (depth.to_f64(), q.to_f64(), g.to_f64());
    let h1 = geo(s64, y1)?;
    let h2 = geo(s64, y2)?;
    let (e1, eq1, eg1) = energy_parts(&h1, qf, gf);
    let (e2, eq2, eg2) = energy_parts(&h2, qf, gf);
    let (f1, fq1, fg1) = force_parts(&h1, qf, gf);
    let (f2, fq2, fg2) = force_parts(&h2, qf, gf);
    // hl = s (E(y1) - E(y2)); F(y2) = F(y1) defines y2, and dE/dy = F_y / A, so the
    // implicit derivative of y2 needs no division by a force slope.
    let s = if y1 <= y2 { 1.0 } else { -1.0 };
    let grad = [
        s * (e1[0] - e2[0] + (f2[0] - f1[0]) / h2.a),
        s * (e1[1] - e2[1] + (f2[1] - f1[1]) / h2.a),
        s * (e1[2] - f1[2] / h2.a),
        s * (eq1 - eq2 + (fq2 - fq1) / h2.a),
        s * (eg1 - eg2 + (fg2 - fg1) / h2.a),
    ];
    let sdf = sd_f64(sd);
    let names = names5(&s64, "discharge");
    let mut w = warn5(s64, y1, sdf, [qf, gf], ["discharge", "g"], [1, 1]);
    if w.is_none() {
        // Near the critical depth the two sides of the jump swap; the value and the
        // gradient are continuous there (the loss grows with the cube of the difference).
        let yc = critical_depth(s64, qf, gf)?;
        if (y1 - yc).abs() <= 2.0 * sdf[2] {
            w = Some("depth");
        }
    }
    finish(v, grad, names, sdf, corr, only_used, w)
}

/// `sequent_depth` with its gradient. The conjugate depth `y2` solves `F(y2) = F(y1)` for the
/// specific force `F`, so `dy2/dp = (F_p(y1) - F_p(y2)) / F_y(y2)` for each input `p` other than
/// the depth, and `dy2/dy1 = F_y(y1) / F_y(y2)`. The slot 2 of the geometry is the depth
/// derivative of the section, so `f[2]` is `F_y` at that depth.
fn sd_run<T: Float>(
    section: Section<T>,
    depth: T,
    q: T,
    g: T,
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = sequent_depth(section, depth, q, g)?;
    let s64 = section_f64(section);
    let (y1, qf, gf) = (depth.to_f64(), q.to_f64(), g.to_f64());
    let y2 = v.to_f64();
    let h1 = geo(s64, y1)?;
    let h2 = geo(s64, y2)?;
    let (f1, fq1, fg1) = force_parts(&h1, qf, gf);
    let (f2, fq2, fg2) = force_parts(&h2, qf, gf);
    let fy2 = f2[2];
    let grad = [
        (f1[0] - f2[0]) / fy2,
        (f1[1] - f2[1]) / fy2,
        f1[2] / fy2,
        (fq1 - fq2) / fy2,
        (fg1 - fg2) / fy2,
    ];
    let sdf = sd_f64(sd);
    let names = names5(&s64, "discharge");
    let mut w = warn5(s64, y1, sdf, [qf, gf], ["discharge", "g"], [1, 1]);
    if w.is_none() {
        // Near the critical depth the conjugate depth is ill-conditioned; name the depth.
        let yc = critical_depth(s64, qf, gf)?;
        if (y1 - yc).abs() <= 2.0 * sdf[2] {
            w = Some("depth");
        }
    }
    finish(v, grad, names, sdf, corr, only_used, w)
}

// ---- section functions without a depth: [s0, s1, a, g] -----------------------------------

type Run4<T> = fn(
    Section<T>,
    T,
    T,
    [T; 4],
    Option<&[[T; 4]; 4]>,
    bool,
) -> Result<Propagated<T, 4>, UncertainError>;

fn names4(section: &Section<f64>, a: &'static str) -> [&'static str; 4] {
    let [n0, n1, _] = slot_names(section);
    [n0, n1, a, "g"]
}

fn warn4(
    s64: Section<f64>,
    vals: [f64; 2],
    sd: [f64; 4],
    name: &'static str,
) -> Option<&'static str> {
    let [s0, s1, sa, sg] = sd;
    dims_warn(&s64, s0, s1).or_else(|| lower_warn(&vals, &[sa, sg], &[name, "g"], &[1, 1]))
}

fn cd_run<T: Float>(
    section: Section<T>,
    q: T,
    g: T,
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    only_used: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let v = critical_depth(section, q, g)?;
    let s64 = section_f64(section);
    let (qf, gf, yc) = (q.to_f64(), g.to_f64(), v.to_f64());
    let h = geo(s64, yc)?;
    // f = q^2 T - g A^3 = 0 defines yc: dyc/dp = -f_p / f_y.
    let fp = |ga: f64, gt: f64| qf * qf * gt - 3.0 * gf * h.a * h.a * ga;
    let [a0, a1, a2] = h.ga;
    let [t0, t1, t2] = h.gt;
    let fy = fp(a2, t2);
    let grad = [
        -fp(a0, t0) / fy,
        -fp(a1, t1) / fy,
        -2.0 * qf * h.t / fy,
        h.a * h.a * h.a / fy,
    ];
    let sdf = sd_f64(sd);
    let w = warn4(s64, [qf, gf], sdf, "discharge");
    finish(v, grad, names4(&s64, "discharge"), sdf, corr, only_used, w)
}

fn mse_run<T: Float>(
    section: Section<T>,
    q: T,
    g: T,
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    only_used: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let v = minimum_specific_energy(section, q, g)?;
    let s64 = section_f64(section);
    let (qf, gf) = (q.to_f64(), g.to_f64());
    let yc = critical_depth(s64, qf, gf)?;
    // dE/dy is 0 at the critical depth: only the partial derivatives remain.
    let ([d0, d1, _], dq, dg) = energy_parts(&geo(s64, yc)?, qf, gf);
    let sdf = sd_f64(sd);
    let w = warn4(s64, [qf, gf], sdf, "discharge");
    finish(
        v,
        [d0, d1, dq, dg],
        names4(&s64, "discharge"),
        sdf,
        corr,
        only_used,
        w,
    )
}

/// The depth where `y + A/(2T) = energy` (the same bracket rule as the plain function).
fn max_discharge_depth(section: Section<f64>, energy: f64) -> Result<f64, Error> {
    let f = |y: f64| {
        let h = geometry_grad(section, y)?;
        let t = h.get(2).map_or(0.0, |d| d.0);
        let a = h.first().map_or(0.0, |d| d.0);
        Ok(y + if t > 0.0 { a / (t + t) } else { f64::MAX })
    };
    if let Section::Circular { diameter } = section {
        let half = diameter * 0.5;
        if f(half)? >= energy {
            solve_monotone(f, half * 0.5, half, Grow::Down, energy)
        } else {
            solve_monotone(f, half, diameter, Grow::No, energy)
        }
    } else {
        let lo = (energy + energy) / 3.0;
        if f(lo)? > energy {
            Ok(lo)
        } else {
            solve_monotone(f, lo, energy, Grow::No, energy)
        }
    }
}

fn mde_run<T: Float>(
    section: Section<T>,
    energy: T,
    g: T,
    sd: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    only_used: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let v = max_discharge_at_energy(section, energy, g)?;
    let s64 = section_f64(section);
    let (ef, gf) = (energy.to_f64(), g.to_f64());
    let y = max_discharge_depth(s64, ef)?;
    let h = geo(s64, y)?;
    // h(y) = y + A/(2T) - E = 0 gives y; Q = sqrt(g) A^1.5 / sqrt(T).
    let q = v.to_f64();
    let hp = |ga: f64, gt: f64| (ga * h.t - h.a * gt) / (2.0 * h.t * h.t);
    let [a0, a1, a2] = h.ga;
    let [t0, t1, t2] = h.gt;
    let hy = 1.0 + hp(a2, t2);
    let qp = |ga: f64, gt: f64| q * (1.5 * ga / h.a - 0.5 * gt / h.t);
    let qy = qp(a2, t2);
    let grad = [
        qp(a0, t0) - qy * hp(a0, t0) / hy,
        qp(a1, t1) - qy * hp(a1, t1) / hy,
        qy / hy,
        q / (2.0 * gf),
    ];
    let sdf = sd_f64(sd);
    let w = warn4(s64, [ef, gf], sdf, "energy");
    finish(v, grad, names4(&s64, "energy"), sdf, corr, only_used, w)
}

macro_rules! depth_u {
    ($u:ident, $prop:ident, $run:ident, $plain:literal, $a:ident, $ex:literal) => {
        #[doc = concat!("`", $plain, "` with numbers that have an uncertainty.")]
        ///
        /// # Usage
        ///
        /// One [`Measured`] number for each real input, in the order of the plain function.
        /// The value has the bits of the plain result. A warning `near_limit` names an input
        /// whose nominal value plus or minus 2 standard deviations leaves its range. An input
        /// with standard deviation 0 is exact.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call refuses its inputs;
        /// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite
        /// or NaN; [`UncertainError::Unavailable`] when an input with a standard deviation
        /// above 0 has no finite single slope here.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = $ex]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("The plain function `", $plain, "`.")]
        pub fn $u<T: Float>(
            section: Section<Measured<T>>,
            depth: Measured<T>,
            $a: Measured<T>,
            g: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let (plain, [s0, s1]) = split(section);
            let sd = [s0, s1, depth.std_dev(), $a.std_dev(), g.std_dev()];
            let run: Run5<T> = $run;
            Ok(run(plain, depth.value(), $a.value(), g.value(), sd, None, true)?.output)
        }

        #[doc = concat!("`", $plain, "` from arrays: the standard deviations of the five slots")]
        /// (dimension 1, dimension 2, depth, second quantity, `g`), an optional correlation
        /// matrix over the same slots, and the full gradient (also of an exact input).
        ///
        /// # Usage
        ///
        /// As the `_u` form, with plain numbers and arrays.
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1 or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = $ex]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("The `_u` form of `", $plain, "`.")]
        pub fn $prop<T: Float>(
            section: Section<T>,
            depth: T,
            $a: T,
            g: T,
            std_dev: [T; 5],
            correlation: Option<&[[T; 5]; 5]>,
        ) -> Result<Propagated<T, 5>, UncertainError> {
            let run: Run5<T> = $run;
            run(section, depth, $a, g, std_dev, correlation, false)
        }
    };
}

macro_rules! plain_u {
    ($u:ident, $prop:ident, $run:ident, $plain:literal, $a:ident, $ex:literal) => {
        #[doc = concat!("`", $plain, "` with numbers that have an uncertainty.")]
        ///
        /// # Usage
        ///
        /// One [`Measured`] number for each real input, in the order of the plain function.
        /// The value has the bits of the plain result. A warning `near_limit` names an input
        /// whose nominal value plus or minus 2 standard deviations leaves its range.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call refuses its inputs;
        /// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite
        /// or NaN; [`UncertainError::Unavailable`] when an input with a standard deviation
        /// above 0 has no finite single slope here.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = $ex]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("The plain function `", $plain, "`.")]
        pub fn $u<T: Float>(
            section: Section<Measured<T>>,
            $a: Measured<T>,
            g: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let (plain, [s0, s1]) = split(section);
            let sd = [s0, s1, $a.std_dev(), g.std_dev()];
            let run: Run4<T> = $run;
            Ok(run(plain, $a.value(), g.value(), sd, None, true)?.output)
        }

        #[doc = concat!("`", $plain, "` from arrays: the standard deviations of the four slots")]
        /// (dimension 1, dimension 2, the quantity, `g`), an optional correlation matrix over
        /// the same slots, and the full gradient (also of an exact input).
        ///
        /// # Usage
        ///
        /// As the `_u` form, with plain numbers and arrays.
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1 or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = $ex]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("The `_u` form of `", $plain, "`.")]
        pub fn $prop<T: Float>(
            section: Section<T>,
            $a: T,
            g: T,
            std_dev: [T; 4],
            correlation: Option<&[[T; 4]; 4]>,
        ) -> Result<Propagated<T, 4>, UncertainError> {
            let run: Run4<T> = $run;
            run(section, $a, g, std_dev, correlation, false)
        }
    };
}

depth_u!(
    specific_energy_u,
    specific_energy_propagate,
    se_run,
    "specific_energy",
    discharge,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::specific_energy_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet e = specific_energy_u(s, m(1.0), m(3.0), Measured::exact(9.81)).unwrap();\nassert!(e.std_dev > 0.0);"
);
depth_u!(
    specific_force_u,
    specific_force_propagate,
    sf_run,
    "specific_force",
    discharge,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::specific_force_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet f = specific_force_u(s, m(1.0), m(3.0), Measured::exact(9.81)).unwrap();\nassert!(f.std_dev > 0.0);"
);
depth_u!(
    froude_number_u,
    froude_number_propagate,
    fr_run,
    "froude_number",
    discharge,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::froude_number_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet f = froude_number_u(s, m(1.0), m(3.0), Measured::exact(9.81)).unwrap();\nassert!(f.std_dev > 0.0);"
);
depth_u!(
    energy_discharge_u,
    energy_discharge_propagate,
    ed_run,
    "energy_discharge",
    energy,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::energy_discharge_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet q = energy_discharge_u(s, m(1.0), m(2.0), Measured::exact(9.81)).unwrap();\nassert!(q.std_dev > 0.0);"
);
depth_u!(
    alternate_depth_u,
    alternate_depth_propagate,
    alt_run,
    "alternate_depth",
    discharge,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::alternate_depth_u;\nlet m = |v: f64| Measured::new(v, 0.001).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet y = alternate_depth_u(s, m(1.5), m(3.0), Measured::exact(9.81)).unwrap();\nassert!(y.std_dev > 0.0);"
);
depth_u!(
    sequent_depth_u,
    sequent_depth_propagate,
    sd_run,
    "sequent_depth",
    discharge,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::sequent_depth_u;\nlet m = |v: f64| Measured::new(v, 0.001).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet y = sequent_depth_u(s, m(0.2), m(1.5), Measured::exact(9.81)).unwrap();\nassert!(y.std_dev > 0.0);"
);
depth_u!(
    jump_head_loss_u,
    jump_head_loss_propagate,
    jh_run,
    "jump_head_loss",
    discharge,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::jump_head_loss_u;\nlet m = |v: f64| Measured::new(v, 0.001).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet h = jump_head_loss_u(s, m(0.4), m(1.5), Measured::exact(9.81)).unwrap();\nassert!(h.std_dev > 0.0);"
);
plain_u!(
    critical_depth_u,
    critical_depth_propagate,
    cd_run,
    "critical_depth",
    discharge,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::critical_depth_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet y = critical_depth_u(s, m(3.0), Measured::exact(9.81)).unwrap();\nassert!(y.std_dev > 0.0);"
);
plain_u!(
    minimum_specific_energy_u,
    minimum_specific_energy_propagate,
    mse_run,
    "minimum_specific_energy",
    discharge,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::minimum_specific_energy_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet e = minimum_specific_energy_u(s, m(3.0), Measured::exact(9.81)).unwrap();\nassert!(e.std_dev > 0.0);"
);
plain_u!(
    max_discharge_at_energy_u,
    max_discharge_at_energy_propagate,
    mde_run,
    "max_discharge_at_energy",
    energy,
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::max_discharge_at_energy_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(2.0) };\nlet q = max_discharge_at_energy_u(s, m(2.0), Measured::exact(9.81)).unwrap();\nassert!(q.std_dev > 0.0);"
);

// ---- culverts -----------------------------------------------------------------------------

/// The culvert of measured numbers as a plain culvert and the standard deviations of its five
/// slots (barrel dimension 1, barrel dimension 2, length, n, `entrance_loss`).
fn split_culvert<T: Float>(c: Culvert<Measured<T>>) -> (Culvert<T>, [T; 5]) {
    let z = T::ZERO;
    let (barrel, b0, b1) = match c.barrel {
        Barrel::Circular { diameter } => (
            Barrel::Circular {
                diameter: diameter.value(),
            },
            diameter.std_dev(),
            z,
        ),
        Barrel::Box { span, rise } => (
            Barrel::Box {
                span: span.value(),
                rise: rise.value(),
            },
            span.std_dev(),
            rise.std_dev(),
        ),
    };
    (
        Culvert {
            barrel,
            length: c.length.value(),
            n: c.n.value(),
            entrance_loss: c.entrance_loss.value(),
        },
        [
            b0,
            b1,
            c.length.std_dev(),
            c.n.std_dev(),
            c.entrance_loss.std_dev(),
        ],
    )
}

/// Names of the first five slots of a culvert.
fn cul_names(b: &Barrel<f64>) -> [&'static str; 5] {
    match b {
        Barrel::Circular { .. } => ["diameter", "", "length", "n", "entrance_loss"],
        _ => ["span", "rise", "length", "n", "entrance_loss"],
    }
}

/// `(A, dA over (d0, d1), P, dP)` of a barrel.
fn barrel_grad(b: &Barrel<f64>) -> (f64, [f64; 2], f64, [f64; 2]) {
    match *b {
        Barrel::Circular { diameter: d } => (
            core::f64::consts::PI * 0.25 * (d * d),
            [core::f64::consts::PI * 0.5 * d, 0.0],
            core::f64::consts::PI * d,
            [core::f64::consts::PI, 0.0],
        ),
        Barrel::Box { span, rise } => (span * rise, [rise, span], (span + rise) * 2.0, [2.0, 2.0]),
    }
}

fn culvert_f64<T: Float>(c: Culvert<T>) -> Culvert<f64> {
    Culvert {
        barrel: match c.barrel {
            Barrel::Circular { diameter } => Barrel::Circular {
                diameter: diameter.to_f64(),
            },
            Barrel::Box { span, rise } => Barrel::Box {
                span: span.to_f64(),
                rise: rise.to_f64(),
            },
        },
        length: c.length.to_f64(),
        n: c.n.to_f64(),
        entrance_loss: c.entrance_loss.to_f64(),
    }
}

/// Gradient of the full-flow loss over `[d0, d1, length, n, entrance_loss, q, k, g]`.
fn loss_grad(c: &Culvert<f64>, q: f64, k: f64, g: f64) -> [f64; 8] {
    let (a, da, p, dp) = barrel_grad(&c.barrel);
    let t1 = (1.0 + c.entrance_loss) * q * q / (2.0 * g * a * a);
    let t2 = c.n * c.n * c.length * q * q * p.powf(4.0 / 3.0) / (k * k * a.powf(10.0 / 3.0));
    let total = t1 + t2;
    let dl_a = -2.0 * t1 / a - 10.0 / 3.0 * t2 / a;
    let dl_p = 4.0 / 3.0 * t2 / p;
    let [da0, da1] = da;
    let [dp0, dp1] = dp;
    let dlen = c.n * c.n * q * q * p.powf(4.0 / 3.0) / (k * k * a.powf(10.0 / 3.0));
    [
        dl_a * da0 + dl_p * dp0,
        dl_a * da1 + dl_p * dp1,
        dlen,
        2.0 * t2 / c.n,
        q * q / (2.0 * g * a * a),
        if q == 0.0 { 0.0 } else { 2.0 * total / q },
        -2.0 * t2 / k,
        -t1 / g,
    ]
}

/// Gradient of the full-flow discharge over `[d0, d1, length, n, entrance_loss, loss, k, g]`.
fn disch_grad(c: &Culvert<f64>, loss: f64, k: f64, g: f64) -> ([f64; 8], f64) {
    let (a, da, p, dp) = barrel_grad(&c.barrel);
    let b = c.n * c.n * c.length * p.powf(4.0 / 3.0) / (k * k * a.powf(4.0 / 3.0));
    let coef = 1.0 + c.entrance_loss + 2.0 * g * b;
    let q = a * (2.0 * g * loss / coef).sqrt();
    let db_len = c.n * c.n * p.powf(4.0 / 3.0) / (k * k * a.powf(4.0 / 3.0));
    let dc_a = -2.0 * g * b * (4.0 / 3.0) / a;
    let dc_p = 2.0 * g * b * (4.0 / 3.0) / p;
    let [da0, da1] = da;
    let [dp0, dp1] = dp;
    // dQ = Q * (dA/A + (dg/g + dL/L - dcoef/coef) / 2)
    let rel = |dcoef: f64, dgr: f64| q * (0.5 * (dgr / g - dcoef / coef));
    let grad = [
        q * da0 / a + q * (-0.5 * (dc_a * da0 + dc_p * dp0) / coef),
        q * da1 / a + q * (-0.5 * (dc_a * da1 + dc_p * dp1) / coef),
        rel(2.0 * g * db_len, 0.0),
        rel(4.0 * g * b / c.n, 0.0),
        rel(1.0, 0.0),
        a * (2.0 * g / coef).sqrt() / (2.0 * loss.sqrt()),
        rel(-4.0 * g * b / k, 0.0),
        rel(2.0 * b, 1.0),
    ];
    (grad, q)
}

fn cul_kinds_warn<const N: usize>(
    vals: [f64; N],
    sd: [f64; N],
    names: [&'static str; N],
    kinds: [u8; N],
) -> Option<&'static str> {
    lower_warn(&vals, &sd, &names, &kinds)
}

fn concat8(a: [&'static str; 5], b: [&'static str; 3]) -> [&'static str; 8] {
    let [a0, a1, a2, a3, a4] = a;
    let [b0, b1, b2] = b;
    [a0, a1, a2, a3, a4, b0, b1, b2]
}

fn concat10(a: [&'static str; 5], b: [&'static str; 5]) -> [&'static str; 10] {
    let [a0, a1, a2, a3, a4] = a;
    let [b0, b1, b2, b3, b4] = b;
    [a0, a1, a2, a3, a4, b0, b1, b2, b3, b4]
}

type Cul8<T> = Result<Propagated<T, 8>, UncertainError>;
type Cul10<T> = Result<Propagated<T, 10>, UncertainError>;

fn loss_run<T: Float>(
    c: Culvert<T>,
    a: [T; 3],
    sd: [T; 8],
    corr: Option<&[[T; 8]; 8]>,
    only_used: bool,
) -> Cul8<T> {
    let [q, k, g] = a;
    let v = culvert_full_flow_loss(c, q, k, g)?;
    let c64 = culvert_f64(c);
    let (qf, kf, gf) = (q.to_f64(), k.to_f64(), g.to_f64());
    let grad = loss_grad(&c64, qf, kf, gf);
    let names = concat8(cul_names(&c64.barrel), ["discharge", "k", "g"]);
    let sdf = sd_f64(sd);
    let [d0, d1] = dims_vals(&c64.barrel);
    let vals = [d0, d1, c64.length, c64.n, c64.entrance_loss, qf, kf, gf];
    let w = cul_kinds_warn(vals, sdf, names, [1, 1, 2, 1, 2, 2, 1, 1]);
    finish(v, grad, names, sdf, corr, only_used, w)
}

fn dims_vals(b: &Barrel<f64>) -> [f64; 2] {
    match *b {
        Barrel::Circular { diameter } => [diameter, 1.0],
        Barrel::Box { span, rise } => [span, rise],
    }
}

fn hw_run<T: Float>(
    c: Culvert<T>,
    a: [T; 5],
    sd: [T; 10],
    corr: Option<&[[T; 10]; 10]>,
    only_used: bool,
) -> Cul10<T> {
    let [q, k, g, od, slope] = a;
    let v = culvert_outlet_control_headwater(c, q, k, g, od, slope)?;
    let c64 = culvert_f64(c);
    let (qf, kf, gf, of, sf) = (
        q.to_f64(),
        k.to_f64(),
        g.to_f64(),
        od.to_f64(),
        slope.to_f64(),
    );
    let [g0, g1, g2, g3, g4, g5, g6, g7] = loss_grad(&c64, qf, kf, gf);
    let grad = [g0, g1, g2 - sf, g3, g4, g5, g6, g7, 1.0, -c64.length];
    let names = concat10(
        cul_names(&c64.barrel),
        ["discharge", "k", "g", "outlet_depth", "slope"],
    );
    let sdf = sd_f64(sd);
    let [d0, d1] = dims_vals(&c64.barrel);
    let vals = [
        d0,
        d1,
        c64.length,
        c64.n,
        c64.entrance_loss,
        qf,
        kf,
        gf,
        of,
        sf,
    ];
    let w = cul_kinds_warn(vals, sdf, names, [1, 1, 2, 1, 2, 2, 1, 1, 2, 0]);
    finish(v, grad, names, sdf, corr, only_used, w)
}

fn fd_run<T: Float>(
    c: Culvert<T>,
    a: [T; 3],
    sd: [T; 8],
    corr: Option<&[[T; 8]; 8]>,
    only_used: bool,
) -> Cul8<T> {
    let [loss, k, g] = a;
    let v = culvert_full_flow_discharge(c, loss, k, g)?;
    let c64 = culvert_f64(c);
    let (lf, kf, gf) = (loss.to_f64(), k.to_f64(), g.to_f64());
    let (grad, _) = disch_grad(&c64, lf, kf, gf);
    let names = concat8(cul_names(&c64.barrel), ["loss", "k", "g"]);
    let sdf = sd_f64(sd);
    let [d0, d1] = dims_vals(&c64.barrel);
    let vals = [d0, d1, c64.length, c64.n, c64.entrance_loss, lf, kf, gf];
    let w = cul_kinds_warn(vals, sdf, names, [1, 1, 2, 1, 2, 2, 1, 1]);
    finish(v, grad, names, sdf, corr, only_used, w)
}

fn od_run<T: Float>(
    c: Culvert<T>,
    a: [T; 5],
    sd: [T; 10],
    corr: Option<&[[T; 10]; 10]>,
    only_used: bool,
) -> Cul10<T> {
    let [headwater, k, g, od, slope] = a;
    let v = culvert_outlet_control_discharge(c, headwater, k, g, od, slope)?;
    let c64 = culvert_f64(c);
    let (hf, kf, gf, of, sf) = (
        headwater.to_f64(),
        k.to_f64(),
        g.to_f64(),
        od.to_f64(),
        slope.to_f64(),
    );
    let loss = hf - of + c64.length * sf;
    let ([g0, g1, g2, g3, g4, dl, g6, g7], _) = disch_grad(&c64, loss, kf, gf);
    let grad = [
        g0,
        g1,
        g2 + if sf == 0.0 { 0.0 } else { sf * dl },
        g3,
        g4,
        dl,
        g6,
        g7,
        -dl,
        if c64.length == 0.0 {
            0.0
        } else {
            c64.length * dl
        },
    ];
    let names = concat10(
        cul_names(&c64.barrel),
        ["headwater", "k", "g", "outlet_depth", "slope"],
    );
    let sdf = sd_f64(sd);
    let [d0, d1] = dims_vals(&c64.barrel);
    let vals = [
        d0,
        d1,
        c64.length,
        c64.n,
        c64.entrance_loss,
        hf,
        kf,
        gf,
        of,
        sf,
    ];
    let mut w = cul_kinds_warn(vals, sdf, names, [1, 1, 2, 1, 2, 0, 1, 1, 2, 0]);
    let [_, _, sl, _, _, sh, _, _, so, ss] = sdf;
    let sd_loss = (sh * sh + so * so + (c64.length * ss) * (c64.length * ss)).sqrt();
    if w.is_none() && loss - 2.0 * sd_loss < 0.0 {
        w = Some("headwater");
    }
    let _ = sl;
    finish(v, grad, names, sdf, corr, only_used, w)
}

macro_rules! cul_doc {
    ($plain:literal) => {
        concat!("`", $plain, "` with numbers that have an uncertainty.")
    };
}

/// The example of every culvert form.
macro_rules! cul_u {
    (
        $u:ident, $prop:ident, $run:ident, $plain:literal, $ex:literal,
        $n:literal, ($($arg:ident),*), ($($sdi:expr),*)
    ) => {
        #[doc = cul_doc!($plain)]
        ///
        /// # Usage
        ///
        /// One [`Measured`] number for each real input, in the order of the plain function
        /// (the barrel dimensions, `length`, `n`, `entrance_loss`, then the other arguments).
        /// The value has the bits of the plain result. A warning `near_limit` names an input
        /// whose nominal value plus or minus 2 standard deviations leaves its range.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call refuses its inputs;
        /// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite
        /// or NaN; [`UncertainError::Unavailable`] when an input with a standard deviation
        /// above 0 has no finite single slope here (the square root at zero loss).
        ///
        /// # Examples
        ///
        /// ```
        #[doc = $ex]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("The plain function `", $plain, "`.")]
        pub fn $u<T: Float>(
            culvert: Culvert<Measured<T>>,
            $($arg: Measured<T>),*
        ) -> Result<Uncertain<T>, UncertainError> {
            let (plain, [b0, b1, b2, b3, b4]) = split_culvert(culvert);
            let sd = [b0, b1, b2, b3, b4, $($sdi($arg)),*];
            Ok($run(plain, [$($arg.value()),*], sd, None, true)?.output)
        }

        #[doc = cul_doc!($plain)]
        /// With the standard deviations of all slots in an array, an optional correlation
        /// matrix and the full gradient (also of an exact input).
        ///
        /// # Usage
        ///
        /// Slots: barrel dimension 1, barrel dimension 2, `length`, `n`, `entrance_loss`,
        /// then the other arguments in order.
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1 or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = $ex]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("The `_u` form of `", $plain, "`.")]
        pub fn $prop<T: Float>(
            culvert: Culvert<T>,
            $($arg: T,)*
            std_dev: [T; $n],
            correlation: Option<&[[T; $n]; $n]>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            $run(culvert, [$($arg),*], std_dev, correlation, false)
        }
    };
}

fn sdv<T: Float>(m: Measured<T>) -> T {
    m.std_dev()
}

cul_u!(
    culvert_full_flow_loss_u,
    culvert_full_flow_loss_propagate,
    loss_run,
    "culvert_full_flow_loss",
    "use ricemath_fluid_channel::{Barrel, Culvert};\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::culvert_full_flow_loss_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet c = Culvert { barrel: Barrel::Circular { diameter: m(1.0) }, length: m(30.0), n: m(0.013), entrance_loss: m(0.5) };\nlet l = culvert_full_flow_loss_u(c, m(1.0), Measured::exact(1.0), Measured::exact(9.81)).unwrap();\nassert!(l.std_dev > 0.0);",
    8,
    (discharge, k, g),
    (sdv, sdv, sdv)
);
cul_u!(
    culvert_full_flow_discharge_u,
    culvert_full_flow_discharge_propagate,
    fd_run,
    "culvert_full_flow_discharge",
    "use ricemath_fluid_channel::{Barrel, Culvert};\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::culvert_full_flow_discharge_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet c = Culvert { barrel: Barrel::Circular { diameter: m(1.0) }, length: m(30.0), n: m(0.013), entrance_loss: m(0.5) };\nlet q = culvert_full_flow_discharge_u(c, m(1.0), Measured::exact(1.0), Measured::exact(9.81)).unwrap();\nassert!(q.std_dev > 0.0);",
    8,
    (loss, k, g),
    (sdv, sdv, sdv)
);
cul_u!(
    culvert_outlet_control_headwater_u,
    culvert_outlet_control_headwater_propagate,
    hw_run,
    "culvert_outlet_control_headwater",
    "use ricemath_fluid_channel::{Barrel, Culvert};\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::culvert_outlet_control_headwater_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet c = Culvert { barrel: Barrel::Circular { diameter: m(1.0) }, length: m(30.0), n: m(0.013), entrance_loss: m(0.5) };\nlet h = culvert_outlet_control_headwater_u(c, m(1.0), Measured::exact(1.0), Measured::exact(9.81), m(0.5), Measured::exact(0.01)).unwrap();\nassert!(h.std_dev > 0.0);",
    10,
    (discharge, k, g, outlet_depth, slope),
    (sdv, sdv, sdv, sdv, sdv)
);
cul_u!(
    culvert_outlet_control_discharge_u,
    culvert_outlet_control_discharge_propagate,
    od_run,
    "culvert_outlet_control_discharge",
    "use ricemath_fluid_channel::{Barrel, Culvert};\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_flow::culvert_outlet_control_discharge_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet c = Culvert { barrel: Barrel::Circular { diameter: m(1.0) }, length: m(30.0), n: m(0.013), entrance_loss: m(0.5) };\nlet q = culvert_outlet_control_discharge_u(c, m(2.0), Measured::exact(1.0), Measured::exact(9.81), m(0.5), Measured::exact(0.01)).unwrap();\nassert!(q.std_dev > 0.0);",
    10,
    (headwater, k, g, outlet_depth, slope),
    (sdv, sdv, sdv, sdv, sdv)
);
