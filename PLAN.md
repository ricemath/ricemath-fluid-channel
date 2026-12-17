# PLAN: ricemath-fluid-channel

Status 2026-12-01: all rows of release 0.1 are done. Version 0.1.0 is ready for the owner;
the owner publishes. Nothing is published on crates.io; `publish = false` remains in place.
Plan source: the owner's `ricemathplan` directory (domains/fluid-fluids-aero.md row FLUID-4;
08-owner-decisions.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate (the plan row's note: "Real gap in both languages; civil engineers")

1. No Rust crate and no maintained Python library covers open-channel hydraulics (plan row and
   its scan); engineers use spreadsheets and one-off scripts.
2. `no_std`, no allocation and `f32`: the relations run in loggers and flow meters at weirs and flumes.
3. Fixtures from an mpmath oracle with an independent second route, and an `f32` file with its own bounds.
4. Pure mechanics only (owner gate D13 / R4-7): energy, momentum and Manning/Chezy friction. No
   design-code factors, clauses or tables; roughness and weir coefficients are caller inputs.
5. Bindings (C, WebAssembly, Python) and calculators can follow on a checked 0.1 core.

## Scope of release 0.1

Open-channel flow for `f32` and `f64`, sections rectangle, symmetric trapezoid, triangle and
circle (part full):

- Geometry: flow area, wetted perimeter, top width, hydraulic radius, centroid depth (seed).
- Critical flow: Froude number and critical depth (seed).
- Uniform flow: Manning and Chezy discharge, critical slope; normal depth (Manning, Chezy).
- Specific energy and the alternate depth; specific force, the sequent depth of a hydraulic jump
  and its energy loss.
- Gradually varied flow: friction slope, `dy/dx`, the direct step length with a stated number of
  steps, one standard step.
- Weirs (sharp-crested rectangular and V-notch, broad-crested) with a caller coefficient, and the
  head of a rectangular weir.
- Culverts under outlet control with a full barrel (circle or box): the barrel loss and the
  headwater depth.
- Added after the seed, each with its own spec in `spec/`: the minimum specific energy and the
  discharge at a given energy, the roughness and Chezy C inverses, the trapezoidal weir and the
  weir heads, the discharge at a given headwater, profile classification (M1 to S3) and the
  reach profile by standard steps. The 16 specs in `spec/` list 40 public functions; the fixture
  files cover 27 of them (C7).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math
through `libm`; `no_std` with the default feature `std`; no allocation; no unsafe code;
`publish = false` until the owner publishes; dependency `libm` only, no dev-dependency, no other
ricemath crate; lint standard v1 (`tools/lint/`) from the first commit.

Adjustments to the plan row (2026-12-01):

1. Culvert inlet control (the FHWA HDS-5 equations) is NOT in 0.1: their coefficient tables were
   not read and their licence record is not in `PROVENANCE.md` (seed sheet rule). 0.1 has the
   outlet-control energy equation of a full barrel only (pure mechanics).
2. Weir coefficients and Manning's n are caller inputs; no table, no empirical coefficient
   correlation (Rehbock, Kindsvater-Carter and others are later, after a source is read).
3. The direct step method is the discrete method with a stated number of steps (its fixture is the
   exact value of the discrete sum), not an adaptive integral.
   Later row FCHAN-X29-COMPOUND-SECTIONS-PARABOLA-H-RS-1 added the parabola and a compound section
   (`src/shapes.rs`); row FCHAN-X29-COMPOUND-SECTIONS-PARABOLA-H-RS-3 added sediment transport (`src/sediment.rs`), which brings the count to the 54 functions of the 18 specs (they list 54 public functions); the C library, the
   bindings and the WebAssembly module still export the first 40. Horseshoe and egg are not built.
4. Not in 0.1: compound sections, other section shapes (parabola, horseshoe, egg), part-full
   culvert flow and hydraulic tables, unsteady flow,
   sediment transport, design codes (owner decision D13), units, bindings, the Python package.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float` (f32, f64) with `ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS` and `from_f64`, `to_f64`, `abs`, `min`, `max`, `sqrt`, `cbrt`, `powf`, `asin`, `tan`, `hypot`, `is_nan`, `is_finite`; the transcendental ones go through `libm`. |
| C2 | Units: the crate is unit-neutral. One consistent set per call. `g` and Manning's unit factor `k` (1 SI, 1.486 US customary) are inputs. Depth is measured from the invert. Side slopes are horizontal over vertical. Angles are in radians. |
| C3 | `Error` (`#[non_exhaustive]`, `Display`, `core::error::Error`): `InvalidInput { name, reason }` (an input outside its domain; a section dimension has its field name; a depth above the diameter of a circle is `"depth"`), `OutOfRange { name, reason }` (a valid input outside the range of the method: a standard step against the flow, `"dx"`), `NoValue { reason }` (no root on the branch, a discharge above the largest one of a circle, a result outside the type), `NoConvergence { reason }`. Checks come first, in the order of the arguments; the section is the first argument. |
| C4 | `Section<T>` (`#[non_exhaustive]`): `Rectangular { width }`, `Trapezoidal { bottom_width, side_slope }`, `Triangular { side_slope }`, `Circular { diameter }`. The crate-internal `section::geometry` gives area, perimeter, top width and the first moment of the area about the surface; every row uses it. Free functions with unique names, so the crate root can re-export all of them. |
| C5 | Inverse functions use the private solver `solve::solve_monotone` (bracket growth up or down or none, Illinois steps with bisection safeguard, at most 2200 growth and 200 refinement steps, no allocation). Each stub doc names the bracket and the growth. The circle: a normal depth is the root below the depth of the largest discharge (ratios 0.9381812... Manning, 0.9497138... Chezy); a root above the diameter does not exist. |
| C6 | Stable forms: the half angle of the circle by `asin` (no `acos` near 1); the top width `2 sqrt(y (D - y))`; Taylor series of the segment area and moment for a half angle below 1; `V = Q / A` before squaring (no `Q^2` overflow in f32); the Belanger form without its cancellation. |
| C7 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` (2342 rows each) for all 27 functions, columns `function variant a1..a8 error o o_dec scale k x mono`. The variant is the section (`rect/3`, `trap/2/1.5`, `tri/0.75`, `circ/1.2`, culvert `box/2/1.5`), with `@<steps>` for the direct step. Rows within 1e-4 of a branch boundary (critical depth, largest circle discharge, `Fr = 1`) are not written. |
| C8 | Accuracy: each row holds its bound `|y - o| <= k eps scale`. `scale` is `|o|`, or for a root the condition `|y| + |target| / |f'(y)|` (and the matching terms of a function of a root). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`), at least 16; 64 for a solver result. A prototype of every row (not committed) met every bound in both types (largest 11.3 of k). |
| C9 | Mono column (route P): rows of one function, variant and the same `a2..a8` in rising `a1` that are monotone in the oracle. |
| C10 | Number types (owner decision D45): every public function is generic over `Float`, so only `f32` and `f64` exist. `f32` is a supported type with its own fixture file and bounds (C7, C8), not a reduced mode: the same relations run in it, the guards of C6 keep overflow out, and a result above the largest `f32` is `NoValue`. Constants and inputs reach `T` through `from_f64`, which rounds once. No result of `f32` is promised to equal that of `f64`; the bound of each row is the promise. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites the
textbook relation and Chow (1959, named by the plan row) with `read: none` and locator `missing`.

| Route | What | Where |
|---|---|---|
| O | The closed forms in mpmath at 100 digits (the circle by `acos(1 - 2 y / D)`); a root by `mpmath.findroot` (anderson) in a bracket | `tools/oracle/formulas.py`, the `o` column |
| S | Independent: the polygon (shoelace) sums of the wetted outline; the circle from the antiderivative of the strip width (asin and atan2 forms); derived quantities rearranged; a root re-solved by secant with that geometry; weirs in exp/log form at 120 digits. The generator stops when O and S differ by more than 1e-45 relative (largest: 3.4e-67) | the generator only |
| X | numpy float64 of the textbook forms, scipy brentq for roots (no open-channel package is installed); an `x` farther than 1e-6 scale from `o` is dropped | the `x` column |
| P | Properties: the `mono` column; complements (circle at y and D - y), parts (trapezoid = rectangle + triangle), scaling, round trips of the inverse functions, the balance at a root (Q^2 T = g A^3, equal E, equal M), f32 against f64 | `tests/common/`, the test files |

Hard cases in the fixtures: a circle at 1e-12 of its diameter and at the full depth; a depth above
the diameter; `Q = 5e19` (f32: `Q^2` overflows, the result is finite; at 1e-4 depth the result is
`NoValue` in f32 and a value in f64); a discharge between the full and the largest discharge of a
circle (two roots) and above the largest (`NoValue`); a weak jump (`F^2 = 1.4e-9`); the series
boundary of the circle (`y / D = 0.2298`, `0.23`); standard steps against the flow. `tests/replay_guard.rs`
proves that the textbook forms fail those rows.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tests/common/` or `tools/`. The tolerances
come from a float mirror of the stated method, not from the code of the row. If a row cannot meet a
tolerance with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (variant, arguments), the largest measured error in units of
the fixture bound, and the method used. The owner then decides on a new generator run.

## Lint standard v1

This crate follows lint standard v1 (`tools/lint/`): the workspace lint tables of `Cargo.toml`,
`tools/lint/check_lints.py` (rules R1 to R6, with `--self-test`) and the lint steps of `tools/gate.sh`.
New code passes it, and no row weakens `tools/lint/` or the lint tables. The baseline holds one
exception (`src/float.rs`: the `f64` to `f32` cast of `from_f64`) and an empty ruff table except
`S603` of `check_lints.py` (it runs ruff).

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `section`, `critical`, solver, oracle, fixtures, stubs, specs, gate | - |
| UNIFORM-FLOW | `uniform`: Manning and Chezy discharge, critical slope | - |
| NORMAL-DEPTH | `normal`: normal depth (Manning, Chezy), the two circle ratios | - |
| SPECIFIC-ENERGY | `energy`: specific energy, alternate depth | - |
| HYDRAULIC-JUMP | `jump`: specific force, sequent depth, jump loss | - |
| GVF-DIRECT-STEP | `gvf`: friction slope, `dy/dx`, direct step length | - |
| STANDARD-STEP | `step`: one standard step | - |
| WEIRS | `weir`: three weir discharges, rectangular weir head | - |
| CULVERT-OUTLET-CONTROL | `culvert`: `Barrel`, `Culvert`, full barrel loss, headwater | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for the 40 functions of the 16 specs in f64 and f32, stateless error codes, error details, generated header, C smoke test, no_std builds, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| FCHAN-WASM-1 to -4 | WebAssembly `wasm/`: module, JavaScript wrapper `wasm/js/`, types check and fixture replay in the gate, docs/wasm.md with a checked example | C-LIBRARY-1 to -7 |
| FCHAN-PYTHON-1 to -4 | Python `python/`: ctypes package, public types and errors, equal-bit fixture replay, thread test, docs/python.md with a checked example; not published, no wheel | FCHAN-WASM-1 to -4 |

Each function row edits only its own module file and spec file and creates its own test file, so the
eight rows without a dependency run in parallel on disjoint files.

## Not measured or not done in the seed

- The row functions do not exist in the repository. A prototype of all eight rows (in a scratch
  folder, not committed) passed every fixture row in f64 and f32; the drafts follow its method.
- The float mirror uses numpy's math library, the crate uses `libm`; the factor 4 covers the difference.
- No comparison with printed tables or measured data. Route X is numpy/scipy of the same textbook
  forms (a check of the method, not of an independent package).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. No WebAssembly or other language binding (the C library `capi/` came after the seed).
- Speed is not measured.
