# fluidchannel, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

The Fortran module `ricemath_fluidchannel` calls the C library of this project. It uses `iso_c_binding`. The package name is `ricemath-fluidchannel`.

## Install

The package is not released yet. Build it from a checkout of the repository. You need `gfortran`, `fpm` and `cargo`.

```text
git clone https://github.com/ricemath/ricemath-fluid-channel
cd ricemath-fluid-channel
cargo build --release -p ricemath-fluid-channel-capi
cd fortran
export LD_LIBRARY_PATH="$PWD/../target/release"
fpm test --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
```

To use the package in your own program, add it to the `fpm.toml` of your program:

```text
[dependencies]
ricemath-fluidchannel = { path = "/path/to/ricemath-fluid-channel/fortran" }
```

Then add `use ricemath_fluidchannel` to your code. Pass the same `--link-flag` to `fpm`, so that the linker finds the C library.

- **Compiler:** `gfortran`. The package uses `real(c_double)` and `integer(c_int32_t)` only.
- **Units:** The functions use no fixed unit system. Use one system for all inputs.

## Quick start

This program gets two results and then shows an error. Run it with `fpm run --example example` and the link flag of the Install section.

```fortran
program example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluidchannel
  implicit none
  type(fc_section) :: section
  type(fc_error_detail) :: detail
  real(c_double) :: area, discharge
  integer(c_int32_t) :: status

  section = fc_rectangle(3.0_c_double)
  status = fc_flow_area(section, 1.0_c_double, area, detail)
  print '(a,f0.3,a,i0)', "area = ", area, " m^2, status = ", status
  status = fc_manning_discharge(section, 1.0_c_double, 0.03_c_double, 0.001_c_double, 1.0_c_double, &
                                discharge, detail)
  print '(a,f0.6,a,i0)', "discharge = ", discharge, " m^3/s, status = ", status

  status = fc_flow_area(fc_circle(1.2_c_double), 1.7999999999999998_c_double, area, detail)
  print '(a,i0,a,a)', "status = ", status, ", kind = ", fc_error_kind_name(status)
  print '(a,a,a,a)', "argument ", fc_detail_field(detail), ": ", fc_detail_reason(detail)
end program example
```

```text
area = 3.000 m^2, status = 0
discharge = 2.249577 m^3/s, status = 0
status = 1, kind = invalid_input
argument depth: must be at most the diameter of a circular section
```

## How to read an error

Each function returns an `integer(c_int32_t)` status. The status 0 means that the call worked. Any other value means that the call failed. The program does not stop, and `out` has no result.

- `fc_error_kind_name(status)` gives the kind as text, for example `invalid_input` or `out_of_range`.
- `fc_error_kind(status)` gives the kind as a number. `FC_OK`, `FC_INVALID_INPUT` and `FC_OUT_OF_RANGE` are the names of the first three.
- The last argument `detail` is optional. When you give it, `fc_detail_field(detail)` names the input at fault and `fc_detail_reason(detail)` says why.
- `fc_version()` gives the version of the C library.

## Functions

Each function takes the section, the culvert or the reach as its first argument, and then the numbers. It returns the status. The result goes in the argument `out`. All numbers are `real(c_double)`.

Build a section with `fc_rectangle(width)`, `fc_trapezoid(bottom_width, side_slope)`, `fc_triangle(side_slope)` or `fc_circle(diameter)`. Build a culvert with `fc_circular_barrel(diameter, length, n, entrance_loss)` or `fc_box_barrel(span, rise, length, n, entrance_loss)`.

Not in this language: abs, asin, batch_kernel, broad_crested_weir_discharge_batch, cbrt, from_f64, hypot, is_finite, is_nan, max, min, powf, rectangular_weir_discharge_batch, sqrt, tan, to_f64.

Those names are helper methods or batch functions of the Rust crate. They are not functions that you call from this language.

The headings below are the Rust names. Put `fc_` in front to get the Fortran name.

### alternate_depth

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `status = fc_alternate_depth(section, depth, discharge, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The alternate depth, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy. The function then returns a status that is not 0.
- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### broad_crested_weir_discharge

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `status = fc_broad_crested_weir_discharge(width, head, cd, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The function then returns a status that is not 0.
- **Method:** The library uses the equation for critical flow over the weir crest.

### centroid_depth

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `status = fc_centroid_depth(section, depth, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The depth of the centre of the water area below the surface, in length units. It goes in `out`.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range. The function then returns a status that is not 0.
- **Method:** The library uses the centroid formula of the shape.

### chezy_coefficient

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `status = fc_chezy_coefficient(section, depth, discharge, slope, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library turns the Chezy equation around to give the coefficient.

### chezy_discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `status = fc_chezy_discharge(section, depth, c, slope, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more).
- **Result:** The discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative. The function then returns a status that is not 0.
- **Method:** The library uses the Chezy equation.

### chezy_normal_depth

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `status = fc_chezy_normal_depth(section, discharge, c, slope, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. It goes in `out`.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. The function then returns a status that is not 0.
- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### critical_depth

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `status = fc_critical_depth(section, discharge, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0).
- **Result:** The critical depth, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer. The function then returns a status that is not 0.
- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### critical_slope

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `status = fc_critical_slope(section, discharge, n, k, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The critical slope, a number without unit. It goes in `out`.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### culvert_full_flow_discharge

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `status = fc_culvert_full_flow_discharge(culvert, loss, k, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library turns the full flow loss equation around.

### culvert_full_flow_loss

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `status = fc_culvert_full_flow_loss(culvert, discharge, k, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The head loss, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### culvert_outlet_control_discharge

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `status = fc_culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative. The function then returns a status that is not 0.
- **Method:** The library finds the available head and turns the loss equation around.

### culvert_outlet_control_headwater

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `status = fc_culvert_outlet_control_headwater(culvert, discharge, k, g, outlet_depth, slope, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The headwater level, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### direct_step_length

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `status = fc_direct_step_length(section, reach, depth_start, depth_end, steps, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit).
- **Result:** The distance along the channel, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step. The function then returns a status that is not 0.
- **Method:** The library adds up the length of each equal depth step with the direct step method.

### energy_discharge

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `status = fc_energy_discharge(section, depth, energy, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### flow_area

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `status = fc_flow_area(section, depth, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The area of the water, in length squared. It goes in `out`.
- **It fails when:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type. The function then returns a status that is not 0.
- **Method:** The library uses the area formula of the shape.

### friction_slope

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `status = fc_friction_slope(section, depth, discharge, n, k, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0).
- **Result:** The friction slope, a number without unit. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### froude_number

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `status = fc_froude_number(section, depth, discharge, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0).
- **Result:** The Froude number, a number without unit. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library divides the speed of the water by the speed of a small wave.

### gvf_slope

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `status = fc_gvf_slope(section, depth, discharge, n, slope, k, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The change of depth for each unit of length, a number without unit. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical. The function then returns a status that is not 0.
- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### hydraulic_radius

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `status = fc_hydraulic_radius(section, depth, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The hydraulic radius, in length units. It goes in `out`.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range. The function then returns a status that is not 0.
- **Method:** The library divides the flow area by the wetted perimeter.

### jump_head_loss

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `status = fc_jump_head_loss(section, depth, discharge, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The energy loss, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth. The function then returns a status that is not 0.
- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### manning_discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `status = fc_manning_discharge(section, depth, n, slope, k, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI).
- **Result:** The discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative. The function then returns a status that is not 0.
- **Method:** The library uses the Manning equation.

### manning_roughness

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `status = fc_manning_roughness(section, depth, discharge, slope, k, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library turns the Manning equation around to give `n`.

### max_discharge_at_energy

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `status = fc_max_discharge_at_energy(section, energy, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### mean_boundary_shear_stress

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `status = fc_mean_boundary_shear_stress(section, depth, slope, density, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### minimum_specific_energy

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `status = fc_minimum_specific_energy(section, discharge, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library finds the critical depth and gives the energy there.

### normal_depth

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `status = fc_normal_depth(section, discharge, n, slope, k, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. It goes in `out`.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer. The function then returns a status that is not 0.
- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### profile_class

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `status = fc_profile_class(section, depth, discharge, n, slope, k, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly. The function then returns a status that is not 0.
- **Method:** The library compares the depth with the normal depth and the critical depth.

### rectangular_weir_discharge

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `status = fc_rectangular_weir_discharge(width, head, cd, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The function then returns a status that is not 0.
- **Method:** The library uses the weir equation with the head to the power 3/2.

### rectangular_weir_head

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `status = fc_rectangular_weir_head(width, discharge, cd, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units. It goes in `out`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative. The function then returns a status that is not 0.
- **Method:** The library turns the rectangular weir equation around.

### sequent_depth

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `status = fc_sequent_depth(section, depth, discharge, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The sequent depth, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force. The function then returns a status that is not 0.
- **Method:** The library finds the other depth that has the same specific force.

### specific_energy

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `status = fc_specific_energy(section, depth, discharge, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific energy, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library adds the depth and the speed head.

### specific_force

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `status = fc_specific_force(section, depth, discharge, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific force, in length cubed. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The function then returns a status that is not 0.
- **Method:** The library adds the momentum term and the pressure term.

### standard_step_depth

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `status = fc_standard_step_depth(section, reach, depth, dx, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow).
- **Result:** The depth at the new place, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits. The function then returns a status that is not 0.
- **Method:** The library solves the energy balance between the two places with a bracketing search.

### standard_step_profile

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `status = fc_standard_step_profile(section, reach, depth, stations, stations_len, depths_len, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units).
- **Result:** Nothing is returned. The function writes one depth for each station into `depths`. It goes in `out`.
- **It fails when:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay. The function then returns a status that is not 0.
- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### top_width

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `status = fc_top_width(section, depth, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The width of the surface, in length units. It goes in `out`.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range. The function then returns a status that is not 0.
- **Method:** The library uses the surface width formula of the shape.

### trapezoidal_weir_discharge

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `status = fc_trapezoidal_weir_discharge(width, side_slope, head, cd, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative. The function then returns a status that is not 0.
- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### trapezoidal_weir_head

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `status = fc_trapezoidal_weir_head(width, side_slope, discharge, cd, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units. It goes in `out`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative. The function then returns a status that is not 0.
- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### v_notch_weir_discharge

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `status = fc_v_notch_weir_discharge(angle, head, cd, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `out`.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative. The function then returns a status that is not 0.
- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### v_notch_weir_head

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `status = fc_v_notch_weir_head(angle, discharge, cd, g, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units. It goes in `out`.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative. The function then returns a status that is not 0.
- **Method:** The library turns the V-notch equation around.

### wetted_perimeter

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `status = fc_wetted_perimeter(section, depth, out, detail)`. The result goes in `out`. `detail` is optional.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The length of the wet wall, in length units. It goes in `out`.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range. The function then returns a status that is not 0.
- **Method:** The library uses the perimeter formula of the shape.

- The Fortran tests call the C library and compare each result with the reference rows of the Rust tests.
- These checks show agreement on the reference rows only. They do not show accuracy for all inputs.

### Parabola, compound sections and sediment

These 14 calls take 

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

For example, a parabola with `c` = 1.5 and `depth` = 4.0 gives an area of 16.0 m^2. A grain of 0.002 m in a stress of 5 Pa gives a Shields parameter of 0.15445 and, with a critical value of 0.047, a bed load of 1.01396e-4 m^2/s (`bedload_mpm`). `fortran/test/expansion.f90` checks each of these functions against the reference data.

These 14 functions, `sequent_depth` and `standard_step_depth` also take `fc_measured` inputs in the same argument order. They return an `fc_measured_out`, as the other measured calls do. For `standard_step_depth`, give the reach as an `fc_reach_u`. `fortran/test/uncertain_forms.f90` checks each form against the reference data, its gradient against a central difference of the plain function, and one invalid input.

## Measured inputs and uncertainty

The plain calls above do not change. Each call keeps its name, its arguments, its errors and its result bits.
This section is only for inputs that you measured.

Give a `fc_measured` value (`value` and `std_dev`, in the units of the input) in place of a number, in the same argument order. The same name `fc_flow_area` takes both forms. Build a section from measured numbers with `fc_rectangle` and the other constructors. `fc_exact(x)` makes an input with `std_dev` 0. The call gives a `fc_measured_out` with `value`, `std_dev`, `gradient` (one partial derivative for each input slot) and the note. `value` has the same bits as the plain result. A temperature deviation is a difference.

```fortran
program measured_example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluidchannel
  implicit none
  type(fc_measured_out) :: r
  type(fc_error_detail) :: detail
  real(c_double) :: area
  integer(c_int32_t) :: status

  ! Plain call: numbers in, a number out.
  status = fc_flow_area(fc_rectangle(3.0_c_double), 0.5_c_double, area, detail)
  print '(a,f0.3)', "plain area = ", area
  ! The same call with measured inputs: width 3 +/- 0.03, depth 0.5 +/- 0.01.
  status = fc_flow_area(fc_rectangle(fc_measured(3.0_c_double, 0.03_c_double)), &
                        fc_measured(0.5_c_double, 0.01_c_double), r, detail)
  print '(a,f0.3,a,f0.5)', "area = ", r%value, ", std_dev = ", r%std_dev
  print '(a,3f8.3)', "gradient = ", r%gradient(1:3)
  print '(a,a,a)', "note = '", fc_note_text(r), "'"
  ! A depth of 0.05 +/- 0.04 has an interval of two deviations below 0.
  status = fc_flow_area(fc_rectangle(fc_exact(3.0_c_double)), fc_measured(0.05_c_double, 0.04_c_double), r, detail)
  print '(a,i0,a,a)', "status = ", status, ", note = ", fc_note_text(r)
  ! A bad deviation is an error that names std_dev.
  status = fc_flow_area(fc_rectangle(fc_exact(3.0_c_double)), fc_measured(0.5_c_double, -0.01_c_double), r, detail)
  print '(a,a,a,a)', "argument ", fc_detail_field(detail), ": ", fc_detail_reason(detail)
end program measured_example
```

```text
plain area = 1.500
area = 1.500, std_dev = .03354
gradient =    0.500   0.000   3.000
note = ''
status = 0, note = near_limit: depth
argument std_dev: is negative, infinite or NaN
```

The inputs are independent unless you give the optional last argument `corr`, the correlation matrix of the input slots in the order of `gradient`. The variance is the sum of `g(i) g(j) u(i) u(j) corr(i,j)` over all `i` and `j`.
A call fails for a negative, infinite or NaN `std_dev` (the error names `std_dev`) and for a nominal point that the plain call refuses.
When the interval of two standard deviations of an input leaves its range, the call works, and `fc_note_text(r)` gives `near_limit: <input>`.
Near a seam of the formulas, the result carries `near_limit`; past it, an output that the seam affects has the note `unavailable`, and the call fails when no output remains.

## Release notes

Newest first. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-08):** Fortran is in this repository. The module `ricemath_fluidchannel` has 40 functions. It has the types `fc_section`, `fc_culvert`, `fc_reach` and `fc_error_detail`. The package is not released yet. Build from a checkout, as the Install section shows.
- **0.1.0 (2026-12-08):** The first release of the Rust crate that the Fortran module follows. It has sections, critical flow, uniform flow, energy and hydraulic jump, gradually varied flow, weirs and culverts under outlet control. Roughness and weir coefficients are inputs.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues). The source is in the [fortran folder](https://github.com/ricemath/ricemath-fluid-channel/tree/main/fortran).

## Technical notes

- The module calls the C functions `rm_fluidchannel_*` of the header `capi/include/ricemath_fluidchannel.h`.
- Link the C library `ricemath_fluid_channel_capi` with your program.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
