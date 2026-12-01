//! Replay every fixture and write a deterministic validation report to the first argument.

#[path = "../tests/common/mod.rs"]
mod common;

use std::fs::File;
use std::io::{self, BufWriter, Write};

use ricemath_fluid_channel::{
    Barrel, Culvert, Error, Float, alternate_depth, broad_crested_weir_discharge, centroid_depth,
    chezy_discharge, chezy_normal_depth, critical_depth, critical_slope, culvert_full_flow_loss,
    culvert_outlet_control_headwater, direct_step_length, flow_area, friction_slope, froude_number,
    gvf_slope, hydraulic_radius, jump_head_loss, manning_discharge, normal_depth,
    rectangular_weir_discharge, rectangular_weir_head, sequent_depth, specific_energy,
    specific_force, standard_step_depth, top_width, v_notch_weir_discharge, wetted_perimeter,
};

// The same barrel variants and numeric conversions as the culvert replay tests.
fn barrel<T: Float>(v: &str) -> Result<Barrel<T>, Error> {
    let mut parts = v.split('/');
    let kind = parts.next().unwrap_or("");
    let d: Vec<T> = parts.map(|p| T::from_f64(common::num(p))).collect();
    match (kind, d.as_slice()) {
        ("circ", &[diameter]) => Ok(Barrel::Circular { diameter }),
        ("box", &[span, rise]) => Ok(Barrel::Box { span, rise }),
        _ => Err(Error::InvalidInput {
            name: "barrel",
            reason: "unknown fixture variant",
        }),
    }
}

fn pipe<T: Float>(barrel: Barrel<T>, length: T, n: T, entrance_loss: T) -> Culvert<T> {
    Culvert {
        barrel,
        length,
        n,
        entrance_loss,
    }
}

fn reports<T: Float>() -> [(&'static str, common::Report); 27] {
    // Slice patterns check the fixture arity without unchecked indexing.
    macro_rules! replay {
        ($name:ident, $v:ident, [$($a:ident),*], $body:expr) => {
            (stringify!($name), common::replay::<T, _>(stringify!($name), |$v, args| {
                let &[$($a),*] = args else {
                    return Err(Error::InvalidInput {
                        name: "args", reason: "wrong fixture argument count",
                    });
                };
                $body
            }))
        };
    }
    [
        replay!(flow_area, v, [a0], flow_area(common::section::<T>(v), a0)),
        replay!(
            wetted_perimeter,
            v,
            [a0],
            wetted_perimeter(common::section::<T>(v), a0)
        ),
        replay!(top_width, v, [a0], top_width(common::section::<T>(v), a0)),
        replay!(
            hydraulic_radius,
            v,
            [a0],
            hydraulic_radius(common::section::<T>(v), a0)
        ),
        replay!(
            centroid_depth,
            v,
            [a0],
            centroid_depth(common::section::<T>(v), a0)
        ),
        replay!(
            froude_number,
            v,
            [a0, a1, a2],
            froude_number(common::section::<T>(v), a0, a1, a2)
        ),
        replay!(
            critical_depth,
            v,
            [a0, a1],
            critical_depth(common::section::<T>(v), a0, a1)
        ),
        replay!(
            manning_discharge,
            v,
            [a0, a1, a2, a3],
            manning_discharge(common::section::<T>(v), a0, a1, a2, a3)
        ),
        replay!(
            chezy_discharge,
            v,
            [a0, a1, a2],
            chezy_discharge(common::section::<T>(v), a0, a1, a2)
        ),
        replay!(
            critical_slope,
            v,
            [a0, a1, a2, a3],
            critical_slope(common::section::<T>(v), a0, a1, a2, a3)
        ),
        replay!(
            normal_depth,
            v,
            [a0, a1, a2, a3],
            normal_depth(common::section::<T>(v), a0, a1, a2, a3)
        ),
        replay!(
            chezy_normal_depth,
            v,
            [a0, a1, a2],
            chezy_normal_depth(common::section::<T>(v), a0, a1, a2)
        ),
        replay!(
            specific_energy,
            v,
            [a0, a1, a2],
            specific_energy(common::section::<T>(v), a0, a1, a2)
        ),
        replay!(
            alternate_depth,
            v,
            [a0, a1, a2],
            alternate_depth(common::section::<T>(v), a0, a1, a2)
        ),
        replay!(
            specific_force,
            v,
            [a0, a1, a2],
            specific_force(common::section::<T>(v), a0, a1, a2)
        ),
        replay!(
            sequent_depth,
            v,
            [a0, a1, a2],
            sequent_depth(common::section::<T>(v), a0, a1, a2)
        ),
        replay!(
            jump_head_loss,
            v,
            [a0, a1, a2],
            jump_head_loss(common::section::<T>(v), a0, a1, a2)
        ),
        replay!(
            friction_slope,
            v,
            [a0, a1, a2, a3],
            friction_slope(common::section::<T>(v), a0, a1, a2, a3)
        ),
        replay!(
            gvf_slope,
            v,
            [a0, a1, a2, a3, a4, a5],
            gvf_slope(common::section::<T>(v), a0, a1, a2, a3, a4, a5)
        ),
        replay!(
            direct_step_length,
            v,
            [a0, a1, a2, a3, a4, a5, a6],
            direct_step_length(
                common::section::<T>(v),
                a0,
                a1,
                a2,
                a3,
                a4,
                [a5, a6],
                common::steps(v)
            )
        ),
        replay!(
            standard_step_depth,
            v,
            [a0, a1, a2, a3, a4, a5, a6],
            standard_step_depth(common::section::<T>(v), a0, a1, a2, a3, a4, a5, a6)
        ),
        replay!(
            rectangular_weir_discharge,
            _v,
            [a0, a1, a2, a3],
            rectangular_weir_discharge(a0, a1, a2, a3)
        ),
        replay!(
            v_notch_weir_discharge,
            _v,
            [a0, a1, a2, a3],
            v_notch_weir_discharge(a0, a1, a2, a3)
        ),
        replay!(
            broad_crested_weir_discharge,
            _v,
            [a0, a1, a2, a3],
            broad_crested_weir_discharge(a0, a1, a2, a3)
        ),
        replay!(
            rectangular_weir_head,
            _v,
            [a0, a1, a2, a3],
            rectangular_weir_head(a0, a1, a2, a3)
        ),
        replay!(
            culvert_full_flow_loss,
            v,
            [a0, a1, a2, a3, a4, a5],
            culvert_full_flow_loss(pipe(barrel(v)?, a1, a2, a3), a0, a4, a5)
        ),
        replay!(
            culvert_outlet_control_headwater,
            v,
            [a0, a1, a2, a3, a4, a5, a6, a7],
            culvert_outlet_control_headwater(pipe(barrel(v)?, a1, a2, a3), a0, a4, a5, a6, a7)
        ),
    ]
}

fn write_report(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "[")?;
    let mut separator = "";
    for ((name, f64_report), (other_name, f32_report)) in
        reports::<f64>().into_iter().zip(reports::<f32>())
    {
        assert_eq!(name, other_name);
        for (kind, report) in [("f64", f64_report), ("f32", f32_report)] {
            write!(
                out,
                "{separator}  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
                report.rows, report.error_rows, report.x_rows, report.worst
            )?;
            separator = ",\n";
        }
    }
    writeln!(out, "\n]")
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected an output path"))?;
    let mut out = BufWriter::new(File::create(path)?);
    write_report(&mut out)?;
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_counts<T: Float>() {
        let table = common::Table::read::<T>();
        let function = table.col("function");
        let error = table.col("error");
        let x = table.col("x");
        let mut total = 0;
        for (name, report) in reports::<T>() {
            let rows: Vec<_> = table.rows.iter().filter(|r| r[function] == name).collect();
            assert_eq!(report.rows, rows.len(), "{name}");
            assert_eq!(
                report.error_rows,
                rows.iter().filter(|r| r[error] != "-").count()
            );
            assert_eq!(
                report.x_rows,
                rows.iter()
                    .filter(|r| r[error] == "-" && r[x] != "-")
                    .count()
            );
            assert!(report.worst.is_finite());
            total += report.rows;
        }
        assert_eq!(total, table.rows.len());
        assert_eq!(total, 2342);
    }

    #[test]
    fn report_counts_match_both_fixture_files() {
        check_counts::<f64>();
        check_counts::<f32>();
    }

    #[test]
    fn report_has_54_entries_and_repeats_exact_bytes() -> io::Result<()> {
        let mut first = Vec::new();
        let mut second = Vec::new();
        write_report(&mut first)?;
        write_report(&mut second)?;
        assert_eq!(first, second);
        let text = String::from_utf8(first).map_err(io::Error::other)?;
        assert_eq!(text.lines().filter(|l| l.starts_with("  {")).count(), 54);
        Ok(())
    }
}
