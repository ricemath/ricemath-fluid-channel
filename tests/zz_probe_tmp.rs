#![allow(missing_docs)]
use ricemath_fluid_channel::*; use ricemath_fluid_channel::step::Reach;
#[test]
fn probe() {
    let section = Section::Rectangular { width: 3.0_f64 };
    let reach = Reach { discharge: 1.0, n: 0.013, slope: 0.001, k: 1.0, g: 9.81 };
    let stations = [10.0, 20.0, 30.0];
    let mut out = [0.0; 3];
    let r = standard_step_profile(section, reach, 1.0, &stations, &mut out);
    println!("PROBE {:?} {:?}", r, out);
    let r2 = standard_step_depth(section, 1.0, 0.013, 0.001, 1.0, 9.81, 1.0, 10.0);
    println!("PROBE2 {:?}", r2);
}
