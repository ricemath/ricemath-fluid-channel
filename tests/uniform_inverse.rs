//! Uniform inverses and mean boundary shear: oracle replay and physical properties.
mod common;

use ricemath_fluid_channel::uniform::{
    chezy_coefficient, chezy_discharge, manning_discharge, manning_roughness,
    mean_boundary_shear_stress,
};
use ricemath_fluid_channel::{Error, Float};

fn evaluate<T: Float>(name: &str, variant: &str, a: &[T]) -> Result<T, Error> {
    let s = common::section(variant);
    match name {
        "manning_roughness" => manning_roughness(s, a[0], a[1], a[2], a[3]),
        "chezy_coefficient" => chezy_coefficient(s, a[0], a[1], a[2]),
        "mean_boundary_shear_stress" => mean_boundary_shear_stress(s, a[0], a[1], a[2], a[3]),
        _ => panic!("unknown function {name}"),
    }
}

fn replay<T: Float>(file: &str) {
    let table = common::Table::read_file(file);
    let mut counts = [(0, 0, 0); 3];
    for row in &table.rows {
        let name = &row[table.col("function")];
        let index = match name.as_str() {
            "manning_roughness" => 0,
            "chezy_coefficient" => 1,
            "mean_boundary_shear_stress" => 2,
            _ => panic!("unknown function {name}"),
        };
        counts[index].0 += 1;
        let args = common::args::<T>(&table, row);
        let variant = &row[table.col("variant")];
        let got = evaluate(name, variant, &args);
        let error = &row[table.col("error")];
        if error != "-" {
            counts[index].1 += 1;
            assert!(common::is_error(error, &got), "{name} {variant}: {got:?}");
            continue;
        }
        let y = got.unwrap().to_f64();
        let o = common::num(&row[table.col("o")]);
        let bound = common::num(&row[table.col("k")])
            * common::eps::<T>()
            * common::num(&row[table.col("scale")]);
        assert!(common::within((y - o).abs(), bound), "O: {row:?}: {y}");
        let x = common::num(&row[table.col("x")]);
        counts[index].2 += 1;
        assert!(common::within((y - x).abs(), bound + (x - o).abs()));
        let s = common::section(variant);
        let recovered = match name.as_str() {
            "manning_roughness" => manning_discharge(s, args[0], got.unwrap(), args[2], args[3]),
            "chezy_coefficient" => chezy_discharge(s, args[0], got.unwrap(), args[2]),
            _ => {
                for i in 1..4 {
                    let mut doubled = args.clone();
                    doubled[i] = doubled[i] * T::TWO;
                    let twice = evaluate(name, variant, &doubled).unwrap().to_f64();
                    assert!(common::within((twice - 2.0 * y).abs(), 4.0 * bound));
                }
                continue;
            }
        };
        let q = args[1].to_f64();
        assert!(common::within(
            (recovered.unwrap().to_f64() - q).abs(),
            64.0 * common::eps::<T>() * q.abs(),
        ));
    }
    // Counts pin the value, error, and route X coverage for every function.
    assert!(
        counts
            .iter()
            .all(|&(rows, errors, x)| rows == errors + x && x >= 8 && errors >= 16)
    );
}

#[test]
fn replay_f64_routes_o_x_p() {
    replay::<f64>("../data/uniform_inverse.tsv");
}

#[test]
fn replay_f32_routes_o_x_p() {
    replay::<f32>("../data/uniform_inverse_f32.tsv");
}
