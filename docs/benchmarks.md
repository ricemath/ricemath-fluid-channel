# Benchmarks of the batch functions

This document shows the cost of the two batch functions.
They are `rectangular_weir_discharge_batch` and `broad_crested_weir_discharge_batch`.

## Result

The SIMD kernel is slower than the scalar kernel on this processor.
The gain is below zero: the SIMD batch takes 1.2 to 1.4 times as long as the scalar batch.
The results have the same bits in all cases.
The `simd` feature is off by default. Leave it off unless your own measure shows a gain.

## Setup

- Processor family: Intel Core, 11th generation (x86-64, AVX2).
- Compiler: rustc 1.100.0 (0ef1bc386 2026-11-09), release profile.
- SIMD kernel: `avx2`.
- Unit: nanoseconds per element, best of five runs. A smaller number is faster.

## Table

| Function | Elements | Loop | Batch scalar | Batch SIMD | SIMD / scalar |
|---|---|---|---|---|---|
| rectangular_weir_discharge | 64 | 12.446 | 12.802 | 16.760 | 1.31 |
| rectangular_weir_discharge | 1000 | 10.540 | 12.636 | 15.769 | 1.25 |
| rectangular_weir_discharge | 100000 | 11.290 | 14.056 | 17.432 | 1.24 |
| broad_crested_weir_discharge | 64 | 11.393 | 13.408 | 18.795 | 1.40 |
| broad_crested_weir_discharge | 1000 | 11.548 | 13.175 | 18.611 | 1.41 |
| broad_crested_weir_discharge | 100000 | 13.298 | 16.315 | 21.175 | 1.30 |

Loop is a loop over the scalar function.
Batch scalar is the batch function without the feature `simd`.
Batch SIMD is the batch function with the feature `simd`.
The loop column comes from the run without the feature.

## Command

Run the program two times. The first line of each run names the kernel.

```sh
cargo bench --offline --locked --bench batch
cargo bench --offline --locked --features simd --bench batch
```

Each result line has four fields: the kind (`loop` or `batch`), the function, the number of elements
and the nanoseconds per element.
Numbers change with the processor and the load. Repeat the measure on your own system.

## Plain scalar calls before uncertain numbers

Measured on source head `907fed3da2771488b16f7b9a68622e7e9fcb0e3b`, with the new
benchmark harness, on 2026-12-23. Compiler: rustc 1.100.1 (20ddd0171 2026-11-25),
release profile, default features, f64, x86-64. No uncertainty code is present.

These three common flow entry points cover forward discharge, flow regime and the
normal-depth inverse. There is no caller-usage telemetry in this repository, so their
selection represents the main scalar workflow rather than a measured usage ranking.

| Scalar function | Nanoseconds per call |
|---|---|
| manning_discharge | 56.847 |
| froude_number | 35.771 |
| normal_depth | 1449.734 |

Run `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`.
The dependency-free harness uses Instant, 100000 calls per run and the best of five
runs. It passes every input and result through black_box. The rectangle has width 3,
depth 1.25, Q 1, Manning n 0.03, slope 0.001, k 1 and g 9.81; each call uses its
named subset of those inputs. Normal depth varies its unknown depth. Timing includes
input checks and result handling, with loop overhead included and no subtraction.
Repeat on the same target and settings when comparing a later implementation.
