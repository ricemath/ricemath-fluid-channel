# ricemath.fluidchannel, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

In MATLAB and Octave you call the functions as `ricemath.fluidchannel.<name>(...)`. Every function works on numbers and arrays in `double` or `single`. The package is in this repository only. It is in no package registry.

## Install

**Supported:** Octave 8.0.0 or newer, and MATLAB (the build uses the `-R2018a` API) with a C compiler. The steps below are for Linux. Other systems need the matching C static library and system link flags. MATLAB is not run by the project tests. Octave is.

You build from a checkout of the repository. You need Cargo, Python 3 and a C compiler. For Octave you also need `mkoctfile`.

**Import line:** none. MATLAB and Octave find the functions through the package name after `addpath` (or `pkg load` for Octave).

### Build with Octave
From the repository root, with Cargo, Python 3, Octave >= 8.0.0 and `mkoctfile` (the Octave development tools) installed, run these commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-channel-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidchannel_mex.mex
```

In Octave, from the repository root:

```matlab
root = pwd;
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'), fullfile(root, 'matlab/pkg'));
eval(fileread('matlab/examples/example.m'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target/matlab/ricemath_fluidchannel_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidchannel');
```

In a fresh Octave session, use `pkg load ricemath-fluidchannel`; uninstall with `pkg uninstall -local ricemath-fluidchannel`. `build_pkg(out_dir, mex_file)` returns the absolute
`ricemath-fluidchannel-0.1.2.tar.gz` path outside the checkout. It includes wrappers, dispatch helper, gateway source, MEX, generated INDEX, DESCRIPTION, and both licences (MIT
also as COPYING). `onCleanup` removes staging; only the archive remains. The builder never writes into the checkout.
### Build with MATLAB
This project supplies no MATLAB licence. With a configured C compiler, build the release C library as above, then on Linux run this from MATLAB
at the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_channel_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidchannel_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
eval(fileread('matlab/examples/example.m'));
```

Other operating systems need the matching C static library and system link flags. You can run MATLAB `checkcode` as a separate step. The Octave package builder and
`%!test` harness are Octave tools; use `addpath` for MATLAB.
### What differs between MATLAB and Octave

- Octave builds the MEX file with `mkoctfile` and installs an Octave package with `pkg`. MATLAB builds it with `mex` and uses `addpath`.
- Octave tests are in the repository. The MATLAB `checkcode` step is a manual step that you can run.
- The functions, the error identifiers and the results are the same in both. Octave does not need a MATLAB licence.

## Quick start

### Get a result

Run this program from the repository root, after the install steps. It finds the area, the discharge, the Froude number, the specific energy and a weir discharge of a rectangular channel 3 m wide.

```matlab
% EXAMPLE Compute channel geometry, flow, energy, and a weir discharge in SI units.
% Copyright (c) 2026 Kevin J. Rice
section = struct('kind', 0, 'width', 3);
area = ricemath.fluidchannel.flow_area(section, 1);
flow = ricemath.fluidchannel.manning_discharge(section, 1, 0.03, 0.001, 1);
froude = ricemath.fluidchannel.froude_number(section, 1, flow, 9.81);
energy = ricemath.fluidchannel.specific_energy(section, 1, flow, 9.81);
weir = ricemath.fluidchannel.rectangular_weir_discharge(2, 0.5, 0.62, 9.81);
[unused, err] = ricemath.fluidchannel.flow_area(section, -1);
fprintf('Area: %.12g m^2\n', area);
fprintf('Manning discharge: %.12g m^3/s\n', flow);
fprintf('Froude number: %.12g\n', froude);
fprintf('Specific energy: %.12g m\n', energy);
fprintf('Weir discharge: %.12g m^3/s\n', weir);
fprintf('Error: %s, field=%s, status=%.12g\n', err.kind_name, err.field, err.status);
```

<!-- expected output of matlab/examples/example.m -->
```text
Area: 3 m^2
Manning discharge: 2.24957684728 m^3/s
Froude number: 0.239411537216
Specific energy: 1.02865894208 m
Weir discharge: 1.2945980071 m^3/s
Error: invalid_input, field=depth, status=513
```

### Show an error

A bad input throws an error. This program catches it and prints the identifier and the message.

```matlab
try
    ricemath.fluidchannel.flow_area(struct('kind', 0, 'width', 3), -1);
catch fault
    fprintf('%s\n', fault.identifier);
    fprintf('%s\n', fault.message);
end
```

```text
ricemath:fluidchannel:invalid_input
invalid input depth: must be at least 0
```

The batch functions are available in the Rust library only.
Not in this language: rectangular_weir_discharge_batch, broad_crested_weir_discharge_batch, batch_kernel.

## Functions

Each name links to its section. Use one consistent set of units in each call: L is length, T is time. The units in the sections are for SI input.

| Function | MATLAB call |
|---|---|
| [`alternate_depth`](#ricemathfluidchannelalternate_depth) | `ricemath.fluidchannel.alternate_depth(section, depth, discharge, g)` |
| [`broad_crested_weir_discharge`](#ricemathfluidchannelbroad_crested_weir_discharge) | `ricemath.fluidchannel.broad_crested_weir_discharge(width, head, cd, g)` |
| [`centroid_depth`](#ricemathfluidchannelcentroid_depth) | `ricemath.fluidchannel.centroid_depth(section, depth)` |
| [`chezy_coefficient`](#ricemathfluidchannelchezy_coefficient) | `ricemath.fluidchannel.chezy_coefficient(section, depth, discharge, slope)` |
| [`chezy_discharge`](#ricemathfluidchannelchezy_discharge) | `ricemath.fluidchannel.chezy_discharge(section, depth, c, slope)` |
| [`chezy_normal_depth`](#ricemathfluidchannelchezy_normal_depth) | `ricemath.fluidchannel.chezy_normal_depth(section, discharge, c, slope)` |
| [`critical_depth`](#ricemathfluidchannelcritical_depth) | `ricemath.fluidchannel.critical_depth(section, discharge, g)` |
| [`critical_slope`](#ricemathfluidchannelcritical_slope) | `ricemath.fluidchannel.critical_slope(section, discharge, n, k, g)` |
| [`culvert_full_flow_discharge`](#ricemathfluidchannelculvert_full_flow_discharge) | `ricemath.fluidchannel.culvert_full_flow_discharge(culvert, loss, k, g)` |
| [`culvert_full_flow_loss`](#ricemathfluidchannelculvert_full_flow_loss) | `ricemath.fluidchannel.culvert_full_flow_loss(culvert, discharge, k, g)` |
| [`culvert_outlet_control_discharge`](#ricemathfluidchannelculvert_outlet_control_discharge) | `ricemath.fluidchannel.culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope)` |
| [`culvert_outlet_control_headwater`](#ricemathfluidchannelculvert_outlet_control_headwater) | `ricemath.fluidchannel.culvert_outlet_control_headwater(culvert, discharge, k, g, outlet_depth, slope)` |
| [`direct_step_length`](#ricemathfluidchanneldirect_step_length) | `ricemath.fluidchannel.direct_step_length(section, reach, depth_start, depth_end, steps)` |
| [`energy_discharge`](#ricemathfluidchannelenergy_discharge) | `ricemath.fluidchannel.energy_discharge(section, depth, energy, g)` |
| [`flow_area`](#ricemathfluidchannelflow_area) | `ricemath.fluidchannel.flow_area(section, depth)` |
| [`friction_slope`](#ricemathfluidchannelfriction_slope) | `ricemath.fluidchannel.friction_slope(section, depth, discharge, n, k)` |
| [`froude_number`](#ricemathfluidchannelfroude_number) | `ricemath.fluidchannel.froude_number(section, depth, discharge, g)` |
| [`gvf_slope`](#ricemathfluidchannelgvf_slope) | `ricemath.fluidchannel.gvf_slope(section, depth, discharge, n, slope, k, g)` |
| [`hydraulic_radius`](#ricemathfluidchannelhydraulic_radius) | `ricemath.fluidchannel.hydraulic_radius(section, depth)` |
| [`jump_head_loss`](#ricemathfluidchanneljump_head_loss) | `ricemath.fluidchannel.jump_head_loss(section, depth, discharge, g)` |
| [`manning_discharge`](#ricemathfluidchannelmanning_discharge) | `ricemath.fluidchannel.manning_discharge(section, depth, n, slope, k)` |
| [`manning_roughness`](#ricemathfluidchannelmanning_roughness) | `ricemath.fluidchannel.manning_roughness(section, depth, discharge, slope, k)` |
| [`max_discharge_at_energy`](#ricemathfluidchannelmax_discharge_at_energy) | `ricemath.fluidchannel.max_discharge_at_energy(section, energy, g)` |
| [`mean_boundary_shear_stress`](#ricemathfluidchannelmean_boundary_shear_stress) | `ricemath.fluidchannel.mean_boundary_shear_stress(section, depth, slope, density, g)` |
| [`minimum_specific_energy`](#ricemathfluidchannelminimum_specific_energy) | `ricemath.fluidchannel.minimum_specific_energy(section, discharge, g)` |
| [`standard_step_profile`](#ricemathfluidchannelstandard_step_profile) | `ricemath.fluidchannel.standard_step_profile(section, reach, depth, stations)` |
| [`normal_depth`](#ricemathfluidchannelnormal_depth) | `ricemath.fluidchannel.normal_depth(section, discharge, n, slope, k)` |
| [`profile_class`](#ricemathfluidchannelprofile_class) | `ricemath.fluidchannel.profile_class(section, depth, discharge, n, slope, k, g)` |
| [`rectangular_weir_discharge`](#ricemathfluidchannelrectangular_weir_discharge) | `ricemath.fluidchannel.rectangular_weir_discharge(width, head, cd, g)` |
| [`rectangular_weir_head`](#ricemathfluidchannelrectangular_weir_head) | `ricemath.fluidchannel.rectangular_weir_head(width, discharge, cd, g)` |
| [`sequent_depth`](#ricemathfluidchannelsequent_depth) | `ricemath.fluidchannel.sequent_depth(section, depth, discharge, g)` |
| [`specific_energy`](#ricemathfluidchannelspecific_energy) | `ricemath.fluidchannel.specific_energy(section, depth, discharge, g)` |
| [`specific_force`](#ricemathfluidchannelspecific_force) | `ricemath.fluidchannel.specific_force(section, depth, discharge, g)` |
| [`standard_step_depth`](#ricemathfluidchannelstandard_step_depth) | `ricemath.fluidchannel.standard_step_depth(section, reach, depth, dx)` |
| [`top_width`](#ricemathfluidchanneltop_width) | `ricemath.fluidchannel.top_width(section, depth)` |
| [`trapezoidal_weir_discharge`](#ricemathfluidchanneltrapezoidal_weir_discharge) | `ricemath.fluidchannel.trapezoidal_weir_discharge(width, side_slope, head, cd, g)` |
| [`trapezoidal_weir_head`](#ricemathfluidchanneltrapezoidal_weir_head) | `ricemath.fluidchannel.trapezoidal_weir_head(width, side_slope, discharge, cd, g)` |
| [`v_notch_weir_discharge`](#ricemathfluidchannelv_notch_weir_discharge) | `ricemath.fluidchannel.v_notch_weir_discharge(angle, head, cd, g)` |
| [`v_notch_weir_head`](#ricemathfluidchannelv_notch_weir_head) | `ricemath.fluidchannel.v_notch_weir_head(angle, discharge, cd, g)` |
| [`version`](#ricemathfluidchannelversion) | `ricemath.fluidchannel.version()` |
| [`wetted_perimeter`](#ricemathfluidchannelwetted_perimeter) | `ricemath.fluidchannel.wetted_perimeter(section, depth)` |

Not in this language: abs, asin, cbrt, from_f64, hypot, is_finite, is_nan, max, min, powf, sqrt, tan, to_f64.

These functions are in the Rust library. This package does not have them yet.

### The struct inputs

Some functions take a `section`, a `reach` or a `culvert`. Each one is a scalar struct. Fields that you omit are zero.

| Struct | Selector and fields |
|---|---|
| `section` | `kind=0`: `width`; `kind=1`: `bottom_width, side_slope`; `kind=2`: `side_slope`; `kind=3`: `diameter` |
| `reach` | `discharge, n, slope, k, g` |
| `culvert` | `barrel=0`: `diameter`; `barrel=1`: `span, rise`; both use `length, n, entrance_loss` |

A `reach` field is `discharge` (L³/T), `n`, `slope`, `k` and `g`. A `section` of kind 1 (trapezoid) uses `bottom_width` and `side_slope`.

### `ricemath.fluidchannel.alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `ricemath.fluidchannel.alternate_depth(section, depth, discharge, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The alternate depth, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.alternate_depth(section, 1, 2, 9.81);
fprintf('%.12g\n', value);
```

```text
0.162259764444
```

- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `ricemath.fluidchannel.broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `ricemath.fluidchannel.broad_crested_weir_discharge(width, head, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | double or single array | L | Width of the weir. | length, above 0 |
| `head` | double or single array | L | Height of the water above the weir top. | length, 0 or more |
| `cd` | double or single array | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The discharge, in volume each unit of time. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.fluidchannel.broad_crested_weir_discharge(2, 0.5, 0.62, 9.81);
fprintf('%.12g\n', value);
```

```text
0.747436507894
```

- **Method:** The library uses the equation for critical flow over the weir crest.

### `ricemath.fluidchannel.centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `ricemath.fluidchannel.centroid_depth(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The depth of the centre of the water area below the surface, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.centroid_depth(section, 1);
fprintf('%.12g\n', value);
```

```text
0.5
```

- **Method:** The library uses the centroid formula of the shape.

### `ricemath.fluidchannel.chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `ricemath.fluidchannel.chezy_coefficient(section, depth, discharge, slope)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `slope` | double or single array | none | Bed slope. | no unit, above 0 |

- **Result:** The Chezy coefficient, in square root of length per time. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.chezy_coefficient(section, 1, 2, 0.001);
fprintf('%.12g\n', value);
```

```text
27.2165526976
```

- **Method:** The library turns the Chezy equation around to give the coefficient.

### `ricemath.fluidchannel.chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `ricemath.fluidchannel.chezy_discharge(section, depth, c, slope)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `c` | double or single array | m^(1/2)/s in SI | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | double or single array | none | Bed slope. | bed slope, 0 or more |

- **Result:** The discharge, in volume each unit of time. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.chezy_discharge(section, 1, 40, 0.001);
fprintf('%.12g\n', value);
```

```text
2.93938769134
```

- **Method:** The library uses the Chezy equation.

### `ricemath.fluidchannel.chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `ricemath.fluidchannel.chezy_normal_depth(section, discharge, c, slope)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `c` | double or single array | m^(1/2)/s in SI | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | double or single array | none | Bed slope. | no unit, above 0 |

- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.chezy_normal_depth(section, 2, 40, 0.001);
fprintf('%.12g\n', value);
```

```text
0.746514965941
```

- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `ricemath.fluidchannel.critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `ricemath.fluidchannel.critical_depth(section, discharge, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume each unit of time, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The critical depth, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.critical_depth(section, 2, 9.81);
fprintf('%.12g\n', value);
```

```text
0.356491756341
```

- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `ricemath.fluidchannel.critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `ricemath.fluidchannel.critical_slope(section, discharge, n, k, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | double or single array | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `k` | double or single array | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The critical slope, a number without unit. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.critical_slope(section, 2, 0.03, 1, 9.81);
fprintf('%.12g\n', value);
```

```text
0.0165461658969
```

- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `ricemath.fluidchannel.culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `ricemath.fluidchannel.culvert_full_flow_discharge(culvert, loss, k, g)`
- **Inputs:** The culvert struct described above, head loss `loss` in length units,
  unit factor `k`, and gravity `g` in length/time squared.
- **Result:** Discharge in volume/time units, with the broadcast shape and precision of the inputs.
- **Method:** Inverts `culvert_full_flow_loss`. Invalid inputs use the error forms described below.

### `ricemath.fluidchannel.culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `ricemath.fluidchannel.culvert_full_flow_loss(culvert, discharge, k, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | scalar struct | none | The culvert. | a `Culvert` value, as above |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `k` | double or single array | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The head loss, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
culvert = struct('barrel', 0, 'diameter', 1, 'length', 20, 'n', 0.012, 'entrance_loss', 0.5);
value = ricemath.fluidchannel.culvert_full_flow_loss(culvert, 1.5, 1, 9.81);
fprintf('%.12g\n', value);
```

```text
0.345568110296
```

- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `ricemath.fluidchannel.culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `ricemath.fluidchannel.culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope)`
- **Inputs:** The culvert struct, headwater and outlet depth in length units, unit factor `k`,
  gravity `g`, and barrel slope. These use the same conventions as `culvert_outlet_control_headwater`.
- **Result:** Discharge in volume/time units, with the broadcast shape and precision of the inputs.
- **Method:** Inverts `culvert_outlet_control_headwater`. Invalid inputs use the error forms below.

### `ricemath.fluidchannel.culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `ricemath.fluidchannel.culvert_outlet_control_headwater(culvert, discharge, k, g, outlet_depth, slope)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | scalar struct | none | The culvert. | a `Culvert` value |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `k` | double or single array | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |
| `outlet_depth` | double or single array | L | Water depth at the culvert outlet. | water depth above the outlet floor, length, 0 or more |
| `slope` | double or single array | none | Bed slope. | barrel slope, any finite number |

- **Result:** The headwater level, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
culvert = struct('barrel', 0, 'diameter', 1, 'length', 20, 'n', 0.012, 'entrance_loss', 0.5);
value = ricemath.fluidchannel.culvert_outlet_control_headwater(culvert, 1.5, 1, 9.81, 0.6, 0.001);
fprintf('%.12g\n', value);
```

```text
0.925568110296
```

- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `ricemath.fluidchannel.direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `ricemath.fluidchannel.direct_step_length(section, reach, depth_start, depth_end, steps)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `reach` | scalar struct | none | The flow data of the reach. | Each field has the limit of its own name. |
| `depth_start` | double or single array | L | Depth at the start of the profile. | the start depth and the end depth, each above 0 |
| `depth_end` | double or single array | L | Depth at the end of the profile. | the start depth and the end depth, each above 0 |
| `steps` | double or single array | none | Number of equal depth steps. | number of equal depth steps, an integer from 1 to 4294967295; no unit |

- **Result:** The distance along the channel, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
reach = struct('discharge', 2, 'n', 0.03, 'slope', 0.001, 'k', 1, 'g', 9.81);
value = ricemath.fluidchannel.direct_step_length(section, reach, 1.2, 1, 10);
fprintf('%.12g\n', value);
```

```text
-533.502708134
```

- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `ricemath.fluidchannel.flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `ricemath.fluidchannel.flow_area(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The area of the water, in length squared. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.flow_area(section, 1);
fprintf('%.12g\n', value);
```

```text
3
```

- **Method:** The library uses the area formula of the shape.

### `ricemath.fluidchannel.friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `ricemath.fluidchannel.friction_slope(section, depth, discharge, n, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `n` | double or single array | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `k` | double or single array | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** The friction slope, a number without unit. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.friction_slope(section, 1, 2, 0.03, 1);
fprintf('%.12g\n', value);
```

```text
0.000790420734331
```

- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `ricemath.fluidchannel.froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `ricemath.fluidchannel.froude_number(section, depth, discharge, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume each unit of time, 0 or more |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The Froude number, a number without unit. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.froude_number(section, 1, 2, 9.81);
fprintf('%.12g\n', value);
```

```text
0.212850285605
```

- **Method:** The library divides the speed of the water by the speed of a small wave.

### `ricemath.fluidchannel.gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `ricemath.fluidchannel.gvf_slope(section, depth, discharge, n, slope, k, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `n` | double or single array | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `slope` | double or single array | none | Bed slope. | bed slope, any finite number |
| `k` | double or single array | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The change of depth for each unit of length, a number without unit. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.gvf_slope(section, 1, 2, 0.03, 0.001, 1, 9.81);
fprintf('%.12g\n', value);
```

```text
0.000219524894601
```

- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `ricemath.fluidchannel.hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `ricemath.fluidchannel.hydraulic_radius(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The hydraulic radius, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.hydraulic_radius(section, 1);
fprintf('%.12g\n', value);
```

```text
0.6
```

- **Method:** The library divides the flow area by the wetted perimeter.

### `ricemath.fluidchannel.jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `ricemath.fluidchannel.jump_head_loss(section, depth, discharge, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The energy loss, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.jump_head_loss(section, 1, 2, 9.81);
fprintf('%.12g\n', value);
```

```text
2.30073683507
```

- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `ricemath.fluidchannel.manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `ricemath.fluidchannel.manning_discharge(section, depth, n, slope, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `n` | double or single array | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `slope` | double or single array | none | Bed slope. | bed slope, 0 or more |
| `k` | double or single array | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0; 1 for SI |

- **Result:** The discharge, in volume each unit of time. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.manning_discharge(section, 1, 0.03, 0.001, 1);
fprintf('%.12g\n', value);
```

```text
2.24957684728
```

- **Method:** The library uses the Manning equation.

### `ricemath.fluidchannel.manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `ricemath.fluidchannel.manning_roughness(section, depth, discharge, slope, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `slope` | double or single array | none | Bed slope. | no unit, above 0 |
| `k` | double or single array | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.manning_roughness(section, 1, 2, 0.001, 1);
fprintf('%.12g\n', value);
```

```text
0.0337436527092
```

- **Method:** The library turns the Manning equation around to give `n`.

### `ricemath.fluidchannel.mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `ricemath.fluidchannel.mean_boundary_shear_stress(section, depth, slope, density, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `slope` | double or single array | none | Bed slope. | no unit, 0 or more |
| `density` | double or single array | kg/m³ | Density of the water. | mass of water for each unit of volume, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The shear stress, in force for each unit of area. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.mean_boundary_shear_stress(section, 1, 0.001, 1000, 9.81);
fprintf('%.12g\n', value);
```

```text
5.886
```

- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `ricemath.fluidchannel.energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `ricemath.fluidchannel.energy_discharge(section, depth, energy, g)`
- **Inputs:** The section struct, depth and specific energy in length units, and gravity `g`.
- **Result:** Discharge in volume/time units, with the broadcast shape and precision of the inputs.
- **Method:** Solves the specific-energy relation for discharge. Invalid inputs use the error forms below.

### `ricemath.fluidchannel.max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `ricemath.fluidchannel.max_discharge_at_energy(section, energy, g)`
- **Inputs:** The section struct, specific energy in length units, and gravity `g`.
- **Result:** Discharge in volume/time units, with the broadcast shape and precision of the inputs.
- **Method:** Finds the maximum discharge for the supplied energy. Invalid inputs use the error forms below.

### `ricemath.fluidchannel.minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `ricemath.fluidchannel.minimum_specific_energy(section, discharge, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The minimum specific energy, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Method:** The library finds the critical depth for the discharge and takes the specific energy at that depth.

### `ricemath.fluidchannel.normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `ricemath.fluidchannel.normal_depth(section, discharge, n, slope, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | double or single array | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `slope` | double or single array | none | Bed slope. | no unit, above 0 |
| `k` | double or single array | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.normal_depth(section, 2, 0.03, 0.001, 1);
fprintf('%.12g\n', value);
```

```text
0.919799694021
```

- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `ricemath.fluidchannel.profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `ricemath.fluidchannel.profile_class(section, depth, discharge, n, slope, k, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | double or single array | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `slope` | double or single array | none | Bed slope. | bed slope, any finite number, negative for an adverse bed |
| `k` | double or single array | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.profile_class(section, 1, 2, 0.03, 0.001, 1, 9.81);
fprintf('%.12g\n', value);
```

```text
4.94065645841e-324
```

- **Method:** The library compares the depth with the normal depth and the critical depth.

### `ricemath.fluidchannel.rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `ricemath.fluidchannel.rectangular_weir_discharge(width, head, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | double or single array | L | Width of the weir. | length, above 0 |
| `head` | double or single array | L | Height of the water above the weir top. | length, 0 or more |
| `cd` | double or single array | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The discharge, in volume each unit of time. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.fluidchannel.rectangular_weir_discharge(2, 0.5, 0.62, 9.81);
fprintf('%.12g\n', value);
```

```text
1.2945980071
```

- **Method:** The library uses the weir equation with the head to the power 3/2.

### `ricemath.fluidchannel.rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `ricemath.fluidchannel.rectangular_weir_head(width, discharge, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | double or single array | L | Width of the weir. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `cd` | double or single array | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The head, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.fluidchannel.rectangular_weir_head(2, 1.2, 0.62, 9.81);
fprintf('%.12g\n', value);
```

```text
0.47533618795
```

- **Method:** The library turns the rectangular weir equation around.

### `ricemath.fluidchannel.sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `ricemath.fluidchannel.sequent_depth(section, depth, discharge, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The sequent depth, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.sequent_depth(section, 1, 2, 9.81);
fprintf('%.12g\n', value);
```

```text
0.0836184439889
```

- **Method:** The library finds the other depth that has the same specific force.

### `ricemath.fluidchannel.specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `ricemath.fluidchannel.specific_energy(section, depth, discharge, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The specific energy, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.specific_energy(section, 1, 2, 9.81);
fprintf('%.12g\n', value);
```

```text
1.02265262204
```

- **Method:** The library adds the depth and the speed head.

### `ricemath.fluidchannel.specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `ricemath.fluidchannel.specific_force(section, depth, discharge, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The specific force, in length cubed. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.specific_force(section, 1, 2, 9.81);
fprintf('%.12g\n', value);
```

```text
1.63591573225
```

- **Method:** The library adds the momentum term and the pressure term.

### `ricemath.fluidchannel.standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `ricemath.fluidchannel.standard_step_depth(section, reach, depth, dx)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `reach` | scalar struct | none | The flow data of the reach. | Each field has the limit of its own name. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | known depth, above 0 |
| `dx` | double or single array | L | Distance to the next section; positive upstream, negative downstream. | distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow |

- **Result:** The depth at the new place, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
reach = struct('discharge', 2, 'n', 0.03, 'slope', 0.001, 'k', 1, 'g', 9.81);
value = ricemath.fluidchannel.standard_step_depth(section, reach, 1, 10);
fprintf('%.12g\n', value);
```

```text
0.997829678282
```

- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `ricemath.fluidchannel.standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `depths = ricemath.fluidchannel.standard_step_profile(section, reach, depth, stations)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `reach` | scalar struct | none | The flow data of the reach. | Each field has the limit of its own name. |
| `depth` | double or single scalar | L | Water depth at the first station. | known depth, above 0 |
| `stations` | real vector | L | Distances from the start; positive upstream for slow flow, negative downstream for fast flow. | a nonempty list of finite nonzero values of one sign, strictly growing in size |

- **Result:** A column vector with one depth for each station, in length units. Class: `double`, or `single` when any input is `single`.
- **Errors:** An input is not finite, the stations are empty or not in order, the section or reach is out of range, or a step fails. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Method:** The library runs the standard step method for each station, starting from the known depth.

### `ricemath.fluidchannel.top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `ricemath.fluidchannel.top_width(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The width of the surface, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.top_width(section, 1);
fprintf('%.12g\n', value);
```

```text
3
```

- **Method:** The library uses the surface width formula of the shape.

### `ricemath.fluidchannel.trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `ricemath.fluidchannel.trapezoidal_weir_discharge(width, side_slope, head, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | double or single array | L | Width of the weir. | bottom width, length, above 0 |
| `side_slope` | double or single array | none | Side slope: horizontal distance for each vertical distance. | horizontal over vertical, 0 or more |
| `head` | double or single array | L | Height of the water above the weir top. | length, 0 or more |
| `cd` | double or single array | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The discharge, in volume each unit of time. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.fluidchannel.trapezoidal_weir_discharge(2, 1.5, 0.5, 0.62, 9.81);
fprintf('%.12g\n', value);
```

```text
1.68297740924
```

- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `ricemath.fluidchannel.trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `ricemath.fluidchannel.trapezoidal_weir_head(width, side_slope, discharge, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | double or single array | L | Width of the weir. | bottom width, length, above 0 |
| `side_slope` | double or single array | none | Side slope: horizontal distance for each vertical distance. | 0 or more |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `cd` | double or single array | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The head, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.fluidchannel.trapezoidal_weir_head(2, 1.5, 1.2, 0.62, 9.81);
fprintf('%.12g\n', value);
```

```text
0.410449324992
```

- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `ricemath.fluidchannel.v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `ricemath.fluidchannel.v_notch_weir_discharge(angle, head, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | double or single array | radian | Full angle of the V notch. | the full angle of the notch, in radians, above 0 and below pi |
| `head` | double or single array | L | Height of the water above the weir top. | length, 0 or more |
| `cd` | double or single array | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The discharge, in volume each unit of time. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.fluidchannel.v_notch_weir_discharge(1.5708, 0.5, 0.62, 9.81);
fprintf('%.12g\n', value);
```

```text
0.258920552488
```

- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `ricemath.fluidchannel.v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `ricemath.fluidchannel.v_notch_weir_head(angle, discharge, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | double or single array | radian | Full angle of the V notch. | in radians, above 0 and below pi |
| `discharge` | double or single array | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `cd` | double or single array | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | double or single array | L/T² | Gravity. | gravity, above 0 |

- **Result:** The head, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.fluidchannel.v_notch_weir_head(1.5708, 1.2, 0.62, 9.81);
fprintf('%.12g\n', value);
```

```text
0.923370281462
```

- **Method:** The library turns the V-notch equation around.

### `ricemath.fluidchannel.wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `ricemath.fluidchannel.wetted_perimeter(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | scalar struct | none | The shape of the channel. | Fields as in the section table above; kind is 0, 1, 2 or 3. |
| `depth` | double or single array | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The length of the wet wall, in length units. Class: `double` array of the broadcast shape of the inputs. If any input is `single`, the call uses single precision and the result is a `single` array.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws an error with an identifier `ricemath:fluidchannel:<kind>` (see [Errors](#errors)). Correct the input that the message names.
- **Example:**

```matlab
section = struct('kind', 0, 'width', 3);
value = ricemath.fluidchannel.wetted_perimeter(section, 1);
fprintf('%.12g\n', value);
```

```text
5
```

- **Method:** The library uses the perimeter formula of the shape.

### `ricemath.fluidchannel.version`

- **Call:** `ricemath.fluidchannel.version()`
- **Inputs:** none.
- **Result:** The version of the C library, as a character string.
- **Errors:** none.
- **Example:**

```matlab
fprintf('%s\n', ricemath.fluidchannel.version());
```

```text
0.1.2
```

- **Method:** The call returns the version text of the C library.

## Measured inputs and uncertainty

The plain calls above do not change. A call with only numbers takes the numeric path, returns the same type and the same bits as before, and does not look at structs for a measured value.

A measured input is a scalar struct with the two fields `value` and `std_dev` (a standard deviation in the unit of the input). Put it in the place of a number, in the argument order of the plain call. Plain numbers and measured structs may be mixed in one call. A section, reach or culvert struct may hold measured fields in the same way. A struct array is rejected. The result is one struct with `value`, `std_dev` and `gradient`.

Plain call and measured call, side by side:

```matlab
rect = struct('kind', 0, 'width', 3);
area = ricemath.fluidchannel.flow_area(rect, 0.5)
```

```text
area = 1.5000
```

```matlab
rect = struct('kind', 0, 'width', struct('value', 3, 'std_dev', 0.02));
depth = struct('value', 0.5, 'std_dev', 0.01);
r = ricemath.fluidchannel.flow_area(rect, depth);
disp([r.value, r.std_dev])
disp(r.gradient)
```

```text
   1.5000   0.0316
   0.5000        0   3.0000
```

The `value` field has the same bits as the plain call. The inputs are independent: the record treats each `std_dev` as unrelated to the others, and `std_dev` is the square root of the sum of (gradient times deviation) squared. The `gradient` has one entry per input in the order of the C library (section fields first, then the scalar arguments in call order; an unused section slot has gradient 0).

For inputs that are correlated, use the gradient `g` and your own covariance matrix `C` (deviations on the diagonal): the standard deviation is `sqrt(g * C * g')`. For example, with a correlation of 0.5 between width and depth:

```matlab
s = [0.02, 0, 0.01];
C = diag(s) * [1 0 0.5; 0 1 0; 0.5 0 1] * diag(s);
sd = sqrt(r.gradient * C * r.gradient')
```

Give a temperature or other offset as a difference with its own deviation, not as two absolute measured values, when the two are correlated.

Errors and warnings:

- A negative, infinite or NaN `std_dev` raises an error that names `std_dev`. A nominal point that the core rejects raises the core error with its reason.
- If the nominal input is in range but its interval of two standard deviations leaves the range, the call returns the full result and issues a warning with the identifier `ricemath:fluidchannel:near_limit` that names the input.
- Near a seam of the function (a corner or a jump), the warning is also `near_limit`; the `std_dev` then includes the step of the seam, and the whole `gradient` comes from one side. If the seam is too close for a result, the output is unavailable: the call raises a `no_value` error that says so.
- Measured inputs use double precision. A function with no measured form raises an error.

MATLAB cannot tell a RiceMath Uncertain handle that is carried in a plain double from any other number. Such a value is read as a plain number, and its uncertainty is lost without a message. Pass a measured struct instead.

## Errors

Every function has two output forms:

```matlab
value = ricemath.fluidchannel.flow_area(section, depth);
[value, err] = ricemath.fluidchannel.flow_area(section, depth);
```

- The one-output form throws an error with the identifier `ricemath:fluidchannel:<kind_name>`. Catch it with `try` and `catch`, and read `fault.identifier` and `fault.message`.
- The two-output form returns `value = []` and an error struct `err`. On success, `err` is `[]`.
- If one element of an array fails, the whole result is empty. `err` holds the first error in column-major order.
- Gateway errors (wrong type, wrong shape, wrong command, wrong argument count) throw in both forms.

| Error field | Meaning |
|---|---|
| `status` | The C code: the kind plus 256 times the position of the argument (counted from one), or the kind alone if no argument applies. |
| `kind_name` | The kind of error. |
| `field` | The name of the input that is wrong. It can be empty. |
| `reason` | The reason, in words. |
| `message` | The formatted message. The throwing form uses it. |

The identifier ends with one of these kinds: `invalid_input` (a value is not valid), `out_of_range` (a value is outside its limits), `no_value` (no finite result exists), `no_convergence` (a search reached its step limit), `null_pointer`, `panic` and `unknown_error` (these three are not expected). See [the C error table](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md#result-codes-and-pointers).

## Number types

- Every number input is a full, real `double` or `single` array. This includes integer selectors and step counts.
- Integer classes such as `int32` are not accepted. Complex arrays, sparse arrays and struct arrays throw `invalid_input`.
- If any input is `single`, including a struct field, the call uses single precision and returns `single`. Otherwise the result is `double`.
- Inputs and scalar struct fields broadcast by singleton dimensions, including empty dimensions. Shapes that do not fit throw `invalid_input`.
- `version` returns a character string.

## Accuracy

Each element calls the C library, which calls the Rust core. The project tests compared the results of every MATLAB and Octave function with the results of the Rust core on the same test inputs, in `double` and in `single`. The tests compared the exact bits of the numbers, the error codes and the error details. The largest difference is zero: the results are the same bit for bit. Display text such as `%.12g` rounds the number. A `double` result that you cast to `single` is a different calculation from a `single` call. These checks cover the test inputs. They are not measurements, and they do not cover all possible inputs.

## Release notes

### 0.1.1 (2026-12-08)

- The MATLAB and Octave support is in this repository. It is in no package registry. Build it from a checkout.

### 0.1.0 (2026-12-08)

- The first release of the Rust core, which these functions call.

The full list of releases is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).


## Technical notes

The C functions `culvert_full_flow_discharge`, `culvert_outlet_control_discharge`, `energy_discharge` and `max_discharge_at_energy` are not in the generated MATLAB API. `error_kind` and `error_kind_name` appear in the returned errors. The generated list is authoritative: `python3 -I tools/matlab/gen_mex.py --list`. Do not hand-edit `matlab/generated/`.

#### Bits
Each element calls C directly, preserving Rust result bits for its precision; the Rust core uses `libm`. Single inputs run in f32; casting a double result to single is a different
calculation. `%.12g` rounds display text. The gate compares fixture result bits, C codes and error details with native Rust in both precisions. These checks cover fixture inputs,
not measurements or all possible inputs.

### Lint and tests
Run `tools/gate.sh` from the root; success ends with `GATE GREEN`. It checks `tools/matlab/gen_mex.py --check`, MISS_HIT (`mh_style`, `mh_lint`, `mh_metric --ci` on `matlab/`), and
the gateway with GCC warnings and analyzer, clang-tidy and cppcheck. Do not hand-edit `matlab/generated/`. The accepted exception syntax is `% mh:ignore_style -- <reason>` for
style or `%| pragma Justify(mh_metric, "<metric>", "<reason>");` for metrics. The MATLAB owner step is `checkcode`; it is not part of the gate.

The gate builds the MEX and a native fixture result stream, then runs:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-channel-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FLUID_CHANNEL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks. `test_docs.m` checks the script, compares output with line-specific failures, and checks every generated
function is documented. `test_pkg.m` builds outside the checkout, then installs and loads in a separate Octave process with a temporary prefix and package list. It checks
wrapper/MEX paths, calls `flow_area`, and uninstalls; `onCleanup` removes temporary folders. The new tests take less than one minute.

The page examples are tests too. `matlab/tests/test_docs.m` runs every `matlab` block that a `text` block follows, and compares the printed output with the page. `matlab/tests/test_excel_docs.m` replays the examples of the Excel page through these functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
