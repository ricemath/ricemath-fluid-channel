//! `_u` and `_propagate` forms of the sediment functions.
//!
//! Input slots follow the plain argument order. Derivatives are exact. The Meyer-Peter and
//! Mueller rate has a corner at `theta = critical_shields` (both slopes 0, no step); the
//! Einstein-Brown rate has a step there when `critical_shields > 0`.

use crate::float::Float;
use crate::sediment::{bedload_eb, bedload_mpm, critical_shear_stress, shields_parameter};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, check_correlation, std_dev_of,
};
use crate::uncertain_flow::{finish, lower_warn, sd_f64};

type Corr<const N: usize> = Option<[[f64; N]; N]>;

/// Checks the standard deviations and the matrix before any use; returns the f64 matrix.
fn validate<T: Float, const N: usize>(
    sd: &[f64; N],
    names: &[&'static str; N],
    corr: Option<&[[T; N]; N]>,
) -> Result<Corr<N>, UncertainError> {
    for (u, name) in sd.iter().zip(names) {
        if !(u.is_finite() && *u >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    let r = corr.map(|m| m.map(|row| row.map(Float::to_f64)));
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    Ok(r)
}

/// Warning for the density pair: `sediment_density` must stay above `water_density`.
fn density_warn(rs: f64, r: f64, u_rs: f64, u_r: f64) -> Option<&'static str> {
    (rs - r - 2.0 * u_rs.hypot(u_r) <= 0.0).then_some("sediment_density")
}

/// `Shields` slots `[tau, rho_s, rho, d, g]`: `theta` and its gradient.
fn theta_parts(tau: f64, rs: f64, r: f64, d: f64, g: f64) -> (f64, f64, [f64; 5]) {
    let dd = rs - r;
    let th = tau / dd / g / d;
    (
        dd,
        th,
        [1.0 / (dd * g * d), -th / dd, th / dd, -th / d, -th / g],
    )
}

type Out<T, const N: usize> = Result<Propagated<T, N>, UncertainError>;

fn shields_run<T: Float>(
    v: [T; 5],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Out<T, 5> {
    let names = [
        "shear_stress",
        "sediment_density",
        "water_density",
        "grain_diameter",
        "g",
    ];
    let sdf = sd_f64(sd);
    validate(&sdf, &names, corr)?;
    let value = shields_parameter(v[0], v[1], v[2], v[3], v[4])?;
    let [tau, rs, r, d, g] = v.map(Float::to_f64);
    let (_, _, grad) = theta_parts(tau, rs, r, d, g);
    let w = lower_warn(
        &[tau, rs, r, d, g],
        &sdf,
        &["shear_stress", "", "water_density", "grain_diameter", "g"],
        &[2, 0, 1, 1, 1],
    )
    .or_else(|| density_warn(rs, r, sdf[1], sdf[2]));
    finish(value, grad, names, sdf, corr, only_used, w)
}

fn critical_run<T: Float>(
    v: [T; 5],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    only_used: bool,
) -> Out<T, 5> {
    let names = [
        "critical_shields",
        "sediment_density",
        "water_density",
        "grain_diameter",
        "g",
    ];
    let sdf = sd_f64(sd);
    validate(&sdf, &names, corr)?;
    let value = critical_shear_stress(v[0], v[1], v[2], v[3], v[4])?;
    let [tc, rs, r, d, g] = v.map(Float::to_f64);
    let dd = rs - r;
    let grad = [
        dd * g * d,
        tc * g * d,
        -tc * g * d,
        tc * dd * g,
        tc * dd * d,
    ];
    let w = lower_warn(
        &[tc, rs, r, d, g],
        &sdf,
        &[
            "critical_shields",
            "",
            "water_density",
            "grain_diameter",
            "g",
        ],
        &[2, 0, 1, 1, 1],
    )
    .or_else(|| density_warn(rs, r, sdf[1], sdf[2]));
    finish(value, grad, names, sdf, corr, only_used, w)
}

/// The rate factor `R = d sqrt((rho_s - rho) g d / rho)` and its gradient over
/// `[tau, theta_c, rho_s, rho, d, g]`.
fn rate_parts(rs: f64, r: f64, d: f64, g: f64) -> (f64, [f64; 6]) {
    let dd = rs - r;
    let big = d * (dd / r * g * d).sqrt();
    (
        big,
        [
            0.0,
            0.0,
            big / (2.0 * dd),
            big * (-1.0 / (2.0 * dd) - 1.0 / (2.0 * r)),
            1.5 * big / d,
            big / (2.0 * g),
        ],
    )
}

/// `theta` gradient and the gradient of `theta - theta_c` over the six common slots.
fn excess_grad(tau: f64, rs: f64, r: f64, d: f64, g: f64) -> (f64, [f64; 6]) {
    let (_, th, [a, b, c, e, f]) = theta_parts(tau, rs, r, d, g);
    (th, [a, -1.0, b, c, e, f])
}

const JUMP: &str = "the bed load steps at the critical Shields parameter; its standard deviation has no meaning here";

fn mpm_run<T: Float>(
    v: [T; 6],
    sd: [T; 6],
    corr: Option<&[[T; 6]; 6]>,
    only_used: bool,
) -> Out<T, 6> {
    let names = [
        "shear_stress",
        "critical_shields",
        "sediment_density",
        "water_density",
        "grain_diameter",
        "g",
    ];
    let sdf = sd_f64(sd);
    let r64 = validate(&sdf, &names, corr)?;
    let value = bedload_mpm(v[0], v[1], v[2], v[3], v[4], v[5])?;
    let [tau, tc, rs, r, d, g] = v.map(Float::to_f64);
    let (th, dx) = excess_grad(tau, rs, r, d, g);
    let x = th - tc;
    let sigx = std_dev_of(&dx, &sdf, r64.as_ref());
    let zone = sigx > 0.0 && x.abs() < 2.0 * sigx;
    // Away from the corner the formula of the side. In the corner zone the slope of the
    // rising side at the upper end of the interval: it never understates the result.
    let xe = if zone {
        (x + 2.0 * sigx).max(0.0)
    } else {
        x.max(0.0)
    };
    let (big, dr) = rate_parts(rs, r, d, g);
    let mut grad = [0.0_f64; 6];
    for ((gi, dxi), dri) in grad.iter_mut().zip(dx).zip(dr) {
        *gi = 12.0 * xe.sqrt() * big * dxi + 8.0 * xe * xe.sqrt() * dri;
    }
    let w = if zone {
        Some("shear_stress")
    } else {
        lower_warn(
            &[tau, tc, rs, r, d, g],
            &sdf,
            &[
                "shear_stress",
                "critical_shields",
                "",
                "water_density",
                "grain_diameter",
                "g",
            ],
            &[2, 2, 0, 1, 1, 1],
        )
        .or_else(|| density_warn(rs, r, sdf[2], sdf[3]))
    };
    finish(value, grad, names, sdf, corr, only_used, w)
}

/// The step of the Einstein-Brown rate at the seam: a jump gives an error, a corner scales the
/// gradient so that the standard deviation is `u + step`.
fn apply_step(
    grad: [f64; 7],
    step: f64,
    sd: &[f64; 7],
    corr: Option<&[[f64; 7]; 7]>,
) -> Result<[f64; 7], UncertainError> {
    let u = std_dev_of(&grad, sd, corr);
    if step > 0.01 * u {
        return Err(UncertainError::Unavailable(Unavailable { reason: JUMP }));
    }
    if step > 0.0 {
        let k = (u + step) / u;
        return Ok(grad.map(|c| c * k));
    }
    Ok(grad)
}

/// The `near_limit` warning of the Einstein-Brown inputs away from the seam.
fn eb_warn(v: [f64; 7], sd: &[f64; 7]) -> Option<&'static str> {
    let [tau, tc, rs, r, d, g, nu] = v;
    lower_warn(
        &[tau, tc, rs, r, d, g, nu],
        sd,
        &[
            "shear_stress",
            "critical_shields",
            "",
            "water_density",
            "grain_diameter",
            "g",
            "viscosity",
        ],
        &[2, 2, 0, 1, 1, 1, 1],
    )
    .or_else(|| density_warn(rs, r, sd[2], sd[3]))
}

fn eb_run<T: Float>(
    v: [T; 7],
    sd: [T; 7],
    corr: Option<&[[T; 7]; 7]>,
    only_used: bool,
) -> Out<T, 7> {
    let names = [
        "shear_stress",
        "critical_shields",
        "sediment_density",
        "water_density",
        "grain_diameter",
        "g",
        "viscosity",
    ];
    let sdf = sd_f64(sd);
    let r64 = validate(&sdf, &names, corr)?;
    let value = bedload_eb(v[0], v[1], v[2], v[3], v[4], v[5], v[6])?;
    let [tau, tc, rs, r, d, g, nu] = v.map(Float::to_f64);
    let (th, dx6) = excess_grad(tau, rs, r, d, g);
    let (big, dr6) = rate_parts(rs, r, d, g);
    let dd = rs - r;
    let a = 36.0 * nu * nu * r / (g * d * d * d * dd);
    let b = 2.0 / 3.0 + a;
    let fall = (2.0 / 3.0) / (b.sqrt() + a.sqrt());
    let dfda = -fall / (2.0 * (a * b).sqrt());
    let dlna = [
        0.0,
        0.0,
        -1.0 / dd,
        1.0 / r + 1.0 / dd,
        -3.0 / d,
        -1.0 / g,
        2.0 / nu,
    ];
    let mut dx = [0.0_f64; 7];
    let mut grad = [0.0_f64; 7];
    for i in 0..7 {
        let (dxi, dri) = (
            dx6.get(i).copied().unwrap_or(0.0),
            dr6.get(i).copied().unwrap_or(0.0),
        );
        let dth = if i == 1 { 0.0 } else { dxi };
        let df = dfda * a * dlna.get(i).copied().unwrap_or(0.0);
        if let Some(c) = dx.get_mut(i) {
            *c = dxi;
        }
        if let Some(c) = grad.get_mut(i) {
            *c = 40.0
                * (big * (df * th * th * th + 3.0 * fall * th * th * dth)
                    + fall * th * th * th * dri);
        }
    }
    let x = th - tc;
    let sigx = std_dev_of(&dx, &sdf, r64.as_ref());
    let zone = sigx > 0.0 && x.abs() < 2.0 * sigx;
    if x <= 0.0 && !zone {
        grad = [0.0; 7];
    }
    let mut w = None;
    if zone {
        let step = 40.0 * fall * tc * tc * tc * big;
        grad = apply_step(grad, step, &sdf, r64.as_ref())?;
        w = Some("shear_stress");
    }
    let w = w.or_else(|| eb_warn([tau, tc, rs, r, d, g, nu], &sdf));
    finish(value, grad, names, sdf, corr, only_used, w)
}

macro_rules! sediment_u {
    ($(#[$attr:meta])* $u:ident, $prop:ident, $run:ident, $plain:literal, $n:literal, [$($a:ident),+], $ex:literal) => {
        #[doc = concat!("`", $plain, "` with numbers that have an uncertainty.")]
        ///
        /// # Usage
        ///
        /// One [`Measured`] number for each input, in the order of the plain function. The
        /// value has the bits of the plain result. A warning `near_limit` names an input whose
        /// nominal value plus or minus 2 standard deviations leaves its range, or the shear
        /// stress when the nominal point is within 2 standard deviations of the critical
        /// Shields parameter.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call refuses its inputs;
        /// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite
        /// or NaN; [`UncertainError::Unavailable`] when the result has no meaningful standard
        /// deviation (a step of the bed load at the critical Shields parameter).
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
        pub fn $u<T: Float>($($a: Measured<T>),+) -> Result<Uncertain<T>, UncertainError> {
            let v = [$($a.value()),+];
            let sd = [$($a.std_dev()),+];
            Ok($run(v, sd, None, true)?.output)
        }

        #[doc = concat!("`", $plain, "` from arrays: the standard deviations of all inputs in the")]
        /// order of the plain function, an optional correlation matrix over the same slots,
        /// and the full gradient (also of an exact input).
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
            $($a: T,)+
            std_dev: [T; $n],
            correlation: Option<&[[T; $n]; $n]>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            $run([$($a),+], std_dev, correlation, false)
        }
    };
}

sediment_u!(
    shields_parameter_u,
    shields_parameter_propagate,
    shields_run,
    "shields_parameter",
    5,
    [
        shear_stress,
        sediment_density,
        water_density,
        grain_diameter,
        g
    ],
    "use ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_sediment::shields_parameter_u;\nlet m = |v: f64| Measured::new(v, 0.01).unwrap();\nlet t = shields_parameter_u(m(16.5), Measured::exact(2650.0), Measured::exact(1000.0), Measured::exact(0.01), Measured::exact(10.0)).unwrap();\nassert!(t.std_dev > 0.0);"
);
sediment_u!(
    critical_shear_stress_u,
    critical_shear_stress_propagate,
    critical_run,
    "critical_shear_stress",
    5,
    [
        critical_shields,
        sediment_density,
        water_density,
        grain_diameter,
        g
    ],
    "use ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_sediment::critical_shear_stress_u;\nlet m = |v: f64| Measured::new(v, 0.001).unwrap();\nlet t = critical_shear_stress_u(m(0.05), Measured::exact(2650.0), Measured::exact(1000.0), Measured::exact(0.01), Measured::exact(10.0)).unwrap();\nassert!(t.std_dev > 0.0);"
);
sediment_u!(
    bedload_mpm_u,
    bedload_mpm_propagate,
    mpm_run,
    "bedload_mpm",
    6,
    [
        shear_stress,
        critical_shields,
        sediment_density,
        water_density,
        grain_diameter,
        g
    ],
    "use ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_sediment::bedload_mpm_u;\nlet q = bedload_mpm_u(Measured::new(25.0, 0.5).unwrap(), Measured::exact(0.047), Measured::exact(2650.0), Measured::exact(1000.0), Measured::exact(0.01), Measured::exact(9.81)).unwrap();\nassert!(q.std_dev > 0.0);"
);
sediment_u!(
    #[expect(
        clippy::too_many_arguments,
        reason = "public signature: one argument for each input of the plain function, then the deviations and the matrix; this exception stays: fewer arguments would change the public signature and break the API"
    )]
    bedload_eb_u,
    bedload_eb_propagate,
    eb_run,
    "bedload_eb",
    7,
    [
        shear_stress,
        critical_shields,
        sediment_density,
        water_density,
        grain_diameter,
        g,
        viscosity
    ],
    "use ricemath_fluid_channel::uncertain::Measured;\nuse ricemath_fluid_channel::uncertain_sediment::bedload_eb_u;\nlet q = bedload_eb_u(Measured::new(25.0, 0.5).unwrap(), Measured::exact(0.0), Measured::exact(2650.0), Measured::exact(1000.0), Measured::exact(0.01), Measured::exact(9.81), Measured::exact(1e-6)).unwrap();\nassert!(q.std_dev > 0.0);"
);
