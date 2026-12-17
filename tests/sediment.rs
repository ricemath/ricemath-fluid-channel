//! Sediment transport against mpmath (100 digits, `tools/oracle/gen_sediment.py`; table
//! `tests/data/sediment.tsv`), which evaluates the definitions independently of the crate.
use ricemath_fluid_channel::sediment::{
    bedload_eb, bedload_mpm, critical_shear_stress, shields_parameter,
};
use ricemath_fluid_channel::{Error, Float};

/// Call `name` with the columns of the table: `tau`, `theta_c`, `rho_s`, `rho`, `d`, `g`, `nu`.
fn call<T: Float>(name: &str, a: [f64; 7]) -> Result<T, Error> {
    let [tau, tc, rs, r, d, g, nu] = a.map(T::from_f64);
    match name {
        "shields_parameter" => shields_parameter(tau, rs, r, d, g),
        "critical_shear_stress" => critical_shear_stress(tc, rs, r, d, g),
        "bedload_mpm" => bedload_mpm(tau, tc, rs, r, d, g),
        "bedload_eb" => bedload_eb(tau, tc, rs, r, d, g, nu),
        other => panic!("unknown {other}"),
    }
}

fn replay<T: Float>(rel: f64) -> usize {
    let text = std::fs::read_to_string("tests/data/sediment.tsv").expect("table");
    let rows = text.lines().filter(|l| !l.starts_with('#')).skip(1);
    rows.map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        let v: Vec<f64> = f[1..].iter().map(|x| x.parse().expect("number")).collect();
        let a = v[..7].try_into().expect("seven inputs");
        let y = call::<T>(f[0], a).expect("value").to_f64();
        assert!((y - v[7]).abs() <= rel * v[7].abs(), "{line}: {y}");
    })
    .count()
}

#[test]
fn reference_values_f64_and_f32() {
    assert_eq!(replay::<f64>(1e-13), 24);
    assert_eq!(replay::<f32>(2e-5), 24);
}

const BASE: [f64; 7] = [1.0, 0.047, 2650.0, 1000.0, 0.002, 9.81, 1e-6];
const ALL: [&str; 4] = [
    "shields_parameter",
    "critical_shear_stress",
    "bedload_mpm",
    "bedload_eb",
];

#[test]
fn no_transport_at_or_below_the_critical_value() {
    // theta of 0.4 Pa on 2 mm quartz is about 0.012, below 0.047.
    let mut a = BASE;
    a[0] = 0.4;
    for name in &ALL[2..] {
        assert_eq!(call::<f64>(name, a), Ok(0.0), "{name}");
    }
    a[1] = call("shields_parameter", a).expect("value");
    assert_eq!(call::<f64>("bedload_mpm", a), Ok(0.0));
}

#[test]
fn the_two_methods_differ() {
    let a = [25.0, 0.047, 2650.0, 1000.0, 0.01, 9.81, 1e-6];
    let mpm: f64 = call("bedload_mpm", a).expect("value");
    let eb: f64 = call("bedload_eb", a).expect("value");
    assert!((mpm - eb).abs() > 0.1 * mpm.max(eb), "{mpm} {eb}");
}

#[test]
fn bad_inputs_are_errors() {
    let invalid = |name: &str, column: usize, bad: f64, want: &str| {
        let mut a = BASE;
        a[column] = bad;
        let r = call::<f64>(name, a);
        assert!(
            matches!(r, Err(Error::InvalidInput { name, .. }) if name == want),
            "{want}: {r:?}"
        );
    };
    for bad in [0.0, -0.002, f64::NAN, f64::INFINITY] {
        for name in ALL {
            invalid(name, 4, bad, "grain_diameter");
        }
    }
    invalid("shields_parameter", 0, -1.0, "shear_stress");
    invalid("critical_shear_stress", 1, -0.1, "critical_shields");
    invalid("bedload_mpm", 1, f64::NAN, "critical_shields");
    invalid("shields_parameter", 2, 1000.0, "sediment_density");
    invalid("shields_parameter", 3, 0.0, "water_density");
    invalid("shields_parameter", 5, 0.0, "g");
    invalid("bedload_eb", 6, 0.0, "viscosity");
    let mut a = BASE;
    a[0] = 1e300;
    let r = call::<f64>("bedload_mpm", a);
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}
