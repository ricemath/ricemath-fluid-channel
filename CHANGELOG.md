# Changelog

## Unreleased

- Python package `ricemath_fluid_channel` through ctypes, fixture and thread replay, and a checked example in `docs/python.md`; not published, no wheel.

- C library `capi/` (static and shared library, no_std static library, stateless error codes, optional caller-owned error details, generated header `capi/include/ricemath_fluidchannel.h`, 27 functions in f64 and f32, not published).

- WebAssembly module `wasm/` with a JavaScript wrapper `wasm/js/`, a gate replay of every fixture row and a checked example in `docs/wasm.md`, not published.

## 0.1.0 (not yet published)

- Public types: sealed `Float` trait (`f32`, `f64`, `libm`), `Error`, `Section`
  (rectangle, symmetric trapezoid, triangle, part-full circle), `Barrel` (circle, box) and `Culvert`.
- Geometry and critical flow: `flow_area`, `wetted_perimeter`, `top_width`, `hydraulic_radius`,
  `centroid_depth`, `froude_number`, `critical_depth`.
- Uniform flow: `manning_discharge`, `chezy_discharge`, `critical_slope`, `normal_depth`,
  `chezy_normal_depth`; constants `MANNING_MAX_DISCHARGE_DEPTH_RATIO` and
  `CHEZY_MAX_DISCHARGE_DEPTH_RATIO`.
- Energy and momentum: `specific_energy`, `alternate_depth`, `specific_force`, `sequent_depth`,
  `jump_head_loss`.
- Gradually varied flow: `friction_slope`, `gvf_slope`, `direct_step_length`, `standard_step_depth`.
- Weirs: `rectangular_weir_discharge`, `v_notch_weir_discharge`, `broad_crested_weir_discharge`,
  `rectangular_weir_head`, with caller coefficients.
- Culvert outlet control with a full barrel: `culvert_full_flow_loss`,
  `culvert_outlet_control_headwater`. No inlet-control equations or coefficient tables.
- All 27 functions and culvert types are re-exported at the crate root; `VERSION` reports the version.
- [`docs/validation-report.json`](docs/validation-report.json) records fixture replay counts and
  largest route O errors for every function in `f64` and `f32`. The gate compares regenerated output.
  Validation includes mpmath at 100 digits, numpy/scipy and properties, including error and edge cases.
- `no_std` without the default `std` feature, no allocation, no unsafe code, `libm` as the only
  dependency, lint standard v1. Publication remains disabled until the owner's first publish.
