# FLUIDCHANNEL: water flow in channels, in Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that you can use in a cell.

In Excel, the library has 40 custom functions. Each function name starts with `FLUIDCHANNEL.`.
You type a function in a cell, as you type `SUM`.
All numbers are double precision. There is no single precision.

## Install

**Two kinds of Excel add-in.** An Office.js add-in is a web page that Excel loads. It works in Excel on the web, on Windows and on Mac. It needs a web server to host the files. An XLL add-in is a native file that Excel on Windows loads. It does not need a web server. This page is about the Office.js add-in. For the XLL, read [the XLL page](excel-xll.md).

**What you need.**

- A version of Excel that supports custom functions in Office.js add-ins.
- Node.js, to build the add-in.
- A checkout of this repository.

**Nothing of the add-in is published.** You build it from a checkout:

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`. The web addresses in the manifest are placeholders. Replace them to host the add-in on another server.
3. In Excel, open Insert > Add-ins > Upload My Add-in. Choose the file `excel/manifest.xml`.

**Include line.** There is no import line. After you load the add-in, type `=FLUIDCHANNEL.` in a cell. Excel then lists the functions.

## Quick start

Type these values in row 1. They describe a trapezoid channel.

| | A | B | C | D | E |
|---|---|---|---|---|---|
| 1 | 0 | 2 | 1.5 | 0 | 1 |

The cells A1 to E1 are the `section`: width, bottom width, side slope, diameter and kind. Kind 1 means a trapezoid. Lengths are in metres here.

Type this formula in cell G1. It finds the Froude number for a water depth of 1.2, a flow of 6 cubic metres per second and a gravity of 9.81:

```text
=FLUIDCHANNEL.FROUDE_NUMBER(A1:E1, 1.2, 6, 9.81)
```

The cell shows `0.465546961211`. A value below 1 means the flow is slow and deep.

**Catch an error.** If you give a bad input, the cell shows an Excel error. Wrap the call in `IFERROR` to show your own text:

```text
=IFERROR(FLUIDCHANNEL.FLOW_AREA(A1:E1, -1), "Check the depth")
```

The depth -1 is below 0. The function gives `#NUM!`, and the cell shows `Check the depth`. Without `IFERROR`, hover over the cell to read the message.

## Functions

Type a function in a cell as `=FLUIDCHANNEL.<NAME>(...)`.
A record input (`section`, `culvert` or `reach`) is a range of one row. The field order is:

- `section`: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle).
- `culvert`: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box).
- `reach`: discharge, n, slope, k, g.

Lengths are in the unit that you use. The constant `k` is 1 in SI units and 1.486 in US customary units. You give every roughness and weir coefficient.

Not in this language: from_f64, to_f64, abs, min, max, sqrt, cbrt, powf, asin, tan, hypot, is_nan, is_finite, rectangular_weir_discharge_batch, broad_crested_weir_discharge_batch, batch_kernel.

Excel does not need the number methods and the batch functions. Excel has its own number type and its own functions for these jobs.

Every example below uses an array constant, such as `{0,2,1.5,0,1}`, in place of a range of cells. An array constant works the same as a range, and you can copy the formula into a cell as it is.

| Function | What it does |
|---|---|
| [`FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS`](#fluidchannelculvert_full_flow_loss) | Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. |
| [`FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER`](#fluidchannelculvert_outlet_control_headwater) | Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge. |
| [`FLUIDCHANNEL.CULVERT_FULL_FLOW_DISCHARGE`](#fluidchannelculvert_full_flow_discharge) | Tells you how much water a full culvert carries, when you know how much head it loses. |
| [`FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_DISCHARGE`](#fluidchannelculvert_outlet_control_discharge) | Tells you how much water a culvert carries, when you know the headwater level and the outlet depth. |
| [`FLUIDCHANNEL.FLOW_AREA`](#fluidchannelflow_area) | Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water. |
| [`FLUIDCHANNEL.WETTED_PERIMETER`](#fluidchannelwetted_perimeter) | Tells you how much of the channel wall the water touches, when you know the shape and the depth. |
| [`FLUIDCHANNEL.TOP_WIDTH`](#fluidchanneltop_width) | Tells you how wide the water surface is, when you know the shape and the depth. |
| [`FLUIDCHANNEL.HYDRAULIC_RADIUS`](#fluidchannelhydraulic_radius) | Tells you how well the channel shape carries water at a given depth. |
| [`FLUIDCHANNEL.CENTROID_DEPTH`](#fluidchannelcentroid_depth) | Tells you how far below the water surface the centre of the water area lies. |
| [`FLUIDCHANNEL.FROUDE_NUMBER`](#fluidchannelfroude_number) | Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. |
| [`FLUIDCHANNEL.CRITICAL_DEPTH`](#fluidchannelcritical_depth) | Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge. |
| [`FLUIDCHANNEL.SPECIFIC_ENERGY`](#fluidchannelspecific_energy) | Tells you how much energy the water has, as a height, when you know the depth and the discharge. |
| [`FLUIDCHANNEL.ALTERNATE_DEPTH`](#fluidchannelalternate_depth) | Tells you the second depth at which the water has the same energy. |
| [`FLUIDCHANNEL.MINIMUM_SPECIFIC_ENERGY`](#fluidchannelminimum_specific_energy) | Tells you the smallest energy at which a given discharge can flow in the channel. |
| [`FLUIDCHANNEL.ENERGY_DISCHARGE`](#fluidchannelenergy_discharge) | Tells you how much water flows at a given depth, when the water has a given energy. |
| [`FLUIDCHANNEL.MAX_DISCHARGE_AT_ENERGY`](#fluidchannelmax_discharge_at_energy) | Tells you the largest discharge that a channel can pass at a given energy. |
| [`FLUIDCHANNEL.SPECIFIC_FORCE`](#fluidchannelspecific_force) | Tells you how hard the water pushes, at a given depth and discharge. |
| [`FLUIDCHANNEL.SEQUENT_DEPTH`](#fluidchannelsequent_depth) | Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump. |
| [`FLUIDCHANNEL.JUMP_HEAD_LOSS`](#fluidchanneljump_head_loss) | Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump. |
| [`FLUIDCHANNEL.NORMAL_DEPTH`](#fluidchannelnormal_depth) | Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness. |
| [`FLUIDCHANNEL.CHEZY_NORMAL_DEPTH`](#fluidchannelchezy_normal_depth) | Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag. |
| [`FLUIDCHANNEL.FRICTION_SLOPE`](#fluidchannelfriction_slope) | Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge. |
| [`FLUIDCHANNEL.GVF_SLOPE`](#fluidchannelgvf_slope) | Tells you how fast the depth of the water changes along the channel, at one place. |
| [`FLUIDCHANNEL.DIRECT_STEP_LENGTH`](#fluidchanneldirect_step_length) | Tells you how far along the channel the water goes from one depth to another depth. |
| [`FLUIDCHANNEL.PROFILE_CLASS`](#fluidchannelprofile_class) | Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. |
| [`FLUIDCHANNEL.STANDARD_STEP_DEPTH`](#fluidchannelstandard_step_depth) | Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them. |
| [`FLUIDCHANNEL.STANDARD_STEP_PROFILE`](#fluidchannelstandard_step_profile) | Tells you the depth of the water at a list of places along the channel, when you know the depth at the start. |
| [`FLUIDCHANNEL.MANNING_DISCHARGE`](#fluidchannelmanning_discharge) | Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness. |
| [`FLUIDCHANNEL.CHEZY_DISCHARGE`](#fluidchannelchezy_discharge) | Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag. |
| [`FLUIDCHANNEL.CRITICAL_SLOPE`](#fluidchannelcritical_slope) | Tells you the bed slope at which the water flows at the critical depth for a given discharge. |
| [`FLUIDCHANNEL.MANNING_ROUGHNESS`](#fluidchannelmanning_roughness) | Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope. |
| [`FLUIDCHANNEL.CHEZY_COEFFICIENT`](#fluidchannelchezy_coefficient) | Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope. |
| [`FLUIDCHANNEL.MEAN_BOUNDARY_SHEAR_STRESS`](#fluidchannelmean_boundary_shear_stress) | Tells you the average drag force of the water on the channel wall, for each unit of wall area. |
| [`FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE`](#fluidchannelrectangular_weir_discharge) | Tells you how much water flows over a rectangular weir, when you know its width and the water head. |
| [`FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE`](#fluidchannelv_notch_weir_discharge) | Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head. |
| [`FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE`](#fluidchannelbroad_crested_weir_discharge) | Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head. |
| [`FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD`](#fluidchannelrectangular_weir_head) | Tells you how high the water rises over a rectangular weir, when you know the discharge and the width. |
| [`FLUIDCHANNEL.TRAPEZOIDAL_WEIR_DISCHARGE`](#fluidchanneltrapezoidal_weir_discharge) | Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head. |
| [`FLUIDCHANNEL.TRAPEZOIDAL_WEIR_HEAD`](#fluidchanneltrapezoidal_weir_head) | Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope. |
| [`FLUIDCHANNEL.V_NOTCH_WEIR_HEAD`](#fluidchannelv_notch_weir_head) | Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle. |

## Functions with an uncertainty for parabola, compound-section and sediment inputs

The 14 functions for a parabola, a compound section and loose bed material have a form for numbers that you measured. Add `_U` to the name: `FLUIDCHANNEL.PARABOLA_AREA_U`, `FLUIDCHANNEL.PARABOLA_WETTED_PERIMETER_U`, `FLUIDCHANNEL.PARABOLA_TOP_WIDTH_U`, `FLUIDCHANNEL.PARABOLA_HYDRAULIC_RADIUS_U`, `FLUIDCHANNEL.COMPOUND_FLOW_AREA_U`, `FLUIDCHANNEL.COMPOUND_WETTED_PERIMETER_U`, `FLUIDCHANNEL.COMPOUND_TOP_WIDTH_U`, `FLUIDCHANNEL.COMPOUND_HYDRAULIC_RADIUS_U`, `FLUIDCHANNEL.COMPOUND_CONVEYANCE_DCM_U`, `FLUIDCHANNEL.COMPOUND_CONVEYANCE_SCM_U`, `FLUIDCHANNEL.SHIELDS_PARAMETER_U`, `FLUIDCHANNEL.CRITICAL_SHEAR_STRESS_U`, `FLUIDCHANNEL.BEDLOAD_MPM_U`, `FLUIDCHANNEL.BEDLOAD_EB_U`.

Each form takes the arguments of the plain function. After them, it takes one standard deviation for each of them, in the same order and in the same unit. An empty cell counts as 0. The form gives one row of three cells: the value, its standard deviation and a note. The note is empty, or it says `near_limit: ` and the name of the input that is near a limit.

For example, `=FLUIDCHANNEL.PARABOLA_AREA_U(1.5, 4, 0.01, 0.02)` gives the area of a parabola, its standard deviation and a note. An invalid input gives `#NUM!`, as for the plain function. A function with a step, such as `bedload_mpm` at the critical Shields parameter, gives `#NUM!` when a standard deviation is not 0 at the step.

### `FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `=FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS(culvert, discharge, k, g)`. Type it in a cell. The inputs `culvert` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | range | lengths | One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit | See the meaning |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The head loss, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `culvert: expected one row of 7 cells`: the range has the wrong shape. Use one row of seven cells.
- `#NUM!` with `barrel: must be 0 (circle) or 1 (box)`: the last cell of `culvert` is not 0 or 1. Use 0 or 1.
- The core fails when: An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS({1.2,0,0,30,0.013,0.5,0}, 2, 1, 9.81) -> 0.31802920196
```

- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `=FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER(culvert, discharge, k, g, outlet_depth, slope)`. Type it in a cell. The inputs `culvert` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | range | lengths | One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit | See the meaning |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |
| `outlet_depth` | number | length | Depth at the outlet | at least 0, a length |
| `slope` | number | none | Barrel slope | finite, dimensionless |

- **Result:** The headwater level, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `culvert: expected one row of 7 cells`: the range has the wrong shape. Use one row of seven cells.
- `#NUM!` with `barrel: must be 0 (circle) or 1 (box)`: the last cell of `culvert` is not 0 or 1. Use 0 or 1.
- The core fails when: An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER({1.2,0,0,30,0.013,0.5,0}, 2, 1, 9.81, 0.5, 0.001) -> 0.78802920196
```

- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `FLUIDCHANNEL.CULVERT_FULL_FLOW_DISCHARGE`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `=FLUIDCHANNEL.CULVERT_FULL_FLOW_DISCHARGE(culvert, loss, k, g)`. Type it in a cell. The inputs `culvert` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | range | lengths | One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit | See the meaning |
| `loss` | number | length | Head loss | at least 0, a length |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `culvert: expected one row of 7 cells`: the range has the wrong shape. Use one row of seven cells.
- `#NUM!` with `barrel: must be 0 (circle) or 1 (box)`: the last cell of `culvert` is not 0 or 1. Use 0 or 1.
- The core fails when: An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CULVERT_FULL_FLOW_DISCHARGE({1.2,0,0,30,0.013,0.5,0}, 0.3, 1, 9.81) -> 1.94248253762
```

- **Method:** The library turns the full flow loss equation around.

### `FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_DISCHARGE`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `=FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_DISCHARGE(culvert, headwater, k, g, outlet_depth, slope)`. Type it in a cell. The inputs `culvert` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | range | lengths | One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit | See the meaning |
| `headwater` | number | length | Headwater depth | a length |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |
| `outlet_depth` | number | length | Depth at the outlet | at least 0, a length |
| `slope` | number | none | Barrel slope | finite, dimensionless |

- **Result:** The discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `culvert: expected one row of 7 cells`: the range has the wrong shape. Use one row of seven cells.
- `#NUM!` with `barrel: must be 0 (circle) or 1 (box)`: the last cell of `culvert` is not 0 or 1. Use 0 or 1.
- The core fails when: An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_DISCHARGE({1.2,0,0,30,0.013,0.5,0}, 2, 1, 9.81, 0.5, 0.001) -> 4.38674319805
```

- **Method:** The library finds the available head and turns the loss equation around.

### `FLUIDCHANNEL.FLOW_AREA`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `=FLUIDCHANNEL.FLOW_AREA(section, depth)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |

- **Result:** The area of the water, in length squared. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.FLOW_AREA({0,2,1.5,0,1}, 1.2) -> 4.56
```

- **Method:** The library uses the area formula of the shape.

### `FLUIDCHANNEL.WETTED_PERIMETER`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `=FLUIDCHANNEL.WETTED_PERIMETER(section, depth)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |

- **Result:** The length of the wet wall, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, a size is out of range, or the depth is out of range.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.WETTED_PERIMETER({0,2,1.5,0,1}, 1.2) -> 6.32666153056
```

- **Method:** The library uses the perimeter formula of the shape.

### `FLUIDCHANNEL.TOP_WIDTH`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `=FLUIDCHANNEL.TOP_WIDTH(section, depth)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |

- **Result:** The width of the surface, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, a size is out of range, or the depth is out of range.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.TOP_WIDTH({0,2,1.5,0,1}, 1.2) -> 5.6
```

- **Method:** The library uses the surface width formula of the shape.

### `FLUIDCHANNEL.HYDRAULIC_RADIUS`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `=FLUIDCHANNEL.HYDRAULIC_RADIUS(section, depth)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |

- **Result:** The hydraulic radius, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, a size is out of range, or the depth is out of range.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.HYDRAULIC_RADIUS({0,2,1.5,0,1}, 1.2) -> 0.720759278488
```

- **Method:** The library divides the flow area by the wetted perimeter.

### `FLUIDCHANNEL.CENTROID_DEPTH`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `=FLUIDCHANNEL.CENTROID_DEPTH(section, depth)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |

- **Result:** The depth of the centre of the water area below the surface, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, a size is out of range, or the depth is out of range.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CENTROID_DEPTH({0,2,1.5,0,1}, 1.2) -> 0.505263157895
```

- **Method:** The library uses the centroid formula of the shape.

### `FLUIDCHANNEL.FROUDE_NUMBER`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `=FLUIDCHANNEL.FROUDE_NUMBER(section, depth, discharge, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The Froude number, a number without unit. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.FROUDE_NUMBER({0,2,1.5,0,1}, 1.2, 6, 9.81) -> 0.465546961211
```

- **Method:** The library divides the speed of the water by the speed of a small wave.

### `FLUIDCHANNEL.CRITICAL_DEPTH`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `=FLUIDCHANNEL.CRITICAL_DEPTH(section, discharge, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The critical depth, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CRITICAL_DEPTH({0,2,1.5,0,1}, 6, 9.81) -> 0.791479998096
```

- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `FLUIDCHANNEL.SPECIFIC_ENERGY`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `=FLUIDCHANNEL.SPECIFIC_ENERGY(section, depth, discharge, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The specific energy, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.SPECIFIC_ENERGY({0,2,1.5,0,1}, 1.2, 6, 9.81) -> 1.28824168904
```

- **Method:** The library adds the depth and the speed head.

### `FLUIDCHANNEL.ALTERNATE_DEPTH`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `=FLUIDCHANNEL.ALTERNATE_DEPTH(section, depth, discharge, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The alternate depth, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.ALTERNATE_DEPTH({0,2,1.5,0,1}, 1.2, 6, 9.81) -> 0.558809965135
```

- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `FLUIDCHANNEL.MINIMUM_SPECIFIC_ENERGY`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `=FLUIDCHANNEL.MINIMUM_SPECIFIC_ENERGY(section, discharge, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The minimum specific energy, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.MINIMUM_SPECIFIC_ENERGY({0,2,1.5,0,1}, 6, 9.81) -> 1.07981643437
```

- **Method:** The library finds the critical depth and gives the energy there.

### `FLUIDCHANNEL.ENERGY_DISCHARGE`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `=FLUIDCHANNEL.ENERGY_DISCHARGE(section, depth, energy, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |
| `energy` | number | length | Specific energy | greater than 0, a length |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.ENERGY_DISCHARGE({0,2,1.5,0,1}, 1.2, 2, 9.81) -> 18.0658890066
```

- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `FLUIDCHANNEL.MAX_DISCHARGE_AT_ENERGY`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `=FLUIDCHANNEL.MAX_DISCHARGE_AT_ENERGY(section, energy, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `energy` | number | length | Specific energy | greater than 0, a length |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The largest discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.MAX_DISCHARGE_AT_ENERGY({0,2,1.5,0,1}, 2, 9.81) -> 19.9685695563
```

- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `FLUIDCHANNEL.SPECIFIC_FORCE`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `=FLUIDCHANNEL.SPECIFIC_FORCE(section, depth, discharge, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The specific force, in length cubed. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.SPECIFIC_FORCE({0,2,1.5,0,1}, 1.2, 6, 9.81) -> 3.10876420409
```

- **Method:** The library adds the momentum term and the pressure term.

### `FLUIDCHANNEL.SEQUENT_DEPTH`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `=FLUIDCHANNEL.SEQUENT_DEPTH(section, depth, discharge, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The sequent depth, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.SEQUENT_DEPTH({0,2,1.5,0,1}, 0.4, 6, 9.81) -> 1.3484038121
```

- **Method:** The library finds the other depth that has the same specific force.

### `FLUIDCHANNEL.JUMP_HEAD_LOSS`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `=FLUIDCHANNEL.JUMP_HEAD_LOSS(section, depth, discharge, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The energy loss, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.JUMP_HEAD_LOSS({0,2,1.5,0,1}, 0.4, 6, 9.81) -> 0.685663501334
```

- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `FLUIDCHANNEL.NORMAL_DEPTH`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `=FLUIDCHANNEL.NORMAL_DEPTH(section, discharge, n, slope, k)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `n` | number | set by k | Manning roughness | greater than 0, in the unit system of k |
| `slope` | number | none | Bed slope | greater than 0, dimensionless |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |

- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.NORMAL_DEPTH({0,2,1.5,0,1}, 6, 0.014, 0.001, 1) -> 1.01972107127
```

- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `FLUIDCHANNEL.CHEZY_NORMAL_DEPTH`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `=FLUIDCHANNEL.CHEZY_NORMAL_DEPTH(section, discharge, c, slope)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `c` | number | length^0.5 per second | Chezy coefficient | greater than 0 |
| `slope` | number | none | Bed slope | greater than 0, dimensionless |

- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CHEZY_NORMAL_DEPTH({0,2,1.5,0,1}, 6, 50, 0.001) -> 1.18722539141
```

- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `FLUIDCHANNEL.FRICTION_SLOPE`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `=FLUIDCHANNEL.FRICTION_SLOPE(section, depth, discharge, n, k)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | at least 0, a length |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `n` | number | set by k | Manning roughness | greater than 0, in the unit system of k |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |

- **Result:** The friction slope, a number without unit. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.FRICTION_SLOPE({0,2,1.5,0,1}, 1.2, 6, 0.014, 1) -> 0.000525099854135
```

- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `FLUIDCHANNEL.GVF_SLOPE`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `=FLUIDCHANNEL.GVF_SLOPE(section, depth, discharge, n, slope, k, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | greater than 0, a length (at most the diameter for a circle) |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `n` | number | set by k | Manning roughness | greater than 0, in the unit system of k |
| `slope` | number | none | Bed slope | finite, dimensionless (negative for an adverse bed) |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The change of depth for each unit of length, a number without unit. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.GVF_SLOPE({0,2,1.5,0,1}, 1.2, 6, 0.014, 0.001, 1, 9.81) -> 0.000606307601187
```

- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `FLUIDCHANNEL.DIRECT_STEP_LENGTH`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `=FLUIDCHANNEL.DIRECT_STEP_LENGTH(section, discharge, n, slope, k, g, depths, steps)`. Type it in a cell. The inputs `section`, `depths` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `discharge` | number | length cubed per second | Discharge | greater than 0, in the unit of the lengths cubed per second |
| `n` | number | set by k | Manning roughness | greater than 0, in the unit system of k |
| `slope` | number | none | Bed slope | finite, dimensionless (negative for an adverse bed) |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |
| `depths` | range | length | Exactly two cells, read row by row: positive first and last depths, lengths | See the meaning |
| `steps` | number | none | Number of steps | a whole number from 1 to 4294967295, dimensionless |

- **Result:** The distance along the channel, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- `#NUM!` with `steps: must be a whole number from 1 to 4294967295`: change `steps`.
- `#VALUE!` with `depths: expected exactly two cells`: give two cells.
- The core fails when: An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.DIRECT_STEP_LENGTH({0,2,1.5,0,1}, 6, 0.014, 0.001, 1, 9.81, {1,1.2}, 10) -> 487.816580066
```

- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `FLUIDCHANNEL.PROFILE_CLASS`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `=FLUIDCHANNEL.PROFILE_CLASS(section, depth, discharge, n, slope, k, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | greater than 0, a length (at most the diameter for a circle) |
| `discharge` | number | length cubed per second | Discharge | greater than 0, in the unit of the lengths cubed per second |
| `n` | number | set by k | Manning roughness | greater than 0, in the unit system of k |
| `slope` | number | none | Bed slope | finite, dimensionless (negative for an adverse bed) |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.PROFILE_CLASS({0,2,1.5,0,1}, 1.2, 6, 0.014, 0.001, 1, 9.81) -> 0
```

- **Method:** The library compares the depth with the normal depth and the critical depth.

### `FLUIDCHANNEL.STANDARD_STEP_DEPTH`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `=FLUIDCHANNEL.STANDARD_STEP_DEPTH(section, discharge, n, slope, k, g, depth, dx)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `discharge` | number | length cubed per second | Discharge | greater than 0, in the unit of the lengths cubed per second |
| `n` | number | set by k | Manning roughness | greater than 0, in the unit system of k |
| `slope` | number | none | Bed slope | finite, dimensionless (negative for an adverse bed) |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |
| `depth` | number | length | Known depth | greater than 0, a length (at most the diameter for a circle) |
| `dx` | number | length | Step length | finite and nonzero, a length; positive upstream for subcritical flow, negative downstream for supercritical flow |

- **Result:** The depth at the new place, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.STANDARD_STEP_DEPTH({0,2,1.5,0,1}, 6, 0.014, 0.001, 1, 9.81, 1.2, 10) -> 1.19398905805
```

- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `FLUIDCHANNEL.STANDARD_STEP_PROFILE`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `=FLUIDCHANNEL.STANDARD_STEP_PROFILE(section, reach, depth, stations, depths)`. Type it in a cell. The inputs `section`, `reach`, `stations`, `depths` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `reach` | range | mixed | One row: discharge, n, slope, k, g (units as in STANDARD_STEP_DEPTH) | See the meaning |
| `depth` | number | length | Known depth at the start | greater than 0, a length (at most the diameter for a circle) |
| `stations` | range | length | Station positions, read row by row, finite nonzero lengths of one sign with increasing magnitude; same direction as STANDARD_STEP_DEPTH | See the meaning |
| `depths` | range | length | Initial depth buffer, read row by row, as many cells as stations; values are replaced by the wrapper | See the meaning |

- **Result:** Nothing is returned. The function writes one depth for each station into `depths`. The result is one number in each cell of a column.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- `#VALUE!` with `reach: expected one row of five cells`: use one row of five cells.
- The core fails when: A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.STANDARD_STEP_PROFILE({0,2,1.5,0,1}, {6,0.014,0.001,1,9.81}, 1.2, {10;20;30}, {0;0;0}) -> {1.19398905805;1.18808345943;1.18228502827}
```

- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### `FLUIDCHANNEL.MANNING_DISCHARGE`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `=FLUIDCHANNEL.MANNING_DISCHARGE(section, depth, n, slope, k)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | greater than 0, a length (at most the diameter for a circle) |
| `n` | number | set by k | Manning roughness | greater than 0, in the unit system of k |
| `slope` | number | none | Bed slope | at least 0, dimensionless |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |

- **Result:** The discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.MANNING_DISCHARGE({0,2,1.5,0,1}, 1.2, 0.014, 0.001, 1) -> 8.27999932843
```

- **Method:** The library uses the Manning equation.

### `FLUIDCHANNEL.CHEZY_DISCHARGE`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `=FLUIDCHANNEL.CHEZY_DISCHARGE(section, depth, c, slope)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | greater than 0, a length (at most the diameter for a circle) |
| `c` | number | length^0.5 per second | Chezy coefficient | greater than 0, in length to the power one half per second |
| `slope` | number | none | Bed slope | at least 0, dimensionless |

- **Result:** The discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CHEZY_DISCHARGE({0,2,1.5,0,1}, 1.2, 50, 0.001) -> 6.12110695323
```

- **Method:** The library uses the Chezy equation.

### `FLUIDCHANNEL.CRITICAL_SLOPE`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `=FLUIDCHANNEL.CRITICAL_SLOPE(section, discharge, n, k, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `discharge` | number | length cubed per second | Discharge | greater than 0, in the unit of the lengths cubed per second |
| `n` | number | set by k | Manning roughness | greater than 0, in the unit system of k |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The critical slope, a number without unit. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CRITICAL_SLOPE({0,2,1.5,0,1}, 6, 0.014, 1, 9.81) -> 0.0026534960805
```

- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `FLUIDCHANNEL.MANNING_ROUGHNESS`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `=FLUIDCHANNEL.MANNING_ROUGHNESS(section, depth, discharge, slope, k)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | greater than 0, a length (at most the diameter for a circle) |
| `discharge` | number | length cubed per second | Discharge | greater than 0, in the unit of the lengths cubed per second |
| `slope` | number | none | Bed slope | greater than 0, dimensionless |
| `k` | number | none | Unit constant | greater than 0 (1 in SI, 1.486 in US customary units) |

- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.MANNING_ROUGHNESS({0,2,1.5,0,1}, 1.2, 8, 0.001, 1) -> 0.0144899988248
```

- **Method:** The library turns the Manning equation around to give `n`.

### `FLUIDCHANNEL.CHEZY_COEFFICIENT`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `=FLUIDCHANNEL.CHEZY_COEFFICIENT(section, depth, discharge, slope)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | greater than 0, a length (at most the diameter for a circle) |
| `discharge` | number | length cubed per second | Discharge | greater than 0, in the unit of the lengths cubed per second |
| `slope` | number | none | Bed slope | greater than 0, dimensionless |

- **Result:** The Chezy coefficient, in square root of length per time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.CHEZY_COEFFICIENT({0,2,1.5,0,1}, 1.2, 8, 0.001) -> 65.3476573855
```

- **Method:** The library turns the Chezy equation around to give the coefficient.

### `FLUIDCHANNEL.MEAN_BOUNDARY_SHEAR_STRESS`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `=FLUIDCHANNEL.MEAN_BOUNDARY_SHEAR_STRESS(section, depth, slope, density, g)`. Type it in a cell. The inputs `section` are ranges of cells or array constants.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range | lengths | One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit | See the meaning |
| `depth` | number | length | Depth | greater than 0, a length (at most the diameter for a circle) |
| `slope` | number | none | Bed slope | at least 0, dimensionless |
| `density` | number | mass per volume | Fluid density | greater than 0, in mass per volume |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The shear stress, in force for each unit of area. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- `#VALUE!` with `section: expected one row of 5 cells`: the range has the wrong shape. Use one row of five cells.
- `#NUM!` with `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)`: the last cell of `section` is not one of these numbers. Use one of them.
- The core fails when: An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.MEAN_BOUNDARY_SHEAR_STRESS({0,2,1.5,0,1}, 1.2, 0.001, 1000, 9.81) -> 7.07064852196
```

- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(width, head, cd, g)`. Type it in a cell.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | number | length | Crest width | greater than 0, a length |
| `head` | number | length | Head over the crest | at least 0, a length |
| `cd` | number | none | Caller-supplied discharge coefficient | greater than 0, dimensionless |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- The core fails when: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(2, 0.3, 0.62, 9.81) -> 0.601674782586
```

- **Method:** The library uses the weir equation with the head to the power 3/2.

### `FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `=FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE(angle, head, cd, g)`. Type it in a cell.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | number | radian | Full notch angle | greater than 0 and less than pi, in radians |
| `head` | number | length | Head over the notch | at least 0, a length |
| `cd` | number | none | Caller-supplied discharge coefficient | greater than 0, dimensionless |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- The core fails when: An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE(1.5708, 0.3, 0.6, 9.81) -> 0.0698721668901
```

- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `=FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE(width, head, cd, g)`. Type it in a cell.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | number | length | Crest width | greater than 0, a length |
| `head` | number | length | Head over the crest | at least 0, a length |
| `cd` | number | none | Caller-supplied discharge coefficient | greater than 0, dimensionless |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- The core fails when: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE(2, 0.3, 0.85, 9.81) -> 0.476242795221
```

- **Method:** The library uses the equation for critical flow over the weir crest.

### `FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `=FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD(width, discharge, cd, g)`. Type it in a cell.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | number | length | Crest width | greater than 0, a length |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `cd` | number | none | Caller-supplied discharge coefficient | greater than 0, dimensionless |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The head, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- The core fails when: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD(2, 0.6, 0.62, 9.81) -> 0.299443034488
```

- **Method:** The library turns the rectangular weir equation around.

### `FLUIDCHANNEL.TRAPEZOIDAL_WEIR_DISCHARGE`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `=FLUIDCHANNEL.TRAPEZOIDAL_WEIR_DISCHARGE(width, side_slope, head, cd, g)`. Type it in a cell.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | number | length | Crest width | greater than 0, a length |
| `side_slope` | number | none | Side slope | horizontal per vertical, at least 0, dimensionless |
| `head` | number | length | Head over the crest | at least 0, a length |
| `cd` | number | none | Caller-supplied discharge coefficient | greater than 0, dimensionless |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The discharge, in volume each unit of time. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- The core fails when: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.TRAPEZOIDAL_WEIR_DISCHARGE(2, 0.25, 0.3, 0.62, 9.81) -> 0.619725026064
```

- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `FLUIDCHANNEL.TRAPEZOIDAL_WEIR_HEAD`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `=FLUIDCHANNEL.TRAPEZOIDAL_WEIR_HEAD(width, side_slope, discharge, cd, g)`. Type it in a cell.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | number | length | Crest width | greater than 0, a length |
| `side_slope` | number | none | Side slope | horizontal per vertical, at least 0, dimensionless |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `cd` | number | none | Caller-supplied discharge coefficient | greater than 0, dimensionless |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The head, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- The core fails when: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.TRAPEZOIDAL_WEIR_HEAD(2, 0.25, 0.6, 0.62, 9.81) -> 0.293719421547
```

- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `FLUIDCHANNEL.V_NOTCH_WEIR_HEAD`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `=FLUIDCHANNEL.V_NOTCH_WEIR_HEAD(angle, discharge, cd, g)`. Type it in a cell.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | number | radian | Full notch angle | greater than 0 and less than pi, in radians |
| `discharge` | number | length cubed per second | Discharge | at least 0, in the unit of the lengths cubed per second |
| `cd` | number | none | Caller-supplied discharge coefficient | greater than 0, dimensionless |
| `g` | number | length per second squared | Gravity | greater than 0, in the unit of the lengths per second squared |

- **Result:** The head, in length units. The result is one number.

- **Errors:**

- `#NUM!`: the core reports `invalid_input` or `no_value`. The message names the input and the reason. Change that input to a value inside its limits.
- `#VALUE!`: the core reports another error, such as `out_of_range` or `no_convergence`. Change the inputs so that a result exists.
- The core fails when: An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.

- **Example:** Type this formula in a cell. The line after `->` is the result.

```text
=FLUIDCHANNEL.V_NOTCH_WEIR_HEAD(1.5708, 0.1, 0.6, 9.81) -> 0.34625780368
```

- **Method:** The library turns the V-notch equation around.

## Errors

A failed call shows an Excel error. Hover over the cell to read the message.

| Cause | Excel error | Message |
|---|---|---|
| The core reports `invalid_input` or `no_value` | `#NUM!` | `<code>: <input>: <reason>` |
| Any other core error (for example `out_of_range` or `no_convergence`) | `#VALUE!` | `<code>: <reason>` |
| A range of the wrong shape | `#VALUE!` | for example `section: expected one row of 5 cells` |
| A number outside the allowed set | `#NUM!` | for example `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)` |

## Number types

All numbers are double precision (64 bits). Excel also uses double precision for numbers in cells. The library has no single precision for Excel.

## Accuracy

The add-in has no math of its own. It calls the Rust core, and the core gives the result. The examples on this page show 12 significant digits. Excel shows fewer digits by default. Widen the column or the number format to see more.

## Release notes

The add-in has 40 functions in the namespace `FLUIDCHANNEL`. Nothing of the add-in is published.

## Help

Read the message in the cell when a call fails. Then read the section of that function on this page. For other questions, use the home page below.

## Technical notes

### How it works

- One shared runtime page (`excel/src/functions.html`) loads the WebAssembly module and the JavaScript wrapper once. Every function uses it.
- `register.ts` associates each function id with its implementation in `excel/src/functions.ts`.
- `excel/generated/functions.json` is made from the JSDoc of `functions.ts` by `excel/tools/addin.mjs functions-json`.
- Each function reads its ranges and calls the wrapper. The wrapper calls the Rust function of the same name.
- The manifest `excel/manifest.xml` registers the functions and the runtime page.

### Checks

The gate runs these Excel steps. It needs no Excel program.

- `functions.json` matches the JSDoc.
- `tsc --strict --noEmit`, `eslint` and `prettier --check`.
- The manifest check.
- Node tests over the WebAssembly module, including a test that runs every example on this page.
- The add-in build.

The gate never runs `npm install`. Install the host tools once with this command:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

### Program example

This program loads the module from its first argument and prints what an Excel user sees. A test keeps the output equal to this page.
Run it with `node --experimental-strip-types excel/examples/example.ts target/wasm/fluid-channel.wasm`.

<!-- expected output of excel/examples/example.ts -->
```text
=FLUIDCHANNEL.FLOW_AREA(A1:E1, 1.2) -> 4.56
=FLUIDCHANNEL.FROUDE_NUMBER(A1:E1, 1.2, 6, 9.81) -> 0.465546961211
=FLUIDCHANNEL.MANNING_DISCHARGE(A1:E1, 1.2, 0.014, 0.001, 1) -> 8.27999932843
=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(2, 0.3, 0.62, 9.81) -> 0.601674782586
=FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS(A2:G2, 2, 1, 9.81) -> 0.31802920196
=FLUIDCHANNEL.FLOW_AREA(A1:E1, -1) -> #NUM! (invalid_input: depth: must be at least 0)
=FLUIDCHANNEL.FLOW_AREA(A1:D1, 1.2) -> #VALUE! (section: expected one row of 5 cells)
```

The source:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/fluid-channel.js";
import { ExcelError, setEngine } from "../src/engine.ts";
import {
  culvert_full_flow_loss,
  flow_area,
  froude_number,
  manning_discharge,
  rectangular_weir_discharge,
} from "../src/functions.ts";

type Cell = () => number;

/** Shows a number as Excel shows it with 12 significant digits. */
function show(value: number): string {
  return String(Number(value.toPrecision(12)));
}

/** Evaluates one cell: a number, or the error code with its hover message. */
function evaluate(cell: Cell): string {
  try {
    return show(cell());
  } catch (error) {
    if (error instanceof ExcelError) {
      return `${error.code} (${error.message})`;
    }
    throw error;
  }
}

const modulePath = process.argv[2];
if (modulePath === undefined) {
  throw new Error("usage: node --experimental-strip-types example.ts <module.wasm>");
}
setEngine(await load(readFileSync(modulePath)));

const trapezoid = [[0, 2, 1.5, 0, 1]];
const rows: [string, Cell][] = [
  ["=FLUIDCHANNEL.FLOW_AREA(A1:E1, 1.2)", (): number => flow_area(trapezoid, 1.2)],
  [
    "=FLUIDCHANNEL.FROUDE_NUMBER(A1:E1, 1.2, 6, 9.81)",
    (): number => froude_number(trapezoid, 1.2, 6, 9.81),
  ],
  [
    "=FLUIDCHANNEL.MANNING_DISCHARGE(A1:E1, 1.2, 0.014, 0.001, 1)",
    (): number => manning_discharge(trapezoid, 1.2, 0.014, 0.001, 1),
  ],
  [
    "=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(2, 0.3, 0.62, 9.81)",
    (): number => rectangular_weir_discharge(2, 0.3, 0.62, 9.81),
  ],
  [
    "=FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS(A2:G2, 2, 1, 9.81)",
    (): number => culvert_full_flow_loss([[1.2, 0, 0, 30, 0.013, 0.5, 0]], 2, 1, 9.81),
  ],
  ["=FLUIDCHANNEL.FLOW_AREA(A1:E1, -1)", (): number => flow_area(trapezoid, -1)],
  ["=FLUIDCHANNEL.FLOW_AREA(A1:D1, 1.2)", (): number => flow_area([[0, 2, 1.5, 0]], 1.2)],
];

for (const [formula, cell] of rows) {
  console.log(`${formula} -> ${evaluate(cell)}`);
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
