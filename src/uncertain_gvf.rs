//! `_u` and `_propagate` forms of `friction_slope`, `gvf_slope`, `normal_depth` and
//! `chezy_normal_depth`.
//!
//! Input slots: `[first dimension, second dimension, then the plain arguments in order]`
//! (the depth of a profile function is the third slot). Derivatives are exact; the normal
//! depth uses the implicit derivative of the equation that the root search solves.
//! `gvf_slope` has a pole at `Fr = 1`: within 2 standard deviations of `Fr^2 = 1` its value
//! changes sign, so its standard deviation has no meaning and the output is unavailable.

use crate::float::Float;
use crate::gvf::{friction_slope, gvf_slope};
use crate::normal::{chezy_normal_depth, normal_depth};
use crate::section::{Section, geometry_grad, near_limit, section_f64, slot_names, split};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, check_correlation, std_dev_of,
};
use crate::uncertain_flow::{dims_warn, finish, lower_warn, sd_f64};

type Out<T, const N: usize> = Result<Propagated<T, N>, UncertainError>;

/// Checks the standard deviations and the matrix; returns the matrix as f64.
fn validate<T: Float, const N: usize>(
    sd: &[f64; N],
    corr: Option<&[[T; N]; N]>,
) -> Result<Option<[[f64; N]; N]>, UncertainError> {
    for u in sd {
        if !(u.is_finite() && *u >= 0.0) {
            return Err(UncertainError::BadStdDev { input: "std_dev" });
        }
    }
    let r = corr.map(|m| m.map(|row| row.map(Float::to_f64)));
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    Ok(r)
}

/// Area and perimeter with gradients and `T`, `T` gradient over the three section slots.
struct Geo {
    a: f64,
    ga: [f64; 3],
    p: f64,
    gp: [f64; 3],
    t: f64,
    gt: [f64; 3],
}

fn geo(s: Section<f64>, y: f64) -> Result<Geo, UncertainError> {
    let [(a, ga), (p, gp), (t, gt), _] = geometry_grad(s, y)?;
    Ok(Geo {
        a,
        ga,
        p,
        gp,
        t,
        gt,
    })
}

/// Friction slope `Sf = c Q^2` over `[slot0, slot1, depth, Q, n, k]`.
fn friction_parts(h: &Geo, q: f64, n: f64, k: f64) -> (f64, [f64; 6]) {
    let c = n * n * h.p.cbrt() * h.p / (k * k * (h.a * h.a * h.a) * h.a.cbrt());
    let sf = c * q * q;
    let mut g = [0.0; 6];
    for ((gi, ga), gp) in g.iter_mut().zip(h.ga).zip(h.gp) {
        *gi = sf * (4.0 / 3.0 * gp / h.p - 10.0 / 3.0 * ga / h.a);
    }
    g[3] = 2.0 * c * q;
    g[4] = 2.0 * sf / n;
    g[5] = -2.0 * sf / k;
    (sf, g)
}

/// The warning of the section, then `Q`, `n`, `k`, ... (kinds as `lower_warn`).
fn warn_flow<const M: usize>(
    s64: Section<f64>,
    y: Option<f64>,
    sd: [f64; 3],
    vals: &[f64; M],
    sds: &[f64; M],
    names: &[&'static str; M],
    kinds: &[u8; M],
) -> Option<&'static str> {
    let sec = match y {
        Some(y) => near_limit(s64, y, sd),
        None => dims_warn(&s64, sd[0], sd[1]),
    };
    sec.or_else(|| lower_warn(vals, sds, names, kinds))
}

fn friction_run<T: Float>(
    section: Section<T>,
    v: [T; 4],
    sd: [T; 6],
    corr: Option<&[[T; 6]; 6]>,
    only_used: bool,
) -> Out<T, 6> {
    let sdf = sd_f64(sd);
    validate(&sdf, corr)?;
    let value = friction_slope(section, v[0], v[1], v[2], v[3])?;
    let s64 = section_f64(section);
    let [y, q, n, k] = v.map(Float::to_f64);
    let h = geo(s64, y)?;
    let (_, grad) = friction_parts(&h, q, n, k);
    let [n0, n1, n2] = slot_names(&s64);
    let w = warn_flow(
        s64,
        Some(y),
        [sdf[0], sdf[1], sdf[2]],
        &[q, n, k],
        &[sdf[3], sdf[4], sdf[5]],
        &["discharge", "n", "k"],
        &[2, 1, 1],
    );
    let names = [n0, n1, n2, "discharge", "n", "k"];
    finish(value, grad, names, sdf, corr, only_used, w)
}

fn gvf_run<T: Float>(
    section: Section<T>,
    v: [T; 6],
    sd: [T; 8],
    corr: Option<&[[T; 8]; 8]>,
    only_used: bool,
) -> Out<T, 8> {
    let sdf = sd_f64(sd);
    let r64 = validate(&sdf, corr)?;
    let value = gvf_slope(section, v[0], v[1], v[2], v[3], v[4], v[5])?;
    let s64 = section_f64(section);
    let [y, q, n, s0, k, g] = v.map(Float::to_f64);
    let h = geo(s64, y)?;
    let (sf, df) = friction_parts(&h, q, n, k);
    let f2 = q * q * h.t / (g * h.a * h.a * h.a);
    let mut d2 = [0.0; 8];
    for ((di, gt), ga) in d2.iter_mut().zip(h.gt).zip(h.ga) {
        *di = f2 * (gt / h.t - 3.0 * ga / h.a);
    }
    d2[3] = 2.0 * q * h.t / (g * h.a * h.a * h.a);
    d2[7] = -f2 / g;
    let den = 1.0 - f2;
    let sigma = std_dev_of(&d2, &sdf, r64.as_ref());
    if sigma > 0.0 && den.abs() < 2.0 * sigma {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the profile slope has a pole at critical flow within 2 standard deviations",
        }));
    }
    let top = s0 - sf;
    let mut grad = [0.0; 8];
    // Slots: [d0, d1, depth, Q, n, slope, k, g]; `df` has [d0, d1, depth, Q, n, k].
    let map = [0, 1, 2, 3, 4, 6];
    for (m, dfi) in map.iter().zip(df) {
        if let Some(c) = grad.get_mut(*m) {
            *c = -dfi / den;
        }
    }
    for (gi, di) in grad.iter_mut().zip(d2) {
        *gi += top * di / (den * den);
    }
    grad[5] = 1.0 / den;
    let [n0, n1, n2] = slot_names(&s64);
    let w = warn_flow(
        s64,
        Some(y),
        [sdf[0], sdf[1], sdf[2]],
        &[q, n, k, g],
        &[sdf[3], sdf[4], sdf[6], sdf[7]],
        &["discharge", "n", "k", "g"],
        &[2, 1, 1, 1],
    );
    let names = [n0, n1, n2, "discharge", "n", "slope", "k", "g"];
    finish(value, grad, names, sdf, corr, only_used, w)
}

/// Implicit derivative of the root of `K(slots, y) = target`: `K = A^a / P^b`.
fn normal_run_with<T: Float>(
    section: Section<T>,
    value: T,
    t: [f64; 4],
    exps: (f64, f64),
    sd: [T; 6],
    corr: Option<&[[T; 6]; 6]>,
    only_used: bool,
) -> Out<T, 6> {
    // `t` is `[Q, second, slope, third]` with the target `Q * second / (third * sqrt(slope))`.
    let sdf = sd_f64(sd);
    validate(&sdf, corr)?;
    let s64 = section_f64(section);
    let y = value.to_f64();
    let h = geo(s64, y)?;
    let [q, a2, s0, a3] = t;
    let (ea, ep) = exps;
    let target = q * a2 / (a3 * s0.sqrt());
    let kk = h.a.powf(ea) / h.p.powf(ep);
    let dk = |ga: f64, gp: f64| kk * (ea * ga / h.a - ep * gp / h.p);
    let ky = dk(h.ga[2], h.gp[2]);
    let mut grad = [0.0; 6];
    grad[0] = -dk(h.ga[0], h.gp[0]) / ky;
    grad[1] = -dk(h.ga[1], h.gp[1]) / ky;
    grad[2] = target / q / ky;
    grad[3] = target / a2 / ky;
    grad[4] = -target / (2.0 * s0) / ky;
    grad[5] = -target / a3 / ky;
    let [n0, n1, _] = slot_names(&s64);
    let w = warn_flow(
        s64,
        None,
        [sdf[0], sdf[1], 0.0],
        &[q, a2, s0, a3],
        &[sdf[2], sdf[3], sdf[4], sdf[5]],
        &["", "", "", ""],
        &[0, 0, 0, 0],
    );
    let names = [n0, n1, "discharge", "n", "slope", "k"];
    finish(value, grad, names, sdf, corr, only_used, w)
}

fn normal_run<T: Float>(
    section: Section<T>,
    v: [T; 4],
    sd: [T; 6],
    corr: Option<&[[T; 6]; 6]>,
    only_used: bool,
) -> Out<T, 6> {
    let value = normal_depth(section, v[0], v[1], v[2], v[3])?;
    let [q, n, s0, k] = v.map(Float::to_f64);
    let mut out = normal_run_with(
        section,
        value,
        [q, n, s0, k],
        (5.0 / 3.0, 2.0 / 3.0),
        sd,
        corr,
        only_used,
    )?;
    // The warning of the four extra inputs, with their names.
    if out.output.warning.is_none() {
        let sdf = sd_f64(sd);
        let s64 = section_f64(section);
        if let Some(name) = warn_flow(
            s64,
            None,
            [sdf[0], sdf[1], 0.0],
            &[q, n, s0, k],
            &[sdf[2], sdf[3], sdf[4], sdf[5]],
            &["discharge", "n", "slope", "k"],
            &[1, 1, 1, 1],
        ) {
            out.output.warning = Some(crate::uncertain::Warning {
                kind: crate::uncertain::WarningKind::NearLimit,
                input: name,
            });
        }
    }
    Ok(out)
}

fn chezy_run<T: Float>(
    section: Section<T>,
    v: [T; 3],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Out<T, 5> {
    let value = chezy_normal_depth(section, v[0], v[1], v[2])?;
    // Reuse the Manning form with `n = 1` and `k = c` (exact slot), then drop the `n` slot.
    let [q, c, s0] = v.map(Float::to_f64);
    let sdf = sd_f64(sd);
    validate(&sdf, corr)?;
    let sd6 = [sdf[0], sdf[1], sdf[2], 0.0, sdf[4], sdf[3]];
    let sd6t = sd6.map(T::from_f64);
    let big = normal_run_with(
        section,
        value,
        [q, 1.0, s0, c],
        (1.5, 0.5),
        sd6t,
        None,
        false,
    )?;
    let g = big.gradient.map(Float::to_f64);
    let grad = [g[0], g[1], g[2], g[5], g[4]];
    let s64 = section_f64(section);
    let [n0, n1, _] = slot_names(&s64);
    let w = warn_flow(
        s64,
        None,
        [sdf[0], sdf[1], 0.0],
        &[q, c, s0],
        &[sdf[2], sdf[3], sdf[4]],
        &["discharge", "c", "slope"],
        &[1, 1, 1],
    );
    finish(
        value,
        grad,
        [n0, n1, "discharge", "c", "slope"],
        sdf,
        corr,
        only_used,
        w,
    )
}

macro_rules! gvf_u {
    ($(#[$attr:meta])* $u:ident, $prop:ident, $run:ident, $plain:literal, $m:literal, $n:literal,
     [$($a:ident),+], $ex:literal) => {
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
        /// above 0 has no finite single slope here, or at a pole of the profile slope.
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
            $($a: Measured<T>),+
        ) -> Result<Uncertain<T>, UncertainError> {
            let (plain, [s0, s1]) = split(section);
            let v = [$($a.value()),+];
            let mut sd = [T::ZERO; $n];
            let all = [s0, s1, $($a.std_dev()),+];
            sd.copy_from_slice(&all);
            Ok($run(plain, v, sd, None, true)?.output)
        }

        #[doc = concat!("`", $plain, "` from arrays: the standard deviations of all slots")]
        /// (two section dimensions, then the plain arguments), an optional correlation matrix
        /// over the same slots, and the full gradient (also of an exact input).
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
        $(#[$attr])*
        pub fn $prop<T: Float>(
            section: Section<T>,
            $($a: T,)+
            std_dev: [T; $n],
            correlation: Option<&[[T; $n]; $n]>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            $run(section, [$($a),+], std_dev, correlation, false)
        }
    };
}

gvf_u!(
    friction_slope_u,
    friction_slope_propagate,
    friction_run,
    "friction_slope",
    4,
    6,
    [depth, discharge, n, k],
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_gvf::friction_slope_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(3.0) };\nlet f = friction_slope_u(s, m(1.0), m(3.0), Measured::exact(0.013), Measured::exact(1.0)).unwrap();\nassert!(f.std_dev > 0.0);"
);
gvf_u!(
    #[expect(
        clippy::too_many_arguments,
        reason = "public signature: one argument for each input of the plain function, then the deviations and the matrix; this exception stays: fewer arguments would change the public signature and break the API"
    )]
    gvf_slope_u,
    gvf_slope_propagate,
    gvf_run,
    "gvf_slope",
    6,
    8,
    [depth, discharge, n, slope, k, g],
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_gvf::gvf_slope_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(3.0) };\nlet f = gvf_slope_u(s, m(1.0), m(3.0), Measured::exact(0.013), Measured::exact(0.001), Measured::exact(1.0), Measured::exact(9.81)).unwrap();\nassert!(f.std_dev > 0.0);"
);
gvf_u!(
    normal_depth_u,
    normal_depth_propagate,
    normal_run,
    "normal_depth",
    4,
    6,
    [discharge, n, slope, k],
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_gvf::normal_depth_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(3.0) };\nlet y = normal_depth_u(s, m(3.0), Measured::exact(0.013), Measured::exact(0.001), Measured::exact(1.0)).unwrap();\nassert!(y.std_dev > 0.0);"
);
gvf_u!(
    chezy_normal_depth_u,
    chezy_normal_depth_propagate,
    chezy_run,
    "chezy_normal_depth",
    3,
    5,
    [discharge, c, slope],
    "use ricemath_fluid_channel::Section;\nuse ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_gvf::chezy_normal_depth_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet s = Section::Rectangular { width: m(3.0) };\nlet y = chezy_normal_depth_u(s, m(3.0), Measured::exact(50.0), Measured::exact(0.001)).unwrap();\nassert!(y.std_dev > 0.0);"
);

/// Direct-step length with independent measured section dimensions, flow inputs and depths.
///
/// # Usage
///
/// The step count is exact. The nominal value has the bits of [`crate::direct_step_length`].
/// Standard deviation uses first-order propagation with checked central differences.
/// A warning names an input whose value plus or minus two standard deviations leaves
/// the plain function's domain. Section dimensions and endpoint depths have length units;
/// discharge has volume/time units, and the result and its standard deviation are lengths.
///
/// Precision: differences are evaluated in `f64`; the nominal call uses `T` unchanged.
/// This is a local linear approximation for independent inputs, without correlations.
///
/// # Errors
///
/// [`UncertainError::Plain`] if the plain function refuses the nominal inputs;
/// [`UncertainError::Unavailable`] if a varied input has no single finite slope or the
/// propagated standard deviation cannot be represented by `T`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::{Section, uncertain::Measured};
/// use ricemath_fluid_channel::uncertain_gvf::direct_step_length_u;
/// let e = Measured::exact;
/// let section = Section::Rectangular { width: e(3.0_f64) };
/// let length = direct_step_length_u(section, e(1.0), e(0.013),
///     Measured::new(0.001, 0.000001).unwrap(), e(1.0), e(9.81),
///     [e(1.0), e(1.1)], 8).unwrap();
/// assert!(length.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`crate::direct_step_length`]: the discrete sum without uncertainty.
/// - [`gvf_slope_u`]: uncertainty of the local profile slope.
///
/// # References
///
/// Method: `docs/methods/gvf.md`, section `direct_step_length_u`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn direct_step_length_u<T: Float>(
    section: Section<Measured<T>>,
    discharge: Measured<T>,
    n: Measured<T>,
    slope: Measured<T>,
    k: Measured<T>,
    g: Measured<T>,
    depths: [Measured<T>; 2],
    steps: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (plain_section, [s0, s1]) = split(section);
    let [start, end] = depths;
    let inputs = [discharge, n, slope, k, g, start, end];
    let [q, roughness, bed, unit, gravity, first, last] = inputs.map(|m| m.value());
    let value = crate::gvf::direct_step_length(
        plain_section,
        q,
        roughness,
        bed,
        unit,
        gravity,
        [first, last],
        steps,
    )?;
    let shape = section_f64(plain_section);
    let (a, b) = match shape {
        Section::Rectangular { width } => (width, 0.0),
        Section::Trapezoidal {
            bottom_width,
            side_slope,
        } => (bottom_width, side_slope),
        Section::Triangular { side_slope } => (side_slope, 0.0),
        Section::Circular { diameter } => (diameter, 0.0),
    };
    let x = [
        a,
        b,
        q.to_f64(),
        roughness.to_f64(),
        bed.to_f64(),
        unit.to_f64(),
        gravity.to_f64(),
        first.to_f64(),
        last.to_f64(),
    ];
    let [uq, un, us, uk, ug, ufirst, ulast] = inputs.map(|m| m.std_dev().to_f64());
    let u = [s0.to_f64(), s1.to_f64(), uq, un, us, uk, ug, ufirst, ulast];
    let [n0, n1, _] = slot_names(&shape);
    let names = [
        n0,
        n1,
        "discharge",
        "n",
        "slope",
        "k",
        "g",
        "depth_start",
        "depth_end",
    ];
    let f = |x: &[f64; 9]| {
        let [a, b, q, n, slope, k, g, start, end] = *x;
        let section = match shape {
            Section::Rectangular { .. } => Section::Rectangular { width: a },
            Section::Trapezoidal { .. } => Section::Trapezoidal {
                bottom_width: a,
                side_slope: b,
            },
            Section::Triangular { .. } => Section::Triangular { side_slope: a },
            Section::Circular { .. } => Section::Circular { diameter: a },
        };
        crate::gvf::direct_step_length(section, q, n, slope, k, g, [start, end], steps)
            .ok()
            .map(|v| [v])
    };
    let ([std_dev], warning) = crate::numeric_slope::std_devs(f, &names, &x, &u)?;
    let std_dev = T::from_f64(std_dev);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite here",
        }));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}
