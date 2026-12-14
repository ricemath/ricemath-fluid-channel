# ricemath-fluid-channel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

## Words to know

- **Section:** the shape of the channel when you cut across it. This library supports a rectangle, a triangle, a circle and a trapezoid (a flat bed with two sloping sides).
- **Depth:** the height of the water above the lowest point of the section.
- **Discharge:** the volume of water that passes a point in one unit of time, for example cubic metres each second.
- **Flow area:** the area of the water in the section.
- **Wetted perimeter:** the length of the section wall that touches the water.
- **Top width:** the width of the water surface.
- **Hydraulic radius:** the flow area divided by the wetted perimeter. It shows how well the shape carries water.
- **Centroid depth:** the depth of the centre of the water area, measured from the surface.
- **Froude number:** the water speed divided by the speed of a small surface wave; below 1 is slow flow, above 1 is fast flow, and 1 is critical flow.
- **Critical depth:** the depth at which the Froude number is 1 for a given discharge.
- **Normal depth:** the depth at which the water flows at a steady speed down a constant slope.
- **Uniform flow:** flow with the same depth and speed along the channel.
- **Slope:** the drop of the channel bed for each unit of length. It has no unit.
- **Manning roughness (n):** a value that says how much the channel wall slows the water. You give it. The library has no table of values.
- **Chezy coefficient (C):** a value for the wall drag, in square root of length per time. You give it.
- **Unit factor (k):** a number for the Manning equation. It is 1 for SI units and 1.486 for US customary units.
- **Gravity (g):** the acceleration of gravity, for example 9.80665 metres each second squared.
- **Specific energy:** the energy of the water for each unit of weight, measured as a height. It includes the depth and the height that represents the energy of the moving water (the speed head).
- **Alternate depth:** the other depth that has the same specific energy and the same discharge.
- **Specific force:** a measure of the push of the water, used for hydraulic jumps.
- **Hydraulic jump:** a sudden rise of the water surface where fast water becomes slow water.
- **Sequent depth:** the other depth with the same water push, which can describe either side of a hydraulic jump.
- **Gradually varied flow:** flow whose depth changes slowly along the channel.
- **Weir:** a wall across a channel. Water flows over it.
- **Head:** the height of the water above the top of a weir.
- **Weir coefficient (cd):** a number for the shape of a weir. You give it.
- **Culvert:** a pipe or box that carries water under a road.
- **Barrel:** the pipe or box of a culvert.
- **Headwater:** the water level before a culvert, measured above the floor of its inlet.
- **Outlet control:** a state where the outlet of the culvert and the barrel limit the flow.
- **Entrance loss coefficient (ke):** a number for the energy that the water loses at the entrance of a culvert. You give it.

The library uses no fixed units. Use one consistent set of units in each call. For example, use metres and seconds.
The input lists use these units: length in metres, time in seconds and mass in kilograms.
Discharge is volume per time (m³/s). Gravity is length per time squared (m/s²).
Slope, side slope, `k` and loss coefficients have no unit. A side slope is horizontal distance per vertical distance.
Manning roughness uses the convention paired with `k`: 1 for SI, or 1.486 for US customary units.
In SI, `n` has units s/m^(1/3). The Chezy coefficient has units m^(1/2)/s.
All hydraulic number inputs must be finite. A finite number is neither infinite nor NaN (not a number).
Every depth uses length units and must be above 0. A circular depth must also be at most the diameter.
All hydraulic functions can fail if a calculated value is not finite in the chosen number type.
Functions that search for a depth or head can also fail if the search reaches its step limit.
A bracketing search narrows a pair of values that enclose the answer.
A radian measures an angle; pi radians is half a turn.
A reach is a length of channel with fixed shape, discharge, roughness and bed slope.


## Sections and geometry

These functions measure the water in a section at a given depth.

### flow_area

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Inputs:** `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The area of the water, in length squared.
- **It fails when:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type.
- **Method:** The library uses the area formula of the shape.

### wetted_perimeter

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The length of the wet wall, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the perimeter formula of the shape.

### top_width

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The width of the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the surface width formula of the shape.

### hydraulic_radius

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The hydraulic radius, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library divides the flow area by the wetted perimeter.

### centroid_depth

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The depth of the centre of the water area below the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the centroid formula of the shape.

## Critical flow

### froude_number

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0).
- **Result:** The Froude number, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library divides the speed of the water by the speed of a small wave.

### critical_depth

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0).
- **Result:** The critical depth, in length units.
- **It fails when:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer.
- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

## Uniform flow

### manning_discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Manning equation.

### chezy_discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Chezy equation.

### critical_slope

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The critical slope, a number without unit.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative.
- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### manning_roughness

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.
- **Method:** The library turns the Manning equation around to give `n`.

### chezy_coefficient

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.
- **Method:** The library turns the Chezy equation around to give the coefficient.

### mean_boundary_shear_stress

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area.
- **It fails when:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.
- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

## Normal depth

### normal_depth

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer.
- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### chezy_normal_depth

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry.
- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

## Energy and hydraulic jump

### specific_energy

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific energy, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the depth and the speed head.

### alternate_depth

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The alternate depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy.
- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### minimum_specific_energy

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units.
- **It fails when:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.
- **Method:** The library finds the critical depth and gives the energy there.

### energy_discharge

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### max_discharge_at_energy

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Inputs:** `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### specific_force

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific force, in length cubed.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the momentum term and the pressure term.

### sequent_depth

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The sequent depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force.
- **Method:** The library finds the other depth that has the same specific force.

### jump_head_loss

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The energy loss, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth.
- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

## Gradually varied flow

### friction_slope

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0).
- **Result:** The friction slope, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative.
- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### gvf_slope

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The change of depth for each unit of length, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical.
- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### direct_step_length

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit).
- **Result:** The distance along the channel, in length units.
- **It fails when:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step.
- **Method:** The library adds up the length of each equal depth step with the direct step method.

### profile_class

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.
- **Method:** The library compares the depth with the normal depth and the critical depth.

### standard_step_depth

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow).
- **Result:** The depth at the new place, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits.
- **Method:** The library solves the energy balance between the two places with a bracketing search.

### standard_step_profile

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Inputs:** `section` (as for `flow_area`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units).
- **Result:** Nothing is returned. The function writes one depth for each station into `depths`.
- **It fails when:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay.
- **Method:** The library calls `standard_step_depth` for each station, one after the other.

## Weirs

### rectangular_weir_discharge

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the weir equation with the head to the power 3/2.

### v_notch_weir_discharge

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Inputs:** `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### broad_crested_weir_discharge

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the equation for critical flow over the weir crest.

### trapezoidal_weir_discharge

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.
- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### rectangular_weir_head

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Inputs:** `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the rectangular weir equation around.

### v_notch_weir_head

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Inputs:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the V-notch equation around.

### trapezoidal_weir_head

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.
- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

## Culverts

A culvert is described by a `Culvert` value. It has a barrel (`Barrel::Circular` with a diameter, or `Barrel::Box` with a span and a rise; each a length above 0), a `length` (length units, 0 or more), a Manning roughness `n` (above 0) and an `entrance_loss` coefficient (0 or more).

### culvert_full_flow_loss

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Inputs:** `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The head loss, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### culvert_outlet_control_headwater

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Inputs:** `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The headwater level, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### culvert_full_flow_discharge

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Inputs:** `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.
- **Method:** The library turns the full flow loss equation around.

### culvert_outlet_control_discharge

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Inputs:** `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.
- **Method:** The library finds the available head and turns the loss equation around.

## Number methods

The public `Float` trait supplies these methods for `f32` and `f64`.
These methods accept special number values and return values directly, without an `Error`.

### from_f64

**In plain words:** Changes a number stored as `f64` to the number type used by your calculation.

- **Inputs:** `v` (an `f64` number; any value, including infinity and NaN; units stay the same).
- **Result:** The value as `f32` or `f64`; conversion to `f32` can round it.
- **It fails when:** It returns no error. A value too large for `f32` becomes infinity.
- **Method:** The library uses a Rust number conversion.

### to_f64

**In plain words:** Changes your number to `f64` so you can use it with other calculations.

- **Inputs:** `self` (any `f32` or `f64` value; units stay the same).
- **Result:** The same value as `f64`, with no rounding for finite input.
- **It fails when:** It returns no error; infinity and NaN stay special values.
- **Method:** The library widens the number to `f64`.

### abs

**In plain words:** Gives the size of a number without its minus sign. Use it when only the distance from zero matters.

- **Inputs:** `self` (any number; any unit).
- **Result:** The size without a sign, in the same units.
- **It fails when:** It returns no error; NaN stays NaN.
- **Method:** The library clears the sign bit.

### min

**In plain words:** Chooses the smaller of two numbers.

- **Inputs:** `self` and `other` (any numbers with the same units).
- **Result:** The smaller value; it returns `other` if the values compare equal or either is NaN.
- **It fails when:** It returns no error; `other` can be NaN.
- **Method:** The library compares the two numbers.

### max

**In plain words:** Chooses the larger of two numbers.

- **Inputs:** `self` and `other` (any numbers with the same units).
- **Result:** The larger value; it returns `other` if the values compare equal or either is NaN.
- **It fails when:** It returns no error; `other` can be NaN.
- **Method:** The library compares the two numbers.

### sqrt

**In plain words:** Finds the positive side length of a square from its area. You can also use it with numbers that have no unit.

- **Inputs:** `self` (0 or more for a real result; any number is accepted).
- **Result:** The square root; its unit is the square root of the input unit.
- **It fails when:** It returns no error; a negative input gives NaN.
- **Method:** The library calls the square root function in `libm`.

### cbrt

**In plain words:** Finds the side length of a cube from its volume. Negative numbers are allowed too.

- **Inputs:** `self` (any number).
- **Result:** The cube root; its unit is the cube root of the input unit.
- **It fails when:** It returns no error; NaN stays NaN.
- **Method:** The library calls the cube root function in `libm`.

### powf

**In plain words:** Raises a number to a power. Use it when a relation needs a power that is not a whole number.

- **Inputs:** `self` (the base, any number); `p` (the power, any number without unit).
- **Result:** The base raised to `p`; its unit is the input unit raised to `p`.
- **It fails when:** It returns no error; an undefined real power can give NaN, and an overflow can give infinity.
- **Method:** The library calls the power function in `libm`.

### asin

**In plain words:** Finds an angle when you know its sine. The sine is the opposite side divided by the longest side of a right triangle.

- **Inputs:** `self` (no unit; from -1 to 1 for a real angle; any number is accepted).
- **Result:** An angle in radians from -pi/2 to pi/2 for input in range.
- **It fails when:** It returns no error; an input outside -1 to 1 gives NaN.
- **Method:** The library calls the inverse sine function in `libm`.

### tan

**In plain words:** Finds the rise divided by the horizontal reach for an angle.

- **Inputs:** `self` (angle in radians; any number is accepted).
- **Result:** The tangent, a number without unit.
- **It fails when:** It returns no error; infinity gives NaN, and values near a vertical angle can be very large.
- **Method:** The library calls the tangent function in `libm`.

### hypot

**In plain words:** Finds the length of the longest side of a right triangle from the other two sides.

- **Inputs:** `self` and `other` (any numbers with the same units).
- **Result:** The longest side length, in the same units.
- **It fails when:** It returns no error; overflow can give infinity, and special inputs follow `libm` rules.
- **Method:** The library calls the hypotenuse function in `libm` without first squaring both inputs.

### is_nan

**In plain words:** Checks if a calculation gave a value that is not a number.

- **Inputs:** `self` (any number; any unit).
- **Result:** `true` for NaN; `false` for all other values.
- **It fails when:** It cannot fail.
- **Method:** The library checks the number type for NaN.

### is_finite

**In plain words:** Checks if a number is usable as a finite value.

- **Inputs:** `self` (any number; any unit).
- **Result:** `true` if the value is neither infinity nor NaN; otherwise `false`.
- **It fails when:** It cannot fail.
- **Method:** The library checks whether the value is finite.

### rectangular_weir_discharge_batch

**In plain words:** Tells you how much water flows over each sharp-crested rectangular weir in a list.

- **Inputs:** Equally sized lists of `width`, `head`, caller coefficient `cd`, gravity `g`, and output lanes. Use the units and ranges of the scalar function.
- **Result:** Each output lane holds its scalar discharge value or error, in the input number type.
- **It fails when:** A list length differs from the output length. No output is written in this case. A scalar error affects only its own lane.
- **Method:** Calls the scalar function for each lane, in groups of at most 64. The result has the same bits as the scalar result. Empty lists succeed.

### broad_crested_weir_discharge_batch

**In plain words:** Tells you how much water flows over each broad-crested weir in a list.

- **Inputs:** Equally sized lists of `width`, `head`, caller coefficient `cd`, gravity `g`, and output lanes. Use the units and ranges of the scalar function.
- **Result:** Each output lane holds its scalar discharge value or error, in the input number type.
- **It fails when:** A list length differs from the output length. No output is written in this case. A scalar error affects only its own lane.
- **Method:** Calls the scalar function for each lane, in groups of at most 64. The result has the same bits as the scalar result. Empty lists succeed.

### batch_kernel

**In plain words:** Tells you which method the batch functions use.

- **Inputs:** No inputs.
- **Result:** The text `scalar`.
- **It fails when:** This function does not fail.
- **Method:** Returns the name of the current batch method.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
