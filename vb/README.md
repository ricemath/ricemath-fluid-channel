# ricemath-fluid-channel for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

This page is for VB.NET with .NET 10 or newer.
Visual Basic has no wrapper of its own: your program calls the C# assembly `RiceMath.FluidChannel`, which calls the C library.
You do not need to know Rust or C to use it.
VBA in Office (Excel, Word and so on) is not covered here. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md).

## Install

You need the .NET 10 SDK and the C library of this project. This library is not on a package index. Build it from the source.
In a copy of this repository, do these steps:

1. Build the C library: `cargo build --release -p ricemath-fluid-channel-capi`.
2. In your own project file, add a project reference to the C# assembly:
   `<ProjectReference Include="<path of the copy>/csharp/src/RiceMath.FluidChannel.csproj" />`.
3. Set the environment variable `RICEMATH_FLUID_CHANNEL_LIB` to the full path of the C library file that step 1 made. It is in `target/release/`: `libricemath_fluid_channel_capi.so` on Linux, `libricemath_fluid_channel_capi.dylib` on macOS and `ricemath_fluid_channel_capi.dll` on Windows.

If the library does not load, the exception message names the variable `RICEMATH_FLUID_CHANNEL_LIB` and the file name that it expects.

## Quick start

This program finds the discharge of a rectangular channel with Manning's equation.
Then it finds the normal depth and the critical depth for that discharge.
Use one consistent set of units. This page uses SI units: metres and seconds.

```vb
Imports RiceMath.FluidChannel

Module Example
    Sub Main()
        Dim section As Section = Section.Rectangle(3.0)
        Dim discharge As Double = FluidChannel.ManningDischarge(section, 1.0, 0.03, 0.001, 1.0)
        Dim normal As Double = FluidChannel.NormalDepth(section, discharge, 0.03, 0.001, 1.0)
        Dim critical As Double = FluidChannel.CriticalDepth(section, discharge, 9.80665)
        Console.WriteLine("discharge: " & discharge.ToString("F4") & " m^3/s")
        Console.WriteLine("normal depth: " & normal.ToString("F4") & " m")
        Console.WriteLine("critical depth: " & critical.ToString("F4") & " m")
    End Sub
End Module
```

Output:

```text
discharge: 2.2496 m^3/s
normal depth: 1.0000 m
critical depth: 0.3856 m
```

## Functions

All functions are shared methods of the class `FluidChannel`. Names are in PascalCase: `flow_area` is `FlowArea`.
Each function has a binary64 form with `Double` arguments and a binary32 form with `Single` arguments.
A shape is a `Section` (made with `Section.Rectangle`, `Section.Trapezoid`, `Section.Triangle` or `Section.Circle`).
A reach is a `Reach`. A culvert is a `Culvert` (made with `Culvert.Circular` or `Culvert.Box`).
`ProfileClass` returns a `ProfileClass` value. `StandardStepProfile` takes an array of stations and returns the depths in a new array.
`FluidChannel.Version()` returns the version text of the C library.
The Manning unit factor `k` is 1 for SI and 1.486 for US customary units.
The V-notch angle is the full angle in radians.
Two functions of the C header have no method: `rm_fluidchannel_error_kind` and `rm_fluidchannel_error_kind_name`. Use `Kind` of the exception instead.

Click a name to go to its section.
Not in this language: abs, asin, batch_kernel, broad_crested_weir_discharge_batch, cbrt, from_f64, hypot, is_finite, is_nan, max, min, powf, rectangular_weir_discharge_batch, sqrt, tan, to_f64.

- Section geometry: [`flow_area`](#flow_area), [`wetted_perimeter`](#wetted_perimeter), [`top_width`](#top_width), [`hydraulic_radius`](#hydraulic_radius), [`centroid_depth`](#centroid_depth)
- Critical flow: [`froude_number`](#froude_number), [`critical_depth`](#critical_depth), [`critical_slope`](#critical_slope)
- Uniform flow: [`manning_discharge`](#manning_discharge), [`chezy_discharge`](#chezy_discharge), [`normal_depth`](#normal_depth), [`chezy_normal_depth`](#chezy_normal_depth)
- Roughness and shear: [`manning_roughness`](#manning_roughness), [`chezy_coefficient`](#chezy_coefficient), [`mean_boundary_shear_stress`](#mean_boundary_shear_stress)
- Specific energy: [`specific_energy`](#specific_energy), [`alternate_depth`](#alternate_depth), [`minimum_specific_energy`](#minimum_specific_energy), [`energy_discharge`](#energy_discharge), [`max_discharge_at_energy`](#max_discharge_at_energy)
- Hydraulic jumps: [`specific_force`](#specific_force), [`sequent_depth`](#sequent_depth), [`jump_head_loss`](#jump_head_loss)
- Gradually varied flow: [`friction_slope`](#friction_slope), [`gvf_slope`](#gvf_slope), [`profile_class`](#profile_class)
- Water surface profiles: [`direct_step_length`](#direct_step_length), [`standard_step_depth`](#standard_step_depth), [`standard_step_profile`](#standard_step_profile)
- Weir discharge: [`rectangular_weir_discharge`](#rectangular_weir_discharge), [`v_notch_weir_discharge`](#v_notch_weir_discharge), [`broad_crested_weir_discharge`](#broad_crested_weir_discharge), [`trapezoidal_weir_discharge`](#trapezoidal_weir_discharge)
- Weir head: [`rectangular_weir_head`](#rectangular_weir_head), [`trapezoidal_weir_head`](#trapezoidal_weir_head), [`v_notch_weir_head`](#v_notch_weir_head)
- Culverts with a full barrel: [`culvert_full_flow_loss`](#culvert_full_flow_loss), [`culvert_outlet_control_headwater`](#culvert_outlet_control_headwater), [`culvert_full_flow_discharge`](#culvert_full_flow_discharge), [`culvert_outlet_control_discharge`](#culvert_outlet_control_discharge)

### `alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `FluidChannel.AlternateDepth(section As Section, depth As Double, discharge As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The alternate depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy.
- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `FluidChannel.BroadCrestedWeirDischarge(width As Double, head As Double, cd As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the equation for critical flow over the weir crest.

### `centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `FluidChannel.CentroidDepth(section As Section, depth As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The depth of the centre of the water area below the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the centroid formula of the shape.

### `chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `FluidChannel.ChezyCoefficient(section As Section, depth As Double, discharge As Double, slope As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.
- **Method:** The library turns the Chezy equation around to give the coefficient.

### `chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `FluidChannel.ChezyDischarge(section As Section, depth As Double, c As Double, slope As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Chezy equation.

### `chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `FluidChannel.ChezyNormalDepth(section As Section, discharge As Double, c As Double, slope As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry.
- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `FluidChannel.CriticalDepth(section As Section, discharge As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0).
- **Result:** The critical depth, in length units.
- **It fails when:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer.
- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `FluidChannel.CriticalSlope(section As Section, discharge As Double, n As Double, k As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The critical slope, a number without unit.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative.
- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `FluidChannel.CulvertFullFlowDischarge(culvert As Culvert, loss As Double, k As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.
- **Method:** The library turns the full flow loss equation around.

### `culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `FluidChannel.CulvertFullFlowLoss(culvert As Culvert, discharge As Double, k As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The head loss, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `FluidChannel.CulvertOutletControlDischarge(culvert As Culvert, headwater As Double, k As Double, g As Double, outletDepth As Double, slope As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.
- **Method:** The library finds the available head and turns the loss equation around.

### `culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `FluidChannel.CulvertOutletControlHeadwater(culvert As Culvert, discharge As Double, k As Double, g As Double, outletDepth As Double, slope As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The headwater level, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `FluidChannel.DirectStepLength(section As Section, reach As Reach, depthStart As Double, depthEnd As Double, steps As int) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit).
- **Result:** The distance along the channel, in length units.
- **It fails when:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step.
- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `FluidChannel.EnergyDischarge(section As Section, depth As Double, energy As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `FluidChannel.FlowArea(section As Section, depth As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The area of the water, in length squared.
- **It fails when:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type.
- **Method:** The library uses the area formula of the shape.

### `friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `FluidChannel.FrictionSlope(section As Section, depth As Double, discharge As Double, n As Double, k As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0).
- **Result:** The friction slope, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative.
- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `FluidChannel.FroudeNumber(section As Section, depth As Double, discharge As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0).
- **Result:** The Froude number, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library divides the speed of the water by the speed of a small wave.

### `gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `FluidChannel.GvfSlope(section As Section, depth As Double, discharge As Double, n As Double, slope As Double, k As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The change of depth for each unit of length, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical.
- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `FluidChannel.HydraulicRadius(section As Section, depth As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The hydraulic radius, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library divides the flow area by the wetted perimeter.

### `jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `FluidChannel.JumpHeadLoss(section As Section, depth As Double, discharge As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The energy loss, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth.
- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `FluidChannel.ManningDischarge(section As Section, depth As Double, n As Double, slope As Double, k As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Manning equation.

### `manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `FluidChannel.ManningRoughness(section As Section, depth As Double, discharge As Double, slope As Double, k As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.
- **Method:** The library turns the Manning equation around to give `n`.

### `max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `FluidChannel.MaxDischargeAtEnergy(section As Section, energy As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `FluidChannel.MeanBoundaryShearStress(section As Section, depth As Double, slope As Double, density As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area.
- **It fails when:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.
- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `FluidChannel.MinimumSpecificEnergy(section As Section, discharge As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units.
- **It fails when:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.
- **Method:** The library finds the critical depth and gives the energy there.

### `normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `FluidChannel.NormalDepth(section As Section, discharge As Double, n As Double, slope As Double, k As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer.
- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `FluidChannel.ProfileClass(section As Section, depth As Double, discharge As Double, n As Double, slope As Double, k As Double, g As Double) As ProfileClass`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.
- **Method:** The library compares the depth with the normal depth and the critical depth.

### `rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `FluidChannel.RectangularWeirDischarge(width As Double, head As Double, cd As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the weir equation with the head to the power 3/2.

### `rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `FluidChannel.RectangularWeirHead(width As Double, discharge As Double, cd As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the rectangular weir equation around.

### `sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `FluidChannel.SequentDepth(section As Section, depth As Double, discharge As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The sequent depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force.
- **Method:** The library finds the other depth that has the same specific force.

### `specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `FluidChannel.SpecificEnergy(section As Section, depth As Double, discharge As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific energy, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the depth and the speed head.

### `specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `FluidChannel.SpecificForce(section As Section, depth As Double, discharge As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific force, in length cubed.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the momentum term and the pressure term.

### `standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `FluidChannel.StandardStepDepth(section As Section, reach As Reach, depth As Double, dx As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow).
- **Result:** The depth at the new place, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits.
- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `FluidChannel.StandardStepProfile(section As Section, reach As Reach, depth As Double, stations As Double()) As Double()`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units).
- **Result:** Nothing is returned. The function writes one depth for each station into `depths`.
- **It fails when:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay.
- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### `top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `FluidChannel.TopWidth(section As Section, depth As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The width of the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the surface width formula of the shape.

### `trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `FluidChannel.TrapezoidalWeirDischarge(width As Double, sideSlope As Double, head As Double, cd As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.
- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `FluidChannel.TrapezoidalWeirHead(width As Double, sideSlope As Double, discharge As Double, cd As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.
- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `FluidChannel.VNotchWeirDischarge(angle As Double, head As Double, cd As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `FluidChannel.VNotchWeirHead(angle As Double, discharge As Double, cd As Double, g As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the V-notch equation around.

### `wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `FluidChannel.WettedPerimeter(section As Section, depth As Double) As Double`. The method of the same name with `Single` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The length of the wet wall, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the perimeter formula of the shape.

## Parabola, compound-section and sediment functions

These fourteen methods of `FluidChannel` take plain numbers in SI units. Each has a `Double` form and a `Single` form, and a Measured form for numbers with an uncertainty.

### `parabola_area, parabola_wetted_perimeter, parabola_top_width, parabola_hydraulic_radius`

- **Call:** `FluidChannel.ParabolaArea(c As Double, depth As Double) As Double`
- **Call:** `FluidChannel.ParabolaWettedPerimeter(c As Double, depth As Double) As Double`
- **Call:** `FluidChannel.ParabolaTopWidth(c As Double, depth As Double) As Double`
- **Call:** `FluidChannel.ParabolaHydraulicRadius(c As Double, depth As Double) As Double`
- **Inputs:** `c` (m^0.5, above 0) and `depth` (m, at least 0; above 0 for the hydraulic radius).
- **Result:** One number: m^2, m, m or m.
- **It fails when:** `c` is not above 0, or `depth` is negative (or 0 for the hydraulic radius).
- **Example:** `c = 1.5`, `depth = 4.0` gives area 16.0 m^2, wetted perimeter 10.46484 m, top width 6.0 m and hydraulic radius 1.52893 m.

### `compound_flow_area, compound_wetted_perimeter, compound_top_width, compound_hydraulic_radius`

- **Call:** `FluidChannel.CompoundFlowArea(bottomWidth As Double, sideSlope As Double, bankHeight As Double, leftWidth As Double, rightWidth As Double, depth As Double) As Double`
- **Call:** `FluidChannel.CompoundWettedPerimeter(bottomWidth As Double, sideSlope As Double, bankHeight As Double, leftWidth As Double, rightWidth As Double, depth As Double) As Double`
- **Call:** `FluidChannel.CompoundTopWidth(bottomWidth As Double, sideSlope As Double, bankHeight As Double, leftWidth As Double, rightWidth As Double, depth As Double) As Double`
- **Call:** `FluidChannel.CompoundHydraulicRadius(bottomWidth As Double, sideSlope As Double, bankHeight As Double, leftWidth As Double, rightWidth As Double, depth As Double) As Double`
- **Inputs:** `bottom_width`, `side_slope` (horizontal per vertical), `bank_height`, `left_width`, `right_width` and `depth`, all in m except the slope.
- **Result:** One number: m^2, m, m or m.
- **It fails when:** `bottom_width` or `bank_height` is not above 0, `side_slope`, a floodplain width or `depth` is negative (`depth` 0 also fails for the hydraulic radius).
- **Example:** `4.0, 0.0, 1.0, 10.0, 6.0, 1.5` gives area 14.0 m^2, wetted perimeter 23.0 m, top width 20.0 m and hydraulic radius 0.608696 m.

### `compound_conveyance_dcm, compound_conveyance_scm`

- **Call:** `FluidChannel.CompoundConveyanceDcm(bottomWidth As Double, sideSlope As Double, bankHeight As Double, leftWidth As Double, rightWidth As Double, depth As Double, nMain As Double, nPlain As Double, k As Double) As Double`
- **Call:** `FluidChannel.CompoundConveyanceScm(bottomWidth As Double, sideSlope As Double, bankHeight As Double, leftWidth As Double, rightWidth As Double, depth As Double, nMain As Double, nPlain As Double, k As Double) As Double`
- **Inputs:** the six section inputs above, then `n_main` and `n_plain` (Manning n, s/m^(1/3)) and `k` (unit factor, 1.0 for SI).
- **Result:** One number in m^3/s.
- **It fails when:** `depth`, `n_main`, `n_plain` or `k` is not above 0, or a section input fails as above.
- **Example:** `4.0, 0.0, 1.0, 10.0, 6.0, 1.5, 0.03, 0.06, 1.0` gives 280.66766 (`dcm`) and 189.54699 (`scm`).

### `shields_parameter, critical_shear_stress`

- **Call:** `FluidChannel.ShieldsParameter(shearStress As Double, sedimentDensity As Double, waterDensity As Double, grainDiameter As Double, g As Double) As Double`
- **Call:** `FluidChannel.CriticalShearStress(criticalShields As Double, sedimentDensity As Double, waterDensity As Double, grainDiameter As Double, g As Double) As Double`
- **Inputs:** `shear_stress` (Pa) or `critical_shields` (no unit), `sediment_density`, `water_density` (kg/m^3), `grain_diameter` (m) and `g` (m/s^2).
- **Result:** One number: no unit, or Pa.
- **It fails when:** a density, the diameter or `g` is not above 0, the sediment is not denser than the water, or the stress or critical Shields value is negative.
- **Example:** `5.0 Pa`, `2650`, `1000`, `0.002 m`, `9.81` gives a Shields parameter of 0.15445. A critical Shields value of 0.047 gives a critical stress of 1.521531 Pa.

### `bedload_mpm, bedload_eb`

- **Call:** `FluidChannel.BedloadMpm(shearStress As Double, criticalShields As Double, sedimentDensity As Double, waterDensity As Double, grainDiameter As Double, g As Double) As Double`
- **Call:** `FluidChannel.BedloadEb(shearStress As Double, criticalShields As Double, sedimentDensity As Double, waterDensity As Double, grainDiameter As Double, g As Double, viscosity As Double) As Double`
- **Inputs:** `shear_stress` (Pa), `critical_shields`, `sediment_density`, `water_density`, `grain_diameter`, `g`, and for `eb` also `viscosity` (m^2/s).
- **Result:** One number in m^2/s.
- **It fails when:** a density, the diameter, `g` or the viscosity is not above 0, the sediment is not denser than the water, or the stress or critical Shields value is negative.
- **Example:** `5.0`, `0.047`, `2650`, `1000`, `0.002`, `9.81` gives `mpm` 1.01396e-4 m^2/s and, with viscosity 1.0e-6, `eb` 4.24257e-5 m^2/s.

A bad input throws `FluidChannelException`; the C library does not call back, so nothing crosses the call.

```vb
Imports RiceMath.FluidChannel

Module Example
    Sub Main()
        Console.WriteLine(FluidChannel.ParabolaArea(1.5, 4.0))
        Console.WriteLine(FluidChannel.CompoundFlowArea(4.0, 0.0, 1.0, 10.0, 6.0, 1.5))
        Console.WriteLine(FluidChannel.CompoundTopWidth(4.0, 0.0, 1.0, 10.0, 6.0, 1.5))
    End Sub
End Module
```

Output:

```text
16
14
20
```

## Errors

A failed calculation throws `FluidChannelException`. The exception never has a status code.
These properties give the cause:

- `Kind`: an `ErrorKind`: `InvalidInput`, `OutOfRange`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`. The kind `LibraryNotFound` means that the C library did not load.
- `Field`: the name of the input that failed.
- `Reason`: the cause, as text.
- `Position`: the position of the argument that failed (the first is 0), or -1.

```vb
Imports RiceMath.FluidChannel

Module Example
    Sub Main()
        Dim section As Section = Section.Rectangle(3.0)
        Try
            FluidChannel.FlowArea(section, 0.0)
        Catch problem As FluidChannelException
            Console.WriteLine(problem.Kind.ToString() & " " & problem.Field)
            Console.WriteLine(problem.Reason)
            Console.WriteLine(problem.Position)
        End Try
    End Sub
End Module
```

Output:

```text
InvalidInput depth
must be greater than 0
1
```

## Numbers with an uncertainty

A plain call gives one number. A caller who has a measured number for each input can use the method of the same name with one `Measured(value, stdDev)` for each input, in the order of the plain call. A section, culvert or reach has a measured form: `MeasuredSection`, `MeasuredCulvert`, `MeasuredReach`. `Measured.Exact(x)` is an exact input (standard deviation 0). The standard deviation has the unit of its input.

```vb
Imports RiceMath.FluidChannel

Module Example
    Sub Main()
        Dim plain As Double = FluidChannel.FlowArea(Section.Circle(2.0), 1.0)
        Dim u As MeasuredResult = FluidChannel.FlowArea(MeasuredSection.Circle(New Measured(2.0, 0.01)), New Measured(1.0, 0.02))
        Dim near As MeasuredResult = FluidChannel.FlowArea(MeasuredSection.Circle(Measured.Exact(2.0)), New Measured(1.99, 0.05))
        Console.WriteLine(plain.ToString("F6"))
        Console.WriteLine(u.Value.ToString("F6") & " +/- " & u.StdDev.ToString("F6"))
        Console.WriteLine(near.Warnings(0))
    End Sub
End Module
```

Output:

```text
1.570796
1.570796 +/- 0.040405
near_limit: depth
```

The value of an uncertain result has the same bits as the plain result. `MeasuredResult` has `Value`, `StdDev`, `Gradient` (the partial derivatives in the order of the inputs; a section, culvert or reach gives its fields first), `Warnings` and `IsAvailable`.

A warning `near_limit: depth` is a note. It means that the nominal value plus or minus 2 standard deviations leaves the range of that input. The full result is still given. A nominal value outside the range is an error, as in the plain call. When an output is unavailable (a jump in the formula), `IsAvailable` is false, `Reason` says why, and reading `Value`, `StdDev` or `Gradient` throws `FluidChannelException`. A standard deviation that is negative or not finite is an error with the field `std_dev`.

## Number types

- Give numbers as `Double` or `Single` values. A call with `Double` arguments uses the binary64 form. A call with only `Single` arguments uses the binary32 form.
- An integer literal fits both forms; write `1.0` for a binary64 call.
- A method is safe to call from more than one thread. Each call has its own memory, and no memory stays after the call.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/validation-report.json) records each function of the Rust core that has reference rows, with the number of rows for each function and number type.
The rows compare the values with mpmath at 100 digits.
Tests replay some of the same rows through Visual Basic and require each result to agree within the same tolerance as the other languages.
These checks apply to the tested rows only, not to all inputs or to measured data.

## Release notes

No release yet.

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).

For the source of the Visual Basic example and tests, see the [vb folder](https://github.com/ricemath/ricemath-fluid-channel/tree/main/vb).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
