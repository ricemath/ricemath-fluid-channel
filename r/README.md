# ricemath-fluid-channel for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

This package is the R form of the library, named `ricemathfluidchannel`.
It calls the C library. The package computes no number itself.
You do not need to know Rust or C to use it.

## Install

You need R 4.0 or later and a C compiler. Build the C library first, then install the package from the `r` folder:

```sh
cargo build --release -p ricemath-fluid-channel-capi
R CMD INSTALL r
```

## Quick start

A shape comes from a `section_` helper: `section_rectangular`, `section_trapezoidal`, `section_triangular` or `section_circular`.
A function takes plain numbers and gives a plain number. Lengths are in metres and flows in cubic metres each second when you use SI units.

```r
library(ricemathfluidchannel)
section <- section_rectangular(width = 3)
flow_area(section, 0.5)
manning_discharge(section, 1, 0.013, 0.001, 1)
parabola_area(1.5, 4)
bedload_mpm(5, 0.047, 2650, 1000, 0.002, 9.81)
```

The output of these four calls is:

```text
[1] 1.5
[1] 5.191331
[1] 16
[1] 0.0001013956
```

## How to read an error

The C library rejects a bad input. The function then stops with an error of class `fluidchannel_error`.
The message names the function, the kind of fault and the input. The error also has the field `status`.
Your program goes on after you catch the error.

```r
result <- tryCatch(flow_area(section, -1), error = function(e) e)
class(result)
conditionMessage(result)
```

The output is:

```text
[1] "fluidchannel_error" "error"              "condition"         
[1] "flow_area: invalid_input (status 513, field depth)"
```

The text `invalid_input` says that a number is out of range. The text `field depth` says which input it is.

## Functions

Every function takes the extra argument `single`. When it is `TRUE`, the C library works in single precision.
The Manning unit factor `k` is 1 for SI and 1.486 for US customary units.
The V-notch angle is the full angle in radians.
A section is made by a `section_` helper. A culvert is made by `culvert_circular` or `culvert_box`. A reach is made by `reach(discharge, n, slope, k, g)`.
`profile_class` gives a number from 1 to 12. `standard_step_profile` gives a vector with one depth for each station.
Not in this language: abs, asin, batch_kernel, broad_crested_weir_discharge_batch, cbrt, from_f64, hypot, is_finite, is_nan, max, min, powf, rectangular_weir_discharge_batch, sqrt, tan, to_f64.

### `alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `alternate_depth(section, depth, discharge, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The alternate depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy.
- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `broad_crested_weir_discharge(width, head, cd, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the equation for critical flow over the weir crest.

### `centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `centroid_depth(section, depth, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The depth of the centre of the water area below the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the centroid formula of the shape.

### `chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `chezy_coefficient(section, depth, discharge, slope, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.
- **Method:** The library turns the Chezy equation around to give the coefficient.

### `chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `chezy_discharge(section, depth, c, slope, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Chezy equation.

### `chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `chezy_normal_depth(section, discharge, c, slope, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry.
- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `critical_depth(section, discharge, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0).
- **Result:** The critical depth, in length units.
- **It fails when:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer.
- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `critical_slope(section, discharge, n, k, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The critical slope, a number without unit.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative.
- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `culvert_full_flow_discharge(culvert, loss, k, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.
- **Method:** The library turns the full flow loss equation around.

### `culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `culvert_full_flow_loss(culvert, discharge, k, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The head loss, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.
- **Method:** The library finds the available head and turns the loss equation around.

### `culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `culvert_outlet_control_headwater(culvert, discharge, k, g, outlet_depth, slope, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The headwater level, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `direct_step_length(section, reach, depth_start, depth_end, steps, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit).
- **Result:** The distance along the channel, in length units.
- **It fails when:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step.
- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `energy_discharge(section, depth, energy, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `flow_area(section, depth, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The area of the water, in length squared.
- **It fails when:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type.
- **Method:** The library uses the area formula of the shape.

### `friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `friction_slope(section, depth, discharge, n, k, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0).
- **Result:** The friction slope, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative.
- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `froude_number(section, depth, discharge, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0).
- **Result:** The Froude number, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library divides the speed of the water by the speed of a small wave.

### `gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `gvf_slope(section, depth, discharge, n, slope, k, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The change of depth for each unit of length, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical.
- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `hydraulic_radius(section, depth, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The hydraulic radius, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library divides the flow area by the wetted perimeter.

### `jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `jump_head_loss(section, depth, discharge, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The energy loss, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth.
- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `manning_discharge(section, depth, n, slope, k, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Manning equation.

### `manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `manning_roughness(section, depth, discharge, slope, k, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.
- **Method:** The library turns the Manning equation around to give `n`.

### `max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `max_discharge_at_energy(section, energy, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `mean_boundary_shear_stress(section, depth, slope, density, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area.
- **It fails when:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.
- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `minimum_specific_energy(section, discharge, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units.
- **It fails when:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.
- **Method:** The library finds the critical depth and gives the energy there.

### `normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `normal_depth(section, discharge, n, slope, k, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer.
- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `profile_class(section, depth, discharge, n, slope, k, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.
- **Method:** The library compares the depth with the normal depth and the critical depth.

### `rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `rectangular_weir_discharge(width, head, cd, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the weir equation with the head to the power 3/2.

### `rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `rectangular_weir_head(width, discharge, cd, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the rectangular weir equation around.

### `sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `sequent_depth(section, depth, discharge, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The sequent depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force.
- **Method:** The library finds the other depth that has the same specific force.

### `specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `specific_energy(section, depth, discharge, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific energy, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the depth and the speed head.

### `specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `specific_force(section, depth, discharge, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific force, in length cubed.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the momentum term and the pressure term.

### `standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `standard_step_depth(section, reach, depth, dx, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow).
- **Result:** The depth at the new place, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits.
- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `standard_step_profile(section, reach, depth, stations, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units).
- **Result:** Nothing is returned. The function writes one depth for each station into `depths`.
- **It fails when:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay.
- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### `top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `top_width(section, depth, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The width of the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the surface width formula of the shape.

### `trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `trapezoidal_weir_discharge(width, side_slope, head, cd, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.
- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `trapezoidal_weir_head(width, side_slope, discharge, cd, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.
- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `v_notch_weir_discharge(angle, head, cd, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `v_notch_weir_head(angle, discharge, cd, g, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the V-notch equation around.

### `wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `wetted_perimeter(section, depth, single = FALSE)`. With `single = TRUE` the C library works in single precision.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The length of the wet wall, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the perimeter formula of the shape.

### Parabola, compound-section and sediment functions

These fourteen functions take plain numbers only; SI units.

#### `parabola_area, parabola_wetted_perimeter, parabola_top_width, parabola_hydraulic_radius`

- **Call:** `parabola_area(c, depth, single = FALSE)`; `parabola_wetted_perimeter(c, depth, single = FALSE)`; `parabola_top_width(c, depth, single = FALSE)`; `parabola_hydraulic_radius(c, depth, single = FALSE)`
- **Inputs:** `c` (m^0.5, above 0) and `depth` (m, at least 0; above 0 for the hydraulic radius).
- **Result:** One number: m^2, m, m or m.
- **It fails when:** `c` is not above 0, or `depth` is negative (or 0 for the hydraulic radius).
- **Example:** `c = 1.5`, `depth = 4.0` gives area 16.0 m^2, wetted perimeter 10.46484 m, top width 6.0 m and hydraulic radius 1.52893 m.

#### `compound_flow_area, compound_wetted_perimeter, compound_top_width, compound_hydraulic_radius`

- **Call:** `compound_flow_area(bottom_width, side_slope, bank_height, left_width, right_width, depth, single = FALSE)`; `compound_wetted_perimeter(bottom_width, side_slope, bank_height, left_width, right_width, depth, single = FALSE)`; `compound_top_width(bottom_width, side_slope, bank_height, left_width, right_width, depth, single = FALSE)`; `compound_hydraulic_radius(bottom_width, side_slope, bank_height, left_width, right_width, depth, single = FALSE)`
- **Inputs:** `bottom_width`, `side_slope` (horizontal per vertical), `bank_height`, `left_width`, `right_width` and `depth`, all in m except the slope.
- **Result:** One number: m^2, m, m or m.
- **It fails when:** `bottom_width` or `bank_height` is not above 0, `side_slope`, a floodplain width or `depth` is negative (`depth` 0 also fails for the hydraulic radius).
- **Example:** `4.0, 0.0, 1.0, 10.0, 6.0, 1.5` gives area 14.0 m^2, wetted perimeter 23.0 m, top width 20.0 m and hydraulic radius 0.608696 m.

#### `compound_conveyance_dcm, compound_conveyance_scm`

- **Call:** `compound_conveyance_dcm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, single = FALSE)`; `compound_conveyance_scm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, single = FALSE)`
- **Inputs:** the six section inputs above, then `n_main` and `n_plain` (Manning n, s/m^(1/3)) and `k` (unit factor, 1.0 for SI).
- **Result:** One number in m^3/s.
- **It fails when:** `depth`, `n_main`, `n_plain` or `k` is not above 0, or a section input fails as above.
- **Example:** `4.0, 0.0, 1.0, 10.0, 6.0, 1.5, 0.03, 0.06, 1.0` gives 280.66766 (`dcm`) and 189.54699 (`scm`).

#### `shields_parameter, critical_shear_stress`

- **Call:** `shields_parameter(shear_stress, sediment_density, water_density, grain_diameter, g, single = FALSE)`; `critical_shear_stress(critical_shields, sediment_density, water_density, grain_diameter, g, single = FALSE)`
- **Inputs:** `shear_stress` (Pa) or `critical_shields` (no unit), `sediment_density`, `water_density` (kg/m^3), `grain_diameter` (m) and `g` (m/s^2).
- **Result:** One number: no unit, or Pa.
- **It fails when:** a density, the diameter or `g` is not above 0, the sediment is not denser than the water, or the stress or critical Shields value is negative.
- **Example:** `5.0 Pa`, `2650`, `1000`, `0.002 m`, `9.81` gives a Shields parameter of 0.15445. A critical Shields value of 0.047 gives a critical stress of 1.521531 Pa.

#### `bedload_mpm, bedload_eb`

- **Call:** `bedload_mpm(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, single = FALSE)`; `bedload_eb(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity, single = FALSE)`
- **Inputs:** `shear_stress` (Pa), `critical_shields`, `sediment_density`, `water_density`, `grain_diameter`, `g`, and for `eb` also `viscosity` (m^2/s).
- **Result:** One number in m^2/s.
- **It fails when:** a density, the diameter, `g` or the viscosity is not above 0, the sediment is not denser than the water, or the stress or critical Shields value is negative.
- **Example:** `5.0`, `0.047`, `2650`, `1000`, `0.002`, `9.81` gives `mpm` 1.01396e-4 m^2/s and, with viscosity 1.0e-6, `eb` 4.24257e-5 m^2/s.

## Uncertain numbers

A number type of your own can go in place of any plain scalar, or in a field of a section,
culvert or reach, with no change to the other arguments. The package imports no number package.
The type is an S3 class with three small methods and the operators `+`, `-` and `*`:

- `fc_nominal(x)` returns the nominal value.
- `fc_std_dev(x)` returns the standard deviation.
- `fc_covariance(x, y)` (optional) returns the covariance of two objects.

```r
flow_area(section, 0.5)        # plain call: 1.5, a plain number
flow_area(section, depth)      # uncertain call: depth is an object of your class
```

The first call is the plain call. The second gives an object of your class. Its nominal value
equals the plain result bit for bit. Its deviation uses the derivative of the C library, and the
same object in two calls keeps its correlation, so `a - b` has the deviation of the combined
derivative. The plain calls above do not change: no signature, error message, return type or
result bit differs, and plain numbers never reach the uncertain code.

- A deviation that is negative, infinite or NaN stops with an error that names `std_dev`.
- An uncertain element in a vector (such as `stations`) is a type error of class
  `fluidchannel_type_error`.
- An input at a limit or a corner gives a warning of class `near_limit`; its field `input` names
  the input and the result keeps its uncertainty.
- A function with one result that the C library cannot give at that point stops with a
  `fluidchannel_error` that names the input.
- `direct_step_length`, `profile_class` and `standard_step_profile` take plain numbers only.

## Release notes

The newest release is first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

### Unreleased

- The R page is a user page now. It names each function with its inputs, units and result.
- New functions: `parabola_area`, `parabola_wetted_perimeter`, `parabola_top_width`, `parabola_hydraulic_radius`, `compound_flow_area`, `compound_wetted_perimeter`, `compound_top_width`, `compound_hydraulic_radius`, `compound_conveyance_dcm`, `compound_conveyance_scm`, `shields_parameter`, `critical_shear_stress`, `bedload_mpm` and `bedload_eb`.

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).

## Technical notes

### Tests

```sh
Rscript -e 'library(testthat); library(ricemathfluidchannel); test_dir("r/tests/testthat")'
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
