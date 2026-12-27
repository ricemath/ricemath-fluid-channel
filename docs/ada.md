# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
The Ada package `Ricemath_Fluid_Channel` is a native Ada 2022 port of the Rust crate.
It has no dependency outside the Ada standard library.

## Install

The crate is not in the Alire index yet. Make a copy of the repository first:

```sh
git clone https://github.com/ricemath/ricemath-fluid-channel
```

Then, in your own Alire project, add the crate from the copy. Use the crate name of `ada/alire.toml`
and the path of the `ada` folder of the copy:

```sh
alr with ricemath_fluid_channel --use=<path of the copy>/ada
```

Or build the project file in the folder `ada/` with `gprbuild`:

```sh
cd ricemath-fluid-channel/ada
gprbuild -P ricemath_fluid_channel.gpr
```

You can also add `with "ricemath_fluid_channel";` to your own project file. Use `-gnat2022`.

## How to use it

Each unit is a generic package with one formal type, `Real`. Make an instance for your float type:

```ada
package Uniform is new Ricemath_Fluid_Channel.Uniform (Long_Float);
```

Use one consistent set of units in each call. Depth is above the invert. The side slope is
horizontal/vertical. The V-notch full angle is in radians. Gravity `G` and the Manning unit factor `K`
(1 for SI, 1.486 for US customary units) are inputs of the caller. Roughness and discharge
coefficients are also inputs of the caller. The library has no design-code factor.

The Ada names are the Rust names in `Pascal_Snake_Case`, for example `Manning_Discharge`.
Sections are values of the type `Shapes.Section`, with the kinds `Rectangular`, `Trapezoidal`,
`Triangular` and `Circular`. A culvert uses `Shapes.Culvert` and `Shapes.Barrel`.
Instances do not share types. Use the chain of one instance. For example, `Uniform.Flow.Critical_Flow`
is the `Critical` package that goes with `Uniform`.

## Measured inputs

Plain calls do not change: their signatures, errors and result bits stay the same. The package
`Ricemath_Fluid_Channel.Section_Uncertain` adds same-name overloads for `Flow_Area`,
`Wetted_Perimeter` and `Top_Width` (rectangle, trapezoid and triangle; the circle is not yet written).
A `Measured` holds `Value` and `Std_Dev` in the unit of the input. The correlation is the identity unless
you pass a matrix as the last argument.

```ada
package U is new Ricemath_Fluid_Channel.Section_Uncertain (Long_Float);
Plain : constant U.Plain.Result := U.Plain.Flow_Area ((Rectangular, 2.0), 0.5);
Meas  : constant U.Result := U.Flow_Area ((Rectangular, (2.0, 0.1)), (0.5, 0.02));
--  Meas.Value = Plain.Value; Meas.Std_Dev and Meas.Gradient hold the deviation and gradient.
--  U.Unc.Image (Meas.Note) is "" or "near_limit: depth" when depth - 2 Std_Dev leaves its range.
```

A negative, infinite or NaN `Std_Dev` gives an `Invalid_Input` error named `std_dev`. Jump seams and
unavailable outputs are not written yet in Ada.

The package `Ricemath_Fluid_Channel.Measured_Forms` has Measured forms of 40 more functions.
Weirs: `rectangular_weir_discharge`, `v_notch_weir_discharge`, `broad_crested_weir_discharge`,
`rectangular_weir_head`, `trapezoidal_weir_discharge`, `trapezoidal_weir_head`, `v_notch_weir_head`.
Parabola, compound section and sediment: `parabola_area`, `parabola_top_width`,
`parabola_wetted_perimeter`, `parabola_hydraulic_radius`, `compound_flow_area`,
`compound_wetted_perimeter`, `compound_top_width`, `compound_hydraulic_radius`,
`compound_conveyance_dcm`, `compound_conveyance_scm`, `shields_parameter`, `critical_shear_stress`,
`bedload_mpm` and `bedload_eb`. Section functions (type `Measured_Section`): `manning_discharge`,
`chezy_discharge`, `critical_slope`, `manning_roughness`, `chezy_coefficient`,
`mean_boundary_shear_stress`, `friction_slope`, `gvf_slope`, `standard_step_depth`, `froude_number`,
`specific_energy`, `alternate_depth`, `minimum_specific_energy`, `energy_discharge` and
`max_discharge_at_energy`. Culvert functions (type `Measured_Culvert`): `culvert_full_flow_loss`,
`culvert_full_flow_discharge`, `culvert_outlet_control_headwater` and
`culvert_outlet_control_discharge`. The value is the plain value, bit for bit. The gradient comes from
central differences with one Richardson step (one-sided at the edge of the domain), not from a closed
form. In the gradient, the section or culvert fields come first, then the other inputs. The default
correlation is the identity. A `Near_Limit` note names an input whose two-deviation interval goes
below 0. An invalid input gives the same error as the plain function.

## Normal depth, hydraulic jumps and profiles

These functions are new in the Ada package. Each unit is a generic package; the names are the Rust names.
All lengths are in one unit, discharge is volume per time and `G` is length per time squared.
An error is a value, as in the other units. The examples use `Long_Float` and the result of a real run.

| Ada call | Unit | Result | Fails when |
| --- | --- | --- | --- |
| `Normal.Normal_Depth (Section, Q, N, Slope, K)` | `Normal` | depth, length | `Invalid_Input` for Q, N, Slope or K not above 0; `No_Value` when Q is above the largest discharge of a circle |
| `Normal.Chezy_Normal_Depth (Section, Q, C, Slope)` | `Normal` | depth, length | `Invalid_Input` for Q, C or Slope not above 0; `No_Value` as above |
| `Jump.Specific_Force (Section, Depth, Q, G)` | `Jump` | momentum function, length^3 | `Invalid_Input` for depth or G not above 0, or Q below 0 |
| `Jump.Sequent_Depth (Section, Depth, Q, G)` | `Jump` | the other equal-force depth, length | `Invalid_Input` for depth, Q or G not above 0; `No_Value` when no depth fits in a circle |
| `Jump.Jump_Head_Loss (Section, Depth, Q, G)` | `Jump` | energy lost, length, never negative | as `Sequent_Depth` |
| `Profile_Class.Classify (Section, Depth, Q, N, Slope, K, G)` | `Profile_Class` | `Profile` (`M1` to `A3`) | `No_Value` when the depth is on a zone boundary |
| `Step.Standard_Step_Profile (Section, Q, N, Slope, K, G, Depth, Stations, Depths, Outcome)` | `Step` | `Depths` and the last depth in `Outcome.Value` | `Invalid_Input` for bad `Stations` or a `Depths` of another length |

`Classify` is the Ada name of `profile_class`, because `Profile_Class` is the unit. `Standard_Step_Profile`
is a procedure: a function cannot fill an array, so `Depths` is an `out` parameter and `Outcome` holds the
result record. `Stations` are distances from the start depth, finite, not zero, of one sign and growing in size.
The Rust function takes a `Reach` record; the Ada call takes `Q, N, Slope, K, G` in that order.
The measured (`_u`) forms of these functions are not written in Ada. Ada has them only for `Flow_Area`,
`Wetted_Perimeter` and `Top_Width`; `sequent_depth_u` and the other measured forms stay open.

```ada
package J is new Ricemath_Fluid_Channel.Jump (Long_Float);
package P is new Ricemath_Fluid_Channel.Profile_Class (Long_Float);
Rect : constant P.Shapes.Section := (P.Shapes.Rectangular, 2.0);
--  P.Normal.Normal_Depth (Rect, 2.0, 0.013, 0.001, 1.0).Value        = 0.730529
--  P.Normal.Chezy_Normal_Depth (Rect, 2.0, 50.0, 0.001).Value        = 0.914971
--  J.Specific_Force ((J.Shapes.Rectangular, 2.0), 1.0, 2.0, 9.81).Value = 1.203874
--  J.Sequent_Depth ((J.Shapes.Rectangular, 2.0), 0.3, 2.0, 9.81).Value  = 0.687901
--  J.Jump_Head_Loss ((J.Shapes.Rectangular, 2.0), 0.3, 2.0, 9.81).Value = 0.070706
--  P.Classify ((P.Shapes.Rectangular, 3.0), 1.0, 1.0, 0.013, 0.0, 1.0, 9.81).Value = H2
--  Standard_Step_Profile (width 2, Q 2, n 0.013, slope 0.001, k 1, g 9.81, depth 0.85,
--    stations [50, 100]) gives Depths = [0.830742, 0.813760]
```

## Errors

An error is a value, not an exception. Each function returns a `Result` record. When `Result.Success`
is `True`, read `Result.Value`. Otherwise read `Result.Fault`, a value of the type
`Ricemath_Fluid_Channel.Error` with the kind `Invalid_Input`, `Out_Of_Range`, `No_Value` or
`No_Convergence`. `Message (Fault)` gives the text of the Rust `Display`:

- `invalid input <name>: <reason>`
- `out of range <name>: <reason>`
- `no value: <reason>`
- `no convergence: <reason>`

## Limits

The text of a name or a reason is at most 80 characters. The count of steps of
`Direct_Step_Length` is at most 2^32 - 1. Results can differ from the Rust results in the last bits.
They are within the tolerance of the Rust tests.

## Example

The code below is the file `ada/examples/example_report.adb`. An AUnit test keeps it, and its output,
equal to this document. The program `ada/examples/example.adb` prints the output.

```ada
with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Fluid_Channel.Uniform;

package body Example_Report is

   package Uniform is new Ricemath_Fluid_Channel.Uniform (Long_Float);
   package Critical renames Uniform.Flow.Critical_Flow;
   package Float_Text is new Ada.Text_IO.Float_IO (Long_Float);

   function Show (X : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Float_Text.Put (Text, X, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Show;

   function Output return String is
      LF      : constant Character := Ada.Characters.Latin_1.LF;
      Channel : constant Uniform.Shapes.Section :=
        (Kind => Uniform.Shapes.Rectangular, Width => 2.0);
      Flow    : constant Uniform.Result :=
        Uniform.Manning_Discharge (Channel, 1.0, 0.013, 0.001, 1.0);
      Depth   : constant Critical.Result :=
        Critical.Critical_Depth (Channel, 5.0, 9.80665);
      Bad     : constant Uniform.Result :=
        Uniform.Manning_Discharge (Channel, -1.0, 0.013, 0.001, 1.0);
   begin
      return "flow = " & Show (Flow.Value) & " m3/s" & LF
        & "critical depth = " & Show (Depth.Value) & " m" & LF
        & (if Bad.Success then "no error" & LF
           else "error: " & Ricemath_Fluid_Channel.Message (Bad.Fault) & LF);
   end Output;

end Example_Report;
```

```text
flow = 3.0648 m3/s
critical depth = 0.8606 m
error: invalid input depth: must be at least 0
```

## Functions

### Froude_Number

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Ada call:** `Ricemath_Fluid_Channel.Critical.Froude_Number (Item, Depth, Discharge, G)`, a function of the generic package `Critical`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0).
- **Result:** The Froude number, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Critical.Result := Critical.Froude_Number (Channel, Depth, Discharge, G);
```

### Critical_Depth

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Ada call:** `Ricemath_Fluid_Channel.Critical.Critical_Depth (Item, Discharge, G)`, a function of the generic package `Critical`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0).
- **Result:** The critical depth, in length units.
- **Errors:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Critical.Result := Critical.Critical_Depth (Channel, Discharge, G);
```

### Culvert_Full_Flow_Loss

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Ada call:** `Ricemath_Fluid_Channel.Culvert.Culvert_Full_Flow_Loss (Item, Discharge, K, G)`, a function of the generic package `Culvert`. It returns a `Result`.
- **Inputs and units:** `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The head loss, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Culvert.Result := Culvert.Culvert_Full_Flow_Loss (Channel, Discharge, K, G);
```

### Culvert_Outlet_Control_Headwater

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Ada call:** `Ricemath_Fluid_Channel.Culvert.Culvert_Outlet_Control_Headwater (Item, Discharge, K, G, Outlet_Depth, Slope)`, a function of the generic package `Culvert`. It returns a `Result`.
- **Inputs and units:** `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The headwater level, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Culvert.Result := Culvert.Culvert_Outlet_Control_Headwater (Channel, Discharge, K, G, Outlet_Depth, Slope);
```

### Culvert_Full_Flow_Discharge

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Ada call:** `Ricemath_Fluid_Channel.Culvert.Culvert_Full_Flow_Discharge (Item, Loss, K, G)`, a function of the generic package `Culvert`. It returns a `Result`.
- **Inputs and units:** `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Culvert.Result := Culvert.Culvert_Full_Flow_Discharge (Channel, Loss, K, G);
```

### Culvert_Outlet_Control_Discharge

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Ada call:** `Ricemath_Fluid_Channel.Culvert.Culvert_Outlet_Control_Discharge (Item, Headwater, K, G, Outlet_Depth, Slope)`, a function of the generic package `Culvert`. It returns a `Result`.
- **Inputs and units:** `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Culvert.Result := Culvert.Culvert_Outlet_Control_Discharge (Channel, Headwater, K, G, Outlet_Depth, Slope);
```

### Specific_Energy

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Ada call:** `Ricemath_Fluid_Channel.Energy.Specific_Energy (Item, Depth, Discharge, G)`, a function of the generic package `Energy`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific energy, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Energy.Result := Energy.Specific_Energy (Channel, Depth, Discharge, G);
```

### Alternate_Depth

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Ada call:** `Ricemath_Fluid_Channel.Energy.Alternate_Depth (Item, Depth, Discharge, G)`, a function of the generic package `Energy`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The alternate depth, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Energy.Result := Energy.Alternate_Depth (Channel, Depth, Discharge, G);
```

### Minimum_Specific_Energy

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Ada call:** `Ricemath_Fluid_Channel.Energy.Minimum_Specific_Energy (Item, Discharge, G)`, a function of the generic package `Energy`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units.
- **Errors:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Energy.Result := Energy.Minimum_Specific_Energy (Channel, Discharge, G);
```

### Energy_Discharge

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Ada call:** `Ricemath_Fluid_Channel.Energy.Energy_Discharge (Item, Depth, Energy, G)`, a function of the generic package `Energy`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Energy.Result := Energy.Energy_Discharge (Channel, Depth, Energy, G);
```

### Max_Discharge_At_Energy

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Ada call:** `Ricemath_Fluid_Channel.Energy.Max_Discharge_At_Energy (Item, Energy, G)`, a function of the generic package `Energy`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Energy.Result := Energy.Max_Discharge_At_Energy (Channel, Energy, G);
```

### Friction_Slope

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Ada call:** `Ricemath_Fluid_Channel.Gvf.Friction_Slope (Item, Depth, Discharge, N, K)`, a function of the generic package `Gvf`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0).
- **Result:** The friction slope, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Gvf.Result := Gvf.Friction_Slope (Channel, Depth, Discharge, N, K);
```

### Gvf_Slope

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Ada call:** `Ricemath_Fluid_Channel.Gvf.Gvf_Slope (Item, Depth, Discharge, N, Slope, K, G)`, a function of the generic package `Gvf`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The change of depth for each unit of length, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Gvf.Result := Gvf.Gvf_Slope (Channel, Depth, Discharge, N, Slope, K, G);
```

### Direct_Step_Length

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Ada call:** `Ricemath_Fluid_Channel.Gvf.Direct_Step_Length (Item, Discharge, N, Slope, K, G, Depth_Start, Depth_End, Steps)`, a function of the generic package `Gvf`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit).
- **Result:** The distance along the channel, in length units.
- **Errors:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Gvf.Result := Gvf.Direct_Step_Length (Channel, Discharge, N, Slope, K, G, Depth_Start, Depth_End, Steps);
```

### Standard_Step_Depth

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Ada call:** `Ricemath_Fluid_Channel.Step.Standard_Step_Depth (Item, Discharge, N, Slope, K, G, Depth, Dx)`, a function of the generic package `Step`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow).
- **Result:** The depth at the new place, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Step.Result := Step.Standard_Step_Depth (Channel, Discharge, N, Slope, K, G, Depth, Dx);
```

### Flow_Area

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Ada call:** `Ricemath_Fluid_Channel.Section.Flow_Area (Item, Depth)`, a function of the generic package `Section`. It returns a `Result`.
- **Inputs and units:** `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The area of the water, in length squared.
- **Errors:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Section.Result := Section.Flow_Area (Channel, Depth);
```

### Wetted_Perimeter

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Ada call:** `Ricemath_Fluid_Channel.Section.Wetted_Perimeter (Item, Depth)`, a function of the generic package `Section`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The length of the wet wall, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Section.Result := Section.Wetted_Perimeter (Channel, Depth);
```

### Top_Width

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Ada call:** `Ricemath_Fluid_Channel.Section.Top_Width (Item, Depth)`, a function of the generic package `Section`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The width of the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Section.Result := Section.Top_Width (Channel, Depth);
```

### Hydraulic_Radius

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Ada call:** `Ricemath_Fluid_Channel.Section.Hydraulic_Radius (Item, Depth)`, a function of the generic package `Section`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The hydraulic radius, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Section.Result := Section.Hydraulic_Radius (Channel, Depth);
```

### Centroid_Depth

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Ada call:** `Ricemath_Fluid_Channel.Section.Centroid_Depth (Item, Depth)`, a function of the generic package `Section`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The depth of the centre of the water area below the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Section.Result := Section.Centroid_Depth (Channel, Depth);
```

### Manning_Discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Ada call:** `Ricemath_Fluid_Channel.Uniform.Manning_Discharge (Item, Depth, N, Slope, K)`, a function of the generic package `Uniform`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI).
- **Result:** The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Uniform.Result := Uniform.Manning_Discharge (Channel, Depth, N, Slope, K);
```

### Chezy_Discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Ada call:** `Ricemath_Fluid_Channel.Uniform.Chezy_Discharge (Item, Depth, C, Slope)`, a function of the generic package `Uniform`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more).
- **Result:** The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Uniform.Result := Uniform.Chezy_Discharge (Channel, Depth, C, Slope);
```

### Critical_Slope

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Ada call:** `Ricemath_Fluid_Channel.Uniform.Critical_Slope (Item, Discharge, N, K, G)`, a function of the generic package `Uniform`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The critical slope, a number without unit.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Uniform.Result := Uniform.Critical_Slope (Channel, Discharge, N, K, G);
```

### Manning_Roughness

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Ada call:** `Ricemath_Fluid_Channel.Uniform.Manning_Roughness (Item, Depth, Discharge, Slope, K)`, a function of the generic package `Uniform`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Uniform.Result := Uniform.Manning_Roughness (Channel, Depth, Discharge, Slope, K);
```

### Chezy_Coefficient

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Ada call:** `Ricemath_Fluid_Channel.Uniform.Chezy_Coefficient (Item, Depth, Discharge, Slope)`, a function of the generic package `Uniform`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Uniform.Result := Uniform.Chezy_Coefficient (Channel, Depth, Discharge, Slope);
```

### Mean_Boundary_Shear_Stress

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Ada call:** `Ricemath_Fluid_Channel.Uniform.Mean_Boundary_Shear_Stress (Item, Depth, Slope, Density, G)`, a function of the generic package `Uniform`. It returns a `Result`.
- **Inputs and units:** `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area.
- **Errors:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Uniform.Result := Uniform.Mean_Boundary_Shear_Stress (Channel, Depth, Slope, Density, G);
```

### Rectangular_Weir_Discharge

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Ada call:** `Ricemath_Fluid_Channel.Weir.Rectangular_Weir_Discharge (Width, Head, Cd, G)`, a function of the generic package `Weir`. It returns a `Result`.
- **Inputs and units:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Weir.Result := Weir.Rectangular_Weir_Discharge (Width, Head, Cd, G);
```

### V_Notch_Weir_Discharge

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Ada call:** `Ricemath_Fluid_Channel.Weir.V_Notch_Weir_Discharge (Angle, Head, Cd, G)`, a function of the generic package `Weir`. It returns a `Result`.
- **Inputs and units:** `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Weir.Result := Weir.V_Notch_Weir_Discharge (Angle, Head, Cd, G);
```

### Broad_Crested_Weir_Discharge

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Ada call:** `Ricemath_Fluid_Channel.Weir.Broad_Crested_Weir_Discharge (Width, Head, Cd, G)`, a function of the generic package `Weir`. It returns a `Result`.
- **Inputs and units:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Weir.Result := Weir.Broad_Crested_Weir_Discharge (Width, Head, Cd, G);
```

### Rectangular_Weir_Head

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Ada call:** `Ricemath_Fluid_Channel.Weir.Rectangular_Weir_Head (Width, Discharge, Cd, G)`, a function of the generic package `Weir`. It returns a `Result`.
- **Inputs and units:** `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Weir.Result := Weir.Rectangular_Weir_Head (Width, Discharge, Cd, G);
```

### Trapezoidal_Weir_Discharge

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Ada call:** `Ricemath_Fluid_Channel.Weir.Trapezoidal_Weir_Discharge (Width, Side_Slope, Head, Cd, G)`, a function of the generic package `Weir`. It returns a `Result`.
- **Inputs and units:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Weir.Result := Weir.Trapezoidal_Weir_Discharge (Width, Side_Slope, Head, Cd, G);
```

### Trapezoidal_Weir_Head

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Ada call:** `Ricemath_Fluid_Channel.Weir.Trapezoidal_Weir_Head (Width, Side_Slope, Discharge, Cd, G)`, a function of the generic package `Weir`. It returns a `Result`.
- **Inputs and units:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Weir.Result := Weir.Trapezoidal_Weir_Head (Width, Side_Slope, Discharge, Cd, G);
```

### V_Notch_Weir_Head

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Ada call:** `Ricemath_Fluid_Channel.Weir.V_Notch_Weir_Head (Angle, Discharge, Cd, G)`, a function of the generic package `Weir`. It returns a `Result`.
- **Inputs and units:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative. The function then returns a `Result` with `Success = False`.
- **Example:**

```ada
R : constant Weir.Result := Weir.V_Notch_Weir_Head (Angle, Discharge, Cd, G);
```

Not in this language: abs, asin, batch_kernel, broad_crested_weir_discharge_batch, cbrt, chezy_normal_depth, from_f64, hypot, is_finite, is_nan, jump_head_loss, max, min, normal_depth, powf, profile_class, rectangular_weir_discharge_batch, sequent_depth, specific_force, sqrt, standard_step_profile, tan, to_f64.

## Release notes

- 0.1.1: the Ada port has the functions above, with the same results as the Rust crate within the test tolerance.

## Technical notes

### Tests

The AUnit tests are in `ada/tests.gpr`. The gate (`tools/gate.sh`) builds them with `gprbuild` in a
clean folder, runs the test program from the repository root, and prints the count of tests that ran.
The gate looks for `aunit.gpr` in `GPR_PROJECT_PATH`, with the folders `/usr/share/gpr`,
`/usr/local/share/gpr` and `$HOME/.local/share/gpr` added. When `gprbuild` or AUnit is missing, the
gate fails and names the tool. It does not skip the step. A failed test or a crash fails the gate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
