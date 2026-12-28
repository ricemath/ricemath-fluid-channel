# ricemath-fluid-channel for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

Calculate open-channel flow from Swift 6 on Linux. This package calls the C library of ricemath-fluid-channel. It has one Swift function for each function of the library. A function with a measured input also gives a standard deviation.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

The package is not on a package index. Use it as a path dependency on the `swift/` folder of the source tree.

1. Build the C library with cargo: `cargo build --release -p ricemath-fluid-channel-capi`. This makes `target/release/libricemath_fluid_channel_capi.so`.
2. Add the package to your `Package.swift`: `.package(path: "ricemath-fluid-channel/swift")`. Add the product `RiceMathFluidChannel` to your target.
3. Tell the linker where the C library is, for build and for run: `swift build -Xlinker -L/path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release`.

## Example

The program below is `RiceMathFluidChannelExample` in this package. It finds the discharge of a trapezoid channel, then the same discharge with measured inputs, then shows an error.

```swift
import Foundation
import RiceMathFluidChannel

func round3(_ value: Double) -> Double { (value * 1000).rounded() / 1000 }

let channel = Section.trapezoid(bottomWidth: 2.0, sideSlope: 1.5)
do {
    let flow = try manningDischarge(channel, depth: 0.8, n: 0.03, slope: 0.001, k: 1.0)
    print("discharge: \(round3(flow))")
    let measured = try manningDischarge(
        MeasuredSection.trapezoid(bottomWidth: Measured(2.0, stdDev: 0.02), sideSlope: Measured(1.5)),
        depth: Measured(0.8, stdDev: 0.04), n: Measured(0.03, stdDev: 0.003),
        slope: Measured(0.001), k: Measured(1.0))
    print("measured: \(round3(measured.value)) +/- \(round3(measured.stdDev))")
    print("note: \(measured.note.text)")
    _ = try flowArea(channel, depth: -1.0)
} catch let error as FluidChannelError {
    print("error: \(error.kindName) at \(error.field)")
}
```

The program prints:

```text
discharge: 1.754
measured: 1.754 +/- 0.242
note: no note
error: invalid_input at depth
```

## Reading an error

Each function can throw a `FluidChannelError`. It has these parts:

- `kind`: a `FluidChannelErrorKind`: `invalidInput`, `outOfRange`, `noValue`, `noConvergence`, `nullPointer`, `panic` or `unknownError`.
- `field`: the name of the input that caused the error, for example `depth`. It is empty when no input applies.
- `position`: the zero-based position of that input in the C call, or `nil`.
- `reason`: a short text from the library.
- `kindName`: the name of the kind, for example `invalid_input`.

A function never gives a wrong number when it fails: it throws.

## Reading a result with a standard deviation

A call with `Measured` inputs gives a `MeasuredResult` (or `MeasuredResultF32` for `Float`). Make an input with `Measured(value, stdDev: deviation)`. The result has `value`, `stdDev` and `note`.

The `note` tells you when the number needs care:

- `note.text` is `no note` when there is nothing to report.
- `note.isNearLimit` is true when an input is within 2 standard deviations of a limit of its range.
- `note.isUnavailable` is true when the value and the standard deviation are not available (NaN).
- `note.inputPosition` is the zero-based position of the input that the note names, or `nil`.

A call with a name that ends in `Propagate` takes a plain input and an array of standard deviations in the order of the inputs. A section counts as 2 inputs, a reach as 5 and a culvert as 5; each number is 1. It gives a `Propagated` with `value`, `stdDev`, `note` and the `gradient` array. Give a `correlation` array of N times N values (row by row) when the inputs are not independent. The call throws an `invalidInput` error when an array has the wrong length.

## Functions

Each function has a `Double` form and a `Float` form (the types with the end `F32`). A shape is a `Section` (`Section.rectangle`, `Section.trapezoid`, `Section.triangle` or `Section.circle`). A reach is a `Reach`. A culvert is a `Culvert` (`Culvert.circular` or `Culvert.box`). `profileClass` gives a `ProfileClass`. `standardStepProfile` takes an array of stations and gives an array of depths. `libraryVersion()` gives the version text of the C library. The Manning unit factor `k` is 1 for SI and 1.486 for US customary units. The V-notch angle is the full angle in radians.

The package has no `bulk` or `batch` call, because the C library has none. Two functions of the C library have no Swift call by name: `rm_fluidchannel_error_kind` and `rm_fluidchannel_error_kind_name`. Use `kind` and `kindName` of the error.

Not in this language: abs, asin, batch_kernel, broad_crested_weir_discharge_batch, cbrt, from_f64, hypot, is_finite, is_nan, max, min, powf, rectangular_weir_discharge_batch, sqrt, tan, to_f64.


<!-- BEGIN GENERATED FUNCTIONS (tools/gen_swift.py) -->
| Function | Swift call | Inputs | Result |
| --- | --- | --- | --- |
| `alternate_depth` | `alternateDepth` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0). | The alternate depth, in length units. |
| `bedload_eb` | `bedloadEb` | see the C header | see the C header |
| `bedload_mpm` | `bedloadMpm` | see the C header | see the C header |
| `broad_crested_weir_discharge` | `broadCrestedWeirDischarge` | `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. |
| `centroid_depth` | `centroidDepth` | `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter). | The depth of the centre of the water area below the surface, in length units. |
| `chezy_coefficient` | `chezyCoefficient` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0). | The Chezy coefficient, in square root of length per time. |
| `chezy_discharge` | `chezyDischarge` | `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more). | The discharge, in volume each unit of time. |
| `chezy_normal_depth` | `chezyNormalDepth` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0). | The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. |
| `compound_conveyance_dcm` | `compoundConveyanceDcm` | see the C header | see the C header |
| `compound_conveyance_scm` | `compoundConveyanceScm` | see the C header | see the C header |
| `compound_flow_area` | `compoundFlowArea` | see the C header | see the C header |
| `compound_hydraulic_radius` | `compoundHydraulicRadius` | see the C header | see the C header |
| `compound_top_width` | `compoundTopWidth` | see the C header | see the C header |
| `compound_wetted_perimeter` | `compoundWettedPerimeter` | see the C header | see the C header |
| `critical_depth` | `criticalDepth` | `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0). | The critical depth, in length units. |
| `critical_shear_stress` | `criticalShearStress` | see the C header | see the C header |
| `critical_slope` | `criticalSlope` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0). | The critical slope, a number without unit. |
| `culvert_full_flow_discharge` | `culvertFullFlowDischarge` | `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. |
| `culvert_full_flow_loss` | `culvertFullFlowLoss` | `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0). | The head loss, in length units. |
| `culvert_outlet_control_discharge` | `culvertOutletControlDischarge` | `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number). | The discharge, in volume each unit of time. |
| `culvert_outlet_control_headwater` | `culvertOutletControlHeadwater` | `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number). | The headwater level, in length units. |
| `direct_step_length` | `directStepLength` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit). | The distance along the channel, in length units. |
| `energy_discharge` | `energyDischarge` | `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0). | The discharge, in volume each unit of time. |
| `flow_area` | `flowArea` | `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter). | The area of the water, in length squared. |
| `friction_slope` | `frictionSlope` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0). | The friction slope, a number without unit. |
| `froude_number` | `froudeNumber` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0). | The Froude number, a number without unit. |
| `gvf_slope` | `gvfSlope` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0). | The change of depth for each unit of length, a number without unit. |
| `hydraulic_radius` | `hydraulicRadius` | `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter). | The hydraulic radius, in length units. |
| `jump_head_loss` | `jumpHeadLoss` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0). | The energy loss, in length units. |
| `manning_discharge` | `manningDischarge` | `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI). | The discharge, in volume each unit of time. |
| `manning_roughness` | `manningRoughness` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0). | The Manning roughness `n`, in s/m^(1/3) with SI inputs. |
| `max_discharge_at_energy` | `maxDischargeAtEnergy` | `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0). | The largest discharge, in volume each unit of time. |
| `mean_boundary_shear_stress` | `meanBoundaryShearStress` | `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0). | The shear stress, in force for each unit of area. |
| `minimum_specific_energy` | `minimumSpecificEnergy` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0). | The minimum specific energy, in length units. |
| `normal_depth` | `normalDepth` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0). | The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. |
| `parabola_area` | `parabolaArea` | see the C header | see the C header |
| `parabola_hydraulic_radius` | `parabolaHydraulicRadius` | see the C header | see the C header |
| `parabola_top_width` | `parabolaTopWidth` | see the C header | see the C header |
| `parabola_wetted_perimeter` | `parabolaWettedPerimeter` | see the C header | see the C header |
| `profile_class` | `profileClass` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0). | A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it. |
| `rectangular_weir_discharge` | `rectangularWeirDischarge` | `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. |
| `rectangular_weir_head` | `rectangularWeirHead` | `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The head, in length units. |
| `sequent_depth` | `sequentDepth` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0). | The sequent depth, in length units. |
| `shields_parameter` | `shieldsParameter` | see the C header | see the C header |
| `specific_energy` | `specificEnergy` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0). | The specific energy, in length units. |
| `specific_force` | `specificForce` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0). | The specific force, in length cubed. |
| `standard_step_depth` | `standardStepDepth` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow). | The depth at the new place, in length units. |
| `standard_step_profile` | `standardStepProfile` | `section` (as for `flow_area`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units). | Nothing is returned. The function writes one depth for each station into `depths`. |
| `top_width` | `topWidth` | `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter). | The width of the surface, in length units. |
| `trapezoidal_weir_discharge` | `trapezoidalWeirDischarge` | `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. |
| `trapezoidal_weir_head` | `trapezoidalWeirHead` | `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The head, in length units. |
| `v_notch_weir_discharge` | `vNotchWeirDischarge` | `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. |
| `v_notch_weir_head` | `vNotchWeirHead` | `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The head, in length units. |
| `wetted_perimeter` | `wettedPerimeter` | `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter). | The length of the wet wall, in length units. |

### `alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `alternateDepth(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double`
- **Float form:** `alternateDepth(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float`
- **With a standard deviation:** `alternateDepth(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `alternateDepthPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `broadCrestedWeirDischarge(width: Double, head: Double, cd: Double, g: Double) throws -> Double`
- **Float form:** `broadCrestedWeirDischarge(width: Float, head: Float, cd: Float, g: Float) throws -> Float`
- **With a standard deviation:** `broadCrestedWeirDischarge(width: Measured, head: Measured, cd: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `broadCrestedWeirDischargePropagate(width: Double, head: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `centroidDepth(_ section: Section, depth: Double) throws -> Double`
- **Float form:** `centroidDepth(_ section: SectionF32, depth: Float) throws -> Float`
- **With a standard deviation:** `centroidDepth(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `centroidDepthPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `chezyCoefficient(_ section: Section, depth: Double, discharge: Double, slope: Double) throws -> Double`
- **Float form:** `chezyCoefficient(_ section: SectionF32, depth: Float, discharge: Float, slope: Float) throws -> Float`
- **With a standard deviation:** `chezyCoefficient(_ section: MeasuredSection, depth: Measured, discharge: Measured, slope: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `chezyCoefficientPropagate(_ section: Section, depth: Double, discharge: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `chezyDischarge(_ section: Section, depth: Double, c: Double, slope: Double) throws -> Double`
- **Float form:** `chezyDischarge(_ section: SectionF32, depth: Float, c: Float, slope: Float) throws -> Float`
- **With a standard deviation:** `chezyDischarge(_ section: MeasuredSection, depth: Measured, c: Measured, slope: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `chezyDischargePropagate(_ section: Section, depth: Double, c: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `chezyNormalDepth(_ section: Section, discharge: Double, c: Double, slope: Double) throws -> Double`
- **Float form:** `chezyNormalDepth(_ section: SectionF32, discharge: Float, c: Float, slope: Float) throws -> Float`
- **With a standard deviation:** `chezyNormalDepth(_ section: MeasuredSection, discharge: Measured, c: Measured, slope: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `chezyNormalDepthPropagate(_ section: Section, discharge: Double, c: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `criticalDepth(_ section: Section, discharge: Double, g: Double) throws -> Double`
- **Float form:** `criticalDepth(_ section: SectionF32, discharge: Float, g: Float) throws -> Float`
- **With a standard deviation:** `criticalDepth(_ section: MeasuredSection, discharge: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `criticalDepthPropagate(_ section: Section, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `criticalSlope(_ section: Section, discharge: Double, n: Double, k: Double, g: Double) throws -> Double`
- **Float form:** `criticalSlope(_ section: SectionF32, discharge: Float, n: Float, k: Float, g: Float) throws -> Float`
- **With a standard deviation:** `criticalSlope(_ section: MeasuredSection, discharge: Measured, n: Measured, k: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `criticalSlopePropagate(_ section: Section, discharge: Double, n: Double, k: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `culvertFullFlowDischarge(_ culvert: Culvert, loss: Double, k: Double, g: Double) throws -> Double`
- **Float form:** `culvertFullFlowDischarge(_ culvert: CulvertF32, loss: Float, k: Float, g: Float) throws -> Float`
- **With a standard deviation:** `culvertFullFlowDischarge(_ culvert: MeasuredCulvert, loss: Measured, k: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `culvertFullFlowDischargePropagate(_ culvert: Culvert, loss: Double, k: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `culvertFullFlowLoss(_ culvert: Culvert, discharge: Double, k: Double, g: Double) throws -> Double`
- **Float form:** `culvertFullFlowLoss(_ culvert: CulvertF32, discharge: Float, k: Float, g: Float) throws -> Float`
- **With a standard deviation:** `culvertFullFlowLoss(_ culvert: MeasuredCulvert, discharge: Measured, k: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `culvertFullFlowLossPropagate(_ culvert: Culvert, discharge: Double, k: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `culvertOutletControlDischarge(_ culvert: Culvert, headwater: Double, k: Double, g: Double, outletDepth: Double, slope: Double) throws -> Double`
- **Float form:** `culvertOutletControlDischarge(_ culvert: CulvertF32, headwater: Float, k: Float, g: Float, outletDepth: Float, slope: Float) throws -> Float`
- **With a standard deviation:** `culvertOutletControlDischarge(_ culvert: MeasuredCulvert, headwater: Measured, k: Measured, g: Measured, outletDepth: Measured, slope: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `culvertOutletControlDischargePropagate(_ culvert: Culvert, headwater: Double, k: Double, g: Double, outletDepth: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `culvertOutletControlHeadwater(_ culvert: Culvert, discharge: Double, k: Double, g: Double, outletDepth: Double, slope: Double) throws -> Double`
- **Float form:** `culvertOutletControlHeadwater(_ culvert: CulvertF32, discharge: Float, k: Float, g: Float, outletDepth: Float, slope: Float) throws -> Float`
- **With a standard deviation:** `culvertOutletControlHeadwater(_ culvert: MeasuredCulvert, discharge: Measured, k: Measured, g: Measured, outletDepth: Measured, slope: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `culvertOutletControlHeadwaterPropagate(_ culvert: Culvert, discharge: Double, k: Double, g: Double, outletDepth: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `directStepLength(_ section: Section, _ reach: Reach, depthStart: Double, depthEnd: Double, steps: UInt32) throws -> Double`
- **Float form:** `directStepLength(_ section: SectionF32, _ reach: ReachF32, depthStart: Float, depthEnd: Float, steps: UInt32) throws -> Float`

### `energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `energyDischarge(_ section: Section, depth: Double, energy: Double, g: Double) throws -> Double`
- **Float form:** `energyDischarge(_ section: SectionF32, depth: Float, energy: Float, g: Float) throws -> Float`
- **With a standard deviation:** `energyDischarge(_ section: MeasuredSection, depth: Measured, energy: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `energyDischargePropagate(_ section: Section, depth: Double, energy: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `flowArea(_ section: Section, depth: Double) throws -> Double`
- **Float form:** `flowArea(_ section: SectionF32, depth: Float) throws -> Float`
- **With a standard deviation:** `flowArea(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `flowAreaPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `frictionSlope(_ section: Section, depth: Double, discharge: Double, n: Double, k: Double) throws -> Double`
- **Float form:** `frictionSlope(_ section: SectionF32, depth: Float, discharge: Float, n: Float, k: Float) throws -> Float`
- **With a standard deviation:** `frictionSlope(_ section: MeasuredSection, depth: Measured, discharge: Measured, n: Measured, k: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `frictionSlopePropagate(_ section: Section, depth: Double, discharge: Double, n: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `froudeNumber(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double`
- **Float form:** `froudeNumber(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float`
- **With a standard deviation:** `froudeNumber(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `froudeNumberPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `gvfSlope(_ section: Section, depth: Double, discharge: Double, n: Double, slope: Double, k: Double, g: Double) throws -> Double`
- **Float form:** `gvfSlope(_ section: SectionF32, depth: Float, discharge: Float, n: Float, slope: Float, k: Float, g: Float) throws -> Float`
- **With a standard deviation:** `gvfSlope(_ section: MeasuredSection, depth: Measured, discharge: Measured, n: Measured, slope: Measured, k: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `gvfSlopePropagate(_ section: Section, depth: Double, discharge: Double, n: Double, slope: Double, k: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `hydraulicRadius(_ section: Section, depth: Double) throws -> Double`
- **Float form:** `hydraulicRadius(_ section: SectionF32, depth: Float) throws -> Float`
- **With a standard deviation:** `hydraulicRadius(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `hydraulicRadiusPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `jumpHeadLoss(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double`
- **Float form:** `jumpHeadLoss(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float`
- **With a standard deviation:** `jumpHeadLoss(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `jumpHeadLossPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `manningDischarge(_ section: Section, depth: Double, n: Double, slope: Double, k: Double) throws -> Double`
- **Float form:** `manningDischarge(_ section: SectionF32, depth: Float, n: Float, slope: Float, k: Float) throws -> Float`
- **With a standard deviation:** `manningDischarge(_ section: MeasuredSection, depth: Measured, n: Measured, slope: Measured, k: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `manningDischargePropagate(_ section: Section, depth: Double, n: Double, slope: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `manningRoughness(_ section: Section, depth: Double, discharge: Double, slope: Double, k: Double) throws -> Double`
- **Float form:** `manningRoughness(_ section: SectionF32, depth: Float, discharge: Float, slope: Float, k: Float) throws -> Float`
- **With a standard deviation:** `manningRoughness(_ section: MeasuredSection, depth: Measured, discharge: Measured, slope: Measured, k: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `manningRoughnessPropagate(_ section: Section, depth: Double, discharge: Double, slope: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `maxDischargeAtEnergy(_ section: Section, energy: Double, g: Double) throws -> Double`
- **Float form:** `maxDischargeAtEnergy(_ section: SectionF32, energy: Float, g: Float) throws -> Float`
- **With a standard deviation:** `maxDischargeAtEnergy(_ section: MeasuredSection, energy: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `maxDischargeAtEnergyPropagate(_ section: Section, energy: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `meanBoundaryShearStress(_ section: Section, depth: Double, slope: Double, density: Double, g: Double) throws -> Double`
- **Float form:** `meanBoundaryShearStress(_ section: SectionF32, depth: Float, slope: Float, density: Float, g: Float) throws -> Float`
- **With a standard deviation:** `meanBoundaryShearStress(_ section: MeasuredSection, depth: Measured, slope: Measured, density: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `meanBoundaryShearStressPropagate(_ section: Section, depth: Double, slope: Double, density: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `minimumSpecificEnergy(_ section: Section, discharge: Double, g: Double) throws -> Double`
- **Float form:** `minimumSpecificEnergy(_ section: SectionF32, discharge: Float, g: Float) throws -> Float`
- **With a standard deviation:** `minimumSpecificEnergy(_ section: MeasuredSection, discharge: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `minimumSpecificEnergyPropagate(_ section: Section, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `normalDepth(_ section: Section, discharge: Double, n: Double, slope: Double, k: Double) throws -> Double`
- **Float form:** `normalDepth(_ section: SectionF32, discharge: Float, n: Float, slope: Float, k: Float) throws -> Float`
- **With a standard deviation:** `normalDepth(_ section: MeasuredSection, discharge: Measured, n: Measured, slope: Measured, k: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `normalDepthPropagate(_ section: Section, discharge: Double, n: Double, slope: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `profileClass(_ section: Section, depth: Double, discharge: Double, n: Double, slope: Double, k: Double, g: Double) throws -> ProfileClass`
- **Float form:** `profileClass(_ section: SectionF32, depth: Float, discharge: Float, n: Float, slope: Float, k: Float, g: Float) throws -> ProfileClass`

### `rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `rectangularWeirDischarge(width: Double, head: Double, cd: Double, g: Double) throws -> Double`
- **Float form:** `rectangularWeirDischarge(width: Float, head: Float, cd: Float, g: Float) throws -> Float`
- **With a standard deviation:** `rectangularWeirDischarge(width: Measured, head: Measured, cd: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `rectangularWeirDischargePropagate(width: Double, head: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `rectangularWeirHead(width: Double, discharge: Double, cd: Double, g: Double) throws -> Double`
- **Float form:** `rectangularWeirHead(width: Float, discharge: Float, cd: Float, g: Float) throws -> Float`
- **With a standard deviation:** `rectangularWeirHead(width: Measured, discharge: Measured, cd: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `rectangularWeirHeadPropagate(width: Double, discharge: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `sequentDepth(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double`
- **Float form:** `sequentDepth(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float`
- **With a standard deviation:** `sequentDepth(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `sequentDepthPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `specificEnergy(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double`
- **Float form:** `specificEnergy(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float`
- **With a standard deviation:** `specificEnergy(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `specificEnergyPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `specificForce(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double`
- **Float form:** `specificForce(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float`
- **With a standard deviation:** `specificForce(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `specificForcePropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `standardStepDepth(_ section: Section, _ reach: Reach, depth: Double, dx: Double) throws -> Double`
- **Float form:** `standardStepDepth(_ section: SectionF32, _ reach: ReachF32, depth: Float, dx: Float) throws -> Float`
- **With a standard deviation:** `standardStepDepth(_ section: MeasuredSection, _ reach: MeasuredReach, depth: Measured, dx: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `standardStepDepthPropagate(_ section: Section, _ reach: Reach, depth: Double, dx: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `standardStepProfile(_ section: Section, _ reach: Reach, depth: Double, stations: [Double]) throws -> [Double]`
- **Float form:** `standardStepProfile(_ section: SectionF32, _ reach: ReachF32, depth: Float, stations: [Float]) throws -> [Float]`

### `top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `topWidth(_ section: Section, depth: Double) throws -> Double`
- **Float form:** `topWidth(_ section: SectionF32, depth: Float) throws -> Float`
- **With a standard deviation:** `topWidth(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `topWidthPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `trapezoidalWeirDischarge(width: Double, sideSlope: Double, head: Double, cd: Double, g: Double) throws -> Double`
- **Float form:** `trapezoidalWeirDischarge(width: Float, sideSlope: Float, head: Float, cd: Float, g: Float) throws -> Float`
- **With a standard deviation:** `trapezoidalWeirDischarge(width: Measured, sideSlope: Measured, head: Measured, cd: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `trapezoidalWeirDischargePropagate(width: Double, sideSlope: Double, head: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `trapezoidalWeirHead(width: Double, sideSlope: Double, discharge: Double, cd: Double, g: Double) throws -> Double`
- **Float form:** `trapezoidalWeirHead(width: Float, sideSlope: Float, discharge: Float, cd: Float, g: Float) throws -> Float`
- **With a standard deviation:** `trapezoidalWeirHead(width: Measured, sideSlope: Measured, discharge: Measured, cd: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `trapezoidalWeirHeadPropagate(width: Double, sideSlope: Double, discharge: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `vNotchWeirDischarge(angle: Double, head: Double, cd: Double, g: Double) throws -> Double`
- **Float form:** `vNotchWeirDischarge(angle: Float, head: Float, cd: Float, g: Float) throws -> Float`
- **With a standard deviation:** `vNotchWeirDischarge(angle: Measured, head: Measured, cd: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `vNotchWeirDischargePropagate(angle: Double, head: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `vNotchWeirHead(angle: Double, discharge: Double, cd: Double, g: Double) throws -> Double`
- **Float form:** `vNotchWeirHead(angle: Float, discharge: Float, cd: Float, g: Float) throws -> Float`
- **With a standard deviation:** `vNotchWeirHead(angle: Measured, discharge: Measured, cd: Measured, g: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `vNotchWeirHeadPropagate(angle: Double, discharge: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

### `wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `wettedPerimeter(_ section: Section, depth: Double) throws -> Double`
- **Float form:** `wettedPerimeter(_ section: SectionF32, depth: Float) throws -> Float`
- **With a standard deviation:** `wettedPerimeter(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult`
- **With a standard deviation and a gradient:** `wettedPerimeterPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated`

<!-- END GENERATED FUNCTIONS -->

## Release notes

No release yet. The first release has the Swift 6 package for Linux over the C library, with the Double, Float, measured and Propagate forms of every function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
