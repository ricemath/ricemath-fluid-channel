//! Replay every fixture and write a deterministic validation report to the first argument.

use std::fs::File;
use std::io::{self, BufWriter, Write};

use ricemath_fluid_channel::culvert::{
    culvert_full_flow_discharge, culvert_outlet_control_discharge,
};
use ricemath_fluid_channel::energy::{
    energy_discharge, max_discharge_at_energy, minimum_specific_energy,
};
use ricemath_fluid_channel::gvf::profile_class;
use ricemath_fluid_channel::step::{Reach, standard_step_profile};
use ricemath_fluid_channel::uniform::{
    chezy_coefficient, manning_roughness, mean_boundary_shear_stress,
};
use ricemath_fluid_channel::weir::{
    trapezoidal_weir_discharge, trapezoidal_weir_head, v_notch_weir_head,
};
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, Float, alternate_depth, broad_crested_weir_discharge, centroid_depth,
    chezy_discharge, chezy_normal_depth, critical_depth, critical_slope, culvert_full_flow_loss,
    culvert_outlet_control_headwater, direct_step_length, flow_area, friction_slope, froude_number,
    gvf_slope, hydraulic_radius, jump_head_loss, manning_discharge, normal_depth,
    rectangular_weir_discharge, rectangular_weir_head, sequent_depth, specific_energy,
    specific_force, standard_step_depth, top_width, v_notch_weir_discharge, wetted_perimeter,
};

mod common {
    use std::collections::HashMap;
    use std::fs;
    use std::io;
    use std::path::PathBuf;

    use ricemath_fluid_channel::{Error, Float, Section};

    const ARGS: [&str; 8] = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"];

    pub(super) struct Table {
        name: String,
        columns: Vec<String>,
        pub(super) rows: Vec<Vec<String>>,
    }

    impl Table {
        pub(super) fn read<T: Float>() -> io::Result<Self> {
            if T::MANTISSA_DIGITS == 53 {
                Self::read_file("values.tsv")
            } else {
                Self::read_file("values_f32.tsv")
            }
        }

        fn read_file(name: &str) -> io::Result<Self> {
            let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
                .iter()
                .collect();
            let text = fs::read_to_string(&path)?;
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let header = lines.next().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{name}: no column line"),
                )
            })?;
            let columns: Vec<String> = header.split('\t').map(str::to_string).collect();
            let mut rows = Vec::new();
            for line in lines {
                let fields: Vec<String> = line.split('\t').map(str::to_string).collect();
                if fields.len() != columns.len() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{name}: bad row {line:?}"),
                    ));
                }
                rows.push(fields);
            }
            Ok(Self {
                name: name.to_string(),
                columns,
                rows,
            })
        }

        pub(super) fn col(&self, column: &str) -> io::Result<usize> {
            self.columns
                .iter()
                .position(|c| c == column)
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{}: no column {column}", self.name),
                    )
                })
        }

        fn cell<'a>(&self, row: &'a [String], col: usize) -> io::Result<&'a str> {
            row.get(col).map(String::as_str).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}: missing column {col}", self.name),
                )
            })
        }
    }

    pub(super) fn num(field: &str) -> Result<f64, Error> {
        field.parse().map_err(|_| Error::InvalidInput {
            name: "fixture",
            reason: "bad number",
        })
    }

    fn opt(field: &str) -> io::Result<Option<f64>> {
        if field == "-" {
            Ok(None)
        } else {
            num(field).map(Some).map_err(io::Error::other)
        }
    }

    fn within(err: f64, bound: f64) -> bool {
        err <= bound
    }

    fn eps<T: Float>() -> f64 {
        T::EPSILON.to_f64()
    }

    fn args<T: Float>(table: &Table, row: &[String]) -> io::Result<Vec<T>> {
        let mut out = Vec::new();
        for column in ARGS {
            let col = table.col(column)?;
            if let Some(value) = opt(table.cell(row, col)?)? {
                out.push(T::from_f64(value));
            }
        }
        Ok(out)
    }

    pub(super) fn section<T: Float>(variant: &str) -> Result<Section<T>, Error> {
        let body = variant.split('@').next().unwrap_or(variant);
        let mut parts = body.split('/');
        let kind = parts.next().unwrap_or("");
        let d: Vec<T> = parts
            .map(|p| num(p).map(T::from_f64))
            .collect::<Result<_, _>>()?;
        match (kind, d.as_slice()) {
            ("rect", &[width]) => Ok(Section::Rectangular { width }),
            ("trap", &[bottom_width, side_slope]) => Ok(Section::Trapezoidal {
                bottom_width,
                side_slope,
            }),
            ("tri", &[side_slope]) => Ok(Section::Triangular { side_slope }),
            ("circ", &[diameter]) => Ok(Section::Circular { diameter }),
            _ => Err(Error::InvalidInput {
                name: "section",
                reason: "unknown fixture variant",
            }),
        }
    }

    pub(super) fn steps(variant: &str) -> Result<u32, Error> {
        let text = variant.split('@').nth(1).ok_or(Error::InvalidInput {
            name: "steps",
            reason: "missing @ in fixture variant",
        })?;
        text.parse().map_err(|_| Error::InvalidInput {
            name: "steps",
            reason: "bad steps in fixture variant",
        })
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub(super) struct Report {
        pub(super) rows: usize,
        pub(super) error_rows: usize,
        pub(super) x_rows: usize,
        pub(super) worst: f64,
    }

    fn is_error<T: Float>(error: &str, got: &Result<T, Error>) -> bool {
        if let Some(want) = error.strip_prefix("InvalidInput:") {
            matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want)
        } else if let Some(want) = error.strip_prefix("OutOfRange:") {
            matches!(got, Err(Error::OutOfRange { name, .. }) if *name == want)
        } else {
            error == "NoValue" && matches!(got, Err(Error::NoValue { .. }))
        }
    }

    struct Replay {
        report: Report,
        failures: Vec<String>,
        last: HashMap<String, (f64, f64)>,
    }

    impl Replay {
        fn check_mono(
            &mut self,
            table: &Table,
            row: &[String],
            at: &str,
            y: f64,
            bound: f64,
        ) -> io::Result<()> {
            let mono = table.cell(row, table.col("mono")?)?;
            if mono == "up" || mono == "down" {
                let variant = table.cell(row, table.col("variant")?)?;
                let tail = row.get(3..10).ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{}: short row for mono key", table.name),
                    )
                })?;
                let key = [variant, &tail.join(" ")].join("|");
                if let Some(&(py, pb)) = self.last.get(&key) {
                    let step = if mono == "up" { py - y } else { y - py };
                    if !within(step, 2.0 * bound.max(pb)) {
                        self.failures
                            .push(format!("{at}: route P: not {mono}: {py:e} then {y:e}"));
                    }
                }
                self.last.insert(key, (y, bound));
            }
            Ok(())
        }

        fn value_row<T: Float>(
            &mut self,
            table: &Table,
            row: &[String],
            at: &str,
            y: f64,
        ) -> io::Result<()> {
            let o = num(table.cell(row, table.col("o")?)?).map_err(io::Error::other)?;
            let scale = num(table.cell(row, table.col("scale")?)?).map_err(io::Error::other)?;
            let k = num(table.cell(row, table.col("k")?)?).map_err(io::Error::other)?;
            let unit = eps::<T>() * scale;
            let bound = k * unit;
            if unit > 0.0 {
                self.report.worst = self.report.worst.max((y - o).abs() / unit);
            }
            if !within((y - o).abs(), bound) {
                self.failures.push(format!(
                    "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
                    (y - o).abs()
                ));
            }
            if let Some(x) = opt(table.cell(row, table.col("x")?)?)? {
                self.report.x_rows += 1;
                if !within((y - x).abs(), bound + (x - o).abs()) {
                    self.failures
                        .push(format!("{at}: route X: got {y:e}, route X {x:e}"));
                }
            }
            self.check_mono(table, row, at, y, bound)
        }
    }

    pub(super) fn replay<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
        function: &str,
        f: F,
    ) -> io::Result<Report> {
        replay_table(&Table::read::<T>()?, function, f)
    }

    /// Replays a data file of `tests/data/` (f64 file, f32 file) in the same way.
    pub(super) fn replay_data<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
        files: [&str; 2],
        function: &str,
        f: F,
    ) -> io::Result<Report> {
        let name = if T::MANTISSA_DIGITS == 53 {
            files[0]
        } else {
            files[1]
        };
        replay_table(&Table::read_file(&format!("../data/{name}"))?, function, f)
    }

    fn replay_table<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
        table: &Table,
        function: &str,
        f: F,
    ) -> io::Result<Report> {
        let (cf, cv, ce) = (
            table.col("function")?,
            table.col("variant")?,
            table.col("error")?,
        );
        let mut state = Replay {
            report: Report::default(),
            failures: Vec::new(),
            last: HashMap::new(),
        };
        for row in &table.rows {
            if table.cell(row, cf)? != function {
                continue;
            }
            state.report.rows += 1;
            let variant = table.cell(row, cv)?;
            let row_args = args::<T>(table, row)?;
            let at = format!(
                "{} {function} variant={variant} args={:?}",
                table.name,
                row_args.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
            );
            let got = f(variant, &row_args);
            let error = table.cell(row, ce)?;
            if error != "-" {
                state.report.error_rows += 1;
                if !is_error(error, &got) {
                    state
                        .failures
                        .push(format!("{at}: expected {error}, got {got:?}"));
                }
                continue;
            }
            match got {
                Ok(y) => state.value_row::<T>(table, row, &at, y.to_f64())?,
                Err(err) => state
                    .failures
                    .push(format!("{at}: expected a value, got the error {err:?}")),
            }
        }
        if state.report.rows == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: no rows of {function}", table.name),
            ));
        }
        if !state.failures.is_empty() {
            return Err(io::Error::other(format!(
                "{}: {} failed rows:\n{}",
                table.name,
                state.failures.len(),
                state.failures.join("\n")
            )));
        }
        Ok(state.report)
    }
}

// The same barrel variants and numeric conversions as the culvert replay tests.
fn barrel<T: Float>(v: &str) -> Result<Barrel<T>, Error> {
    let mut parts = v.split('/');
    let kind = parts.next().unwrap_or("");
    let d: Vec<T> = parts
        .map(|p| common::num(p).map(T::from_f64))
        .collect::<Result<_, _>>()?;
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
        })?)
    };
}

macro_rules! data_replay {
    ($file:literal, $name:ident, $v:ident, [$($a:ident),*], $body:expr) => {
        (stringify!($name), common::replay_data::<T, _>(
            [concat!($file, ".tsv"), concat!($file, "_f32.tsv")],
            stringify!($name),
            |$v, args| {
                let &[$($a),*] = args else {
                    return Err(Error::InvalidInput {
                        name: "args", reason: "wrong fixture argument count",
                    });
                };
                $body
            },
        )?)
    };
}

macro_rules! section_replay {
    ($name:ident, [$($a:ident),*]) => {
        replay!($name, v, [$($a),*], $name(common::section::<T>(v)?, $($a),*))
    };
}

fn geometry_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 7]> {
    Ok([
        section_replay!(flow_area, [a0]),
        section_replay!(wetted_perimeter, [a0]),
        section_replay!(top_width, [a0]),
        section_replay!(hydraulic_radius, [a0]),
        section_replay!(centroid_depth, [a0]),
        section_replay!(froude_number, [a0, a1, a2]),
        section_replay!(critical_depth, [a0, a1]),
    ])
}

fn flow_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 10]> {
    Ok([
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
    ])
}

fn remaining_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 10]> {
    Ok([
        section_replay!(friction_slope, [a0, a1, a2, a3]),
        section_replay!(gvf_slope, [a0, a1, a2, a3, a4, a5]),
        replay!(
            direct_step_length,
            v,
            [a0, a1, a2, a3, a4, a5, a6],
            direct_step_length(
                common::section::<T>(v)?,
                a0,
                a1,
                a2,
                a3,
                a4,
                [a5, a6],
                common::steps(v)?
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
    ])
}

fn data_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 7]> {
    Ok([
        data_replay!(
            "culvert_inverse",
            culvert_full_flow_discharge,
            v,
            [a0, a1, a2, a3, a4, a5],
            culvert_full_flow_discharge(pipe(barrel(v)?, a1, a2, a3), a0, a4, a5)
        ),
        data_replay!(
            "culvert_inverse",
            culvert_outlet_control_discharge,
            v,
            [a0, a1, a2, a3, a4, a5, a6, a7],
            culvert_outlet_control_discharge(pipe(barrel(v)?, a1, a2, a3), a0, a4, a5, a6, a7)
        ),
        data_replay!(
            "energy_curve",
            energy_discharge,
            v,
            [a0, a1, a2],
            energy_discharge(common::section::<T>(v)?, a0, a1, a2)
        ),
        data_replay!(
            "energy_curve",
            max_discharge_at_energy,
            v,
            [a0, a1],
            max_discharge_at_energy(common::section::<T>(v)?, a0, a1)
        ),
        data_replay!(
            "energy_curve",
            minimum_specific_energy,
            v,
            [a0, a1],
            minimum_specific_energy(common::section::<T>(v)?, a0, a1)
        ),
        data_replay!(
            "profile_class",
            profile_class,
            v,
            [a0, a1, a2, a3, a4, a5],
            profile_class(common::section::<T>(v)?, a0, a1, a2, a3, a4, a5)
                .map(|p| T::from_f64(f64::from(p as u8 + 1)))
        ),
        data_replay!(
            "step_profile",
            standard_step_profile,
            v,
            [a0, a1, a2, a3, a4, a5, a6, a7],
            {
                let reach = Reach {
                    discharge: a0,
                    n: a1,
                    slope: a2,
                    k: a3,
                    g: a4,
                };
                let mut stations = Vec::new();
                let mut i = T::ZERO;
                while i < a7 {
                    i = i + T::ONE;
                    stations.push(a6 * i);
                }
                let mut depths = vec![T::ZERO; stations.len()];
                standard_step_profile(common::section::<T>(v)?, reach, a5, &stations, &mut depths)?;
                Ok(depths.last().copied().unwrap_or(T::ZERO))
            }
        ),
    ])
}

fn data_reports_more<T: Float>() -> io::Result<[(&'static str, common::Report); 6]> {
    Ok([
        data_replay!(
            "uniform_inverse",
            chezy_coefficient,
            v,
            [a0, a1, a2],
            chezy_coefficient(common::section::<T>(v)?, a0, a1, a2)
        ),
        data_replay!(
            "uniform_inverse",
            manning_roughness,
            v,
            [a0, a1, a2, a3],
            manning_roughness(common::section::<T>(v)?, a0, a1, a2, a3)
        ),
        data_replay!(
            "uniform_inverse",
            mean_boundary_shear_stress,
            v,
            [a0, a1, a2, a3],
            mean_boundary_shear_stress(common::section::<T>(v)?, a0, a1, a2, a3)
        ),
        data_replay!(
            "weir_heads",
            trapezoidal_weir_discharge,
            _v,
            [a0, a1, a2, a3, a4],
            trapezoidal_weir_discharge(a0, a1, a2, a3, a4)
        ),
        data_replay!(
            "weir_heads",
            trapezoidal_weir_head,
            _v,
            [a0, a1, a2, a3, a4],
            trapezoidal_weir_head(a0, a1, a2, a3, a4)
        ),
        data_replay!(
            "weir_heads",
            v_notch_weir_head,
            _v,
            [a0, a1, a2, a3],
            v_notch_weir_head(a0, a1, a2, a3)
        ),
    ])
}

fn reports<T: Float>() -> io::Result<impl Iterator<Item = (&'static str, common::Report)>> {
    Ok(geometry_reports::<T>()?
        .into_iter()
        .chain(flow_reports::<T>()?)
        .chain(remaining_reports::<T>()?))
}

fn batch_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 2]> {
    macro_rules! batch_replay {
        ($batch:ident, $scalar:ident) => {{
            let (_, report) = replay!($scalar, _v, [w, h, c, g], {
                let mut out = [Ok(T::ZERO)];
                ricemath_fluid_channel::$batch(&[w], &[h], &[c], &[g], &mut out).map_err(|_| {
                    Error::InvalidInput {
                        name: "batch",
                        reason: "wrong lane count",
                    }
                })?;
                out[0]
            });
            (stringify!($batch), report)
        }};
    }
    Ok([
        batch_replay!(rectangular_weir_discharge_batch, rectangular_weir_discharge),
        batch_replay!(
            broad_crested_weir_discharge_batch,
            broad_crested_weir_discharge
        ),
    ])
}

fn write_report(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "[")?;
    let mut separator = "";
    for ((name, f64_report), (other_name, f32_report)) in reports::<f64>()?
        .chain(batch_reports::<f64>()?)
        .chain(data_reports::<f64>()?)
        .chain(data_reports_more::<f64>()?)
        .zip(
            reports::<f32>()?
                .chain(batch_reports::<f32>()?)
                .chain(data_reports::<f32>()?)
                .chain(data_reports_more::<f32>()?),
        )
    {
        if name != other_name {
            return Err(io::Error::other(format!(
                "report order mismatch: {name} vs {other_name}"
            )));
        }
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

    fn check_counts<T: Float>() -> io::Result<()> {
        let table = common::Table::read::<T>()?;
        let function = table.col("function")?;
        let error = table.col("error")?;
        let x = table.col("x")?;
        let mut total = 0;
        for (name, report) in reports::<T>()? {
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
        Ok(())
    }

    #[test]
    fn report_counts_match_both_fixture_files() -> io::Result<()> {
        check_counts::<f64>()?;
        check_counts::<f32>()
    }

    #[test]
    fn report_has_84_entries_and_repeats_exact_bytes() -> io::Result<()> {
        let mut first = Vec::new();
        let mut second = Vec::new();
        write_report(&mut first)?;
        write_report(&mut second)?;
        assert_eq!(first, second);
        let text = String::from_utf8(first).map_err(io::Error::other)?;
        assert_eq!(text.lines().filter(|l| l.starts_with("  {")).count(), 84);
        Ok(())
    }
}
