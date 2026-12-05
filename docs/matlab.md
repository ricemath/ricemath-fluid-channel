# MATLAB and Octave

## Status

The `ricemath.fluidchannel` functions are not published. They call the Rust core
through the C library and one MEX gateway; there are no hydraulic formulas in the
binding. The binary Octave package is local to the platform and Octave ABI used to
build it. It is not a portable source distribution.

## Build with Octave

From the repository root, with Cargo, Python 3, Octave >= 8.0.0 and `mkoctfile`
(the Octave development tools) installed, run the gate's build commands:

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

To use the installed package alone, start a fresh Octave session and run
`pkg load ricemath-fluidchannel`. `build_pkg(out_dir, mex_file)` returns the
absolute tarball path, `ricemath-fluidchannel-0.1.0.tar.gz`. Choose an output
folder outside the checkout. Staging is removed with `onCleanup`; the archive
remains in that output folder. It includes the wrappers, dispatch helper, gateway
source, prebuilt MEX, generated function INDEX, DESCRIPTION, and both licence
files (MIT is also supplied as Octave's required COPYING file).
No build or installation file is written into the source tree by the builder.
Uninstall with `pkg uninstall -local ricemath-fluidchannel`.

## Build with MATLAB

MATLAB is not run by the gate, and this project supplies no MATLAB licence.
With a configured C compiler, build the release C library as above, then on Linux
run this from MATLAB at the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_channel_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidchannel_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
eval(fileread('matlab/examples/example.m'));
```

Other operating systems need the matching C static library and system link flags.
The owner runs MATLAB `checkcode` as a separate step (D54). The Octave package
builder and `%!test` harness are Octave tools; use `addpath` for MATLAB.

## API

Use consistent units in each call: depth above the invert, side slope as
horizontal/vertical, full notch angle in radians, caller-supplied gravity `g`,
Manning factor `k` (1 in SI, 1.486 in US customary units), roughness and weir
coefficient `cd`. No design-code factors or coefficient tables are supplied.
See [the C API](c-api.md) for domains and [the Rust specs](../spec/) for methods.

All numeric inputs are full, real `double` or `single` arrays, including integer
selectors and step counts (integer classes such as `int32` are not accepted).
Any `single` input, including a struct field, selects the C `_f32` form and a
`single` result; otherwise the result is `double`. Inputs and scalar-struct
fields broadcast by singleton dimensions, including empty dimensions; incompatible
shapes, complex/sparse inputs and struct arrays throw `invalid_input`.

Input structs use the C field names; omitted fields default to zero:

| Struct | Selector and fields |
|---|---|
| `section` | `kind=0`: `width`; `kind=1`: `bottom_width, side_slope`; `kind=2`: `side_slope`; `kind=3`: `diameter` |
| `reach` | `discharge, n, slope, k, g` |
| `culvert` | `barrel=0`: `diameter`; `barrel=1`: `span, rise`; both use `length, n, entrance_loss` |

Each table row gives the f64 C export; append `_f32` for single precision, except for `version` (no precision variant).
The MATLAB call column includes the arguments in order. Successful numeric
results are arrays of the broadcast shape, with the quantity shown under result;
there are no result struct fields. `version` returns a character string.

| C export | MATLAB call and arguments | Result |
|---|---|---|
| `rm_fluidchannel_alternate_depth` | `ricemath.fluidchannel.alternate_depth(section, depth, discharge, g)` | Alternate depth in length units. |
| `rm_fluidchannel_broad_crested_weir_discharge` | `ricemath.fluidchannel.broad_crested_weir_discharge(width, head, cd, g)` | Broad-crested weir discharge in cubed length units per time. |
| `rm_fluidchannel_centroid_depth` | `ricemath.fluidchannel.centroid_depth(section, depth)` | Centroid depth in length units. |
| `rm_fluidchannel_chezy_coefficient` | `ricemath.fluidchannel.chezy_coefficient(section, depth, discharge, slope)` | Chezy coefficient. |
| `rm_fluidchannel_chezy_discharge` | `ricemath.fluidchannel.chezy_discharge(section, depth, c, slope)` | Chezy discharge in volume/time units. |
| `rm_fluidchannel_chezy_normal_depth` | `ricemath.fluidchannel.chezy_normal_depth(section, discharge, c, slope)` | Chezy normal depth in length units. |
| `rm_fluidchannel_critical_depth` | `ricemath.fluidchannel.critical_depth(section, discharge, g)` | Critical depth in length units. |
| `rm_fluidchannel_critical_slope` | `ricemath.fluidchannel.critical_slope(section, discharge, n, k, g)` | Dimensionless critical bed slope. |
| `rm_fluidchannel_culvert_full_flow_loss` | `ricemath.fluidchannel.culvert_full_flow_loss(culvert, discharge, k, g)` | Full-barrel culvert head loss in length units. |
| `rm_fluidchannel_culvert_outlet_control_headwater` | `ricemath.fluidchannel.culvert_outlet_control_headwater(culvert, discharge, k, g, outlet_depth, slope)` | Full-barrel outlet-control headwater in length units above the inlet invert. |
| `rm_fluidchannel_direct_step_length` | `ricemath.fluidchannel.direct_step_length(section, reach, depth_start, depth_end, steps)` | Direct-step profile length in length units; a circular profile above the diameter returns code 1 alone with detail field depth. |
| `rm_fluidchannel_flow_area` | `ricemath.fluidchannel.flow_area(section, depth)` | Flow area in squared length units. |
| `rm_fluidchannel_friction_slope` | `ricemath.fluidchannel.friction_slope(section, depth, discharge, n, k)` | Dimensionless Manning friction slope. |
| `rm_fluidchannel_froude_number` | `ricemath.fluidchannel.froude_number(section, depth, discharge, g)` | Dimensionless Froude number. |
| `rm_fluidchannel_gvf_slope` | `ricemath.fluidchannel.gvf_slope(section, depth, discharge, n, slope, k, g)` | Dimensionless depth gradient along the flow. |
| `rm_fluidchannel_hydraulic_radius` | `ricemath.fluidchannel.hydraulic_radius(section, depth)` | Hydraulic radius in length units. |
| `rm_fluidchannel_jump_head_loss` | `ricemath.fluidchannel.jump_head_loss(section, depth, discharge, g)` | Jump head loss in length units. |
| `rm_fluidchannel_manning_discharge` | `ricemath.fluidchannel.manning_discharge(section, depth, n, slope, k)` | Manning discharge in volume/time units. |
| `rm_fluidchannel_manning_roughness` | `ricemath.fluidchannel.manning_roughness(section, depth, discharge, slope, k)` | Manning roughness. |
| `rm_fluidchannel_mean_boundary_shear_stress` | `ricemath.fluidchannel.mean_boundary_shear_stress(section, depth, slope, density, g)` | Mean boundary shear stress. |
| `rm_fluidchannel_normal_depth` | `ricemath.fluidchannel.normal_depth(section, discharge, n, slope, k)` | Manning normal depth in length units. |
| `rm_fluidchannel_profile_class` | `ricemath.fluidchannel.profile_class(section, depth, discharge, n, slope, k, g)` | Profile class numbered 0 through 11: M1 M2 M3 S1 S2 S3 C1 C3 H2 H3 A2 A3. |
| `rm_fluidchannel_rectangular_weir_discharge` | `ricemath.fluidchannel.rectangular_weir_discharge(width, head, cd, g)` | Rectangular weir discharge in cubed length units per time. |
| `rm_fluidchannel_rectangular_weir_head` | `ricemath.fluidchannel.rectangular_weir_head(width, discharge, cd, g)` | Rectangular weir head in length units. |
| `rm_fluidchannel_sequent_depth` | `ricemath.fluidchannel.sequent_depth(section, depth, discharge, g)` | Sequent depth in length units. |
| `rm_fluidchannel_specific_energy` | `ricemath.fluidchannel.specific_energy(section, depth, discharge, g)` | Specific energy in length units. |
| `rm_fluidchannel_specific_force` | `ricemath.fluidchannel.specific_force(section, depth, discharge, g)` | Specific force in cubed length units. |
| `rm_fluidchannel_standard_step_depth` | `ricemath.fluidchannel.standard_step_depth(section, reach, depth, dx)` | Standard-step depth in length units. |
| `rm_fluidchannel_top_width` | `ricemath.fluidchannel.top_width(section, depth)` | Top width in length units. |
| `rm_fluidchannel_trapezoidal_weir_discharge` | `ricemath.fluidchannel.trapezoidal_weir_discharge(width, side_slope, head, cd, g)` | Trapezoidal weir discharge. |
| `rm_fluidchannel_trapezoidal_weir_head` | `ricemath.fluidchannel.trapezoidal_weir_head(width, side_slope, discharge, cd, g)` | Trapezoidal weir head. |
| `rm_fluidchannel_v_notch_weir_discharge` | `ricemath.fluidchannel.v_notch_weir_discharge(angle, head, cd, g)` | V-notch weir discharge in cubed length units per time; angle in radians. |
| `rm_fluidchannel_v_notch_weir_head` | `ricemath.fluidchannel.v_notch_weir_head(angle, discharge, cd, g)` | V-notch weir head. |
| `rm_fluidchannel_version` | `ricemath.fluidchannel.version()` | C library version. |
| `rm_fluidchannel_wetted_perimeter` | `ricemath.fluidchannel.wetted_perimeter(section, depth)` | Wetted perimeter in length units. |

The C functions `standard_step_profile` (slice/buffer binding),
`culvert_full_flow_discharge`, `culvert_outlet_control_discharge`,
`minimum_specific_energy`, `energy_discharge`, and `max_discharge_at_energy`
are not exposed by the current generated MATLAB API. `error_kind` and
`error_kind_name` are represented in returned errors rather than separate calls.
The generated list is authoritative: `python3 -I tools/matlab/gen_mex.py --list`.

Both output forms are available for every wrapper:

```matlab
value = ricemath.fluidchannel.flow_area(section, depth);
[value, err] = ricemath.fluidchannel.flow_area(section, depth);
```

The one-output form throws core errors with identifier
`ricemath:fluidchannel:<kind_name>`; the two-output form returns `value=[]` and
an error struct. Success returns `err=[]`. If an array element fails, the whole
result is empty, with the first error in column-major order. Gateway validation
errors (type, shape, command, argument count) throw in both forms.

| Error field | Meaning |
|---|---|
| `status` | Full C code: kind plus 256 times the one-based C argument position, or kind alone if no argument applies |
| `kind_name` | C error kind name |
| `field` | Core input field name, possibly empty |
| `reason` | Core reason text |
| `message` | Formatted message, also used by the throwing form |

Optional `expected`, `found`, `index`, `expected_value`, and `found_value` fields
appear only if their C detail validity bits are set; this core sets none of those
bits. The identifiers use `invalid_input`, `out_of_range`, `no_value`,
`no_convergence`, `null_pointer`, `panic`, or `unknown_error` as the suffix
(see the [C error table](c-api.md#result-codes-and-pointers)).

## Bits

Each array element calls the corresponding C function, preserving Rust result
bits for the selected precision. Transcendental math is supplied by the Rust
core through `libm`. Single inputs are evaluated in f32; converting a double
result to single afterwards is a different calculation. Printed `%.12g` output
is rounded display text, not a representation of every bit.
The gate replays generated fixture rows against a separate native Rust result
stream, including result bits, C codes and error detail fields in both precisions.
These checks cover fixture inputs; they do not claim agreement with measurements
or accuracy for all possible inputs.

## Lint and tests

Run `tools/gate.sh` from the root; success ends with `GATE GREEN`. It checks
`tools/matlab/gen_mex.py --check`, MISS_HIT (`mh_style`, `mh_lint`,
`mh_metric --ci` on `matlab/`), and the gateway with GCC warnings and analyzer,
clang-tidy and cppcheck. Do not hand-edit `matlab/generated/`.
The accepted exception syntax is `% mh:ignore_style -- <reason>` for style or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` for metrics.
The MATLAB owner step is `checkcode`; it is not part of the gate.

The gate builds the MEX and a native fixture result stream, then runs:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-channel-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FLUID_CHANNEL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs the `%!test` blocks in every `test_*.m` file.
`test_docs.m` checks the script below byte for byte, compares output by line
(and names a differing line), and checks that the document names every generated
function. `test_pkg.m` builds the archive outside the checkout and starts a
separate Octave process with a temporary package prefix and local list file.
It installs, loads, verifies that the wrapper and MEX resolve inside that prefix,
calls `flow_area`, and uninstalls; `onCleanup` removes the temporary folders.
The new tests take less than one minute.

## Example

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
