//! Discharge inverses: independent O/X replay and forward round trips (P).
mod common;

use ricemath_fluid_channel::Float;
use ricemath_fluid_channel::culvert::{
    Barrel, Culvert, culvert_full_flow_discharge, culvert_full_flow_loss,
    culvert_outlet_control_discharge, culvert_outlet_control_headwater,
};

fn pipe<T: Float>(variant: &str, a: &[T]) -> Culvert<T> {
    let d: Vec<T> = variant
        .split('/')
        .skip(1)
        .map(|v| T::from_f64(common::num(v)))
        .collect();
    Culvert {
        barrel: if variant.starts_with("circ/") {
            Barrel::Circular { diameter: d[0] }
        } else {
            Barrel::Box {
                span: d[0],
                rise: d[1],
            }
        },
        length: a[1],
        n: a[2],
        entrance_loss: a[3],
    }
}

fn replay<T: Float>(file: &str) {
    let table = common::Table::read_file(file);
    let mut counts = [(0, 0, 0); 2];
    let mut previous = None;
    for row in &table.rows {
        let name = &row[table.col("function")];
        let index = match name.as_str() {
            "culvert_full_flow_discharge" => 0,
            "culvert_outlet_control_discharge" => 1,
            _ => panic!("unknown function {name}"),
        };
        let a = common::args::<T>(&table, row);
        let variant = &row[table.col("variant")];
        let c = pipe(variant, &a);
        let got = if index == 0 {
            culvert_full_flow_discharge(c, a[0], a[4], a[5])
        } else {
            culvert_outlet_control_discharge(c, a[0], a[4], a[5], a[6], a[7])
        };
        counts[index].0 += 1;
        let error = &row[table.col("error")];
        if error != "-" {
            counts[index].1 += 1;
            assert!(common::is_error(error, &got), "{row:?}: {got:?}");
            continue;
        }
        let q = got.unwrap();
        let o = common::num(&row[table.col("o")]);
        let k = common::num(&row[table.col("k")]);
        let bound = k * common::eps::<T>() * common::num(&row[table.col("scale")]);
        assert!(
            common::within((q.to_f64() - o).abs(), bound),
            "O: {row:?}: {q:?}"
        );
        let x = common::num(&row[table.col("x")]);
        counts[index].2 += 1;
        assert!(common::within(
            (q.to_f64() - x).abs(),
            bound + (x - o).abs()
        ));
        let loss = culvert_full_flow_loss(c, q, a[4], a[5]).unwrap();
        let head = if index == 0 {
            loss
        } else {
            culvert_outlet_control_headwater(c, q, a[4], a[5], a[6], a[7]).unwrap()
        };
        assert!(
            common::within(
                (head.to_f64() - a[0].to_f64()).abs(),
                8.0 * k * common::eps::<T>() * (loss.to_f64().abs() + head.to_f64().abs()),
            ),
            "P: {row:?}"
        );
        if index == 0 && a[0] == T::ZERO {
            assert_eq!(q, T::ZERO);
        }
        if let Some((old_index, old_variant, old_head, old_q)) = previous {
            if old_index == index && old_variant == variant && a[0] > old_head {
                assert!(q > old_q, "discharge must rise with head");
            }
        }
        previous = Some((index, variant, a[0], q));
    }
    assert_eq!(counts, [(12, 4, 8); 2]);
}

#[test]
fn replay_f64_routes_o_x_p() {
    replay::<f64>("../data/culvert_inverse.tsv");
}

#[test]
fn replay_f32_routes_o_x_p() {
    replay::<f32>("../data/culvert_inverse_f32.tsv");
}
