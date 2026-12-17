//! Benchmark of the batch weir functions. It uses no dependency and prints one line per measure:
//! `<kind> <function> <elements> <nanoseconds per element>`.
//! The kind `loop` is a loop over the scalar function. The kind `batch` is the batch function.
//! The batch kernel is `scalar` by default and `avx2` or `neon` with `--features simd`.

use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_fluid_channel::{
    Error, batch_kernel, broad_crested_weir_discharge, broad_crested_weir_discharge_batch,
    rectangular_weir_discharge, rectangular_weir_discharge_batch,
};

type Scalar = fn(f64, f64, f64, f64) -> Result<f64, Error>;
type Batch = fn(
    &[f64],
    &[f64],
    &[f64],
    &[f64],
    &mut [Result<f64, Error>],
) -> Result<(), ricemath_fluid_channel::BatchError>;

/// Time `work` and return the best of five runs, in nanoseconds per element.
fn measure(elements: usize, mut work: impl FnMut()) -> f64 {
    // About two million element operations per run, at least one call.
    let calls = (2_000_000 / elements).max(1);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..calls {
            work();
        }
        let seconds = start.elapsed().as_secs_f64();
        best = best
            .min(seconds * 1e9 / f64::from(u32::try_from(calls * elements).unwrap_or(u32::MAX)));
    }
    best
}

fn main() {
    let mut out = std::io::stdout().lock();
    let functions: [(&str, Scalar, Batch); 2] = [
        (
            "rectangular_weir_discharge",
            rectangular_weir_discharge,
            rectangular_weir_discharge_batch,
        ),
        (
            "broad_crested_weir_discharge",
            broad_crested_weir_discharge,
            broad_crested_weir_discharge_batch,
        ),
    ];
    let _ = writeln!(out, "kernel {}", batch_kernel());
    for (name, scalar, batch) in functions {
        for elements in [64_usize, 1_000, 100_000] {
            let ramp = |base: f64, step: f64| -> Vec<f64> {
                (0..elements)
                    .map(|i| base + step * f64::from(u8::try_from(i % 97).unwrap_or(0)))
                    .collect()
            };
            let (width, head) = (ramp(1.0, 0.05), ramp(0.1, 0.01));
            let (cd, g) = (ramp(0.55, 0.002), vec![9.81; elements]);
            let mut output = vec![Ok(0.0); elements];
            let looped = measure(elements, || {
                for i in 0..elements {
                    if let (Some(&w), Some(&h), Some(&c), Some(&gv), Some(slot)) = (
                        width.get(i),
                        head.get(i),
                        cd.get(i),
                        g.get(i),
                        output.get_mut(i),
                    ) {
                        *slot = scalar(black_box(w), h, c, gv);
                    }
                }
                black_box(&output);
            });
            let batched = measure(elements, || {
                let _ = batch(black_box(&width), &head, &cd, &g, &mut output);
                black_box(&output);
            });
            let _ = writeln!(out, "loop {name} {elements} {looped:.3}");
            let _ = writeln!(out, "batch {name} {elements} {batched:.3}");
        }
    }
}
