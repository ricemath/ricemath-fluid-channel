# C library

`capi/` is a thin layer over the Rust crate, with no formula of its own.
It exposes the 40 functions below in f64 and f32; each successful result has the
bits of the corresponding Rust result. The library is not published.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-fluid-channel-capi
```

Include `ricemath_fluidchannel.h` in your C99 program. On Linux, link statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_channel_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

C names are `rm_fluidchannel_<function>` for f64 (`double`), with `_f32`
appended for f32 (`float`). The header and C names use `fluidchannel`;
the Cargo package uses `fluid-channel`, and library files use `fluid_channel`.
The input struct types also append `_f32` for float fields. Integer fields
and `rm_fluidchannel_error_detail` are the same for both precisions.

Use one consistent set of units in each call. Depth is above the invert,
side slope is horizontal/vertical, and the V-notch full angle is in radians.
Gravitational acceleration `g` and Manning's unit factor `k` are caller inputs
(`k = 1` for SI, `1.486` for US customary units). Roughness and discharge
coefficients are caller inputs; the library supplies no design-code factors.

The header is generated, and the gate checks it with `--check`:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

## Input structs and constants

Use the field order shown here or C99 designated initializers. Initialize unused
fields to zero; only the fields selected by `kind` or `barrel` are read.
All real fields are `double`, or `float` in the `_f32` struct.

| `rm_fluidchannel_section` field | Meaning |
|---|---|
| `width` | Rectangle width (length) |
| `bottom_width` | Trapezoid bottom width (length) |
| `side_slope` | Trapezoid or triangle side slope (horizontal/vertical) |
| `diameter` | Circle diameter (length) |
| `kind` | `int32_t`, selects the section below |

| `kind` | Constant suffix after `RM_FLUIDCHANNEL_SECTION_` | Fields read |
|---|---|---|
| 0 | `RECTANGULAR` | `width` |
| 1 | `TRAPEZOIDAL` | `bottom_width`, `side_slope` |
| 2 | `TRIANGULAR` | `side_slope` |
| 3 | `CIRCULAR` | `diameter` |

| `rm_fluidchannel_reach` field | Meaning (all five fields are read) |
|---|---|
| `discharge` | Flow magnitude (volume/time) |
| `n` | Manning roughness |
| `slope` | Dimensionless bed slope |
| `k` | Manning unit factor |
| `g` | Gravitational acceleration (length/time squared) |

| `rm_fluidchannel_culvert` field | Meaning |
|---|---|
| `diameter` | Circular barrel diameter (length) |
| `span` | Box barrel width (length) |
| `rise` | Box barrel height (length) |
| `length` | Barrel length (length) |
| `n` | Manning roughness |
| `entrance_loss` | Dimensionless entrance loss coefficient |
| `barrel` | `int32_t`, selects the barrel below |

| `barrel` | Constant suffix after `RM_FLUIDCHANNEL_BARREL_` | Dimensions read |
|---|---|---|
| 0 | `CIRCULAR` | `diameter` |
| 1 | `BOX` | `span`, `rise` |

Both barrels also read `length`, `n` and `entrance_loss`.
The culvert functions assume a full barrel and outlet control.

`RM_FLUIDCHANNEL_MANNING_MAX_DISCHARGE_DEPTH_RATIO` and
`RM_FLUIDCHANNEL_CHEZY_MAX_DISCHARGE_DEPTH_RATIO` are the depth/diameter ratios
at maximum uniform discharge in a circular section. The normal-depth functions
return the smaller root when a circular section has two roots.

Profile class returns a scalar integer value 0..11 in this order:
M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3.
Standard-step profile takes nonnull stations and depths pointers and their separate
`uint32_t` counts. Arrays must be aligned, valid for their counts and nonoverlapping;
counts must fit a Rust slice. Empty stations and unequal counts are core errors.
On a step error the depths already computed remain written; the rest are unchanged.

## Functions

Each row gives the suffix after `rm_fluidchannel_` and the C arguments in order.
Every row also has an `_f32` form. Scalar inputs and `*out` use the chosen
precision; `steps` is `uint32_t`. `section`, `reach` and `culvert` are pointers
to the corresponding const input structs; `out` is a writable scalar pointer.
`detail` is the optional writable error-detail pointer and is always last.
Every function below returns an `int32_t` result code.

| Rust module | Function suffix | C arguments | Successful `*out` |
|---|---|---|---|
| `section` | `flow_area` | `section, depth, out, detail` | Wetted area (length squared) |
| `section` | `wetted_perimeter` | `section, depth, out, detail` | Wetted perimeter (length) |
| `section` | `top_width` | `section, depth, out, detail` | Free-surface width (length) |
| `section` | `hydraulic_radius` | `section, depth, out, detail` | Area/perimeter (length) |
| `section` | `centroid_depth` | `section, depth, out, detail` | Centroid below free surface (length) |
| `critical` | `froude_number` | `section, depth, discharge, g, out, detail` | Dimensionless Froude number |
| `critical` | `critical_depth` | `section, discharge, g, out, detail` | Critical depth (length) |
| `energy` | `specific_energy` | `section, depth, discharge, g, out, detail` | Energy head above invert (length) |
| `energy` | `alternate_depth` | `section, depth, discharge, g, out, detail` | Other depth at equal energy (length) |
| `jump` | `specific_force` | `section, depth, discharge, g, out, detail` | Momentum function (length cubed) |
| `jump` | `sequent_depth` | `section, depth, discharge, g, out, detail` | Conjugate depth (length) |
| `jump` | `jump_head_loss` | `section, depth, discharge, g, out, detail` | Jump energy loss (length) |
| `weir` | `rectangular_weir_discharge` | `width, head, cd, g, out, detail` | Sharp-crested discharge (volume/time) |
| `weir` | `v_notch_weir_discharge` | `angle, head, cd, g, out, detail` | V-notch discharge (volume/time) |
| `weir` | `broad_crested_weir_discharge` | `width, head, cd, g, out, detail` | Broad-crested discharge (volume/time) |
| `weir` | `rectangular_weir_head` | `width, discharge, cd, g, out, detail` | Head above crest (length) |
| `uniform` | `manning_discharge` | `section, depth, n, slope, k, out, detail` | Manning discharge (volume/time) |
| `uniform` | `chezy_discharge` | `section, depth, c, slope, out, detail` | Chezy discharge (volume/time) |
| `uniform` | `critical_slope` | `section, discharge, n, k, g, out, detail` | Dimensionless critical bed slope |
| `normal` | `normal_depth` | `section, discharge, n, slope, k, out, detail` | Manning normal depth (length) |
| `normal` | `chezy_normal_depth` | `section, discharge, c, slope, out, detail` | Chezy normal depth (length) |
| `gvf` | `friction_slope` | `section, depth, discharge, n, k, out, detail` | Dimensionless friction slope |
| `gvf` | `gvf_slope` | `section, depth, discharge, n, slope, k, g, out, detail` | Depth gradient along flow |
| `gvf` | `direct_step_length` | `section, reach, depth_start, depth_end, steps, out, detail` | Signed profile length, positive downstream |
| `step` | `standard_step_depth` | `section, reach, depth, dx, out, detail` | Next station depth (length) |
| `culvert` | `culvert_full_flow_loss` | `culvert, discharge, k, g, out, detail` | Full-barrel head loss (length) |
| `culvert` | `culvert_outlet_control_headwater` | `culvert, discharge, k, g, outlet_depth, slope, out, detail` | Headwater above inlet invert (length) |
| `culvert` | `culvert_full_flow_discharge` | `culvert, loss, k, g, out, detail` | Full-barrel discharge in volume/time units. |
| `culvert` | `culvert_outlet_control_discharge` | `culvert, headwater, k, g, outlet_depth, slope, out, detail` | Outlet-control discharge in volume/time units. |
| `energy` | `minimum_specific_energy` | `section, discharge, g, out, detail` | Minimum specific energy in length units. |
| `energy` | `energy_discharge` | `section, depth, energy, g, out, detail` | Discharge at a given depth and energy. |
| `energy` | `max_discharge_at_energy` | `section, energy, g, out, detail` | Maximum discharge at a given energy. |

| `gvf` | `profile_class` | `section, depth, discharge, n, slope, k, g, out, detail` | Profile code (`int32_t`) |
| `step` | `standard_step_profile` | `section, reach, depth, stations, stations_len, depths_len, out, detail` | Station depths in caller buffer |
| `uniform` | `manning_roughness` | `section, depth, discharge, slope, k, out, detail` | Manning roughness |
| `uniform` | `chezy_coefficient` | `section, depth, discharge, slope, out, detail` | Chezy coefficient |
| `uniform` | `mean_boundary_shear_stress` | `section, depth, slope, density, g, out, detail` | Mean boundary shear stress |
| `weir` | `trapezoidal_weir_discharge` | `width, side_slope, head, cd, g, out, detail` | Trapezoidal weir discharge |
| `weir` | `trapezoidal_weir_head` | `width, side_slope, discharge, cd, g, out, detail` | Trapezoidal weir head |
| `weir` | `v_notch_weir_head` | `angle, discharge, cd, g, out, detail` | V-notch head |

`profile_class` writes an `int32_t` code: M1=1, M2=2, M3=3, S1=4, S2=5,
S3=6, C1=7, C3=8, H2=9, H3=10, A2=11, A3=12, for both precisions.
`standard_step_profile` takes cumulative stations and two `size_t` lengths.
All four required pointers must be nonnull, including for empty buffers; lengths
must fit `isize::MAX` bytes. The lengths must agree; an error naming `depths`
identifies `depths_len`. Stations are nonzero, finite, of one sign and grow in size.
Each completed step writes its depth. If a later step fails, earlier depths remain,
matching the core function. Other errors leave outputs unchanged.

For `standard_step_depth`, `dx` is positive upstream for subcritical flow and
negative downstream for supercritical flow. `direct_step_length` uses the
specified number of discrete steps. See the Rust function docs for input domains.

## Result codes and pointers

Success is 0. An error is `kind + 256 * (position + 1)`, where `position` is
the zero-based place in the C parameter list. Inputs, lengths and output
pointers all count. When no parameter applies, the result is the kind alone.
For example, `standard_step_depth` with subcritical flow and `dx = -10` returns
1026: kind 2 (`out_of_range`) plus 256 times (3 + 1). Position 3 is `dx`.

| Kind | Name |
|---|---|
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `out_of_range` |
| 3 | `no_value` |
| 4 | `no_convergence` |
| 5 | `null_pointer` |
| 6 | `panic` |
| 7 | `unknown_error` |

`rm_fluidchannel_error_kind(code)` returns the low-byte kind.
`rm_fluidchannel_error_kind_name(code)` takes the full code and returns a
static NUL-terminated name (`unknown` for an unrecognized kind).
`rm_fluidchannel_version(void)` returns the static NUL-terminated version.
These three functions cannot fail and have no `detail` argument. Do not free
the returned strings.

A bad struct field, or an unknown `kind` or `barrel`, gives the position of its
`section`, `reach` or `culvert` pointer. Other core error names match C parameter
names. There is one exception: a `direct_step_length` profile above a circular
diameter has the core name `depth`, which is no C parameter; it gives kind 1 alone.

The first null required pointer in parameter order gives kind 5 with its position,
before every other check. `detail` is optional: NULL never changes the code.
Non-NULL pointers must be aligned and valid for one value. Outputs and detail
must be writable and must not overlap another argument. Inputs must not be
concurrently mutated during a call. On success the function writes `*out`;
on error it leaves `*out` unchanged (except completed steps of `standard_step_profile`, as described above). With `std`, a caught Rust panic gives kind
6 (`panic`); without `std` there is no unwinding.

## Caller-owned error details

Pass NULL when only the code is needed, or pass a pointer to
`rm_fluidchannel_error_detail`. Its size is 208 bytes, with this layout:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

The validity bits of `set` are `RM_FLUIDCHANNEL_DETAIL_EXPECTED` (1),
`RM_FLUIDCHANNEL_DETAIL_FOUND` (2), `RM_FLUIDCHANNEL_DETAIL_INDEX` (4),
`RM_FLUIDCHANNEL_DETAIL_EXPECTED_VALUE` (8), and
`RM_FLUIDCHANNEL_DETAIL_FOUND_VALUE` (16). No error of this version has a
number: `set` and every number field other than `code` are zero.

`field` is the core name, including a section, reach or culvert field such as
`width`; the code still identifies the C argument. The `depth` exception above
keeps `field = "depth"` with code 1. Errors without a field use an empty string.
`reason` is UTF-8, cut at a character boundary to at most 127 bytes, and always
ends in NUL. `field` is also NUL-terminated. The library writes the whole struct
on every outcome, all zero on success, without reading its previous contents.
Use one struct for each call in progress; it must not overlap any other argument.

The library is stateless: no `last_error` function, stored error state or
allocation. A caller that changes threads between calls, such as .NET async
code or Java virtual threads, cannot retrieve another call's error. Calls can
run concurrently with distinct outputs and distinct non-NULL detail structs.

## no_std static library

Installing the target is a toolchain setup step. With it installed, build:

```sh
cargo rustc --release -p ricemath-fluid-channel-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The result is `target/thumbv7em-none-eabihf/release/libricemath_fluid_channel_capi.a`.
Use the same header and link into firmware without `-ldl -lpthread -lm`.
The panic handler loops forever. Firmware must link one Rust static library only.
The gate builds this library when the target is installed, and always compiles
the no_std code on the host.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
The gate compiles it with both libraries and compares each output with this block.

<!-- expected output of capi/examples/example.c -->
```text
flow_area: 3.5
critical_depth: 1.25992104989487
normal_depth: 0.328466887251547
standard_step_depth: 0.990264274530057
culvert_full_flow_loss: 0.318029201959759
flow_area_f32: 3.5
standard_step_depth error: code=1026 kind=2 out_of_range position=3 field=dx
```

## Additional profile, uniform and weir calls

`profile_class(section, depth, discharge, n, slope, k, g, out, detail)` writes
one scalar code: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3 are 0 through 11.
`standard_step_profile(section, reach, depth, stations, station_count, depths,
depth_count, detail)` uses caller arrays and uint32 lengths. Both pointers must be
nonnull even for empty arrays, aligned, disjoint and valid for their lengths;
lengths must also fit the platform slice size limit. Depths may contain a completed
prefix on error; detail is written once, as for scalar calls.

The remaining new calls use scalar outputs and the usual `out, detail` suffix:
`manning_roughness(section, depth, discharge, slope, k)`,
`chezy_coefficient(section, depth, discharge, slope)`,
`mean_boundary_shear_stress(section, depth, slope, density, g)`,
`trapezoidal_weir_discharge(width, side_slope, head, cd, g)`,
`trapezoidal_weir_head(width, side_slope, discharge, cd, g)`, and
`v_notch_weir_head(angle, discharge, cd, g)`. All have `_f32` twins.
