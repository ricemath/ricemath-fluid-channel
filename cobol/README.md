# fluidchannel for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#vb)

Use fluidchannel from COBOL to find how water behaves in an open channel, a pipe under a road, a weir or over a loose bed. You can find the area of the water, the flow in a channel for a given depth, the depth for a given flow, and how fast loose sand and gravel move. The library calls the C library, so each number is the same as in the other languages.

## Install

You need GnuCOBOL 3 or later (`cobc`) and a Rust toolchain. Build the C library once, from a checkout of the repository:

```text
cargo build --release -p ricemath-fluid-channel-capi
```

The copybooks are in `cobol/copy/`. Put `COPY FCCONST.` and `COPY FCSTRUCT.` in your WORKING-STORAGE SECTION. Then compile and link your program with the C library:

```text
cobc -x -free -fstatic-call -I cobol/copy my.cob target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm -o my
```

`bash cobol/build.sh` builds and runs the tests and the examples in this way.

## Quick start

This program, `cobol/examples/example.cob`, gets two results and then shows an error. The channel is a rectangle 3 m wide.

```cobol
           MOVE 3.0 TO FC-SECTION-WIDTH
           MOVE RM-FC-SECTION-RECTANGULAR TO FC-SECTION-KIND
           CALL "rm_fluidchannel_flow_area" USING
               BY REFERENCE FC-SECTION BY VALUE DEPTH
               BY REFERENCE AREA-OUT BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           CALL "rm_fluidchannel_manning_discharge" USING
               BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE ROUGHNESS
               BY VALUE SLOPE BY VALUE FACTOR
               BY REFERENCE DISCHARGE BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
```

The program sets the depth to 1.0 m, the Manning roughness to 0.03, the slope to 0.001 and the unit factor to 1.0. Run it with `bash cobol/build.sh`. It prints:

```text
area =     3.000 m^2, status = 0
discharge =     2.249 m^3/s, status = 0
status = 3, kind = invalid_input out_of
argument depth               : must be at most the diameter of a circular section
```

The last two lines come from a call that fails: a pipe 1.2 m wide with a water depth of 1.8 m.

## How to read an error

Every function returns a status. A status of 0 is success. Any other status is an error, and the result is not set. When a call fails, the process does not stop. The record `FC-ERROR-DETAIL` says what was wrong:

- `FC-DETAIL-FIELD` is the name of the input at fault, for example `depth`.
- `FC-DETAIL-REASON` is the reason in words.
- `rm_fluidchannel_error_kind_name` gives the name of a status code. The constants `RM-FC-INVALID-INPUT`, `RM-FC-OUT-OF-RANGE` and `RM-FC-NO-VALUE` are in the copybook `FCCONST`.

Always check the status before you use a result.

## Functions

Each C function is called with `CALL "rm_fluidchannel_<name>"`. Pass the section, reach or culvert record `BY REFERENCE`, each number `BY VALUE` as `COMP-2`, then the result and `FC-ERROR-DETAIL` `BY REFERENCE`, and take the status with `RETURNING`. The result is one `COMP-2` number, unless the table says another type. Use one unit system for all inputs. The unit factor `k` is 1.0 in SI units and 1.486 in US units. Gravity `g` is 9.80665 m/s^2 in SI units. Build a section with `FC-SECTION-KIND` set to `RM-FC-SECTION-RECTANGULAR` (width), `RM-FC-SECTION-TRAPEZOIDAL` (bottom width, side slope), `RM-FC-SECTION-TRIANGULAR` (side slope) or `RM-FC-SECTION-CIRCULAR` (diameter).

**Section geometry** (inputs: section, depth in m). Results are in m^2 or m.

| Name | Result |
|---|---|
| `flow_area` | area of the water, m^2 |
| `wetted_perimeter` | length of the wet boundary, m |
| `top_width` | width of the water surface, m |
| `hydraulic_radius` | area divided by wetted perimeter, m |
| `centroid_depth` | depth of the centre of the water, m |

**Flow, energy and jump** (inputs: section, then the numbers shown; `discharge` in m^3/s, `energy` in m).

| Name | Inputs after the section | Result |
|---|---|---|
| `froude_number` | `depth`, `discharge`, `g` | Froude number, no unit |
| `critical_depth` | `discharge`, `g` | depth where Froude is 1, m |
| `specific_energy` | `depth`, `discharge`, `g` | energy head, m |
| `alternate_depth` | `depth`, `discharge`, `g` | depth with the same energy, m |
| `minimum_specific_energy` | `discharge`, `g` | smallest energy head, m |
| `energy_discharge` | `depth`, `energy`, `g` | discharge, m^3/s |
| `max_discharge_at_energy` | `energy`, `g` | largest discharge, m^3/s |
| `specific_force` | `depth`, `discharge`, `g` | force per unit weight, m^3 |
| `sequent_depth` | `depth`, `discharge`, `g` | depth after a jump, m |
| `jump_head_loss` | `depth`, `discharge`, `g` | energy lost in a jump, m |

**Uniform flow and roughness** (inputs: section, then the numbers shown; `n` is Manning roughness, `c` is the Chezy coefficient, `slope` is m/m).

| Name | Inputs after the section | Result |
|---|---|---|
| `manning_discharge` | `depth`, `n`, `slope`, `k` | discharge, m^3/s |
| `chezy_discharge` | `depth`, `c`, `slope` | discharge, m^3/s |
| `normal_depth` | `discharge`, `n`, `slope`, `k` | depth for uniform flow, m |
| `chezy_normal_depth` | `discharge`, `c`, `slope` | depth for uniform flow, m |
| `critical_slope` | `discharge`, `n`, `k`, `g` | slope where flow is critical, m/m |
| `friction_slope` | `depth`, `discharge`, `n`, `k` | friction slope, m/m |
| `manning_roughness` | `depth`, `discharge`, `slope`, `k` | Manning n |
| `chezy_coefficient` | `depth`, `discharge`, `slope` | Chezy coefficient |
| `mean_boundary_shear_stress` | `depth`, `slope`, `density`, `g` | stress on the bed, Pa |

**Gradually varied flow** (inputs: section; `FC-REACH` holds discharge, n, slope, k and g).

| Name | Inputs | Result |
|---|---|---|
| `gvf_slope` | section, `depth`, `discharge`, `n`, `slope`, `k`, `g` | slope of the water surface |
| `standard_step_depth` | section, reach, `depth`, `dx` | depth after a step of `dx` m |
| `direct_step_length` | section, reach, `depth_start`, `depth_end`, `steps` (`BINARY-LONG`) | length, m |
| `profile_class` | section, `depth`, `discharge`, `n`, `slope`, `k`, `g` | class code (`BINARY-LONG`) |

**Weirs** (inputs in m, m^3/s; `cd` is the discharge coefficient).

| Name | Inputs | Result |
|---|---|---|
| `rectangular_weir_discharge` | `width`, `head`, `cd`, `g` | discharge, m^3/s |
| `rectangular_weir_head` | `width`, `discharge`, `cd`, `g` | head, m |
| `broad_crested_weir_discharge` | `width`, `head`, `cd`, `g` | discharge, m^3/s |
| `v_notch_weir_discharge` | `angle` (radians), `head`, `cd`, `g` | discharge, m^3/s |
| `v_notch_weir_head` | `angle`, `discharge`, `cd`, `g` | head, m |
| `trapezoidal_weir_discharge` | `width`, `side_slope`, `head`, `cd`, `g` | discharge, m^3/s |
| `trapezoidal_weir_head` | `width`, `side_slope`, `discharge`, `cd`, `g` | head, m |

**Culverts** (inputs: `FC-CULVERT` with `FC-CULVERT-BARREL` set to `RM-FC-BARREL-CIRCULAR` or `RM-FC-BARREL-BOX`; the culvert has a length in m, Manning n and an entrance loss).

| Name | Inputs after the culvert | Result |
|---|---|---|
| `culvert_full_flow_loss` | `discharge`, `k`, `g` | head loss, m |
| `culvert_full_flow_discharge` | `loss`, `k`, `g` | discharge, m^3/s |
| `culvert_outlet_control_headwater` | `discharge`, `k`, `g`, `outlet_depth`, `slope` | headwater level, m |
| `culvert_outlet_control_discharge` | `headwater`, `k`, `g`, `outlet_depth`, `slope` | discharge, m^3/s |

**Parabola, compound sections and sediment** (no section record; all numbers by value).

| Name | Inputs | Result |
|---|---|---|
| `parabola_area` | `c`, `depth` | area, m^2 |
| `parabola_wetted_perimeter` | `c`, `depth` | wet length, m |
| `parabola_top_width` | `c`, `depth` | surface width, m |
| `parabola_hydraulic_radius` | `c`, `depth` (above 0) | m |
| `compound_flow_area` | `bottom_width`, `side_slope`, `bank_height`, `left_width`, `right_width`, `depth` | area, m^2 |
| `compound_wetted_perimeter` | the same six | m |
| `compound_top_width` | the same six | m |
| `compound_hydraulic_radius` | the same six (`depth` above 0) | m |
| `compound_conveyance_dcm` | the six, then `n_main`, `n_plain`, `k` | conveyance, m^3/s |
| `compound_conveyance_scm` | the six, then `n_main`, `n_plain`, `k` | conveyance, m^3/s |
| `shields_parameter` | `shear_stress` (Pa), `sediment_density`, `water_density` (kg/m^3), `grain_diameter` (m), `g` | no unit |
| `critical_shear_stress` | `critical_shields`, the two densities, `grain_diameter`, `g` | Pa |
| `bedload_mpm` | `shear_stress`, `critical_shields`, the two densities, `grain_diameter`, `g` | bed load, m^2/s |
| `bedload_eb` | the same six, then `viscosity` (m^2/s) | bed load, m^2/s |

For example, a parabola with `c` = 1.5 and `depth` = 4.0 gives an area of 16.0 m^2. A grain of 0.002 m in a stress of 5 Pa gives a Shields parameter of 0.15445 and, with a critical value of 0.047, a bed load of 1.01396e-4 m^2/s (`bedload_mpm`). `cobol/tests/expansion.cob` checks each of these calls against the reference data.

## Measured inputs and uncertainty

A measured call takes one standard deviation per input. Copy `FCUDATA` into WORKING-STORAGE,
copy `FCUPROC` after `STOP RUN`, and `PERFORM` the paragraph `<FUNCTION-NAME>-U`. The paragraph
calls the C `_propagate` function of the same name with the arrays passed by reference.

| Plain call | Measured call |
|---|---|
| `CALL "rm_fluidchannel_flow_area" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY REFERENCE AREA-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V` | `MOVE 0.5 TO FC-U-X(1)`, `MOVE 0.01 TO FC-U-STD(3)`, `PERFORM FLOW-AREA-U` |

- `FC-U-X(1..)` hold the scalar inputs in plain argument order; the section, reach or culvert
  keeps its plain record.
- `FC-U-STD(1..)` hold one standard deviation per input in the order of the C header (section
  dimensions 1 and 2 first, then the scalar inputs). A zero is an exact input.
- Set `FC-U-CORR-USED` to 1 and fill `FC-U-CORR` (row-major N x N) for correlated inputs;
  otherwise the inputs are independent.
- Results: `FC-U-VALUE`, `FC-U-STD-DEV`, `FC-U-GRAD(1..N)`, `FC-U-NOTE` and `FC-U-STATUS`.
  A negative, infinite or NaN deviation is an error whose detail field is `std_dev`.
- Note access: `PERFORM FC-NOTE-TEXT-U` puts the text of `FC-U-NOTE` in `FC-U-NOTE-TEXT`, for
  example `near_limit: input 3` when the two-standard-deviation interval of an input leaves its
  range. The call still succeeds with a full result.

The plain calls do not change: their signatures, results, errors and dependencies stay as they
were. `examples/measured.cob` is the full program.

## Release notes

Newest first. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

- **Unreleased:** COBOL has a user page, copybooks for the C library, measured entries `<FUNCTION-NAME>-U`, and the parabola, compound-section and sediment functions. The package is not released yet. Build from a checkout, as the Install section shows.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues). The source is in the [cobol folder](https://github.com/ricemath/ricemath-fluid-channel/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
