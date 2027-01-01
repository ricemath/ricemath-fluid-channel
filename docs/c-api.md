# ricemath-fluid-channel, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

`capi/` is a thin layer over the Rust crate, with no formula of its own.
It exposes the 40 functions of the crate in `f64` and `f32`.
Each successful result has the bits of the corresponding Rust result.
The header `ricemath_fluidchannel.h` also works in C++.

## Install

The C library is in this repository.
It is in no package registry.
It needs Rust (`cargo`) and a C99 compiler.
Build the static and shared libraries from a checkout:

```sh
cargo build --release -p ricemath-fluid-channel-capi
```

Include `ricemath_fluidchannel.h` from `capi/include/`.
On Linux, link statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_channel_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The C names are `rm_fluidchannel_<function>` for `f64` (`double`).
The `f32` (`float`) names end with `_f32`.
The header and the C names use `fluidchannel`.
The Cargo package uses `fluid-channel`, and the library files use `fluid_channel`.
The import line is:

```c
#include "ricemath_fluidchannel.h"
```

A program finds the shared library by its file name (`libricemath_fluid_channel_capi.so` on Linux, `@rpath/libricemath_fluid_channel_capi.dylib` on macOS), so it works from any folder where the library is installed; it does not need the build folder.
Link with `-lricemath_fluid_channel_capi` and keep the library next to the program, or in a standard folder such as `/usr/local/lib`.

## Prebuilt archives

Download the C archives from [GitHub Releases](https://github.com/ricemath/ricemath-fluid-channel/releases).
The archive name is `ricemath-fluid-channel-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-fluid-channel-capi-<version>-<target>.zip`.

| Archive | Target | System | Use |
|---|---|---|---|
| Normal archive (recommended) | `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | Runs on every x86-64 processor |
| Normal archive (recommended) | `aarch64-unknown-linux-gnu` | Linux, ARM64, glibc | |
| Normal archive (recommended) | `x86_64-apple-darwin` | macOS, Intel | |
| Normal archive (recommended) | `aarch64-apple-darwin` | macOS, Apple silicon | |
| Normal archive (recommended) | `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | |
| Normal archive (recommended) | `aarch64-pc-windows-msvc` | Windows on ARM64, MSVC | |
| Level archive, `-x86-64-v3` suffix | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | x86-64-v3 processors | Needs AVX2, BMI2, F16C, FMA, LZCNT and MOVBE |
| Level archive, `-x86-64-v4` suffix | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | x86-64-v4 processors | Also needs AVX-512 (F, BW, CD, DQ, VL) |

Use the normal archive unless you need a build for a fixed processor level.
The name of a level archive is `ricemath-fluid-channel-capi-<version>-<target>-<level>`.
Level builds switch off fused multiply-add, so the results have the same bits as the normal archive.
A program that uses a level archive stops on a processor below that level.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
It lists `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for each level that the processor has.
The release text says `<target> <level>: built and not run` for a level archive that the build machine could not run.

Each archive contains `include/ricemath_fluidchannel.h` and the libraries in `lib/`.
It also contains `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Linux and macOS include shared and static libraries.
Windows includes a DLL and its `.dll.lib` import library.
It also includes the static `.lib` file if the build produces it.
Linux archives use Ubuntu 24.04 and need a compatible glibc system.
The macOS deployment target is 11.0.

Download `SHA256SUMS.txt` and all ten archives into one folder.
Run this command in that folder:

```sh
sha256sum -c SHA256SUMS.txt
```

Check that each archive reports `OK`.
Extract the archive for your target.
Use its `include/` and `lib/` paths when you compile and link your program.
For a shared library, add its `lib/` folder to the system library search path.
On Windows, add that folder to `PATH`.

Tag pushes with `v<version>` or `c-v<version>` attach the archives to a release.
The tag version must match the Rust and C package versions.
A manual workflow run builds test artifacts only.
It does not create or update a release.

## Quick start

This program gets two results.

```c
#include <stdio.h>
#include "ricemath_fluidchannel.h"

int main(void) {
    /* A rectangular channel, 3 m wide. A rectangle does not use the other fields. */
    rm_fluidchannel_section section = {3.0, 0.0, 0.0, 0.0, RM_FLUIDCHANNEL_SECTION_RECTANGULAR};
    double area = 0.0;
    double depth = 0.0;
    int32_t code = rm_fluidchannel_flow_area(&section, 1.0, &area, NULL);
    printf("flow_area: code=%d value=%g\n", (int)code, area);
    code = rm_fluidchannel_critical_depth(&section, 5.0, 9.81, &depth, NULL);
    printf("critical_depth: code=%d value=%.15g\n", (int)code, depth);
    return code == RM_FLUIDCHANNEL_OK ? 0 : 1;
}
```

```text
flow_area: code=0 value=3
critical_depth: code=0 value=0.656663429682135
```

This program shows an error.
The depth is below 0, so the call returns a code that is not 0 and fills the error detail.

```c
#include <stdio.h>
#include "ricemath_fluidchannel.h"

int main(void) {
    rm_fluidchannel_section section = {3.0, 0.0, 0.0, 0.0, RM_FLUIDCHANNEL_SECTION_RECTANGULAR};
    double area = 0.0;
    rm_fluidchannel_error_detail detail;
    /* A depth of 0 or less is not valid. */
    int32_t code = rm_fluidchannel_flow_area(&section, -1.0, &area, &detail);
    printf("code=%d kind=%s field=%s\n", (int)code, rm_fluidchannel_error_kind_name(code), detail.field);
    printf("reason=%s\n", detail.reason);
    return 0;
}
```

```text
code=513 kind=invalid_input field=depth
reason=must be at least 0
```

A larger program is [capi/examples/example.c](https://github.com/ricemath/ricemath-fluid-channel/blob/main/capi/examples/example.c).
It is compiled with both libraries, and each output is the same as this block.

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
It is compiled with both libraries, and each output is the same as this block.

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

The batch functions are available in the Rust library only.
Not in this language: rectangular_weir_discharge_batch, broad_crested_weir_discharge_batch, batch_kernel.

## Functions

Every function returns an `int32_t` status code.
The result goes into the `out` pointer.
`detail` is the optional error-detail pointer and is always last.
Use one consistent set of units in each call.
Depth is above the invert (the lowest point of the section).
Gravity `g` and the Manning unit factor `k` are inputs (`k` is 1 for SI and 1.486 for US customary units).
Roughness and weir coefficients are inputs. The library has no table of values.

| Function | What it does |
|---|---|
| [`manning_discharge`](#manning_discharge) | Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness. |
| [`chezy_discharge`](#chezy_discharge) | Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag. |
| [`critical_slope`](#critical_slope) | Tells you the bed slope at which the water flows at the critical depth for a given discharge. |
| [`normal_depth`](#normal_depth) | Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness. |
| [`chezy_normal_depth`](#chezy_normal_depth) | Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag. |
| [`friction_slope`](#friction_slope) | Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge. |
| [`gvf_slope`](#gvf_slope) | Tells you how fast the depth of the water changes along the channel, at one place. |
| [`standard_step_depth`](#standard_step_depth) | Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them. |
| [`direct_step_length`](#direct_step_length) | Tells you how far along the channel the water goes from one depth to another depth. |
| [`culvert_full_flow_loss`](#culvert_full_flow_loss) | Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. |
| [`culvert_outlet_control_headwater`](#culvert_outlet_control_headwater) | Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge. |
| [`flow_area`](#flow_area) | Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water. |
| [`wetted_perimeter`](#wetted_perimeter) | Tells you how much of the channel wall the water touches, when you know the shape and the depth. |
| [`top_width`](#top_width) | Tells you how wide the water surface is, when you know the shape and the depth. |
| [`hydraulic_radius`](#hydraulic_radius) | Tells you how well the channel shape carries water at a given depth. |
| [`centroid_depth`](#centroid_depth) | Tells you how far below the water surface the centre of the water area lies. |
| [`froude_number`](#froude_number) | Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. |
| [`critical_depth`](#critical_depth) | Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge. |
| [`specific_energy`](#specific_energy) | Tells you how much energy the water has, as a height, when you know the depth and the discharge. |
| [`alternate_depth`](#alternate_depth) | Tells you the second depth at which the water has the same energy. |
| [`specific_force`](#specific_force) | Tells you how hard the water pushes, at a given depth and discharge. |
| [`sequent_depth`](#sequent_depth) | Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump. |
| [`jump_head_loss`](#jump_head_loss) | Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump. |
| [`rectangular_weir_discharge`](#rectangular_weir_discharge) | Tells you how much water flows over a rectangular weir, when you know its width and the water head. |
| [`v_notch_weir_discharge`](#v_notch_weir_discharge) | Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head. |
| [`broad_crested_weir_discharge`](#broad_crested_weir_discharge) | Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head. |
| [`rectangular_weir_head`](#rectangular_weir_head) | Tells you how high the water rises over a rectangular weir, when you know the discharge and the width. |
| [`culvert_full_flow_discharge`](#culvert_full_flow_discharge) | Tells you how much water a full culvert carries, when you know how much head it loses. |
| [`culvert_outlet_control_discharge`](#culvert_outlet_control_discharge) | Tells you how much water a culvert carries, when you know the headwater level and the outlet depth. |
| [`minimum_specific_energy`](#minimum_specific_energy) | Tells you the smallest energy at which a given discharge can flow in the channel. |
| [`energy_discharge`](#energy_discharge) | Tells you how much water flows at a given depth, when the water has a given energy. |
| [`max_discharge_at_energy`](#max_discharge_at_energy) | Tells you the largest discharge that a channel can pass at a given energy. |
| [`profile_class`](#profile_class) | Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. |
| [`standard_step_profile`](#standard_step_profile) | Tells you the depth of the water at a list of places along the channel, when you know the depth at the start. |
| [`manning_roughness`](#manning_roughness) | Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope. |
| [`chezy_coefficient`](#chezy_coefficient) | Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope. |
| [`mean_boundary_shear_stress`](#mean_boundary_shear_stress) | Tells you the average drag force of the water on the channel wall, for each unit of wall area. |
| [`trapezoidal_weir_discharge`](#trapezoidal_weir_discharge) | Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head. |
| [`trapezoidal_weir_head`](#trapezoidal_weir_head) | Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope. |
| [`v_notch_weir_head`](#v_notch_weir_head) | Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle. |

The input records are described in the next section.
Each example below runs inside `main`, after this set-up code.
Each example prints the status code and the `f64` result first, then the status code and the `f32` result.

```c
#include <stdio.h>
#include "ricemath_fluidchannel.h"

static const rm_fluidchannel_section section = {3.0, 0.0, 0.0, 0.0, RM_FLUIDCHANNEL_SECTION_RECTANGULAR};
static const rm_fluidchannel_section_f32 section32 = {3.0f, 0.0f, 0.0f, 0.0f, RM_FLUIDCHANNEL_SECTION_RECTANGULAR};
static const rm_fluidchannel_reach reach = {5.0, 0.013, 0.001, 1.0, 9.81};
static const rm_fluidchannel_reach_f32 reach32 = {5.0f, 0.013f, 0.001f, 1.0f, 9.81f};
static const rm_fluidchannel_culvert culvert = {1.0, 0.0, 0.0, 20.0, 0.013, 0.5, RM_FLUIDCHANNEL_BARREL_CIRCULAR};
static const rm_fluidchannel_culvert_f32 culvert32 = {1.0f, 0.0f, 0.0f, 20.0f, 0.013f, 0.5f, RM_FLUIDCHANNEL_BARREL_CIRCULAR};
```

Not in this language: `abs`, `asin`, `cbrt`, `from_f64`, `hypot`, `is_finite`, `is_nan`, `max`, `min`, `powf`, `sqrt`, `tan`, `to_f64`.

### `manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `int32_t rm_fluidchannel_manning_discharge(const rm_fluidchannel_section *section, double depth, double n, double slope, double k, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_manning_discharge_f32(const rm_fluidchannel_section_f32 *section, float depth, float n, float slope, float k, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `n` | `double` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `slope` | `double` | none | The bed slope. | bed slope, 0 or more |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0; 1 for SI |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_manning_discharge(&section, 1.0, 0.013, 0.001, 1.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_manning_discharge_f32(&section32, 1.0f, 0.013f, 0.001f, 1.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 5.1913311860268
0 5.19133091
```

- **Method:** The library uses the Manning equation.

### `chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `int32_t rm_fluidchannel_chezy_discharge(const rm_fluidchannel_section *section, double depth, double c, double slope, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_chezy_discharge_f32(const rm_fluidchannel_section_f32 *section, float depth, float c, float slope, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `c` | `double` | m^(1/2)/s in SI | The Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `double` | none | The bed slope. | bed slope, 0 or more |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_chezy_discharge(&section, 1.0, 50.0, 0.001, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_chezy_discharge_f32(&section32, 1.0f, 50.0f, 0.001f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 3.67423461417477
0 3.67423463
```

- **Method:** The library uses the Chezy equation.

### `critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `int32_t rm_fluidchannel_critical_slope(const rm_fluidchannel_section *section, double discharge, double n, double k, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_critical_slope_f32(const rm_fluidchannel_section_f32 *section, float discharge, float n, float k, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `n` | `double` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The critical slope, a number without unit.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_critical_slope(&section, 5.0, 0.013, 1.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_critical_slope_f32(&section32, 5.0f, 0.013f, 1.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.00309525372689781
0 0.00309525267
```

- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `int32_t rm_fluidchannel_normal_depth(const rm_fluidchannel_section *section, double discharge, double n, double slope, double k, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_normal_depth_f32(const rm_fluidchannel_section_f32 *section, float discharge, float n, float slope, float k, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `n` | `double` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `slope` | `double` | none | The bed slope. | no unit, above 0 |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_normal_depth(&section, 5.0, 0.013, 0.001, 1.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_normal_depth_f32(&section32, 5.0f, 0.013f, 0.001f, 1.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.973573343474334
0 0.973573148
```

- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `int32_t rm_fluidchannel_chezy_normal_depth(const rm_fluidchannel_section *section, double discharge, double c, double slope, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_chezy_normal_depth_f32(const rm_fluidchannel_section_f32 *section, float discharge, float c, float slope, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `c` | `double` | m^(1/2)/s in SI | The Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `double` | none | The bed slope. | no unit, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_chezy_normal_depth(&section, 5.0, 50.0, 0.001, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_chezy_normal_depth_f32(&section32, 5.0f, 50.0f, 0.001f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 1.27084581747305
0 1.27084577
```

- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `int32_t rm_fluidchannel_friction_slope(const rm_fluidchannel_section *section, double depth, double discharge, double n, double k, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_friction_slope_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float n, float k, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `n` | `double` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The friction slope, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_friction_slope(&section, 1.0, 5.0, 0.013, 1.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_friction_slope_f32(&section32, 1.0f, 5.0f, 0.013f, 1.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.000927646556263612
0 0.000927646528
```

- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `int32_t rm_fluidchannel_gvf_slope(const rm_fluidchannel_section *section, double depth, double discharge, double n, double slope, double k, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_gvf_slope_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float n, float slope, float k, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `n` | `double` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `slope` | `double` | none | The bed slope. | bed slope, any finite number |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The change of depth for each unit of length, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_gvf_slope(&section, 1.0, 5.0, 0.013, 0.001, 1.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_gvf_slope_f32(&section32, 1.0f, 5.0f, 0.013f, 0.001f, 1.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.000100933568454506
0 0.000100933663
```

- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `int32_t rm_fluidchannel_standard_step_depth(const rm_fluidchannel_section *section, const rm_fluidchannel_reach *reach, double depth, double dx, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_standard_step_depth_f32(const rm_fluidchannel_section_f32 *section, const rm_fluidchannel_reach_f32 *reach, float depth, float dx, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `reach` | `const rm_fluidchannel_reach *` | none | The flow data of one reach: discharge, n, slope, k and g. | Pointer. It must not be NULL. The caller owns it. The library only reads it. No limit beyond the rules of the other inputs. |
| `depth` | `double` | length | The depth of the water. | known depth, above 0 |
| `dx` | `double` | length | The distance to the next station. | distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The depth at the new place, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_standard_step_depth(&section, &reach, 1.2, 10.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_standard_step_depth_f32(&section32, &reach32, 1.2f, 10.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 1.19476854235822
0 1.19476855
```

- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `int32_t rm_fluidchannel_direct_step_length(const rm_fluidchannel_section *section, const rm_fluidchannel_reach *reach, double depth_start, double depth_end, uint32_t steps, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_direct_step_length_f32(const rm_fluidchannel_section_f32 *section, const rm_fluidchannel_reach_f32 *reach, float depth_start, float depth_end, uint32_t steps, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `reach` | `const rm_fluidchannel_reach *` | none | The flow data of one reach: discharge, n, slope, k and g. | Pointer. It must not be NULL. The caller owns it. The library only reads it. No limit beyond the rules of the other inputs. |
| `depth_start` | `double` | length | The start depth. | the start depth and the end depth, each above 0 |
| `depth_end` | `double` | length | The end depth. | the start depth and the end depth, each above 0 |
| `steps` | `uint32_t` | count | The number of steps. | number of equal depth steps, an integer from 1 to 4294967295; no unit |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The distance along the channel, in length units.
- **Errors:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_direct_step_length(&section, &reach, 1.2, 1.0, 4, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_direct_step_length_f32(&section32, &reach32, 1.2f, 1.0f, 4, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 -664.620753113533
0 -664.620117
```

- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `int32_t rm_fluidchannel_culvert_full_flow_loss(const rm_fluidchannel_culvert *culvert, double discharge, double k, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_culvert_full_flow_loss_f32(const rm_fluidchannel_culvert_f32 *culvert, float discharge, float k, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `const rm_fluidchannel_culvert *` | none | The culvert barrel and its data. | Pointer. It must not be NULL. The caller owns it. The library only reads it. a `Culvert` value, as above |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The head loss, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_culvert_full_flow_loss(&culvert, 5.0, 1.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_culvert_full_flow_loss_f32(&culvert32, 5.0f, 1.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 3.96831555275638
0 3.96831536
```

- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `int32_t rm_fluidchannel_culvert_outlet_control_headwater(const rm_fluidchannel_culvert *culvert, double discharge, double k, double g, double outlet_depth, double slope, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_culvert_outlet_control_headwater_f32(const rm_fluidchannel_culvert_f32 *culvert, float discharge, float k, float g, float outlet_depth, float slope, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `const rm_fluidchannel_culvert *` | none | The culvert barrel and its data. | Pointer. It must not be NULL. The caller owns it. The library only reads it. a `Culvert` value |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `outlet_depth` | `double` | length | The water depth at the culvert outlet. | water depth above the outlet floor, length, 0 or more |
| `slope` | `double` | none | The bed slope. | barrel slope, any finite number |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The headwater level, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_culvert_outlet_control_headwater(&culvert, 5.0, 1.0, 9.81, 0.5, 0.001, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_culvert_outlet_control_headwater_f32(&culvert32, 5.0f, 1.0f, 9.81f, 0.5f, 0.001f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 4.44831555275638
0 4.44831514
```

- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `int32_t rm_fluidchannel_flow_area(const rm_fluidchannel_section *section, double depth, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_flow_area_f32(const rm_fluidchannel_section_f32 *section, float depth, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle |
| `depth` | `double` | length | The depth of the water. | length, above 0; for a circle at most the diameter |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The area of the water, in length squared.
- **Errors:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_flow_area(&section, 1.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_flow_area_f32(&section32, 1.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 3
0 3
```

- **Method:** The library uses the area formula of the shape.

### `wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `int32_t rm_fluidchannel_wetted_perimeter(const rm_fluidchannel_section *section, double depth, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_wetted_perimeter_f32(const rm_fluidchannel_section_f32 *section, float depth, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0; for a circle at most the diameter |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The length of the wet wall, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_wetted_perimeter(&section, 1.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_wetted_perimeter_f32(&section32, 1.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 5
0 5
```

- **Method:** The library uses the perimeter formula of the shape.

### `top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `int32_t rm_fluidchannel_top_width(const rm_fluidchannel_section *section, double depth, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_top_width_f32(const rm_fluidchannel_section_f32 *section, float depth, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0; for a circle at most the diameter |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The width of the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_top_width(&section, 1.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_top_width_f32(&section32, 1.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 3
0 3
```

- **Method:** The library uses the surface width formula of the shape.

### `hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `int32_t rm_fluidchannel_hydraulic_radius(const rm_fluidchannel_section *section, double depth, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_hydraulic_radius_f32(const rm_fluidchannel_section_f32 *section, float depth, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0; for a circle at most the diameter |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The hydraulic radius, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_hydraulic_radius(&section, 1.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_hydraulic_radius_f32(&section32, 1.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.6
0 0.600000024
```

- **Method:** The library divides the flow area by the wetted perimeter.

### `centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `int32_t rm_fluidchannel_centroid_depth(const rm_fluidchannel_section *section, double depth, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_centroid_depth_f32(const rm_fluidchannel_section_f32 *section, float depth, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0; for a circle at most the diameter |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The depth of the centre of the water area below the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_centroid_depth(&section, 1.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_centroid_depth_f32(&section32, 1.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.5
0 0.5
```

- **Method:** The library uses the centroid formula of the shape.

### `froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `int32_t rm_fluidchannel_froude_number(const rm_fluidchannel_section *section, double depth, double discharge, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_froude_number_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume each unit of time, 0 or more |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The Froude number, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_froude_number(&section, 1.0, 5.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_froude_number_f32(&section32, 1.0f, 5.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.532125714011751
0 0.532125652
```

- **Method:** The library divides the speed of the water by the speed of a small wave.

### `critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `int32_t rm_fluidchannel_critical_depth(const rm_fluidchannel_section *section, double discharge, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_critical_depth_f32(const rm_fluidchannel_section_f32 *section, float discharge, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume each unit of time, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The critical depth, in length units.
- **Errors:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_critical_depth(&section, 5.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_critical_depth_f32(&section32, 5.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.656663429682135
0 0.656663477
```

- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `int32_t rm_fluidchannel_specific_energy(const rm_fluidchannel_section *section, double depth, double discharge, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_specific_energy_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The specific energy, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_specific_energy(&section, 1.0, 5.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_specific_energy_f32(&section32, 1.0f, 5.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 1.14157888775626
0 1.14157891
```

- **Method:** The library adds the depth and the speed head.

### `alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `int32_t rm_fluidchannel_alternate_depth(const rm_fluidchannel_section *section, double depth, double discharge, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_alternate_depth_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The alternate depth, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_alternate_depth(&section, 0.5, 5.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_alternate_depth_f32(&section32, 0.5f, 5.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.885931448913828
0 0.885931373
```

- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `int32_t rm_fluidchannel_specific_force(const rm_fluidchannel_section *section, double depth, double discharge, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_specific_force_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The specific force, in length cubed.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_specific_force(&section, 1.0, 5.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_specific_force_f32(&section32, 1.0f, 5.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 2.34947332653755
0 2.34947324
```

- **Method:** The library adds the momentum term and the pressure term.

### `sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `int32_t rm_fluidchannel_sequent_depth(const rm_fluidchannel_section *section, double depth, double discharge, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_sequent_depth_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The sequent depth, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_sequent_depth(&section, 0.4, 5.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_sequent_depth_f32(&section32, 0.4f, 5.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 1.0065607641402
0 1.00656068
```

- **Method:** The library finds the other depth that has the same specific force.

### `jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `int32_t rm_fluidchannel_jump_head_loss(const rm_fluidchannel_section *section, double depth, double discharge, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_jump_head_loss_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The energy loss, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_jump_head_loss(&section, 0.4, 5.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_jump_head_loss_f32(&section32, 0.4f, 5.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.138568004379313
0 0.138567969
```

- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `int32_t rm_fluidchannel_rectangular_weir_discharge(double width, double head, double cd, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_rectangular_weir_discharge_f32(float width, float head, float cd, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | length | The width. | length, above 0 |
| `head` | `double` | length | The head above the weir crest. | length, 0 or more |
| `cd` | `double` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_rectangular_weir_discharge(2.0, 0.3, 0.6, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_rectangular_weir_discharge_f32(2.0f, 0.3f, 0.6f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.582265918631685
0 0.582266033
```

- **Method:** The library uses the weir equation with the head to the power 3/2.

### `v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `int32_t rm_fluidchannel_v_notch_weir_discharge(double angle, double head, double cd, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_v_notch_weir_discharge_f32(float angle, float head, float cd, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `double` | radian | The full angle of the V notch. | the full angle of the notch, in radians, above 0 and below pi |
| `head` | `double` | length | The head above the weir crest. | length, 0 or more |
| `cd` | `double` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_v_notch_weir_discharge(1.5, 0.3, 0.6, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_v_notch_weir_discharge_f32(1.5f, 0.3f, 0.6f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.0650924242252033
0 0.0650924444
```

- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `int32_t rm_fluidchannel_broad_crested_weir_discharge(double width, double head, double cd, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_broad_crested_weir_discharge_f32(float width, float head, float cd, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | length | The width. | length, above 0 |
| `head` | `double` | length | The head above the weir crest. | length, 0 or more |
| `cd` | `double` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_broad_crested_weir_discharge(2.0, 0.3, 0.6, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_broad_crested_weir_discharge_f32(2.0f, 0.3f, 0.6f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.336171384861948
0 0.336171418
```

- **Method:** The library uses the equation for critical flow over the weir crest.

### `rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `int32_t rm_fluidchannel_rectangular_weir_head(double width, double discharge, double cd, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_rectangular_weir_head_f32(float width, float discharge, float cd, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | length | The width. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `cd` | `double` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_rectangular_weir_head(2.0, 5.0, 0.6, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_rectangular_weir_head_f32(2.0f, 5.0f, 0.6f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 1.2580184501833
0 1.25801849
```

- **Method:** The library turns the rectangular weir equation around.

### `culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `int32_t rm_fluidchannel_culvert_full_flow_discharge(const rm_fluidchannel_culvert *culvert, double loss, double k, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_culvert_full_flow_discharge_f32(const rm_fluidchannel_culvert_f32 *culvert, float loss, float k, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `const rm_fluidchannel_culvert *` | none | The culvert barrel and its data. | Pointer. It must not be NULL. The caller owns it. The library only reads it. a `Culvert` value |
| `loss` | `double` | length | The head loss in the barrel. | head loss, length, 0 or more |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_culvert_full_flow_discharge(&culvert, 0.3, 1.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_culvert_full_flow_discharge_f32(&culvert32, 0.3f, 1.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 1.37476204085958
0 1.37476218
```

- **Method:** The library turns the full flow loss equation around.

### `culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `int32_t rm_fluidchannel_culvert_outlet_control_discharge(const rm_fluidchannel_culvert *culvert, double headwater, double k, double g, double outlet_depth, double slope, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_culvert_outlet_control_discharge_f32(const rm_fluidchannel_culvert_f32 *culvert, float headwater, float k, float g, float outlet_depth, float slope, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `const rm_fluidchannel_culvert *` | none | The culvert barrel and its data. | Pointer. It must not be NULL. The caller owns it. The library only reads it. a `Culvert` value |
| `headwater` | `double` | length | The headwater depth. | water level above the inlet floor, length, any finite number |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `outlet_depth` | `double` | length | The water depth at the culvert outlet. | length, 0 or more |
| `slope` | `double` | none | The bed slope. | barrel slope, any finite number |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_culvert_outlet_control_discharge(&culvert, 2.0, 1.0, 9.81, 0.5, 0.001, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_culvert_outlet_control_discharge_f32(&culvert32, 2.0f, 1.0f, 9.81f, 0.5f, 0.001f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 3.09448725793809
0 3.09448743
```

- **Method:** The library finds the available head and turns the loss equation around.

### `minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `int32_t rm_fluidchannel_minimum_specific_energy(const rm_fluidchannel_section *section, double discharge, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_minimum_specific_energy_f32(const rm_fluidchannel_section_f32 *section, float discharge, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The minimum specific energy, in length units.
- **Errors:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_minimum_specific_energy(&section, 5.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_minimum_specific_energy_f32(&section32, 5.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.984995144523203
0 0.984995127
```

- **Method:** The library finds the critical depth and gives the energy there.

### `energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `int32_t rm_fluidchannel_energy_discharge(const rm_fluidchannel_section *section, double depth, double energy, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_energy_discharge_f32(const rm_fluidchannel_section_f32 *section, float depth, float energy, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `energy` | `double` | length | The specific energy. | length, above 0, and not below the depth |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_energy_discharge(&section, 1.0, 2.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_energy_discharge_f32(&section32, 1.0f, 2.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 13.2883407542101
0 13.2883415
```

- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `int32_t rm_fluidchannel_max_discharge_at_energy(const rm_fluidchannel_section *section, double energy, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_max_discharge_at_energy_f32(const rm_fluidchannel_section_f32 *section, float energy, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `energy` | `double` | length | The specific energy. | length, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The largest discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_max_discharge_at_energy(&section, 2.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_max_discharge_at_energy_f32(&section32, 2.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 14.4665130560201
0 14.4665136
```

- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `int32_t rm_fluidchannel_profile_class(const rm_fluidchannel_section *section, double depth, double discharge, double n, double slope, double k, double g, int32_t *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_profile_class_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float n, float slope, float k, float g, int32_t *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `n` | `double` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `slope` | `double` | none | The bed slope. | bed slope, any finite number, negative for an adverse bed |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `int32_t *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` is an `int32_t` profile code, 1 to 12 (M1=1, M2=2, M3=3, S1=4, S2=5, S3=6, C1=7, C3=8, H2=9, H3=10, A2=11, A3=12).
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
int32_t out;
int32_t code = rm_fluidchannel_profile_class(&section, 1.0, 5.0, 0.013, 0.001, 1.0, 9.81, &out, NULL);
printf("%d %d\n", code, (int)out);
int32_t out32;
code = rm_fluidchannel_profile_class_f32(&section32, 1.0f, 5.0f, 0.013f, 0.001f, 1.0f, 9.81f, &out32, NULL);
printf("%d %d\n", code, (int)out32);
```

```text
0 1
0 1
```

- **Method:** The library compares the depth with the normal depth and the critical depth.

### `standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `int32_t rm_fluidchannel_standard_step_profile(const rm_fluidchannel_section *section, const rm_fluidchannel_reach *reach, double depth, const double *stations, size_t stations_len, size_t depths_len, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_standard_step_profile_f32(const rm_fluidchannel_section_f32 *section, const rm_fluidchannel_reach_f32 *reach, float depth, const float *stations, size_t stations_len, size_t depths_len, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `reach` | `const rm_fluidchannel_reach *` | none | The flow data of one reach: discharge, n, slope, k and g. | Pointer. It must not be NULL. The caller owns it. The library only reads it. a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth` |
| `depth` | `double` | length | The depth of the water. | start depth, above 0 |
| `stations` | `const double *` | length | The distances from the start. | Pointer. It must not be NULL, also for an empty list. The caller owns it. distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow |
| `stations_len` | `size_t` | count | The number of stations. | distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow |
| `depths_len` | `size_t` | count | The length of the depths buffer. | a writable output list as long as `stations`; initial values are unused; output values use length units |
| `out` | `double *` | as the result | The buffer for the depths, one for each station. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success (and one depth for each completed step). |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `out` holds one depth for each station. Nothing is returned. The function writes one depth for each station into `depths`.
- **Errors:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double stations[3] = {10.0, 20.0, 30.0};
double depths[3];
int32_t code = rm_fluidchannel_standard_step_profile(&section, &reach, 1.2, stations, 3, 3, depths, NULL);
printf("%d %.15g %.15g %.15g\n", code, (double)depths[0], (double)depths[1], (double)depths[2]);
float stations32[3] = {10.0f, 20.0f, 30.0f};
float depths32[3];
code = rm_fluidchannel_standard_step_profile_f32(&section32, &reach32, 1.2f, stations32, 3, 3, depths32, NULL);
printf("%d %.9g %.9g %.9g\n", code, (double)depths32[0], (double)depths32[1], (double)depths32[2]);
```

```text
0 1.19476854235822 1.18960461340798 1.18450880256058
0 1.19476855 1.18960452 1.18450856
```

- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### `manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `int32_t rm_fluidchannel_manning_roughness(const rm_fluidchannel_section *section, double depth, double discharge, double slope, double k, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_manning_roughness_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float slope, float k, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `slope` | `double` | none | The bed slope. | no unit, above 0 |
| `k` | `double` | none | The Manning unit factor. | unit factor, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_manning_roughness(&section, 1.0, 5.0, 0.001, 1.0, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_manning_roughness_f32(&section32, 1.0f, 5.0f, 0.001f, 1.0f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.0134974610836697
0 0.0134974616
```

- **Method:** The library turns the Manning equation around to give `n`.

### `chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `int32_t rm_fluidchannel_chezy_coefficient(const rm_fluidchannel_section *section, double depth, double discharge, double slope, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_chezy_coefficient_f32(const rm_fluidchannel_section_f32 *section, float depth, float discharge, float slope, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `slope` | `double` | none | The bed slope. | no unit, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The Chezy coefficient, in square root of length per time.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_chezy_coefficient(&section, 1.0, 5.0, 0.001, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_chezy_coefficient_f32(&section32, 1.0f, 5.0f, 0.001f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 68.0413817439772
0 68.0413818
```

- **Method:** The library turns the Chezy equation around to give the coefficient.

### `mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `int32_t rm_fluidchannel_mean_boundary_shear_stress(const rm_fluidchannel_section *section, double depth, double slope, double density, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_mean_boundary_shear_stress_f32(const rm_fluidchannel_section_f32 *section, float depth, float slope, float density, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `const rm_fluidchannel_section *` | none | The channel shape. | Pointer. It must not be NULL. The caller owns it. The library only reads it. as for `flow_area` |
| `depth` | `double` | length | The depth of the water. | length, above 0 |
| `slope` | `double` | none | The bed slope. | no unit, 0 or more |
| `density` | `double` | mass per volume (kg/m³) | The density of the water. | mass of water for each unit of volume, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The shear stress, in force for each unit of area.
- **Errors:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_mean_boundary_shear_stress(&section, 1.0, 0.001, 1000.0, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_mean_boundary_shear_stress_f32(&section32, 1.0f, 0.001f, 1000.0f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 5.886
0 5.88600016
```

- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `int32_t rm_fluidchannel_trapezoidal_weir_discharge(double width, double side_slope, double head, double cd, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_trapezoidal_weir_discharge_f32(float width, float side_slope, float head, float cd, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | length | The width. | bottom width, length, above 0 |
| `side_slope` | `double` | none (horizontal per vertical) | The side slope. | horizontal over vertical, 0 or more |
| `head` | `double` | length | The head above the weir crest. | length, 0 or more |
| `cd` | `double` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_trapezoidal_weir_discharge(2.0, 1.0, 0.3, 0.6, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_trapezoidal_weir_discharge_f32(2.0f, 1.0f, 0.3f, 0.6f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 0.652137828867487
0 0.652137876
```

- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `int32_t rm_fluidchannel_trapezoidal_weir_head(double width, double side_slope, double discharge, double cd, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_trapezoidal_weir_head_f32(float width, float side_slope, float discharge, float cd, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | length | The width. | bottom width, length, above 0 |
| `side_slope` | `double` | none (horizontal per vertical) | The side slope. | 0 or more |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `cd` | `double` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_trapezoidal_weir_head(2.0, 1.0, 5.0, 0.6, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_trapezoidal_weir_head_f32(2.0f, 1.0f, 5.0f, 0.6f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 1.00439585351974
0 1.00439572
```

- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `int32_t rm_fluidchannel_v_notch_weir_head(double angle, double discharge, double cd, double g, double *out, rm_fluidchannel_error_detail *detail);`
  Single precision: `int32_t rm_fluidchannel_v_notch_weir_head_f32(float angle, float discharge, float cd, float g, float *out, rm_fluidchannel_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `double` | radian | The full angle of the V notch. | in radians, above 0 and below pi |
| `discharge` | `double` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `cd` | `double` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `double` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `out` | `double *` | as the result | Where the library writes the result. | Pointer. It must not be NULL. The caller owns it. The library writes it only on success. |
| `detail` | `rm_fluidchannel_error_detail *` | none | Where the library writes the error detail. | Pointer. It can be NULL. The caller owns it. The library writes all of it on every call. |

- **Result:** `int32_t`: the status code, 0 on success. `*out` holds the value. The head, in length units.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative. The function returns a code that is not 0, and it does not change `*out`. Use `rm_fluidchannel_error_kind(code)` for the kind. If you pass `detail`, read `detail->field` for the input to correct and `detail->reason` for the cause.
- **Example:**

```c
double out;
int32_t code = rm_fluidchannel_v_notch_weir_head(1.5, 5.0, 0.6, 9.81, &out, NULL);
printf("%d %.15g\n", code, (double)out);
float out32;
code = rm_fluidchannel_v_notch_weir_head_f32(1.5f, 5.0f, 0.6f, 9.81f, &out32, NULL);
printf("%d %.9g\n", code, (double)out32);
```

```text
0 1.70332326369141
0 1.70332325
```

- **Method:** The library turns the V-notch equation around.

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

## Errors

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

## Number types

- `f64` functions use `double`. `f32` functions use `float`.
- The `f32` struct types end with `_f32`. Integer fields and `rm_fluidchannel_error_detail` are the same for both types.
- `profile_class` writes an `int32_t` code for both types.
- The library has no stored state, so calls can run at the same time with different outputs and different detail structs.
- A circular section has two normal depths when the discharge is below the maximum. The normal-depth functions return the smaller one.


The plain functions take `double`. The `_f32` forms take and return `float`;
for example, `rm_fluidchannel_parabola_top_width_f32(1, 1, &out, NULL)`
writes `2` to a `float out`.

The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each real
input. For example, `rm_fluidchannel_parabola_top_width_ratio((rm_ratio){1,1},
(rm_ratio){1,1}, &out, NULL)` writes `2` to a `double out`.
A zero denominator is an error. Rounded forms refuse an integral ratio that
cannot be represented by `double`, including `9007199254740993/1`.

The `_i64` forms take `int64_t` inputs. For example,
`rm_fluidchannel_parabola_top_width_i64(1, 1, &out, NULL)` writes `2` to a
`double out`. An `int32_t` widens to this input type without loss.
These names matter because C silently converts an `int64_t` to `double`,
including values above 2^53, when the plain function is called.

The two exact forms, `shields_parameter` and `critical_shear_stress`, return
`rm_ratio` instead of `double`. For example, the `_i64` form of
`critical_shear_stress(1, 3, 1, 1, 1)` writes `{2,1}`. A numerator or denominator
that does not fit in `int64_t` is an error. Errors leave the output unchanged.

Section, reach and culvert inputs have matching `_ratio` and `_i64` structs;
only fields selected by the section or barrel code are converted.
The ratio and integer forms of `standard_step_profile` are absent: converting
its station arrays would need caller work storage. It retains its float forms.
Rust functions with no present C entry point have no C number forms. The full
list and the reason for each absence are in [the coverage table](../docs/c-number-forms.tsv).
All listed results follow the index: rounded results are `double`, exact results
are `rm_ratio`, and classification results remain integer codes.

## Accuracy

The validation report records 27 functions of the Rust core, with 2,342 rows for each number type.
Each row compares the library with a reference value that was computed with mpmath at 100 digits.
The largest error is 13.28 for `f64` and 7.424 for `f32`.
The unit of this error is the machine epsilon of the number type, multiplied by the size of the result.
It is not a percentage.
The checks cover the tested rows only, not all inputs and not measured data.
The full numbers are in the [validation report](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/validation-report.json).

## Release notes

- 0.1.1 (2026-12-08): the C library has the 40 functions of the Rust crate release 0.1.1. It is in this repository only. It is in no package registry.
- 0.1.0 (2026-12-08): the Rust crate only.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).

## Numbers with an uncertainty

`direct_step_length_u`: not exported, the C form comes with its own task.

The optional header `ricemath_fluid_channel_uncertain.h` is for measured inputs. Each measured input has a
value and a standard deviation, and the result has a standard deviation too. The plain header is not
changed and does not know these types. The C archive holds both headers in `include/`.

The names follow one rule. For each plain call `rm_fluidchannel_<name>` there is a measured call
`rm_fluidchannel_<name>_u` (double) and `rm_fluidchannel_<name>_f32_u` (float).

| | Plain call | Measured call |
|---|---|---|
| Header | `ricemath_fluidchannel.h` | `ricemath_fluid_channel_uncertain.h` |
| Each real input | `double` | `rm_measured` (`value`, `std_dev`) |
| Result | `double *out` | `rm_measured_out *out` (`value`, `std_dev`, `note`) |
| Errors | status and `detail` | the same status and `detail` |

Here are both calls for a rectangular weir. The program also shows a head with a wide standard deviation and a
head with a bad standard deviation, and it reads `note` after every status 0:

```c
#include <stdio.h>
#include "ricemath_fluidchannel.h"
#include "ricemath_fluid_channel_uncertain.h"

static void show(const char *label, int32_t status, const rm_measured_out *out)
{
    if (status != 0) {
        printf("%s: error, status %d\n", label, (int)status);
    } else if ((out->note & 255) == 2) {
        printf("%s: unavailable, %s\n", label, rm_fluidchannel_note_text(out->note));
    } else if (out->note != 0) {
        printf("%s: %.4f +- %.4f, warning: %s\n", label, out->value, out->std_dev,
               rm_fluidchannel_note_text(out->note));
    } else {
        printf("%s: %.4f +- %.4f\n", label, out->value, out->std_dev);
    }
}

int main(void)
{
    double plain = 0.0;
    rm_measured_out out;
    rm_measured width = {2.0, 0.02}, cd = {0.6, 0.0}, g = {9.81, 0.0};
    rm_measured head = {0.3, 0.003}, wide = {0.3, 0.2}, bad = {0.3, -0.1};
    int32_t status;

    status = rm_fluidchannel_rectangular_weir_discharge(2.0, 0.3, 0.6, 9.81, &plain, NULL);
    printf("plain: status %d, %.4f\n", (int)status, plain);
    status = rm_fluidchannel_rectangular_weir_discharge_u(width, head, cd, g, &out, NULL);
    show("measured", status, &out);
    status = rm_fluidchannel_rectangular_weir_discharge_u(width, wide, cd, g, &out, NULL);
    show("wide head", status, &out);
    status = rm_fluidchannel_rectangular_weir_discharge_u(width, bad, cd, g, &out, NULL);
    show("bad std_dev", status, &out);
    return 0;
}
```

```text
plain: status 0, 0.5823
measured: 0.5823 +- 0.0105
wide head: 0.5823 +- 0.5823, warning: near_limit: input 2
bad std_dev: error, status 513
```

### Valid warnings and unavailable results

- Read `out->note` after status 0. It is 0 for a normal result. Else it is `kind + 256 * (input position + 1)`.
- Kind 1 is a warning: an input, or a corner within 2 standard deviations of an input limit, is near a limit
  (`near_limit`). The result is still valid, and `value` and `std_dev` are finite.
- Kind 2 means that this output is unavailable, for example when one of several outputs jumps. Only then are `value`
  and `std_dev` NaN. Other outputs of the same call keep their values.
- `rm_fluidchannel_note_text(note)` returns a static text such as `near_limit: input 2`. Do not free it.
- An error returns the plain error codes and does not write `out`. A negative, infinite or NaN `std_dev` is
  `invalid_input`, with detail field `std_dev`. So are a nominal value outside its range and a jump of the only output.

### Units

The `std_dev` of an input has the unit of its `value`. The `std_dev` of the result has the unit of the result.
It is one standard deviation, not a range and not a percentage. A temperature difference has the same size in
degrees Celsius and in kelvin, so give a `std_dev` of a temperature as a difference. The library has no
temperature input; its inputs are lengths, slopes, coefficients and flows. Use `std_dev` 0 for an exact input.
The inputs are independent. A section, reach or culvert is the `_u` struct of the same name, with a measured
value in each real field; `kind` and `barrel` stay plain integers.

The layouts of `rm_measured`, `rm_measured_out`, `rm_measured_f32` and `rm_measured_out_f32` are frozen
(the value and `std_dev` fields in that order, then the `int32_t` note). Each has its own definition guard
(`RM_MEASURED_DEFINED`, `RM_MEASURED_OUT_DEFINED`, `RM_MEASURED_F32_DEFINED`, `RM_MEASURED_OUT_F32_DEFINED`),
so a second library header can define the same types.

### The lower-level form

Each measured call has a `_propagate` form (`_propagate_f32` for float) that takes plain values and arrays.
`std_dev` has one entry for each real input, `corr` is NULL for independent inputs, and the result has an
optional gradient array `out_grad` with one entry for each input:

```c
#include <stdio.h>
#include "ricemath_fluidchannel.h"
#include "ricemath_fluid_channel_uncertain.h"

int main(void)
{
    double std_dev[4] = {0.02, 0.003, 0.0, 0.0};
    double value = 0.0, spread = 0.0, grad[4] = {0.0, 0.0, 0.0, 0.0};
    int32_t note = -1;
    int32_t status = rm_fluidchannel_rectangular_weir_discharge_propagate(
        2.0, 0.3, 0.6, 9.81, std_dev, NULL, &value, &spread, &note, grad, NULL);
    printf("status %d, note %d\n", (int)status, (int)note);
    printf("%.4f +- %.4f\n", value, spread);
    printf("d/dwidth %.4f, d/dhead %.4f\n", grad[0], grad[1]);
    return 0;
}
```

```text
status 0, note 0
0.5823 +- 0.0105
d/dwidth 0.2911, d/dhead 2.9113
```

The functions come from `tools/gen_capi_measured.py`; the tests are `capi/tests/measured.c` and
`capi/tests/measured_coexist.c`, run by `capi/tests/measured_c.rs`.

## Technical notes

The header is generated, and the gate checks it with `--check`:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

### no_std static library

Installing the target is a toolchain setup step. With it installed, build:

```sh
cargo rustc --release -p ricemath-fluid-channel-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The result is `target/thumbv7em-none-eabihf/release/libricemath_fluid_channel_capi.a`.
Use the same header and link into firmware without `-ldl -lpthread -lm`.
The panic handler loops forever. Firmware must link one Rust static library only.
The gate builds this library when the target is installed, and always compiles the no_std code on the host.

### Documentation examples

The gate runs `capi/tests/docs_examples.rs`.
It compiles every example of this page and compares each output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
