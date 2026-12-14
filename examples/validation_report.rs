//! Replay every fixture and write a deterministic validation report to the first argument.

#[cfg_attr(
    not(test),
    expect(
        unused_imports,
        dead_code,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::print_stderr,
        reason = "shared test helper reused by the validation report example"
    )
)]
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

macro_rules! section_replay {
    ($name:ident, [$($a:ident),*]) => {
        replay!($name, v, [$($a),*], $name(common::section::<T>(v), $($a),*))
    };
}

fn geometry_reports<T: Float>() -> [(&'static str, common::Report); 7] {
    [
        section_replay!(flow_area, [a0]),
        section_replay!(wetted_perimeter, [a0]),
        section_replay!(top_width, [a0]),
        section_replay!(hydraulic_radius, [a0]),
        section_replay!(centroid_depth, [a0]),
        section_replay!(froude_number, [a0, a1, a2]),
        section_replay!(critical_depth, [a0, a1]),
    ]
}

fn flow_reports<T: Float>() -> [(&'static str, common::Report); 10] {
    [
        section_replay!(manning_discharge, [a0, a1, a2, a3]),
        section_replay!(chezy_discharge, [a0, a1, a2]),
        section_replay!(critical_slope, [a0, a1, a2, a3]),
        section_replay!(normal_depth, [a0, a1, a2, a3]),
        section_replay!(chezy_normal_depth, [a0, a1, a2]),
        section_replay!(specific_energy, [a0, a1, a2]),
        section_replay!(alternate_depth, [a0, a1, a2]),
        section_replay!(specific_force, [a0, a1, a2]),
        section_replay!(sequent_depth, [a0, a1, a2]),
        section_replay!(jump_head_loss, [a0, a1, a2]),
    ]
}

fn remaining_reports<T: Float>() -> [(&'static str, common::Report); 10] {
    [
        section_replay!(friction_slope, [a0, a1, a2, a3]),
        section_replay!(gvf_slope, [a0, a1, a2, a3, a4, a5]),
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
        section_replay!(standard_step_depth, [a0, a1, a2, a3, a4, a5, a6]),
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

fn reports<T: Float>() -> impl Iterator<Item = (&'static str, common::Report)> {
    geometry_reports::<T>()
        .into_iter()
        .chain(flow_reports::<T>())
        .chain(remaining_reports::<T>())
}

// Batch names reuse scalar fixture keys; the oracle does not call batch code.
fn batch_reports<T: Float>() -> [(&'static str, common::Report); 2] {
    macro_rules! batch_replay {
        ($batch:ident, $scalar:literal) => {
            (
                stringify!($batch),
                common::replay::<T, _>($scalar, |_, args| {
                    let &[w, h, c, g] = args else {
                        return Err(Error::InvalidInput {
                            name: "args",
                            reason: "wrong fixture argument count",
                        });
                    };
                    let mut out = [Ok(T::ZERO)];
                    ricemath_fluid_channel::$batch(&[w], &[h], &[c], &[g], &mut out).map_err(
                        |_| Error::InvalidInput {
                            name: "batch",
                            reason: "wrong lane count",
                        },
                    )?;
                    out[0]
                }),
            )
        };
    }
    [
        batch_replay!(
            rectangular_weir_discharge_batch,
            "rectangular_weir_discharge"
        ),
        batch_replay!(
            broad_crested_weir_discharge_batch,
            "broad_crested_weir_discharge"
        ),
    ]
}

fn write_report(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "[")?;
    let mut separator = "";
    for ((name, f64_report), (other_name, f32_report)) in reports::<f64>()
        .chain(batch_reports::<f64>())
        .zip(reports::<f32>().chain(batch_reports::<f32>()))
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
    fn report_has_58_entries_and_repeats_exact_bytes() -> io::Result<()> {
        let mut first = Vec::new();
        let mut second = Vec::new();
        write_report(&mut first)?;
        write_report(&mut second)?;
        assert_eq!(first, second);
        let text = String::from_utf8(first).map_err(io::Error::other)?;
        assert_eq!(text.lines().filter(|l| l.starts_with("  {")).count(), 58);
        Ok(())
    }
}
