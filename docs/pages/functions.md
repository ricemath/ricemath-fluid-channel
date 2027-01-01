# ricemath-fluid-channel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

## In plain words

This library helps you work out how much water a ditch or stream can carry.
It also finds how deep the water will be.

**What you can do with it:**

- Find the amount of water passing each second, called <abbr title="Discharge is the volume of water that passes a point in one unit of time.">discharge</abbr>, with [manning_discharge](#manning_discharge).
- Find the height of water above the channel floor, called <abbr title="Depth is the height of water above the lowest point of the channel.">depth</abbr>, with [normal_depth](#normal_depth).
- Measure the wet part of a channel's cut-across shape, called its <abbr title="A section is the shape of a channel when viewed across the flow.">section</abbr>, with [flow_area](#flow_area).
- Check whether water moves faster than small surface waves with [froude_number](#froude_number), the <abbr title="The Froude number compares water speed with the speed of a small surface wave.">Froude number</abbr>.
- Find the rise where fast water becomes slow water, called a <abbr title="A hydraulic jump is a sudden rise where fast water becomes slow water.">hydraulic jump</abbr>, with [sequent_depth](#sequent_depth).
- Follow the water surface along a channel with [standard_step_profile](#standard_step_profile).
- Calculate flow over a low wall, called a <abbr title="A weir is a wall across a channel over which water flows.">weir</abbr>, with [rectangular_weir_discharge](#rectangular_weir_discharge).
- Calculate the upstream water level for a full road pipe, called a <abbr title="A culvert is a pipe or box that carries water under a road.">culvert</abbr>, with [culvert_outlet_control_headwater](#culvert_outlet_control_headwater).

**Who uses it:**

- Civil engineers check how much water a roadside ditch can carry.
- Water engineers find how high water rises before a road pipe.
- Environmental scientists follow changes in stream water levels.
- Instrument engineers turn a measured water height above a low wall into a flow rate.

**Main topics:**

These English Wikipedia pages are optional reading aids, not sources for the formulas.
The function sections below give the inputs and limits used by this library.

- [Channel geometry](https://en.wikipedia.org/wiki/Cross_section_(geometry)): measure the size and shape of the water across a channel.
- [<abbr title="Critical flow occurs when water speed equals the speed of a small surface wave.">Critical flow</abbr>](https://en.wikipedia.org/wiki/Froude_number): find the boundary between flow slower and faster than small surface waves.
- [<abbr title="Uniform flow has the same water depth and speed along a channel.">Uniform flow</abbr>](https://en.wikipedia.org/wiki/Open-channel_flow): calculate flow with the same water height and speed along a channel.
- [<abbr title="Normal depth is the water depth for uniform flow at the given discharge.">Normal depth</abbr>](https://en.wikipedia.org/wiki/Normal_depth): find that steady water height from the flow rate and wall drag.
- [<abbr title="Specific energy is energy per unit weight measured above the channel floor.">Specific energy</abbr>](https://en.wikipedia.org/wiki/Open-channel_flow): compare the energy due to water height and water motion.
- [Hydraulic jumps](https://en.wikipedia.org/wiki/Hydraulic_jump): find a sudden water-surface rise and the energy it removes from the flow.
- [<abbr title="Gradually varied flow has a depth that changes slowly along a channel.">Gradually varied flow</abbr>](https://en.wikipedia.org/wiki/Open-channel_flow): follow a water surface that changes slowly along a channel.
- [Weirs](https://en.wikipedia.org/wiki/Weir): calculate flow over a wall from the water height above its top.
- [Culverts](https://en.wikipedia.org/wiki/Culvert): calculate losses and upstream water levels for a full road pipe or box.
- [Number methods](https://en.wikipedia.org/wiki/Floating-point_arithmetic): convert and check the computer numbers used in the calculations.
- [<abbr title="A batch call applies a calculation to a list of inputs.">Batch calls</abbr>](https://en.wikipedia.org/wiki/Batch_processing): calculate a list of weir flows with one call.

### A short worked example

A rectangular channel is 3 metres wide.
The water is 1 metre deep.
Its <abbr title="Flow area is the area occupied by water in a section.">flow area</abbr> is 3 × 1 = **3 m²**.
Its <abbr title="The wetted perimeter is the length of channel wall that touches the water.">wetted perimeter</abbr> is 3 + 2 × 1 = **5 m**.
Its <abbr title="The hydraulic radius is the flow area divided by the wetted perimeter.">hydraulic radius</abbr> is 3 / 5 = **0.6 m**.
These are the rectangular relations in the library's section geometry.
The example uses <abbr title="A floating-point number is a computer representation of a number with limited precision.">floating-point numbers</abbr> of type `f64`.

```rust
use ricemath_fluid_channel::{flow_area, hydraulic_radius, wetted_perimeter, Section};

let section = Section::Rectangular { width: 3.0_f64 };
assert_eq!(flow_area(section, 1.0)?, 3.0);
assert_eq!(wetted_perimeter(section, 1.0)?, 5.0);
assert_eq!(hydraulic_radius(section, 1.0)?, 0.6);
```

You can pass the same shape and water height to [manning_discharge](#manning_discharge).
You must also supply the bed <abbr title="Bed slope is the drop of the channel floor for each unit of length.">slope</abbr>, <abbr title="Manning roughness is a caller-supplied measure of the drag of a channel wall.">Manning roughness</abbr> and <abbr title="The unit factor selects the unit convention in the Manning equation.">unit factor</abbr>.
The library calculates the area and radius inside that call.
You do not need to pass the three results above to it.

![Rectangular channel viewed across the flow, showing water area, wet walls, width and depth](../images/channel-section.svg)

Channel measurements; illustration, not to scale.
The drawing labels the same quantities as [flow_area](#flow_area), [wetted_perimeter](#wetted_perimeter) and [top_width](#top_width).

## Words to know

- **[Section](https://en.wikipedia.org/wiki/Cross_section_(geometry)):** the shape of the channel when you cut across it. This library supports a rectangle, a triangle, a circle and a trapezoid (a flat bed with two sloping sides).
- **[Depth](https://en.wikipedia.org/wiki/Open-channel_flow):** the height of the water above the lowest point of the section.
- **[Discharge](https://en.wikipedia.org/wiki/Discharge_(hydrology)):** the volume of water that passes a point in one unit of time, for example cubic metres each second.
- **[Flow area](https://en.wikipedia.org/wiki/Cross_section_(geometry)):** the area of the water in the section.
- **[Wetted perimeter](https://en.wikipedia.org/wiki/Wetted_perimeter):** the length of the section wall that touches the water.
- **[Top width](https://en.wikipedia.org/wiki/Open-channel_flow):** the width of the water surface.
- **[Hydraulic radius](https://en.wikipedia.org/wiki/Hydraulic_diameter):** the flow area divided by the wetted perimeter. It shows how well the shape carries water.
- **[Centroid depth](https://en.wikipedia.org/wiki/Centroid):** the depth of the centre of the water area, measured from the surface.
- **[Froude number](https://en.wikipedia.org/wiki/Froude_number):** the water speed divided by the speed of a small surface wave; below 1 is slow flow, above 1 is fast flow, and 1 is critical flow.
- **[Critical depth](https://en.wikipedia.org/wiki/Froude_number):** the depth at which the Froude number is 1 for a given discharge.
- **[Normal depth](https://en.wikipedia.org/wiki/Normal_depth):** the depth at which the water flows at a steady speed down a constant slope.
- **[Uniform flow](https://en.wikipedia.org/wiki/Open-channel_flow):** flow with the same depth and speed along the channel.
- **[Slope](https://en.wikipedia.org/wiki/Slope):** the drop of the channel bed for each unit of length. It has no unit.
- **[Manning roughness (n)](https://en.wikipedia.org/wiki/Manning_formula):** a value that says how much the channel wall slows the water. You give it. The library has no table of values.
- **[Chezy coefficient (C)](https://en.wikipedia.org/wiki/Ch%C3%A9zy_formula):** a value for the wall drag, in square root of length per time. You give it.
- **[Unit factor (k)](https://en.wikipedia.org/wiki/Manning_formula):** a number for the Manning equation. It is 1 for SI units and 1.486 for US customary units.
- **[Gravity (g)](https://en.wikipedia.org/wiki/Gravitational_acceleration):** the acceleration of gravity, for example 9.80665 metres each second squared.
- **[Specific energy](https://en.wikipedia.org/wiki/Open-channel_flow):** the energy of the water for each unit of weight, measured as a height. It includes the depth and the height that represents the energy of the moving water (the speed head).
- **[Alternate depth](https://en.wikipedia.org/wiki/Open-channel_flow):** the other depth that has the same specific energy and the same discharge.
- **[Specific force](https://en.wikipedia.org/wiki/Hydraulic_jump):** a measure of the push of the water, used for hydraulic jumps.
- **[Hydraulic jump](https://en.wikipedia.org/wiki/Hydraulic_jump):** a sudden rise of the water surface where fast water becomes slow water.
- **[Sequent depth](https://en.wikipedia.org/wiki/Hydraulic_jump):** the other depth with the same water push, which can describe either side of a hydraulic jump.
- **[Gradually varied flow](https://en.wikipedia.org/wiki/Open-channel_flow):** flow whose depth changes slowly along the channel.
- **[Weir](https://en.wikipedia.org/wiki/Weir):** a wall across a channel. Water flows over it.
- **[Head](https://en.wikipedia.org/wiki/Hydraulic_head):** the height of the water above the top of a weir.
- **[Weir coefficient (cd)](https://en.wikipedia.org/wiki/Discharge_coefficient):** a number for the shape of a weir. You give it.
- **[Culvert](https://en.wikipedia.org/wiki/Culvert):** a pipe or box that carries water under a road.
- **[Barrel](https://en.wikipedia.org/wiki/Culvert):** the pipe or box of a culvert.
- **[Headwater](https://en.wikipedia.org/wiki/Culvert):** the water level before a culvert, measured above the floor of its inlet.
- **[Outlet control](https://en.wikipedia.org/wiki/Culvert):** a state where the outlet of the culvert and the barrel limit the flow.
- **[Entrance loss coefficient (ke)](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow):** a number for the energy that the water loses at the entrance of a culvert. You give it.
- **[Critical flow](https://en.wikipedia.org/wiki/Froude_number):** flow at the boundary between slower and faster than small surface waves.
- **[Invert](https://en.wikipedia.org/wiki/Culvert):** the lowest inside point of a channel or pipe.
- **[Side slope](https://en.wikipedia.org/wiki/Slope):** horizontal distance divided by vertical distance on a channel side.
- **[Speed head](https://en.wikipedia.org/wiki/Hydraulic_head):** the height that represents the energy of water motion, equal to speed squared divided by twice gravity.
- **[Head loss](https://en.wikipedia.org/wiki/Hydraulic_head):** energy removed from the flow per unit weight, expressed as a height.
- **[Friction slope](https://en.wikipedia.org/wiki/Open-channel_flow):** the loss of energy height to wall drag per unit of channel length.
- **[Reach](https://en.wikipedia.org/wiki/Reach_(geography)):** a length of channel with fixed shape, discharge, roughness and bed slope in these calculations.
- **[Station](https://en.wikipedia.org/wiki/Chainage):** a position measured by distance along a reach.
- **[Direct step method](https://en.wikipedia.org/wiki/Open-channel_flow):** a method that starts with two water depths and finds the distance between them.
- **[Standard step method](https://en.wikipedia.org/wiki/Standard_step_method):** a method that starts with a water depth and a distance and finds the depth at the next station.
- **[Profile](https://en.wikipedia.org/wiki/Open-channel_flow):** the shape of the water surface along a channel.
- **[Density](https://en.wikipedia.org/wiki/Density):** mass per unit volume.
- **[Shear stress](https://en.wikipedia.org/wiki/Shear_stress):** force parallel to a wall divided by the wall area.
- **[Finite number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a computer number that is neither infinite nor NaN (not a number).
- **[Bracketing search](https://en.wikipedia.org/wiki/Root-finding_algorithms):** a search that narrows a pair of values enclosing an answer.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** a unit of angle in which pi radians is half a turn.
- **[Batch call](https://en.wikipedia.org/wiki/Batch_processing):** one call that calculates results for a list of inputs.
- **[Lane](https://en.wikipedia.org/wiki/Array_(data_structure)):** one position in an input or output list for a batch call.
- **[Scalar](https://en.wikipedia.org/wiki/Scalar_(computing)):** a single value, rather than a list of values.
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a computer representation of a number with limited precision; this library supports `f32` and `f64`.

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

## How the parts fit together

Pick the group that matches what you know and what you need to find.
Each group takes the original shape and physical inputs.
The arrows show useful calls in a program, not extra arguments required by the library.

- **Shape and measurements:** choose a `Section` and a depth first. Call [flow_area](#flow_area), [wetted_perimeter](#wetted_perimeter), [top_width](#top_width), [hydraulic_radius](#hydraulic_radius) or [centroid_depth](#centroid_depth) for the measurements you need. The flow functions calculate their own geometry internally.
- **Flow at a steady depth:** give depth, bed slope and Manning roughness to [manning_discharge](#manning_discharge). Its discharge can be the input to [normal_depth](#normal_depth) to recover that depth. Use [chezy_discharge](#chezy_discharge) and [chezy_normal_depth](#chezy_normal_depth) instead when you have a Chezy coefficient. Use [manning_roughness](#manning_roughness) or [chezy_coefficient](#chezy_coefficient) to infer wall drag from measurements. With density and gravity, [mean_boundary_shear_stress](#mean_boundary_shear_stress) estimates wall stress.
- **Wave-speed checks:** pass a known discharge to [critical_depth](#critical_depth). Use [froude_number](#froude_number) at the actual depth to check the flow state. [critical_slope](#critical_slope) finds the bed slope for uniform flow at the critical depth.
- **Energy and jumps:** [specific_energy](#specific_energy) gives energy height at a known depth. [alternate_depth](#alternate_depth) takes that original depth and finds its energy partner; it does not take the returned energy as an argument. [minimum_specific_energy](#minimum_specific_energy), [energy_discharge](#energy_discharge) and [max_discharge_at_energy](#max_discharge_at_energy) answer related energy questions. For a sudden rise, use [sequent_depth](#sequent_depth) to find the paired depth. [jump_head_loss](#jump_head_loss) takes the original depth, discharge and gravity; it finds the paired depth internally. [specific_force](#specific_force) lets you compare the push on either side.
- **Water surface along a reach:** [friction_slope](#friction_slope) gives the energy loss per length. [gvf_slope](#gvf_slope) gives the local change in depth. [profile_class](#profile_class) identifies the surface type. Use [direct_step_length](#direct_step_length) when two depths are known. Use [standard_step_depth](#standard_step_depth) when a depth and distance are known. Its returned depth can start another step. [standard_step_profile](#standard_step_profile) repeats those steps and writes depths into your output list. These methods describe gradually varied flow; they do not step through a hydraulic jump.
- **Flow over a wall:** choose a [rectangular](#rectangular_weir_discharge), [V-notch](#v_notch_weir_discharge), [broad-crested](#broad_crested_weir_discharge) or [trapezoidal](#trapezoidal_weir_discharge) weir call. Give the head and your weir coefficient to obtain discharge. For the rectangular, V-notch and trapezoidal forms, the matching head function takes discharge instead. The [rectangular](#rectangular_weir_discharge_batch) and [broad-crested](#broad_crested_weir_discharge_batch) batch calls apply the same scalar calculations to lists.
- **Flow through a full road pipe:** build a `Culvert` with its barrel and loss inputs. [culvert_full_flow_loss](#culvert_full_flow_loss) gives loss from discharge. [culvert_full_flow_discharge](#culvert_full_flow_discharge) reverses that calculation. [culvert_outlet_control_headwater](#culvert_outlet_control_headwater) also uses outlet depth and barrel slope. Its headwater result can be the input to [culvert_outlet_control_discharge](#culvert_outlet_control_discharge). These calls assume a full barrel under outlet control.
- **Computer numbers:** the [number methods](#number-methods) support calculations with `f32` and `f64`. You can use them independently. They are not a required first stage of a hydraulic calculation. [batch_kernel](#batch_kernel) reports the batch method in use.

![Call choices from channel shape and depth to discharge, then normal depth or critical depth, with direct alternatives for weirs and culverts](../images/function-call-map.svg)

Usual call choices; illustration, not to scale.
The discharge output can be reused with the same section and the other inputs required by each receiving call.
Weir and culvert calls are independent alternatives for their own structures.

**New in Ada:** `normal_depth`, `chezy_normal_depth`, `specific_force`, `sequent_depth`, `jump_head_loss`, `profile_class` and `standard_step_profile` are now in the Ada package (units `Normal`, `Jump`, `Profile_Class` and `Step`). `profile_class` is `Profile_Class.Classify` and `standard_step_profile` is a procedure with an `out` array. The measured forms of these functions are not yet in Ada. See [the Ada page](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md).

**New in Ada and JavaScript:** 40 weir, parabola, compound-section, sediment, section and culvert functions have a Measured form in Ada (`Measured_Forms`). The 14 parabola, compound-section and sediment functions have a form with `{ value, stdDev }` in JavaScript.

## Sections and geometry

These functions measure the water in a section at a given depth.

### flow_area

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

**More detail:** The result is the area of the water cut across the channel. The library picks the exact area formula for the shape you give. A rectangle uses width times depth, and a circle uses the area of a circular segment. The result grows as the depth grows.

**How it fits:** Use it to inspect the area used internally by [hydraulic_radius](#hydraulic_radius) and [froude_number](#froude_number). Pair it with [wetted_perimeter](#wetted_perimeter) and [top_width](#top_width) to describe the same water.

- **Inputs:** `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The area of the water, in length squared.
- **It fails when:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type.
- **Method:** The library uses the area formula of the shape.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/section.md#flow_area`.
- **Uncertain form:** `flow_area_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### wetted_perimeter

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

**More detail:** The result is the length of wall under water, so the free surface is not counted. The library adds the wet bed and the wet sides by the formula of the shape. A circle uses the arc length of the wet part.

**How it fits:** Use it with [flow_area](#flow_area) to get the [hydraulic_radius](#hydraulic_radius). The same section and depth go to every call in this group.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The length of the wet wall, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the perimeter formula of the shape.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/section.md#wetted_perimeter`.
- **Uncertain form:** `wetted_perimeter_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### top_width

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

**More detail:** The result is the width of the free water surface. The library reads it from the shape: a rectangle keeps its width, and a triangle or trapezoid widens as the water rises. A circle is widest at half depth.

**How it fits:** Use it to inspect the surface width used internally by [froude_number](#froude_number) and [critical_depth](#critical_depth). It takes the same inputs as [flow_area](#flow_area).

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The width of the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the surface width formula of the shape.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/section.md#top_width`.
- **Uncertain form:** `top_width_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### hydraulic_radius

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

**More detail:** The result is the flow area divided by the wetted perimeter. It measures how well the shape moves water: a large value means less wall for the same area. The Manning and Chezy equations use this value.

**How it fits:** Call [flow_area](#flow_area) and [wetted_perimeter](#wetted_perimeter) to see its two parts. Then pass the section on to [manning_discharge](#manning_discharge) or [chezy_discharge](#chezy_discharge).

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The hydraulic radius, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library divides the flow area by the wetted perimeter.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/section.md#hydraulic_radius`.
- **Uncertain form:** `hydraulic_radius_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### centroid_depth

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

**More detail:** The result is how far the [centroid](https://en.wikipedia.org/wiki/Centroid) of the water area lies below the surface. The library uses the centroid formula of each shape. The water pushes on the section with a force that depends on this depth.

**How it fits:** Call it with [flow_area](#flow_area) when you build a force balance by hand. [specific_force](#specific_force) already uses it for you.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The depth of the centre of the water area below the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the centroid formula of the shape.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/section.md#centroid_depth`.
- **Uncertain form:** `centroid_depth_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

## Critical flow

### froude_number

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

**More detail:** The result is the [Froude number](https://en.wikipedia.org/wiki/Froude_number): water speed divided by the speed of a small surface wave. The wave speed is the square root of gravity times the flow area over the top width. A value below 1 means slow flow, 1 means critical flow, and above 1 means fast flow.

**How it fits:** Call it after you know the discharge and depth. Compare it with [critical_depth](#critical_depth), which gives the depth where the value is exactly 1.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0).
- **Result:** The Froude number, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library divides the speed of the water by the speed of a small wave.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/critical.md#froude_number`.
- **Uncertain form:** `froude_number_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q >= 0; g > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### critical_depth

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

**More detail:** The result is the depth where the Froude number is 1 for the given discharge. A rectangle and a triangle have an exact formula. Other shapes use a [bracketing search](https://en.wikipedia.org/wiki/Root-finding_algorithms).

**How it fits:** Use it with [normal_depth](#normal_depth) to see if the flow is slow or fast, or call [profile_class](#profile_class) to do that. [minimum_specific_energy](#minimum_specific_energy) builds on it.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0).
- **Result:** The critical depth, in length units.
- **It fails when:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer.
- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/critical.md#critical_depth`.
- **Uncertain form:** `critical_depth_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; Q, g > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); a solver switch (a corner). Jumps: none, so no output is unavailable here.

## Uniform flow

### manning_discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

**More detail:** The result is the discharge from the [Manning equation](https://en.wikipedia.org/wiki/Manning_formula): a unit factor over roughness, times flow area, times the hydraulic radius to the power 2/3, times the square root of the slope. A rougher wall gives less flow. A steeper slope gives more flow.

**How it fits:** Use it to find the flow for a known depth. To find the depth for a known flow, call [normal_depth](#normal_depth). [chezy_discharge](#chezy_discharge) is the alternative with a Chezy coefficient.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Manning equation.
- **Sources:** U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and p. 2-9 (PDF page 31); Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator (complete). Method: `docs/methods/uniform.md#manning_discharge`.
- **Uncertain form:** `manning_discharge_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; n, k > 0; slope >= 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### chezy_discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

**More detail:** The result is the discharge from the [Chezy equation](https://en.wikipedia.org/wiki/Ch%C3%A9zy_formula): the coefficient times the flow area times the square root of the hydraulic radius times the slope. It gives the same kind of answer as the Manning equation. Choose it when you know the Chezy coefficient.

**How it fits:** Use it instead of [manning_discharge](#manning_discharge) when you have the Chezy coefficient. [chezy_normal_depth](#chezy_normal_depth) turns it around for the depth.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Chezy equation.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/uniform.md#chezy_discharge`.
- **Uncertain form:** `chezy_discharge_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; c > 0; slope >= 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### critical_slope

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

**More detail:** The result is the bed slope at which uniform flow is critical for the given discharge. The library first finds the critical depth. It then solves the Manning equation for the slope at that depth.

**How it fits:** Compare it with the real bed slope to call the channel mild or steep. It needs [critical_depth](#critical_depth) for its first step, and [profile_class](#profile_class) uses the same idea.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The critical slope, a number without unit.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative.
- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.
- **Sources:** U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and p. 2-9 (PDF page 31); Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator (complete). Method: `docs/methods/uniform.md#critical_slope`.
- **Uncertain form:** `critical_slope_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; Q, n, k, g > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); a solver switch (a corner). Jumps: none, so no output is unavailable here.

### manning_roughness

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

**More detail:** The result is the roughness `n` that fits a measured discharge, depth and slope. The library solves the Manning equation for `n`. Use it to calibrate a channel from a field measurement.

**How it fits:** It is the inverse of [manning_discharge](#manning_discharge) for roughness. Feed the result into [normal_depth](#normal_depth) for other flows.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.
- **Method:** The library turns the Manning equation around to give `n`.
- **Sources:** U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and p. 2-9 (PDF page 31); Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator (complete). Method: `docs/methods/uniform.md#manning_roughness`.
- **Uncertain form:** `manning_roughness_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q, slope, k > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### chezy_coefficient

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

**More detail:** The result is the Chezy coefficient that fits a measured discharge, depth and slope. The library solves the Chezy equation for the coefficient. Use it to calibrate a channel.

**How it fits:** It is the inverse of [chezy_discharge](#chezy_discharge). Use the result in [chezy_normal_depth](#chezy_normal_depth).

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.
- **Method:** The library turns the Chezy equation around to give the coefficient.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/uniform.md#chezy_coefficient`.
- **Uncertain form:** `chezy_coefficient_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q, slope > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### mean_boundary_shear_stress

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

**More detail:** The result is the average drag of the water on the channel wall. The library multiplies density, gravity, hydraulic radius and slope. A larger value means the water is more able to move bed material.

**How it fits:** Use [hydraulic_radius](#hydraulic_radius) to inspect the radius that this call calculates internally. Use the result next to [normal_depth](#normal_depth) when you study bed erosion.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area.
- **It fails when:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.
- **Method:** The library multiplies density, gravity, hydraulic radius and slope.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/uniform.md#mean_boundary_shear_stress`.
- **Uncertain form:** `mean_boundary_shear_stress_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; slope >= 0; density, g > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

## Normal depth

### normal_depth

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

**More detail:** The result is the depth at which the water flows evenly at the given discharge, slope and roughness. The library searches for the depth where the [Manning equation](https://en.wikipedia.org/wiki/Manning_formula) gives that discharge, using a [bracketing search](https://en.wikipedia.org/wiki/Root-finding_algorithms). For a circle the discharge peaks before the pipe is full, so the library returns the shallower of two answers.

**How it fits:** Check it with [manning_discharge](#manning_discharge). Compare it with [critical_depth](#critical_depth) or use [profile_class](#profile_class). [chezy_normal_depth](#chezy_normal_depth) is the alternative.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer.
- **Method:** The library solves the Manning equation for the depth with a bracketing search.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/normal.md#normal_depth`.
- **Uncertain form:** `normal_depth_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; Q, n, slope, k > 0; circular Q <= Qmax). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); circular normal depth near the maximum discharge; a solver switch (a corner). Jumps: none, so no output is unavailable here.

### chezy_normal_depth

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

**More detail:** The result is the depth of even flow when you use the Chezy coefficient. The library searches for the depth where the [Chezy equation](https://en.wikipedia.org/wiki/Ch%C3%A9zy_formula) gives the discharge, using a [bracketing search](https://en.wikipedia.org/wiki/Root-finding_algorithms). A circle returns the shallower of two answers.

**How it fits:** Use it instead of [normal_depth](#normal_depth) with a Chezy coefficient. Check the answer with [chezy_discharge](#chezy_discharge).

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry.
- **Method:** The library solves the Chezy equation for the depth with a bracketing search.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/normal.md#chezy_normal_depth`.
- **Uncertain form:** `chezy_normal_depth_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; Q, c, slope > 0; circular Q <= Qmax). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); circular normal depth near the maximum discharge; a solver switch (a corner). Jumps: none, so no output is unavailable here.

## Energy and hydraulic jump

### specific_energy

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

**More detail:** The result is the energy of the water per unit weight, measured from the channel floor. It is the depth plus the speed head, which is speed squared over twice gravity. A given discharge has a minimum energy at critical depth.

**How it fits:** Use it before [alternate_depth](#alternate_depth) or [jump_head_loss](#jump_head_loss). [minimum_specific_energy](#minimum_specific_energy) gives its lowest possible value.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific energy, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the depth and the speed head.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/energy.md#specific_energy`.
- **Uncertain form:** `specific_energy_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q >= 0; g > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### alternate_depth

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

**More detail:** The result is the other depth that has the same specific energy and discharge. One depth is slow and deep and the other is fast and shallow. The library searches on the other side of the critical depth.

**How it fits:** Call [specific_energy](#specific_energy) to confirm that both depths match. [critical_depth](#critical_depth) separates the two sides.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The alternate depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy.
- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/energy.md#alternate_depth`.
- **Uncertain form:** `alternate_depth_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q, g > 0; equal-energy root must fit the circle). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); depth at critical depth (the two roots merge); a circle root that reaches the diameter. Jumps: none, so no output is unavailable here.

### minimum_specific_energy

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

**More detail:** The result is the lowest energy that can carry the discharge. The library finds the critical depth and computes the energy there. Less energy than this cannot pass the flow.

**How it fits:** It uses [critical_depth](#critical_depth) and [specific_energy](#specific_energy). Compare an available energy with it before you call [alternate_depth](#alternate_depth).

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units.
- **It fails when:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.
- **Method:** The library finds the critical depth and gives the energy there.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/energy.md#minimum_specific_energy`.
- **Uncertain form:** `minimum_specific_energy_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; Q, g > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); a solver switch (a corner). Jumps: none, so no output is unavailable here.

### energy_discharge

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

**More detail:** The result is the discharge that passes at a given depth and energy. The library takes the speed from the energy left after the depth, then multiplies by the flow area. It is the reverse of finding energy from flow.

**How it fits:** It is the reverse of [specific_energy](#specific_energy). [max_discharge_at_energy](#max_discharge_at_energy) gives the upper limit of its answers.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/energy.md#energy_discharge`.
- **Uncertain form:** `energy_discharge_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; E >= y; g > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### max_discharge_at_energy

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

**More detail:** The result is the largest discharge that a given energy can pass. The library finds the depth where the discharge peaks, which is the critical depth, and gives the discharge there. Any other depth gives less.

**How it fits:** Call it before [energy_discharge](#energy_discharge) to learn what the limit is. It pairs with [minimum_specific_energy](#minimum_specific_energy).

- **Inputs:** `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/energy.md#max_discharge_at_energy`.
- **Uncertain form:** `max_discharge_at_energy_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; E, g > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); a solver switch (a corner). Jumps: none, so no output is unavailable here.

### specific_force

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

**More detail:** The result is the momentum of the flow plus the push of the water pressure, per unit weight of water. The library adds the momentum term and the pressure term. This sum is equal on both sides of a hydraulic jump.

**How it fits:** Use it with [sequent_depth](#sequent_depth), which finds the second depth with the same value. [centroid_depth](#centroid_depth) supplies its pressure term.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific force, in length cubed.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the momentum term and the pressure term.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/jump.md#specific_force`.
- **Uncertain form:** `specific_force_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q >= 0; g > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### sequent_depth

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

**More detail:** The result is the depth on the other side of a [hydraulic jump](https://en.wikipedia.org/wiki/Hydraulic_jump). The library finds the other depth that has the same specific force. A fast shallow flow gives a slow deep one, and the reverse.

**How it fits:** Call it after [froude_number](#froude_number) shows fast flow. Pass both depths to [jump_head_loss](#jump_head_loss) to find the lost energy.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The sequent depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force.
- **Method:** The library finds the other depth that has the same specific force.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/jump.md#sequent_depth`.
- **Uncertain form:** `sequent_depth_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q, g > 0; equal-force root must fit the circle). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); depth at critical depth (the two roots merge); a circle root that reaches the diameter. Jumps: none, so no output is unavailable here.
- **With uncertainty:** `sequent_depth_u` takes one measured number for each input and gives the depth with its standard deviation; `sequent_depth_propagate` also gives the gradient.

### jump_head_loss

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

**More detail:** The result is the energy the jump removes, as a height of water. A rectangle has a short exact formula. Other shapes take the difference of the specific energy on the two sides.

**How it fits:** Call [sequent_depth](#sequent_depth) first to get the second depth. [specific_energy](#specific_energy) is the quantity it compares.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The energy loss, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth.
- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/jump.md#jump_head_loss`.
- **Uncertain form:** `jump_head_loss_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q, g > 0; sequent root must exist). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); depth at critical depth (the two roots merge); a circle root that reaches the diameter. Jumps: none, so no output is unavailable here.

## Gradually varied flow

### friction_slope

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

**More detail:** The result is the slope of the energy line at a given depth and discharge. The library uses the Manning equation to find the slope that gives this discharge. At normal depth it equals the bed slope.

**How it fits:** [gvf_slope](#gvf_slope) calculates this quantity internally. It is the inverse of [manning_discharge](#manning_discharge) for slope.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0).
- **Result:** The friction slope, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative.
- **Method:** The library uses the Manning equation to find the slope that gives this discharge.
- **Sources:** U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and p. 2-9 (PDF page 31); Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator (complete). Method: `docs/methods/gvf.md#friction_slope`.
- **Uncertain form:** `friction_slope_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q >= 0; n, k > 0). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it). Jumps: none, so no output is unavailable here.

### gvf_slope

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

**More detail:** The result is how fast the depth changes along the channel, as depth per unit length. The top of the fraction is the bed slope minus the friction slope. The bottom is one minus the square of the Froude number. The value is large near critical depth.

**How it fits:** Call [friction_slope](#friction_slope) and [froude_number](#froude_number) to see its parts. [direct_step_length](#direct_step_length) steps through many depths with the same idea.

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The change of depth for each unit of length, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical.
- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/gvf.md#gvf_slope`.
- **Uncertain form:** `gvf_slope_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q >= 0; n, k, g > 0; slope finite; Fr != 1). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); Froude number 1 (no value). Jumps: none, so no output is unavailable here.

### direct_step_length

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

**More detail:** The result is the distance along the channel between two depths. The [direct step method](https://en.wikipedia.org/wiki/Open-channel_flow) splits the depth change into equal steps. It adds the length of each step from the energy change and the average friction slope.

**How it fits:** Use it when you know both depths and want the distance. Use [standard_step_profile](#standard_step_profile) when you know the distances and want the depths.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit).
- **Result:** The distance along the channel, in length units.
- **It fails when:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step.
- **Method:** The library adds up the length of each equal depth step with the direct step method.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/gvf.md#direct_step_length`.
- **Uncertain form:** none. This function takes plain numbers only.

### profile_class

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

**More detail:** The result is the name of the water-surface curve, such as M1 or S2. The library compares the depth with the normal depth and the critical depth. The slope type and the zone give the class.

**How it fits:** Call [normal_depth](#normal_depth) and [critical_depth](#critical_depth) to see the values it compares. Then follow the curve with [standard_step_profile](#standard_step_profile).

- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.
- **Method:** The library compares the depth with the normal depth and the critical depth.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/gvf.md#profile_class`.
- **Uncertain form:** none. This function takes plain numbers only.

### standard_step_depth

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

**More detail:** The result is the depth at the next station. The library balances the energy between the two stations, including the friction loss, using a [bracketing search](https://en.wikipedia.org/wiki/Root-finding_algorithms). It needs the starting depth and the distance.

**How it fits:** Call it for one step. [standard_step_profile](#standard_step_profile) calls it for you at every station.

- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow).
- **Result:** The depth at the new place, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits.
- **Method:** The library solves the energy balance between the two places with a bracketing search.
- **Sources:** U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, energy equation, p. 2-2, and friction loss, p. 2-9 (PDF page 31); Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator (complete). Method: `docs/methods/step.md#standard_step_depth`.
- **Uncertain form:** `standard_step_depth_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid section; 0 < y <= D for circle; y > 0 otherwise; Q, n, k, g > 0; slope finite; dx > 0 if y > yc, dx < 0 otherwise; a root must exist on the selected branch). Corners that give a warning: circle depth where the area formula changes (a corner); circle depth at half the diameter (a corner); a domain end point (an error beyond it); depth at critical depth (the two roots merge); a circle root that reaches the diameter. Jumps: none, so no output is unavailable here.

### standard_step_profile

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

**More detail:** The function fills a list with one depth per station. It starts from the known depth and moves from station to station. Each step uses the standard step method.

**How it fits:** It repeats [standard_step_depth](#standard_step_depth). Call [profile_class](#profile_class) first to know what curve to expect.

- **Inputs:** `section` (as for `flow_area`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units).
- **Result:** Nothing is returned. The function writes one depth for each station into `depths`.
- **It fails when:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay.
- **Method:** The library calls `standard_step_depth` for each station, one after the other.
- **Sources:** U.S. Army Corps of Engineers (2020), HEC-RAS River Analysis System, Hydraulic Reference Manual; formula; taken from another work, locator Chapter 2, energy equation, p. 2-2, and friction loss, p. 2-9 (PDF page 31); Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator (complete). Method: `docs/methods/step.md#standard_step_profile`.
- **Uncertain form:** none. This function takes plain numbers only.

## Parabola, compound sections and sediment

Excel XLL has a `_U` form (a standard deviation for each input; value, std_dev and note as result) for all 51 functions that have a form with an uncertainty in the C library. See [docs/excel-xll.md](../excel-xll.md).

These 14 functions work on a parabola section, a compound section (a trapezoid main channel with a flat floodplain on each side) and on loose bed material. All lengths are in metres, stresses in pascals, densities in kg/m^3, and `g` in m/s^2. Each call fails with `invalid_input` when an input is out of range. The text of each call says which. They are in the Fortran module and the COBOL copybooks. The Fortran module and the Excel add-in (as `FLUIDCHANNEL.<NAME>_U`) also take numbers with an uncertainty for each of them. Each result below is a row of the reference data, checked to a relative 1e-13.

### parabola_area, parabola_wetted_perimeter, parabola_top_width, parabola_hydraulic_radius

**In plain words:** Give the shape constant `c` and the depth. The parabola is `x = c * sqrt(y)`. You get the area, wetted length, water-surface width or area divided by wetted length.

**Inputs:** `c` (m^0.5, above 0) and `depth` (m, at least 0; above 0 for the hydraulic radius).

**Result:** One number: m^2, m, m or m.

**It fails when:** `c` is not above 0, or `depth` is negative (or 0 for the hydraulic radius).

**Example:** `c = 1.5`, `depth = 4.0` gives area 16.0 m^2, wetted perimeter 10.46484 m, top width 6.0 m and hydraulic radius 1.52893 m.

**Languages:** R, Java and C# have these functions with the names and units above (R: `parabola_area(c, depth)`, Java: `parabolaArea`, C#: `ParabolaArea`). The pages of those languages give the calls.

**Uncertain form:** `parabola_area_u`, `parabola_wetted_perimeter_u`, `parabola_top_width_u`, `parabola_hydraulic_radius_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; c > 0; y >= 0). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### compound_flow_area, compound_wetted_perimeter, compound_top_width, compound_hydraulic_radius

**In plain words:** A compound section has a trapezoid main channel and a flat floodplain on each side. These calls give its area, wetted length, top width or hydraulic radius at one depth.

**Inputs:** `bottom_width`, `side_slope` (horizontal per vertical), `bank_height`, `left_width`, `right_width` and `depth`, all in m except the slope.

**Result:** One number: m^2, m, m or m.

**It fails when:** `bottom_width` or `bank_height` is not above 0, `side_slope`, a floodplain width or `depth` is negative (`depth` 0 also fails for the hydraulic radius).

**Example:** `4.0, 0.0, 1.0, 10.0, 6.0, 1.5` gives area 14.0 m^2, wetted perimeter 23.0 m, top width 20.0 m and hydraulic radius 0.608696 m.

**Uncertain form:** `compound_flow_area_u`, `compound_wetted_perimeter_u`, `compound_top_width_u`, `compound_hydraulic_radius_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid compound section; y >= 0). Corners that give a warning: compound depth at the bank height. Jump: `compound_wetted_perimeter` is unavailable when the depth is within 2 std_dev of the bank height; `compound_top_width` is unavailable when the depth is within 2 std_dev of the bank height; `compound_hydraulic_radius` is unavailable when the depth is within 2 std_dev of the bank height.

### compound_conveyance_dcm, compound_conveyance_scm

**In plain words:** Conveyance tells how much water the section carries per unit of the square root of the slope. The divided channel method (`dcm`) adds the conveyance of the main channel and of each floodplain. The single channel method (`scm`) treats the whole section as one channel.

**Inputs:** the six section inputs above, then `n_main` and `n_plain` (Manning n, s/m^(1/3)) and `k` (unit factor, 1.0 for SI).

**Result:** One number in m^3/s.

**It fails when:** `depth`, `n_main`, `n_plain` or `k` is not above 0, or a section input fails as above.

**Example:** `4.0, 0.0, 1.0, 10.0, 6.0, 1.5, 0.03, 0.06, 1.0` gives 280.66766 (`dcm`) and 189.54699 (`scm`).

**Uncertain form:** `compound_conveyance_dcm_u`, `compound_conveyance_scm_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid compound section; y > 0; n_main, n_plain, k > 0). Corners that give a warning: compound depth at the bank height. Jump: `compound_conveyance_scm` is unavailable when the depth is within 2 std_dev of the bank height.

### shields_parameter, critical_shear_stress

**In plain words:** The Shields parameter compares the bed shear stress with the weight of a grain. `critical_shear_stress` gives the stress at which the grain starts to move.

**Inputs:** `shear_stress` (Pa) or `critical_shields` (no unit), `sediment_density`, `water_density` (kg/m^3), `grain_diameter` (m) and `g` (m/s^2).

**Result:** One number: no unit, or Pa.

**It fails when:** a density, the diameter or `g` is not above 0, the sediment is not denser than the water, or the stress or critical Shields value is negative.

**Example:** `5.0 Pa`, `2650`, `1000`, `0.002 m`, `9.81` gives a Shields parameter of 0.15445. A critical Shields value of 0.047 gives a critical stress of 1.521531 Pa.

**Uncertain form:** `shields_parameter_u`, `critical_shear_stress_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; rho_s > rho > 0; d, g > 0; tau, theta_c >= 0; only named arguments apply). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### bedload_mpm, bedload_eb

**In plain words:** Bed load is the volume of grains that the water rolls along the bed, per metre of width and per second. `mpm` is the Meyer-Peter and Muller formula. `eb` is the Engelund and Fredsoe formula, which also needs the water viscosity.

**Inputs:** `shear_stress` (Pa), `critical_shields`, `sediment_density`, `water_density`, `grain_diameter`, `g`, and for `eb` also `viscosity` (m^2/s).

**Result:** One number in m^2/s.

**It fails when:** a density, the diameter, `g` or the viscosity is not above 0, the sediment is not denser than the water, or the stress or critical Shields value is negative.

**Example:** `5.0`, `0.047`, `2650`, `1000`, `0.002`, `9.81` gives `mpm` 1.01396e-4 m^2/s and, with viscosity 1.0e-6, `eb` 4.24257e-5 m^2/s.

## Weirs

**Uncertain form:** `bedload_mpm_u`, `bedload_eb_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; rho_s > rho > 0; d, g > 0; tau, theta_c >= 0; only named arguments apply). Corners that give a warning: sediment stress at the critical value. Jump: `bedload_eb` is unavailable when the shear stress is within 2 std_dev of the critical value.

### rectangular_weir_discharge

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

**More detail:** The result is the flow over a wall with a rectangular opening. The flow grows with the head to the power 3/2, times the width, the weir coefficient and the square root of gravity. For a small relative head error, the relative flow error is about one and a half times as large.

**How it fits:** Use [rectangular_weir_head](#rectangular_weir_head) for the reverse. [trapezoidal_weir_discharge](#trapezoidal_weir_discharge) is the alternative for sloping sides.

- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the weir equation with the head to the power 3/2.
- **Sources:** U.S. Department of the Interior (2001), Water Measurement Manual; formula; taken from another work, locator Chapter 2, Section 9, Eqs. (2-17), (2-18), pp. 2-6 and 2-7; Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator (complete). Method: `docs/methods/weir.md#rectangular_weir_discharge`.
- **Uncertain form:** `rectangular_weir_discharge_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; width, cd, g > 0; 0 < angle < pi; side_slope >= 0; head or Q >= 0; only named arguments apply). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### v_notch_weir_discharge

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

**More detail:** The result is the flow through a triangular notch. The flow grows with the head to the power 5/2 and the tangent of half the notch angle. A V notch measures small flows well, because the opening grows with the head.

**How it fits:** Use [v_notch_weir_head](#v_notch_weir_head) for the reverse. [rectangular_weir_discharge](#rectangular_weir_discharge) suits larger flows.

- **Inputs:** `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the V-notch equation with the head to the power 5/2.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/weir.md#v_notch_weir_discharge`.
- **Uncertain form:** `v_notch_weir_discharge_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; width, cd, g > 0; 0 < angle < pi; side_slope >= 0; head or Q >= 0; only named arguments apply). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### broad_crested_weir_discharge

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

**More detail:** The result is the flow over a wide flat crest. The water goes through critical depth on the crest, so the flow depends on the head to the power 3/2. The equation uses that critical flow.

**How it fits:** It is an alternative to [rectangular_weir_discharge](#rectangular_weir_discharge) for a wide crest. [critical_depth](#critical_depth) explains the critical flow it uses.

- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the equation for critical flow over the weir crest.
- **Sources:** U.S. Department of the Interior (2001), Water Measurement Manual; formula; taken from another work, locator Chapter 2, Discharge Equation for Broad-Crested Rectangular Weirs, Eq. (2-40), p. 21 of the chapter PDF; Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator (complete). Method: `docs/methods/weir.md#broad_crested_weir_discharge`.
- **Uncertain form:** `broad_crested_weir_discharge_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; width, cd, g > 0; 0 < angle < pi; side_slope >= 0; head or Q >= 0; only named arguments apply). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### trapezoidal_weir_discharge

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

**More detail:** The result is the flow over a weir with a flat bottom and sloping sides. The library adds the flow of the rectangle and of the two side triangles. The side slope sets the size of the triangles.

**How it fits:** It combines [rectangular_weir_discharge](#rectangular_weir_discharge) and [v_notch_weir_discharge](#v_notch_weir_discharge). [trapezoidal_weir_head](#trapezoidal_weir_head) is the reverse.

- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.
- **Method:** The library adds the flow of the rectangle and of the two side triangles.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/weir.md#trapezoidal_weir_discharge`.
- **Uncertain form:** `trapezoidal_weir_discharge_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; width, cd, g > 0; 0 < angle < pi; side_slope >= 0; head or Q >= 0; only named arguments apply). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### rectangular_weir_head

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

**More detail:** The result is the head that gives a measured discharge. The library turns the rectangular equation around, so the head follows from the flow by a power of 2/3. It needs no search.

**How it fits:** It is the reverse of [rectangular_weir_discharge](#rectangular_weir_discharge). Use it to turn a measured flow into a water level.

- **Inputs:** `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the rectangular weir equation around.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/weir.md#rectangular_weir_head`.
- **Uncertain form:** `rectangular_weir_head_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; width, cd, g > 0; 0 < angle < pi; side_slope >= 0; head or Q >= 0; only named arguments apply). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### v_notch_weir_head

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

**More detail:** The result is the head that gives a measured discharge through a V notch. The library turns the equation around, so the head follows from the flow by a power of 2/5. It needs no search.

**How it fits:** It is the reverse of [v_notch_weir_discharge](#v_notch_weir_discharge). Use it to read the water level from a known flow.

- **Inputs:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the V-notch equation around.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/weir.md#v_notch_weir_head`.
- **Uncertain form:** `v_notch_weir_head_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; width, cd, g > 0; 0 < angle < pi; side_slope >= 0; head or Q >= 0; only named arguments apply). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### trapezoidal_weir_head

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

**More detail:** The result is the head that gives a measured discharge over a trapezoidal weir. No simple reverse formula exists, so the library runs a [bracketing search](https://en.wikipedia.org/wiki/Root-finding_algorithms) that starts from the rectangular head. The search stops when its residual or bracket meets a tolerance scaled by the number type, or returns an error at its iteration limit.

**How it fits:** It is the reverse of [trapezoidal_weir_discharge](#trapezoidal_weir_discharge). It begins with [rectangular_weir_head](#rectangular_weir_head).

- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.
- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/weir.md#trapezoidal_weir_head`.
- **Uncertain form:** `trapezoidal_weir_head_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; width, cd, g > 0; 0 < angle < pi; side_slope >= 0; head or Q >= 0; only named arguments apply). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

## Culverts

A culvert is described by a `Culvert` value. It has a barrel (`Barrel::Circular` with a diameter, or `Barrel::Box` with a span and a rise; each a length above 0), a `length` (length units, 0 or more), a Manning roughness `n` (above 0) and an `entrance_loss` coefficient (0 or more).

### culvert_full_flow_loss

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

**More detail:** The result is the head the water loses in a full culvert. The library adds three parts, each a multiple of the speed head: the entrance, the wall friction and the exit. A faster flow loses much more, since the loss follows speed squared.

**How it fits:** Call [culvert_outlet_control_headwater](#culvert_outlet_control_headwater) with the same culvert and discharge for the upstream level; it calculates the loss internally. [culvert_full_flow_discharge](#culvert_full_flow_discharge) is the reverse.

- **Inputs:** `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The head loss, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/culvert.md#culvert_full_flow_loss`.
- **Uncertain form:** `culvert_full_flow_loss_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid barrel; k, g > 0; Q or loss >= 0; outlet_depth >= 0; headwater and slope finite; discharge inverse requires headwater - outlet_depth + L slope >= 0). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### culvert_outlet_control_headwater

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

**More detail:** The result is the water level upstream of a culvert when the outlet limits the flow. The library adds the outlet depth and the head loss, then subtracts the fall of the barrel. It gives the level that the pipe forces the water to reach.

**How it fits:** It uses [culvert_full_flow_loss](#culvert_full_flow_loss). [culvert_outlet_control_discharge](#culvert_outlet_control_discharge) is the reverse.

- **Inputs:** `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The headwater level, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/culvert.md#culvert_outlet_control_headwater`.
- **Uncertain form:** `culvert_outlet_control_headwater_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid barrel; k, g > 0; Q or loss >= 0; outlet_depth >= 0; headwater and slope finite; discharge inverse requires headwater - outlet_depth + L slope >= 0). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### culvert_full_flow_discharge

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

**More detail:** The result is the discharge that gives a known head loss in a full culvert. The library turns the loss equation around and solves it for the speed. It then multiplies by the area.

**How it fits:** It is the reverse of [culvert_full_flow_loss](#culvert_full_flow_loss). [culvert_outlet_control_discharge](#culvert_outlet_control_discharge) starts from the water levels.

- **Inputs:** `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.
- **Method:** The library turns the full flow loss equation around.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/culvert.md#culvert_full_flow_discharge`.
- **Uncertain form:** `culvert_full_flow_discharge_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid barrel; k, g > 0; Q or loss >= 0; outlet_depth >= 0; headwater and slope finite; discharge inverse requires headwater - outlet_depth + L slope >= 0). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

### culvert_outlet_control_discharge

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

**More detail:** The result is the discharge for given upstream and downstream levels. The library finds the head that is available and turns the loss equation around. Water moves only when the upstream level is high enough.

**How it fits:** It is the reverse of [culvert_outlet_control_headwater](#culvert_outlet_control_headwater). It builds on [culvert_full_flow_discharge](#culvert_full_flow_discharge).

- **Inputs:** `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.
- **Method:** The library finds the available head and turns the loss equation around.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/culvert.md#culvert_outlet_control_discharge`.
- **Uncertain form:** `culvert_outlet_control_discharge_u` in Rust, and the same name with measured numbers in the other languages (see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)). Warning `near_limit`: an input within 2 std_dev of its limit (Finite inputs; a valid barrel; k, g > 0; Q or loss >= 0; outlet_depth >= 0; headwater and slope finite; discharge inverse requires headwater - outlet_depth + L slope >= 0). Corners that give a warning: no interior seam. Jumps: none, so no output is unavailable here.

## Numbers with an uncertainty

The measured number type is shared by the ricemath libraries (crate ricemath-core): a `Measured` value of another ricemath library goes into a `_u` function with no conversion.

Each function below has a second form with the suffix `_u`, and a form with the suffix `_propagate`. The plain call stays as it is. The `_u` form takes one measured number (value and standard deviation) for each input, in the order of the plain function, and gives a value with its standard deviation. The value has the same bits as the plain result. A standard deviation of 0 means an exact input. The standard deviation comes from exact derivatives, not from small steps. A result that comes from a root search uses the derivative of the equation that is solved.

A warning `near_limit` names an input whose value plus or minus 2 standard deviations leaves its range. The result is complete. A function whose slope with respect to an input that has a standard deviation is infinite or has no single value gives an error that names the input (the energy equal to the depth in `energy_discharge_u`, a loss of 0 in the culvert discharge forms). `alternate_depth_u` gives this error when the depth is within 2 standard deviations of the critical depth.

Functions with this form: `culvert_full_flow_loss_u`, `culvert_outlet_control_headwater_u`, `culvert_full_flow_discharge_u`, `culvert_outlet_control_discharge_u`, `froude_number_u`, `critical_depth_u`, `specific_energy_u`, `alternate_depth_u`, `minimum_specific_energy_u`, `energy_discharge_u`, `max_discharge_at_energy_u`, `specific_force_u`. Each is in the module `uncertain_flow`.

More functions with this form: `friction_slope_u`, `gvf_slope_u`, `normal_depth_u` and `chezy_normal_depth_u` (module `uncertain_gvf`), and `shields_parameter_u`, `critical_shear_stress_u`, `bedload_mpm_u` and `bedload_eb_u` (module `uncertain_sediment`). `gvf_slope_u` gives an error when `Fr^2` is within 2 standard deviations of 1, where the value has a pole. `bedload_mpm_u` gives the result with the `near_limit` warning when the Shields parameter is within 2 standard deviations of the critical value (a corner). `bedload_eb_u` has a step at that point when the critical Shields parameter is above 0, and gives an error there. `jump_head_loss_u` (module `uncertain_flow`) uses the implicit derivative of the equal-force equation that gives the second depth; within 2 standard deviations of the critical depth it gives the result with the `near_limit` warning on the depth (the loss and its slope are continuous there, so it has no jump). `profile_class` returns a discrete class and has no `_u` form (see `docs/uncertainty-scope.md`).

`uncertain_gvf::direct_step_length_u` gives the discrete reach length and its standard deviation (length units) for independent measured section fields, flow inputs and endpoint depths; its step count is exact.
Functions of the modules `shapes`, `step`, `uniform` and `weir` with this form: `compound_conveyance_dcm_u`, `compound_conveyance_scm_u`, `manning_discharge_u`, `chezy_discharge_u`, `critical_slope_u`, `manning_roughness_u`, `chezy_coefficient_u`, `mean_boundary_shear_stress_u`, `standard_step_depth_u`, `rectangular_weir_discharge_u`, `v_notch_weir_discharge_u`, `broad_crested_weir_discharge_u`, `rectangular_weir_head_u`, `trapezoidal_weir_discharge_u`, `trapezoidal_weir_head_u`, `v_notch_weir_head_u`. Each also has a `_propagate` form with the full gradient. The warning `near_limit` names an input that is within 2 standard deviations of its range limit. A result whose slope for an input with a standard deviation above 0 is infinite (a head or slope of 0 under a square root) is unavailable, with the name of the input.

Each function has four number forms. `name` takes `f64`; `name_f32` takes `f32` and rounds once when converting the result. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio result is exact when the function uses only addition, subtraction, multiplication and division with no rounding step; other ratio forms return an `f64` result. A 64-bit integer that `f64` cannot hold exactly is an error. The full list is in `docs/number-forms.tsv`.

For example, `manning_discharge(...)` returns `f64`, `manning_discharge_f32(...)` returns `f32`, `manning_discharge_u(...)` takes measured inputs, and `manning_discharge_ratio(...)` takes exact inputs.

## Number methods

The public `Float` trait supplies these methods for `f32` and `f64`.
These methods accept special number values and return values directly, without an `Error`.

### from_f64

**In plain words:** Changes a number stored as `f64` to the number type used by your calculation.

**More detail:** The result is your `f64` value in the number type of the library. For `f64` nothing changes. For a finite value within the `f32` range, conversion rounds to the nearest `f32`, so digits can be lost. A value beyond that range can become infinity.

**How it fits:** Call it to bring plain numbers into generic code. [to_f64](#to_f64) is the reverse.

- **Inputs:** `v` (an `f64` number; any value, including infinity and NaN; units stay the same).
- **Result:** The value as `f32` or `f64`; conversion to `f32` can round it.
- **It fails when:** It returns no error. A value too large for `f32` becomes infinity.
- **Method:** The library uses a Rust number conversion.
- **Uncertain form:** none. This function takes plain numbers only.

### to_f64

**In plain words:** Changes your number to `f64` so you can use it with other calculations.

**More detail:** The result is the same number as an `f64`. Widening never rounds a finite value. Use it when you need to print or compare results.

**How it fits:** It is the reverse of [from_f64](#from_f64). Call it on the results of any function in this library.

- **Inputs:** `self` (any `f32` or `f64` value; units stay the same).
- **Result:** The same value as `f64`, with no rounding for finite input.
- **It fails when:** It returns no error; infinity and NaN stay special values.
- **Method:** The library widens the number to `f64`.
- **Uncertain form:** none. This function takes plain numbers only.

### abs

**In plain words:** Gives the size of a number without its minus sign. Use it when only the distance from zero matters.

**More detail:** The result is the number without its sign. A negative value turns positive and a positive value stays the same. The library clears the sign bit, so the result is exact.

**How it fits:** Use it to compare sizes of errors. [min](#min) and [max](#max) work on the same number type.

- **Inputs:** `self` (any number; any unit).
- **Result:** The size without a sign, in the same units.
- **It fails when:** It returns no error; NaN stays NaN.
- **Method:** The library clears the sign bit.
- **Uncertain form:** none. This function takes plain numbers only.

### min

**In plain words:** Chooses the smaller of two numbers.

**More detail:** The result is the smaller of two numbers. If they compare equal, or either is NaN, the result is `other`. The library only compares the two numbers.

**How it fits:** Pair it with [max](#max) to clamp a value. Check inputs first with [is_nan](#is_nan).

- **Inputs:** `self` and `other` (any numbers with the same units).
- **Result:** The smaller value; it returns `other` if the values compare equal or either is NaN.
- **It fails when:** It returns no error; `other` can be NaN.
- **Method:** The library compares the two numbers.
- **Uncertain form:** none. This function takes plain numbers only.

### max

**In plain words:** Chooses the larger of two numbers.

**More detail:** The result is the larger of two numbers. If they compare equal, or either is NaN, the result is `other`. The library only compares the two numbers.

**How it fits:** Pair it with [min](#min) to clamp a value. Check inputs first with [is_nan](#is_nan).

- **Inputs:** `self` and `other` (any numbers with the same units).
- **Result:** The larger value; it returns `other` if the values compare equal or either is NaN.
- **It fails when:** It returns no error; `other` can be NaN.
- **Method:** The library compares the two numbers.
- **Uncertain form:** none. This function takes plain numbers only.

### sqrt

**In plain words:** Finds the positive side length of a square from its area. You can also use it with numbers that have no unit.

**More detail:** The result is the number whose square is the input. The library calls the `libm` function, so the result is the same on every machine. A negative input gives NaN.

**How it fits:** It is the inverse of squaring. [cbrt](#cbrt) and [powf](#powf) cover other roots.

- **Inputs:** `self` (0 or more for a real result; any number is accepted).
- **Result:** The square root; its unit is the square root of the input unit.
- **It fails when:** It returns no error; a negative input gives NaN.
- **Method:** The library calls the square root function in `libm`.
- **Uncertain form:** none. This function takes plain numbers only.

### cbrt

**In plain words:** Finds the side length of a cube from its volume. Negative numbers are allowed too.

**More detail:** The result is the number whose cube is the input. It also works for negative input. The library calls the `libm` function.

**How it fits:** Use it instead of [powf](#powf) with 1/3 when the input may be negative. [sqrt](#sqrt) is the square root.

- **Inputs:** `self` (any number).
- **Result:** The cube root; its unit is the cube root of the input unit.
- **It fails when:** It returns no error; NaN stays NaN.
- **Method:** The library calls the cube root function in `libm`.
- **Uncertain form:** none. This function takes plain numbers only.

### powf

**In plain words:** Raises a number to a power. Use it when a relation needs a power that is not a whole number.

**More detail:** The result is the base raised to the power `p`. The library calls the `libm` function. A negative base with a fractional power gives NaN.

**How it fits:** Use [sqrt](#sqrt) or [cbrt](#cbrt) for the common roots. Check the result with [is_finite](#is_finite).

- **Inputs:** `self` (the base, any number); `p` (the power, any number without unit).
- **Result:** The base raised to `p`; its unit is the input unit raised to `p`.
- **It fails when:** It returns no error; an undefined real power can give NaN, and an overflow can give infinity.
- **Method:** The library calls the power function in `libm`.
- **Uncertain form:** none. This function takes plain numbers only.

### asin

**In plain words:** Finds an angle when you know its sine. The sine is the opposite side divided by the longest side of a right triangle.

**More detail:** The result is the angle whose sine is the input, in radians. The input must lie from -1 to 1, or the result is NaN. The library calls the `libm` function.

**How it fits:** Use it to turn a ratio into an angle. [tan](#tan) goes the other way for angles.

- **Inputs:** `self` (no unit; from -1 to 1 for a real angle; any number is accepted).
- **Result:** An angle in radians from -pi/2 to pi/2 for input in range.
- **It fails when:** It returns no error; an input outside -1 to 1 gives NaN.
- **Method:** The library calls the inverse sine function in `libm`.
- **Uncertain form:** none. This function takes plain numbers only.

### tan

**In plain words:** Finds the rise divided by the horizontal reach for an angle.

**More detail:** The result is the tangent of an angle in radians. It is the height over the base of a right triangle. The library calls the `libm` function.

**How it fits:** It pairs with [asin](#asin) for angle work. A side slope is a tangent, so it appears in weir calls.

- **Inputs:** `self` (angle in radians; any number is accepted).
- **Result:** The tangent, a number without unit.
- **It fails when:** It returns no error; infinity gives NaN, and values near a vertical angle can be very large.
- **Method:** The library calls the tangent function in `libm`.
- **Uncertain form:** none. This function takes plain numbers only.

### hypot

**In plain words:** Finds the length of the longest side of a right triangle from the other two sides.

**More detail:** The result is the length of the long side of a right triangle. It is the square root of the sum of the squares. The library avoids overflow from squaring the sides first, but a result beyond the number type still becomes infinity.

**How it fits:** It uses the same idea as [sqrt](#sqrt). Use it for sloping side lengths.

- **Inputs:** `self` and `other` (any numbers with the same units).
- **Result:** The longest side length, in the same units.
- **It fails when:** It returns no error; overflow can give infinity, and special inputs follow `libm` rules.
- **Method:** The library calls the hypotenuse function in `libm` without first squaring both inputs.
- **Uncertain form:** none. This function takes plain numbers only.

### is_nan

**In plain words:** Checks if a calculation gave a value that is not a number.

**More detail:** The result is `true` only when the value is NaN, which means not a number. NaN is the only value that does not equal itself. The library checks the number type directly.

**How it fits:** Use it before [min](#min) or [max](#max). [is_finite](#is_finite) is the wider check.

- **Inputs:** `self` (any number; any unit).
- **Result:** `true` for NaN; `false` for all other values.
- **It fails when:** It cannot fail.
- **Method:** The library checks the number type for NaN.
- **Uncertain form:** none. This function takes plain numbers only.

### is_finite

**In plain words:** Checks if a number is usable as a finite value.

**More detail:** The result is `true` for every finite value, including zero and values smaller than the smallest normal value. Infinity and NaN give `false`. The library checks the number type directly.

**How it fits:** Call it on results from [powf](#powf) or [sqrt](#sqrt). [is_nan](#is_nan) tests only for NaN.

- **Inputs:** `self` (any number; any unit).
- **Result:** `true` if the value is neither infinity nor NaN; otherwise `false`.
- **It fails when:** It cannot fail.
- **Method:** The library checks whether the value is finite.
- **Uncertain form:** none. This function takes plain numbers only.

### rectangular_weir_discharge_batch

**In plain words:** Tells you how much water flows over each sharp-crested rectangular weir in a list.

**More detail:** The result is a list of discharges, one per input lane. The library calls the scalar function for each lane, so each answer has the same bits as a single call. A bad lane gives its own error and does not stop the others.

**How it fits:** It repeats [rectangular_weir_discharge](#rectangular_weir_discharge). Call [batch_kernel](#batch_kernel) to see the method in use.

- **Inputs:** Equally sized lists of `width`, `head`, caller coefficient `cd`, gravity `g`, and output lanes. Use the units and ranges of the scalar function.
- **Result:** Each output lane holds its scalar discharge value or error, in the input number type.
- **It fails when:** A list length differs from the output length. No output is written in this case. A scalar error affects only its own lane.
- **Method:** Calls the scalar function for each lane, in groups of at most 64. The result has the same bits as the scalar result. Empty lists succeed.
- **Sources:** same method as `rectangular_weir_discharge` (complete). Method: ``.
- **Uncertain form:** none. This function takes plain numbers only.

### broad_crested_weir_discharge_batch

**In plain words:** Tells you how much water flows over each broad-crested weir in a list.

**More detail:** The result is a list of discharges, one per input lane. The library calls the scalar function for each lane, so each answer has the same bits as a single call. A bad lane gives its own error and does not stop the others.

**How it fits:** It repeats [broad_crested_weir_discharge](#broad_crested_weir_discharge). Call [batch_kernel](#batch_kernel) to see the method in use.

- **Inputs:** Equally sized lists of `width`, `head`, caller coefficient `cd`, gravity `g`, and output lanes. Use the units and ranges of the scalar function.
- **Result:** Each output lane holds its scalar discharge value or error, in the input number type.
- **It fails when:** A list length differs from the output length. No output is written in this case. A scalar error affects only its own lane.
- **Method:** Calls the scalar function for each lane, in groups of at most 64. The result has the same bits as the scalar result. Empty lists succeed.
- **Sources:** same method as `broad_crested_weir_discharge` (complete). Method: ``.
- **Uncertain form:** none. This function takes plain numbers only.

### batch_kernel

**In plain words:** Tells you which method the batch functions use.

**More detail:** The result is the name of the method that batch calls use now. The name is `scalar` unless the enabled SIMD feature selects `avx2` or `neon` on supported hardware. Scalar means one value at a time; SIMD means one instruction works on several values.

**How it fits:** Call it next to [rectangular_weir_discharge_batch](#rectangular_weir_discharge_batch) or [broad_crested_weir_discharge_batch](#broad_crested_weir_discharge_batch).

- **Inputs:** No inputs.
- **Result:** The text `scalar`.
- **It fails when:** This function does not fail.
- **Method:** Returns the name of the current batch method.
- **Sources:** defined or derived in the method note; no outside source is needed (complete). Method: `docs/methods/batch.md#batch_kernel`.
- **Uncertain form:** none. This function takes plain numbers only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
