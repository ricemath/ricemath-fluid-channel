//! Native reference stream for language binding fixture replays.
use core::error::Error;
use ricemath_fluid_channel::Float;
use ricemath_fluid_channel_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

macro_rules! fixtures {
    ($($name:literal),*) => { [$(($name, include_str!(concat!("../../tests/", $name)))),*] };
}
const FILES: [(&str, &str); 14] = fixtures!(
    "fixtures/values.tsv",
    "fixtures/values_f32.tsv",
    "data/culvert_inverse.tsv",
    "data/culvert_inverse_f32.tsv",
    "data/energy_curve.tsv",
    "data/energy_curve_f32.tsv",
    "data/profile_class.tsv",
    "data/profile_class_f32.tsv",
    "data/step_profile.tsv",
    "data/step_profile_f32.tsv",
    "data/uniform_inverse.tsv",
    "data/uniform_inverse_f32.tsv",
    "data/weir_heads.tsv",
    "data/weir_heads_f32.tsv"
);
fn number(s: &str) -> Result<f64, Box<dyn Error>> {
    Ok(s.parse()?)
}
fn bits(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn arguments<T: Float>(id: u32, variant: &str, a: &[f64]) -> Result<Vec<f64>, Box<dyn Error>> {
    let (shape, steps) = variant.split_once('@').unwrap_or((variant, "0"));
    let mut parts = shape.split('/');
    let kind = parts.next().ok_or("missing shape")?;
    let dims = parts.map(number).collect::<Result<Vec<_>, _>>()?;
    let x = dims.first().copied().unwrap_or(0.0);
    let y = dims.get(1).copied().unwrap_or(0.0);
    if matches!(id, 9 | 10 | 27 | 28) {
        let [q, length, n, entrance, rest @ ..] = a else {
            return Err("culvert arguments".into());
        };
        let mut flat = match kind {
            "circ" => vec![x, 0.0, 0.0],
            "box" => vec![0.0, x, y],
            _ => return Err("culvert shape".into()),
        };
        flat.extend([
            *length,
            *n,
            *entrance,
            f64::from(u8::from(kind == "box")),
            *q,
        ]);
        flat.extend(rest);
        return Ok(flat);
    }
    if matches!(id, 23..=26 | 37..=39) {
        return Ok(a.to_vec());
    }
    let mut flat = match kind {
        "rect" => vec![x, 0.0, 0.0, 0.0, 0.0],
        "trap" => vec![0.0, x, y, 0.0, 1.0],
        "tri" => vec![0.0, 0.0, x, 0.0, 2.0],
        "circ" => vec![0.0, 0.0, 0.0, x, 3.0],
        _ => return Err("section shape".into()),
    };
    if id == 33 {
        let [q, n, slope, k, g, depth, h, count] = a else {
            return Err("profile arguments".into());
        };
        let mut stations = Vec::new();
        let mut i = T::ZERO;
        while i < T::from_f64(*count) {
            i = i + T::ONE;
            stations.push((T::from_f64(*h) * i).to_f64());
        }
        flat.extend([
            *q,
            *n,
            *slope,
            *k,
            *g,
            *depth,
            f64::from(u32::try_from(stations.len())?),
        ]);
        flat.extend(&stations);
        flat.extend(core::iter::repeat_n(0.0, stations.len()));
    } else {
        flat.extend(a);
        if id == 8 {
            flat.push(number(steps)?);
        }
    }
    Ok(flat)
}
fn replay<T: Float>(
    file: &str,
    text: &str,
    output: &mut impl Write,
) -> Result<usize, Box<dyn Error>> {
    let mut lines = text
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty());
    let columns: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
    let mut count = 0;
    for (index, line) in lines.enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != columns.len() {
            return Err(format!("{file}:{index}: bad row").into());
        }
        let get = |name| get_name(&columns, &fields, name);
        let name = get("function")?;
        let id = u32::try_from(
            FUNCTION_NAMES
                .iter()
                .position(|n| n.to_bytes() == name.as_bytes())
                .ok_or("unknown function")?,
        )?;
        let a = (1..=8)
            .map(|i| get_name(&columns, &fields, &format!("a{i}")))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|s| *s != "-")
            .map(number)
            .collect::<Result<Vec<_>, _>>()?;
        let args = arguments::<T>(id, get("variant")?, &a)?;
        let mut out = Vec::new();
        let (status, field) = match call::<T>(id, &args, &mut out) {
            Ok(()) => (0, String::from("-")),
            Err(Fault::Core(fault)) => {
                let d = fault.detail();
                let field: String = d
                    .field
                    .iter()
                    .map(|c| c.to_ne_bytes()[0])
                    .take_while(|c| *c != 0)
                    .map(char::from)
                    .collect();
                (d.code, if field.is_empty() { "-".into() } else { field })
            }
            Err(Fault::Detail(d)) => {
                return Err(format!("{file}:{index}: {name}: uncertainty fault {}", d.code).into());
            }
            Err(Fault::BadCall(reason)) => {
                return Err(format!("{file}:{index}: {name}: BadCall: {reason}").into());
            }
        };
        let expected = get("error")?;
        let (kind, expected_field) = expected.split_once(':').unwrap_or((expected, ""));
        let expected_kind = match kind {
            "-" => 0,
            "InvalidInput" => 1,
            "OutOfRange" => 2,
            "NoValue" => 3,
            "NoConvergence" => 4,
            _ => return Err(format!("unknown error: {expected}").into()),
        };
        if status % 256 != expected_kind || (!expected_field.is_empty() && field != expected_field)
        {
            return Err(format!(
                "{file}:{index}: {name}: expected {expected}, got {status} {field}"
            )
            .into());
        }
        let precision = if T::MANTISSA_DIGITS == 53 {
            "f64"
        } else {
            "f32"
        };
        writeln!(
            output,
            "R\t{precision}\t{id}\t{file}:{index}\t{}\t{}\t{status}\t{field}",
            bits(&args),
            bits(&out)
        )?;
        count += 1;
    }
    Ok(count)
}
fn get_name<'a>(
    columns: &[&str],
    fields: &[&'a str],
    name: &str,
) -> Result<&'a str, Box<dyn Error>> {
    let index = columns
        .iter()
        .position(|c| *c == name)
        .ok_or("missing argument column")?;
    Ok(fields.get(index).copied().ok_or("missing argument")?)
}
fn main() -> Result<(), Box<dyn Error>> {
    let mut output = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    for (file, text) in FILES {
        count += if file.contains("_f32") {
            replay::<f32>(file, text, &mut output)?
        } else {
            replay::<f64>(file, text, &mut output)?
        };
    }
    writeln!(output, "END {count}")?;
    Ok(())
}
