//! Dependency-free timings of three common scalar flow calls; see docs/benchmarks.md.
use core::hint::black_box;
use ricemath_fluid_channel::{Section, froude_number, manning_discharge, normal_depth};
use std::io::{self, Write};
use std::time::Instant;

fn measure(mut work: impl FnMut()) -> f64 {
    let mut best = f64::INFINITY;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..100_000 {
            work();
        }
        best = best.min(start.elapsed().as_secs_f64() * 10_000.0);
    }
    best
}

fn main() -> io::Result<()> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let measures = [
        (
            "manning_discharge",
            measure(|| {
                let _ = black_box(manning_discharge(
                    black_box(section),
                    black_box(1.25),
                    black_box(0.03),
                    black_box(0.001),
                    black_box(1.0),
                ));
            }),
        ),
        (
            "froude_number",
            measure(|| {
                let _ = black_box(froude_number(
                    black_box(section),
                    black_box(1.25),
                    black_box(1.0),
                    black_box(9.81),
                ));
            }),
        ),
        (
            "normal_depth",
            measure(|| {
                let _ = black_box(normal_depth(
                    black_box(section),
                    black_box(1.0),
                    black_box(0.03),
                    black_box(0.001),
                    black_box(1.0),
                ));
            }),
        ),
    ];
    let mut output = io::BufWriter::new(io::stdout().lock());
    for (name, ns) in measures {
        writeln!(output, "{name} {ns:.3} ns/call")?;
    }
    Ok(())
}
