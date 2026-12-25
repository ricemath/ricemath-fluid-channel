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

Not in this language: abs, asin, batch_kernel, broad_crested_weir_discharge_batch, cbrt, from_f64, hypot, is_finite, is_nan, max, min, powf, rectangular_weir_discharge_batch, sqrt, tan, to_f64.

Those names are helper methods or batch functions of the Rust crate. They are not functions that you call from this language.

The headings below are the Rust names. The call name is `rm_fluidchannel_` before the heading name. Each call uses the variables `RESULT-OUT` (`COMP-2`) and `STATUS-V` (`BINARY-LONG`) of the example.

### alternate_depth

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `CALL "rm_fluidchannel_alternate_depth" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The alternate depth, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy. The call then returns a status that is not 0.
- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### broad_crested_weir_discharge

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `CALL "rm_fluidchannel_broad_crested_weir_discharge" USING BY VALUE WIDTH BY VALUE HEAD BY VALUE CD BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call then returns a status that is not 0.
- **Method:** The library uses the equation for critical flow over the weir crest.

### centroid_depth

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `CALL "rm_fluidchannel_centroid_depth" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The depth of the centre of the water area below the surface, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range. The call then returns a status that is not 0.
- **Method:** The library uses the centroid formula of the shape.

### chezy_coefficient

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `CALL "rm_fluidchannel_chezy_coefficient" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE SLOPE BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library turns the Chezy equation around to give the coefficient.

### chezy_discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `CALL "rm_fluidchannel_chezy_discharge" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE C BY VALUE SLOPE BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more).
- **Result:** The discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative. The call then returns a status that is not 0.
- **Method:** The library uses the Chezy equation.

### chezy_normal_depth

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `CALL "rm_fluidchannel_chezy_normal_depth" USING BY REFERENCE FC-SECTION BY VALUE DISCHARGE BY VALUE C BY VALUE SLOPE BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. The call then returns a status that is not 0.
- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### critical_depth

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `CALL "rm_fluidchannel_critical_depth" USING BY REFERENCE FC-SECTION BY VALUE DISCHARGE BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0).
- **Result:** The critical depth, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer. The call then returns a status that is not 0.
- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### critical_slope

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `CALL "rm_fluidchannel_critical_slope" USING BY REFERENCE FC-SECTION BY VALUE DISCHARGE BY VALUE N BY VALUE K BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The critical slope, a number without unit. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### culvert_full_flow_discharge

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `CALL "rm_fluidchannel_culvert_full_flow_discharge" USING BY REFERENCE FC-CULVERT BY VALUE LOSS BY VALUE K BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `culvert` (the record `FC-CULVERT`); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library turns the full flow loss equation around.

### culvert_full_flow_loss

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `CALL "rm_fluidchannel_culvert_full_flow_loss" USING BY REFERENCE FC-CULVERT BY VALUE DISCHARGE BY VALUE K BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The head loss, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### culvert_outlet_control_discharge

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `CALL "rm_fluidchannel_culvert_outlet_control_discharge" USING BY REFERENCE FC-CULVERT BY VALUE HEADWATER BY VALUE K BY VALUE G BY VALUE OUTLET-DEPTH BY VALUE SLOPE BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `culvert` (the record `FC-CULVERT`); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative. The call then returns a status that is not 0.
- **Method:** The library finds the available head and turns the loss equation around.

### culvert_outlet_control_headwater

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `CALL "rm_fluidchannel_culvert_outlet_control_headwater" USING BY REFERENCE FC-CULVERT BY VALUE DISCHARGE BY VALUE K BY VALUE G BY VALUE OUTLET-DEPTH BY VALUE SLOPE BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `culvert` (the record `FC-CULVERT`); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The headwater level, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### direct_step_length

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `CALL "rm_fluidchannel_direct_step_length" USING BY REFERENCE FC-SECTION BY REFERENCE FC-REACH BY VALUE DEPTH-START BY VALUE DEPTH-END BY VALUE STEPS BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit).
- **Result:** The distance along the channel, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step. The call then returns a status that is not 0.
- **Method:** The library adds up the length of each equal depth step with the direct step method.

### energy_discharge

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `CALL "rm_fluidchannel_energy_discharge" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE ENERGY BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### flow_area

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `CALL "rm_fluidchannel_flow_area" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The area of the water, in length squared. It goes in `RESULT-OUT`.
- **It fails when:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type. The call then returns a status that is not 0.
- **Method:** The library uses the area formula of the shape.

### friction_slope

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `CALL "rm_fluidchannel_friction_slope" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE N BY VALUE K BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0).
- **Result:** The friction slope, a number without unit. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### froude_number

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `CALL "rm_fluidchannel_froude_number" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0).
- **Result:** The Froude number, a number without unit. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library divides the speed of the water by the speed of a small wave.

### gvf_slope

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `CALL "rm_fluidchannel_gvf_slope" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE N BY VALUE SLOPE BY VALUE K BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The change of depth for each unit of length, a number without unit. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical. The call then returns a status that is not 0.
- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### hydraulic_radius

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `CALL "rm_fluidchannel_hydraulic_radius" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The hydraulic radius, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range. The call then returns a status that is not 0.
- **Method:** The library divides the flow area by the wetted perimeter.

### jump_head_loss

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `CALL "rm_fluidchannel_jump_head_loss" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The energy loss, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth. The call then returns a status that is not 0.
- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### manning_discharge

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `CALL "rm_fluidchannel_manning_discharge" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE N BY VALUE SLOPE BY VALUE K BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI).
- **Result:** The discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative. The call then returns a status that is not 0.
- **Method:** The library uses the Manning equation.

### manning_roughness

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `CALL "rm_fluidchannel_manning_roughness" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE SLOPE BY VALUE K BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library turns the Manning equation around to give `n`.

### max_discharge_at_energy

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `CALL "rm_fluidchannel_max_discharge_at_energy" USING BY REFERENCE FC-SECTION BY VALUE ENERGY BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### mean_boundary_shear_stress

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `CALL "rm_fluidchannel_mean_boundary_shear_stress" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE SLOPE BY VALUE DENSITY BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### minimum_specific_energy

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `CALL "rm_fluidchannel_minimum_specific_energy" USING BY REFERENCE FC-SECTION BY VALUE DISCHARGE BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library finds the critical depth and gives the energy there.

### normal_depth

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `CALL "rm_fluidchannel_normal_depth" USING BY REFERENCE FC-SECTION BY VALUE DISCHARGE BY VALUE N BY VALUE SLOPE BY VALUE K BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer. The call then returns a status that is not 0.
- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### profile_class

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `CALL "rm_fluidchannel_profile_class" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE N BY VALUE SLOPE BY VALUE K BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly. The call then returns a status that is not 0.
- **Method:** The library compares the depth with the normal depth and the critical depth.

### rectangular_weir_discharge

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `CALL "rm_fluidchannel_rectangular_weir_discharge" USING BY VALUE WIDTH BY VALUE HEAD BY VALUE CD BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call then returns a status that is not 0.
- **Method:** The library uses the weir equation with the head to the power 3/2.

### rectangular_weir_head

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `CALL "rm_fluidchannel_rectangular_weir_head" USING BY VALUE WIDTH BY VALUE DISCHARGE BY VALUE CD BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative. The call then returns a status that is not 0.
- **Method:** The library turns the rectangular weir equation around.

### sequent_depth

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `CALL "rm_fluidchannel_sequent_depth" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The sequent depth, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force. The call then returns a status that is not 0.
- **Method:** The library finds the other depth that has the same specific force.

### specific_energy

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `CALL "rm_fluidchannel_specific_energy" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific energy, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library adds the depth and the speed head.

### specific_force

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `CALL "rm_fluidchannel_specific_force" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY VALUE DISCHARGE BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific force, in length cubed. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call then returns a status that is not 0.
- **Method:** The library adds the momentum term and the pressure term.

### standard_step_depth

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `CALL "rm_fluidchannel_standard_step_depth" USING BY REFERENCE FC-SECTION BY REFERENCE FC-REACH BY VALUE DEPTH BY VALUE DX BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow).
- **Result:** The depth at the new place, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits. The call then returns a status that is not 0.
- **Method:** The library solves the energy balance between the two places with a bracketing search.

### standard_step_profile

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `CALL "rm_fluidchannel_standard_step_profile" USING BY REFERENCE FC-SECTION BY REFERENCE FC-REACH BY VALUE DEPTH BY REFERENCE STATIONS BY VALUE STATIONS-LEN BY VALUE DEPTHS-LEN BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units).
- **Result:** Nothing is returned. The function writes one depth for each station into `depths`. It goes in `RESULT-OUT`.
- **It fails when:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay. The call then returns a status that is not 0.
- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### top_width

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `CALL "rm_fluidchannel_top_width" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The width of the surface, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range. The call then returns a status that is not 0.
- **Method:** The library uses the surface width formula of the shape.

### trapezoidal_weir_discharge

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `CALL "rm_fluidchannel_trapezoidal_weir_discharge" USING BY VALUE WIDTH BY VALUE SIDE-SLOPE BY VALUE HEAD BY VALUE CD BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative. The call then returns a status that is not 0.
- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### trapezoidal_weir_head

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `CALL "rm_fluidchannel_trapezoidal_weir_head" USING BY VALUE WIDTH BY VALUE SIDE-SLOPE BY VALUE DISCHARGE BY VALUE CD BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative. The call then returns a status that is not 0.
- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### v_notch_weir_discharge

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `CALL "rm_fluidchannel_v_notch_weir_discharge" USING BY VALUE ANGLE BY VALUE HEAD BY VALUE CD BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative. The call then returns a status that is not 0.
- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### v_notch_weir_head

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `CALL "rm_fluidchannel_v_notch_weir_head" USING BY VALUE ANGLE BY VALUE DISCHARGE BY VALUE CD BY VALUE G BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative. The call then returns a status that is not 0.
- **Method:** The library turns the V-notch equation around.

### wetted_perimeter

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `CALL "rm_fluidchannel_wetted_perimeter" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY REFERENCE RESULT-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V`. The result goes in `RESULT-OUT`.
- **Inputs:** `section` (the record `FC-SECTION`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The length of the wet wall, in length units. It goes in `RESULT-OUT`.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range. The call then returns a status that is not 0.
- **Method:** The library uses the perimeter formula of the shape.

- The COBOL tests call the C library and compare each result with the reference rows of the Rust tests.
- These checks show agreement on the reference rows only. They do not show accuracy for all inputs.

### Parabola, compound sections and sediment

These 14 calls take no section record. All numbers are passed by value.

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
