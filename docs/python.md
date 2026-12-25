# Python

## Install

```sh
pip install pyrmathfluidchannel
```

```python
import pyrmathfluidchannel
```

The package supports CPython 3.11 and later.
There are wheels for these platforms:

- Linux x86_64 and aarch64, for both manylinux and musllinux.
- macOS x86_64 and arm64.
- Windows x86-64 (amd64).

### Build from source

You need Rust, maturin and a copy of the repository.
Run these commands from the repository root on Linux.
They copy the C library of the fallback and the licence files, then build a wheel.

```sh
cargo build --release --locked -p ricemath-fluid-channel-capi
mkdir -p python/pyrmathfluidchannel/_lib
cp target/release/libricemath_fluid_channel_capi.so python/pyrmathfluidchannel/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --release --locked -o ../target/wheels)
```

On macOS, copy `libricemath_fluid_channel_capi.dylib` instead.
On Windows, copy `ricemath_fluid_channel_capi.dll` instead.
The wheel is in `target/wheels/`.

`python/pyproject.toml` sets `bindings = "pyo3"` and
`module-name = "pyrmathfluidchannel._native_pyo3"`; the pyo3 crate pins pyo3 with the
`abi3-py311` feature. `.github/workflows/wheels.yml` builds the wheels with maturin-action for
Linux (manylinux and musllinux), macOS and Windows, and replays the fixtures from the installed
wheel (not for the musllinux wheels).

## Status

The package `pyrmathfluidchannel` in `python/` is built by maturin as platform wheels
(`cp311-abi3-<platform>`, CPython 3.11 and later). The wheel uses the compiled pyo3 module `pyrmathfluidchannel._native_pyo3` (crate `python/pyo3`).
The wheel also holds the ctypes layer and the C library in `pyrmathfluidchannel/_lib/`.
The ctypes layer is the fallback: when `_native_pyo3` cannot be imported, `import pyrmathfluidchannel` uses
the ctypes layer with the same names, signatures and error classes. `pyrmathfluidchannel.BACKEND`
is `"pyo3"` or `"ctypes"`. Runtime dependencies are Python's standard library and the compiled
module or the C shared library. pytest and ruff are development tools.

## Why ctypes

ctypes ships with Python and loads the existing C ABI without another compiled
extension or a second implementation of the formulas. It is the fallback layer and the
reference of the pyo3 module: both call the same Rust core, which uses `libm` for
transcendental math, so both give equal bits.

## Setup

From the repository root:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-fluid-channel-capi
PYTHONPATH=python python3 python/examples/example.py
```

Set `PYTHONPATH=python` to expose the package. The package loads the library
from `RICEMATH_FLUID_CHANNEL_LIB` if it is set (and only from there), else from
`_lib/` next to `_native.py` (an installed wheel), else
under `target/release`: `libricemath_fluid_channel_capi.so` on Linux,
`libricemath_fluid_channel_capi.dylib` on macOS, or
`ricemath_fluid_channel_capi.dll` on Windows. To select another build, also set
`RICEMATH_FLUID_CHANNEL_LIB` to its absolute path before importing the package.
An unloadable library raises `LibraryNotFoundError` at import time, with the
override, wheel and repository paths in the message. `__version__` comes from the C
function `rm_fluidchannel_version`.

Use consistent units throughout a call. Depth is above the invert; side slope
is horizontal/vertical; V-notch full angles are radians. Supply gravity `g`,
Manning factor `k` (1 for SI, 1.486 for US customary units), roughness and weir
coefficients. No design-code factors or coefficient tables are supplied.
See [the C API](c-api.md) and [specs](../spec/) for input domains.

## API

Functions accept positional or named arguments. Each row explicitly names both
precision forms and the matching C functions. Both return Python `float`
(binary64); `_f32` rounds inputs to binary32 and widens the binary32 result
exactly. The default form uses binary64 inputs and output. `profile_class`
returns a float-valued index 0 through 11 (M1, M2, M3, S1, S2, S3, C1, C3,
H2, H3, A2, A3); C codes are 1 through 12.

| Python functions and arguments | C functions | Python result |
|---|---|---|
| `culvert_full_flow_loss`, `culvert_full_flow_loss_f32` (culvert, discharge, k, g) | `rm_fluidchannel_culvert_full_flow_loss`, `rm_fluidchannel_culvert_full_flow_loss_f32` | float |
| `culvert_outlet_control_headwater`, `culvert_outlet_control_headwater_f32` (culvert, discharge, k, g, outlet_depth, slope) | `rm_fluidchannel_culvert_outlet_control_headwater`, `rm_fluidchannel_culvert_outlet_control_headwater_f32` | float |
| `culvert_full_flow_discharge`, `culvert_full_flow_discharge_f32` (culvert, loss, k, g) | `rm_fluidchannel_culvert_full_flow_discharge`, `rm_fluidchannel_culvert_full_flow_discharge_f32` | float |
| `culvert_outlet_control_discharge`, `culvert_outlet_control_discharge_f32` (culvert, headwater, k, g, outlet_depth, slope) | `rm_fluidchannel_culvert_outlet_control_discharge`, `rm_fluidchannel_culvert_outlet_control_discharge_f32` | float |
| `flow_area`, `flow_area_f32` (section, depth) | `rm_fluidchannel_flow_area`, `rm_fluidchannel_flow_area_f32` | float |
| `wetted_perimeter`, `wetted_perimeter_f32` (section, depth) | `rm_fluidchannel_wetted_perimeter`, `rm_fluidchannel_wetted_perimeter_f32` | float |
| `top_width`, `top_width_f32` (section, depth) | `rm_fluidchannel_top_width`, `rm_fluidchannel_top_width_f32` | float |
| `hydraulic_radius`, `hydraulic_radius_f32` (section, depth) | `rm_fluidchannel_hydraulic_radius`, `rm_fluidchannel_hydraulic_radius_f32` | float |
| `centroid_depth`, `centroid_depth_f32` (section, depth) | `rm_fluidchannel_centroid_depth`, `rm_fluidchannel_centroid_depth_f32` | float |
| `froude_number`, `froude_number_f32` (section, depth, discharge, g) | `rm_fluidchannel_froude_number`, `rm_fluidchannel_froude_number_f32` | float |
| `critical_depth`, `critical_depth_f32` (section, discharge, g) | `rm_fluidchannel_critical_depth`, `rm_fluidchannel_critical_depth_f32` | float |
| `specific_energy`, `specific_energy_f32` (section, depth, discharge, g) | `rm_fluidchannel_specific_energy`, `rm_fluidchannel_specific_energy_f32` | float |
| `alternate_depth`, `alternate_depth_f32` (section, depth, discharge, g) | `rm_fluidchannel_alternate_depth`, `rm_fluidchannel_alternate_depth_f32` | float |
| `minimum_specific_energy`, `minimum_specific_energy_f32` (section, discharge, g) | `rm_fluidchannel_minimum_specific_energy`, `rm_fluidchannel_minimum_specific_energy_f32` | float |
| `energy_discharge`, `energy_discharge_f32` (section, depth, energy, g) | `rm_fluidchannel_energy_discharge`, `rm_fluidchannel_energy_discharge_f32` | float |
| `max_discharge_at_energy`, `max_discharge_at_energy_f32` (section, energy, g) | `rm_fluidchannel_max_discharge_at_energy`, `rm_fluidchannel_max_discharge_at_energy_f32` | float |
| `specific_force`, `specific_force_f32` (section, depth, discharge, g) | `rm_fluidchannel_specific_force`, `rm_fluidchannel_specific_force_f32` | float |
| `sequent_depth`, `sequent_depth_f32` (section, depth, discharge, g) | `rm_fluidchannel_sequent_depth`, `rm_fluidchannel_sequent_depth_f32` | float |
| `jump_head_loss`, `jump_head_loss_f32` (section, depth, discharge, g) | `rm_fluidchannel_jump_head_loss`, `rm_fluidchannel_jump_head_loss_f32` | float |
| `normal_depth`, `normal_depth_f32` (section, discharge, n, slope, k) | `rm_fluidchannel_normal_depth`, `rm_fluidchannel_normal_depth_f32` | float |
| `chezy_normal_depth`, `chezy_normal_depth_f32` (section, discharge, c, slope) | `rm_fluidchannel_chezy_normal_depth`, `rm_fluidchannel_chezy_normal_depth_f32` | float |
| `friction_slope`, `friction_slope_f32` (section, depth, discharge, n, k) | `rm_fluidchannel_friction_slope`, `rm_fluidchannel_friction_slope_f32` | float |
| `gvf_slope`, `gvf_slope_f32` (section, depth, discharge, n, slope, k, g) | `rm_fluidchannel_gvf_slope`, `rm_fluidchannel_gvf_slope_f32` | float |
| `direct_step_length`, `direct_step_length_f32` (section, discharge, n, slope, k, g, depths, steps) | `rm_fluidchannel_direct_step_length`, `rm_fluidchannel_direct_step_length_f32` | float |
| `profile_class`, `profile_class_f32` (section, depth, discharge, n, slope, k, g) | `rm_fluidchannel_profile_class`, `rm_fluidchannel_profile_class_f32` | float index (0..11) |
| `standard_step_depth`, `standard_step_depth_f32` (section, discharge, n, slope, k, g, depth, dx) | `rm_fluidchannel_standard_step_depth`, `rm_fluidchannel_standard_step_depth_f32` | float |
| `standard_step_profile`, `standard_step_profile_f32` (section, reach, depth, stations, depths) | `rm_fluidchannel_standard_step_profile`, `rm_fluidchannel_standard_step_profile_f32` | None; fills mutable depths |
| `manning_discharge`, `manning_discharge_f32` (section, depth, n, slope, k) | `rm_fluidchannel_manning_discharge`, `rm_fluidchannel_manning_discharge_f32` | float |
| `chezy_discharge`, `chezy_discharge_f32` (section, depth, c, slope) | `rm_fluidchannel_chezy_discharge`, `rm_fluidchannel_chezy_discharge_f32` | float |
| `critical_slope`, `critical_slope_f32` (section, discharge, n, k, g) | `rm_fluidchannel_critical_slope`, `rm_fluidchannel_critical_slope_f32` | float |
| `manning_roughness`, `manning_roughness_f32` (section, depth, discharge, slope, k) | `rm_fluidchannel_manning_roughness`, `rm_fluidchannel_manning_roughness_f32` | float |
| `chezy_coefficient`, `chezy_coefficient_f32` (section, depth, discharge, slope) | `rm_fluidchannel_chezy_coefficient`, `rm_fluidchannel_chezy_coefficient_f32` | float |
| `mean_boundary_shear_stress`, `mean_boundary_shear_stress_f32` (section, depth, slope, density, g) | `rm_fluidchannel_mean_boundary_shear_stress`, `rm_fluidchannel_mean_boundary_shear_stress_f32` | float |
| `rectangular_weir_discharge`, `rectangular_weir_discharge_f32` (width, head, cd, g) | `rm_fluidchannel_rectangular_weir_discharge`, `rm_fluidchannel_rectangular_weir_discharge_f32` | float |
| `v_notch_weir_discharge`, `v_notch_weir_discharge_f32` (angle, head, cd, g) | `rm_fluidchannel_v_notch_weir_discharge`, `rm_fluidchannel_v_notch_weir_discharge_f32` | float |
| `broad_crested_weir_discharge`, `broad_crested_weir_discharge_f32` (width, head, cd, g) | `rm_fluidchannel_broad_crested_weir_discharge`, `rm_fluidchannel_broad_crested_weir_discharge_f32` | float |
| `rectangular_weir_head`, `rectangular_weir_head_f32` (width, discharge, cd, g) | `rm_fluidchannel_rectangular_weir_head`, `rm_fluidchannel_rectangular_weir_head_f32` | float |
| `trapezoidal_weir_discharge`, `trapezoidal_weir_discharge_f32` (width, side_slope, head, cd, g) | `rm_fluidchannel_trapezoidal_weir_discharge`, `rm_fluidchannel_trapezoidal_weir_discharge_f32` | float |
| `trapezoidal_weir_head`, `trapezoidal_weir_head_f32` (width, side_slope, discharge, cd, g) | `rm_fluidchannel_trapezoidal_weir_head`, `rm_fluidchannel_trapezoidal_weir_head_f32` | float |
| `v_notch_weir_head`, `v_notch_weir_head_f32` (angle, discharge, cd, g) | `rm_fluidchannel_v_notch_weir_head`, `rm_fluidchannel_v_notch_weir_head_f32` | float |

`standard_step_depth` and `direct_step_length` construct the C reach from the
separate discharge, n, slope, k and g arguments. The direct step takes a
`depths` pair (start, end) and an integer `steps` count. Standard-step dx is
positive upstream for subcritical flow, negative downstream for supercritical
flow. Direct-step length is positive downstream.

`standard_step_profile` takes a `Reach`, a station sequence and a mutable depth
sequence of equal length. It returns `None` and replaces depths on success.
It uses private C arrays; on error the caller sequence is unchanged, even if C
completed earlier steps. Keep output sequences private to each concurrent call.
Stations are cumulative, finite, nonzero, of one sign and grow in magnitude.
Other functions return scalars and leave input records unchanged. Step counts
must fit uint32. Invalid Python arguments may raise Python `TypeError`,
`ValueError` or conversion errors before C runs.

Records are frozen dataclasses; fields default to zero. Unused geometric fields
can remain zero; required dimensions and hydraulic values must meet the domains.

| Python type | C counterpart | Fields / values |
|---|---|---|
| `Section` | `rm_fluidchannel_section`, `rm_fluidchannel_section_f32` | width, bottom_width, side_slope, diameter, kind |
| `Reach` | `rm_fluidchannel_reach`, `rm_fluidchannel_reach_f32` | discharge, n, slope, k, g |
| `Culvert` | `rm_fluidchannel_culvert`, `rm_fluidchannel_culvert_f32` | diameter, span, rise, length, n, entrance_loss, barrel |
| `SectionKind` | `RM_FLUIDCHANNEL_SECTION_*` | RECTANGULAR=0, TRAPEZOIDAL=1, TRIANGULAR=2, CIRCULAR=3 |
| `Barrel` | `RM_FLUIDCHANNEL_BARREL_*` | CIRCULAR=0, BOX=1 |

A failed C call raises a fresh exception. Catch `FluidChannelError` for all C
failures, or one of its specific subclasses:

| Python error | C kind / source | Additional Python base |
|---|---|---|
| `FluidChannelError` | Any nonzero C status | Exception |
| `InvalidInputError` | 1, invalid_input | ValueError |
| `OutOfRangeError` | 2, out_of_range | ValueError |
| `NoValueError` | 3, no_value | ArithmeticError |
| `NoConvergenceError` | 4, no_convergence | ArithmeticError |
| `NullPointerError` | 5, null_pointer | ValueError |
| `PanicError` | 6, panic | ArithmeticError |
| `UnknownError` | 7 or unknown kind | Exception |
| `NearLimitWarning` | A warning, not an error: see the last section | UserWarning |
| `LibraryNotFoundError` | ctypes loader failure, before a C call | OSError; outside FluidChannelError |

Every `FluidChannelError` carries `status` (full integer C code), `kind` (low
byte), `kind_name`, `name` (core field) and `reason` (strings), and `position`
(zero-based C argument position, or `None`). Status is kind plus 256 times
(position + 1), or kind alone when there is no parameter. Positions refer to
the C signature, including its struct pointers, not the expanded Python inputs.
`expected`, `found`, `index`, `expected_value` and `found_value` are copied from
the detail only when their set bit is present; otherwise they are `None`.
Current core failures set none of those numeric fields. All details are copied
before returning to Python; the package stores no last error.

## Threads

The C library has no state, and each Python call creates its own input structs,
output and error-detail struct. ctypes.CDLL releases the interpreter lock during
native calls, so independent calls may run concurrently. Keep mutable profile
outputs private to each call. [test_threads.py](../python/tests/test_threads.py)
uses eight threads to run every f64/f32 fixture-stream call four times, comparing
all result bits or exception class, status and name with serial calls, within
20 seconds.

## Equal bits

The binding performs no hydraulic calculations. Successful scalar outputs and
profile depths match Rust bits for the fixture stream; f32 results are compared
after exact widening to Python float. Errors match the Rust status and field.
[test_replay.py](../python/tests/test_replay.py) replays every R row in
`RICEMATH_FLUID_CHANNEL_RESULTS`, generated by the Rust fixture-results example
in the gate. These checks cover fixture cases, not all possible inputs or
agreement with measured data.

## Example

The complete program is [python/examples/example.py](../python/examples/example.py).
Run it with the setup command above. The gate runs
[test_example.py](../python/tests/test_example.py), which compares its stdout
with this nonempty block and the C example block, and checks API export coverage.

<!-- expected output of python/examples/example.py -->
```text
flow_area: 3.5
critical_depth: 1.25992104989487
normal_depth: 0.328466887251547
standard_step_depth: 0.990264274530057
culvert_full_flow_loss: 0.318029201959759
flow_area_f32: 3.5
standard_step_depth error: code=1026 kind=2 out_of_range position=3 field=dx
```

## Uncertain numbers

Pass a number with a standard deviation in place of any scalar argument. The number type
is yours. It needs numeric `nominal` and `std_dev` attributes and the operators `+`, `-` and `*`.
The package does not import a number package.

```python
section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
plain = channel.flow_area(section, 0.5)             # 1.5, a float
measured = channel.flow_area(section, Depth(0.5, 0.01))  # Depth is your number type
```

Each result is `value + sum(g[i] * (x[i] - x[i].nominal))`, built with your operators, so your
type carries the correlations between calls. If your type has a `covariance(other)` method, the
call passes the correlations of the inputs to the C library. An input that is the same object
twice has correlation 1. The `nominal` of the result has the bits of the plain call.

- A bad `std_dev` (negative, infinite or NaN) raises `InvalidInputError` that names `std_dev`.
- A failed call raises the usual `FluidChannelError` subclass that names the input.
- An input at a limit gives a `NearLimitWarning` (a `UserWarning`) that names the input.
- An uncertain number in a list for `standard_step_profile` or `direct_step_length` raises `TypeError`.
- A function with no uncertain call raises `TypeError` when given an uncertain number.

Plain calls do not change: their signatures, errors, return types and result bits stay the same.

The `_f32` forms accept the same numbers. The type stubs list each plain signature first and its
uncertain overload after it.
