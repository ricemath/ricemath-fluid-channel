//! Sediment transport against mpmath (100 digits, `tools/oracle/gen_sediment.py`; table
//! `tests/data/sediment.tsv`), which evaluates the definitions independently of the crate.
use ricemath_fluid_channel::sediment::{
    bedload_eb, bedload_mpm, critical_shear_stress, shields_parameter,
};
use ricemath_fluid_channel::{Error, Float};

fn replay<T: Float>(rel: f64) -> usize {
    let text = std::fs::read_to_string("tests/data/sediment.tsv").expect("table");
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let a = |i: usize| T::from_f64(f[i].parse().expect("number"));
        let o: f64 = f[8].parse().expect("number");
        let got = match f[0] {
            "shields_parameter" => shields_parameter(a(1), a(3), a(4), a(5), a(6)),
            "critical_shear_stress" => critical_shear_stress(a(2), a(3), a(4), a(5), a(6)),
            "bedload_mpm" => bedload_mpm(a(1), a(2), a(3), a(4), a(5), a(6)),
            "bedload_eb" => bedload_eb(a(1), a(2), a(3), a(4), a(5), a(6), a(7)),
            other => panic!("unknown {other}"),
        }
        .expect("value");
        let y = got.to_f64();
        assert!((y - o).abs() <= rel * o.abs(), "{line}: {y}");
        count += 1;
    }
    count
}

#[test]
fn reference_values_f64() {
    assert_eq!(replay::<f64>(1e-13), 24);
}

#[test]
fn reference_values_f32() {
    assert_eq!(replay::<f32>(2e-5), 24);
}

#[test]
fn no_transport_at_or_below_the_critical_value() {
    // theta of 0.4 Pa on 2 mm quartz is about 0.012, below 0.047.
    assert_eq!(
        bedload_mpm(0.4_f64, 0.047, 2650.0, 1000.0, 0.002, 9.81),
        Ok(0.0)
    );
    assert_eq!(
        bedload_eb(0.4_f64, 0.047, 2650.0, 1000.0, 0.002, 9.81, 1e-6),
        Ok(0.0)
    );
    let tau = critical_shear_stress(0.047_f64, 2650.0, 1000.0, 0.002, 9.81).expect("value");
    let theta = shields_parameter(tau, 2650.0, 1000.0, 0.002, 9.81).expect("value");
    assert_eq!(
        bedload_mpm(tau, theta, 2650.0, 1000.0, 0.002, 9.81),
        Ok(0.0)
    );
}

#[test]
fn the_two_methods_differ() {
    let mpm = bedload_mpm(25.0_f64, 0.047, 2650.0, 1000.0, 0.01, 9.81).expect("value");
    let eb = bedload_eb(25.0_f64, 0.047, 2650.0, 1000.0, 0.01, 9.81, 1e-6).expect("value");
    assert!((mpm - eb).abs() > 0.1 * mpm.max(eb), "{mpm} {eb}");
}

fn invalid(r: Result<f64, Error>, want: &str) {
    assert!(
        matches!(r, Err(Error::InvalidInput { name, .. }) if name == want),
        "{want}: {r:?}"
    );
}

#[test]
fn bad_inputs_are_errors() {
    for bad in [0.0, -0.002, f64::NAN, f64::INFINITY] {
        invalid(
            shields_parameter(1.0, 2650.0, 1000.0, bad, 9.81),
            "grain_diameter",
        );
        invalid(
            critical_shear_stress(0.047, 2650.0, 1000.0, bad, 9.81),
            "grain_diameter",
        );
        invalid(
            bedload_mpm(1.0, 0.047, 2650.0, 1000.0, bad, 9.81),
            "grain_diameter",
        );
        invalid(
            bedload_eb(1.0, 0.047, 2650.0, 1000.0, bad, 9.81, 1e-6),
            "grain_diameter",
        );
    }
    invalid(
        shields_parameter(-1.0, 2650.0, 1000.0, 0.002, 9.81),
        "shear_stress",
    );
    invalid(
        critical_shear_stress(-0.1, 2650.0, 1000.0, 0.002, 9.81),
        "critical_shields",
    );
    invalid(
        bedload_mpm(1.0, f64::NAN, 2650.0, 1000.0, 0.002, 9.81),
        "critical_shields",
    );
    invalid(
        shields_parameter(1.0, 1000.0, 1000.0, 0.002, 9.81),
        "sediment_density",
    );
    invalid(
        shields_parameter(1.0, 2650.0, 0.0, 0.002, 9.81),
        "water_density",
    );
    invalid(shields_parameter(1.0, 2650.0, 1000.0, 0.002, 0.0), "g");
    invalid(
        bedload_eb(1.0, 0.047, 2650.0, 1000.0, 0.002, 9.81, 0.0),
        "viscosity",
    );
    assert!(matches!(
        bedload_mpm(1e300, 0.047, 2650.0, 1000.0, 0.002, 9.81),
        Err(Error::NoValue { .. })
    ));
}
