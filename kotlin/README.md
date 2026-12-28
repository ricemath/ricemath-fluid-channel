# ricemath-fluid-channel for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

This package is the Kotlin form of the library, in the package `com.ricemath.fluidchannel.kotlin`.
It is a thin layer over the [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) package. It does no calculation. Each function calls the Java class `FluidChannel`, and the Java class calls the C library.
The layer gives you named arguments, default values for the Manning unit factor `k` and the gravity `g`, and results with field names.
It runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

You need Java 22 or later, the Kotlin compiler `kotlinc`, and a Rust toolchain for the C library.

The package is not on a package index. Build it from the source. In a copy of this repository, do these steps:

1. Build the C library: `cargo build --release -p ricemath-fluid-channel-capi`.
2. Compile the Java files: `javac --release 22 -d build/java $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin files: `kotlinc -jvm-target 22 -cp build/java -d build/kotlin kotlin/src/main/kotlin`.
4. Compile your program with `kotlinc -cp build/java:build/kotlin`. Put `build/java`, `build/kotlin` and `kotlin-stdlib.jar` of your Kotlin installation on the class path when you run it.
5. Run Java with `--enable-native-access=ALL-UNNAMED`. Set the system property `ricemath.fluid-channel.lib` to the full path of the C library file that step 1 made (in `target/release/`), for example `-Dricemath.fluid-channel.lib=/path/to/libricemath_fluid_channel_capi.so`.

## Quick start

This program finds the discharge of a rectangular channel with Manning's equation.
Then it finds the normal depth and the critical depth for that discharge.
Use one consistent set of units. This page uses SI units: metres and seconds.
The arguments `k` (1) and `g` (9.80665) have default values, so the program does not write them.

```kotlin
import com.ricemath.fluidchannel.kotlin.criticalDepth
import com.ricemath.fluidchannel.kotlin.manningDischarge
import com.ricemath.fluidchannel.kotlin.normalDepth
import com.ricemath.fluidchannel.kotlin.rectangle
import java.util.Locale

fun main() {
    val section = rectangle(width = 3.0)
    val discharge = manningDischarge(section, depth = 1.0, n = 0.03, slope = 0.001)
    val normal = normalDepth(section, discharge = discharge, n = 0.03, slope = 0.001)
    val critical = criticalDepth(section, discharge = discharge)
    println("discharge: %.4f m^3/s".format(Locale.ROOT, discharge))
    println("normal depth: %.4f m".format(Locale.ROOT, normal))
    println("critical depth: %.4f m".format(Locale.ROOT, critical))
}
```

Output:

```text
discharge: 2.2496 m^3/s
normal depth: 1.0000 m
critical depth: 0.3856 m
```

## Errors

A failed calculation throws `FluidChannelException`. It is an unchecked exception.
It never has a status code. These properties give the cause:

- `kind`: an `ErrorKind`: `INVALID_INPUT`, `OUT_OF_RANGE`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. The kind `LIBRARY_NOT_FOUND` means that the C library did not load. The kind `UNAVAILABLE_OUTPUT` means that a result has no value.
- `field`: the name of the input that failed.
- `reason`: the cause, as text.
- `position`: the position of the argument that failed (the first is 0), or -1.
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: extra data, or `null`.

```kotlin
import com.ricemath.fluidchannel.FluidChannelException
import com.ricemath.fluidchannel.kotlin.flowArea
import com.ricemath.fluidchannel.kotlin.rectangle

fun main() {
    try {
        flowArea(rectangle(width = 3.0), depth = 0.0)
    } catch (error: FluidChannelException) {
        println("${error.kind()} ${error.field()}")
        println(error.reason())
        println(error.position())
    }
}
```

Output:

```text
INVALID_INPUT depth
must be greater than 0
1
```

## Results with a standard deviation

Use a measured call when an input has a known standard deviation. Wrap each such input with `measured(value, stdDev)`.
The function name and the order of the arguments stay the same. The result is a `Reading` with the fields `value`, `stdDev`, `gradient` and `warnings`.
The `value` is the same number as the plain call. The library treats the inputs as independent.
The `stdDev` is the square root of the sum of (gradient times input deviation) squared.

The `warnings` list is the note of the result. It is empty when there is nothing to say.
The text `near_limit` with an input name means that this input is near the edge of its range, so the standard deviation may be less exact.
When the library finds a point that has no result, the call throws a `FluidChannelException` of the kind `NO_VALUE` or `UNAVAILABLE_OUTPUT` that names the reason.

```kotlin
import com.ricemath.fluidchannel.kotlin.flowArea
import com.ricemath.fluidchannel.kotlin.measured
import com.ricemath.fluidchannel.kotlin.measuredRectangle
import com.ricemath.fluidchannel.kotlin.rectangle
import java.util.Locale

fun main() {
    val area = flowArea(rectangle(width = 3.0), depth = 0.5)
    val reading = flowArea(measuredRectangle(measured(3.0)), depth = measured(0.5, stdDev = 0.01))
    println("plain: %.4f m^2".format(Locale.ROOT, area))
    println(
        "measured: %.4f m^2, std dev %.4f m^2".format(Locale.ROOT, reading.value, reading.stdDev),
    )
    println("notes: ${reading.warnings}")
}
```

Output:

```text
plain: 1.5000 m^2
measured: 1.5000 m^2, std dev 0.0300 m^2
notes: []
```

Each function also has a `...Propagate` form that takes arrays of values and deviations and an optional correlation matrix.
Only `sequentDepth` has no measured call: the C library has no propagation entry point for it.

## Functions

All functions are top-level functions of the package `com.ricemath.fluidchannel.kotlin`. Names are in lowerCamelCase: `flow_area` is `flowArea`.
Each function has a binary64 form with `Double` arguments and a binary32 form with `Float` arguments. A call with only `Float` arguments uses the binary32 form.
Helper functions make the inputs: `rectangle`, `trapezoid`, `triangle` and `circle` make a section, `circularCulvert` and `boxCulvert` make a culvert, and `reach` makes a reach. `measuredRectangle`, `measuredTrapezoid`, `measuredTriangle`, `measuredCircle`, `measuredCircularCulvert`, `measuredBoxCulvert` and `measuredReach` make the measured forms.
The Manning unit factor `k` is 1 for SI and 1.486 for US customary units. The V-notch angle is the full angle in radians.
The `float` and the uncertain forms share the line of the table.
Some functions of the C library have no call in this package. Each one has a line and a reason in the file `kotlin/not-in-this-package.tsv`.

<!-- functions:start -->

Not in this language: abs, asin, batch_kernel, bedload_mpm, bedload_eb, broad_crested_weir_discharge_batch, cbrt, compound_conveyance_dcm, compound_conveyance_scm, compound_flow_area, compound_wetted_perimeter, compound_top_width, compound_hydraulic_radius, from_f64, hypot, is_finite, is_nan, max, min, parabola_area, parabola_wetted_perimeter, parabola_top_width, parabola_hydraulic_radius, powf, rectangular_weir_discharge_batch, shields_parameter, critical_shear_stress, sqrt, tan, to_f64.

| Function | Inputs | Result | Forms |
|---|---|---|---|
| `version` |  | Open-channel hydraulics: one method for each function of the C library. <p>Each function has a binary64 form (arguments of type `double`) and a binary32 form (arguments of type `float`). Use one consistent set of units in each call. Each method throws [FluidChannelException] when the library rejects an input.</p> / public final class FluidChannel { private FluidChannel() { } /** Returns the version of the C library. | `Double` |
| `manningDischarge` | `section` (the channel shape); `depth` (water depth, in length units); `n` (Manning roughness, above 0); `slope` (bed slope, no unit); `k` (unit factor of the Manning equation (1 for SI)) | Manning discharge in volume per unit of time. | `Double`, `Float`, uncertain |
| `chezyDischarge` | `section` (the channel shape); `depth` (water depth, in length units); `c` (Chezy coefficient); `slope` (bed slope, no unit) | Chezy discharge in volume per unit of time. | `Double`, `Float`, uncertain |
| `criticalSlope` | `section` (the channel shape); `discharge` (discharge, in volume per unit of time); `n` (Manning roughness, above 0); `k` (unit factor of the Manning equation (1 for SI)); `g` (gravity, in length per time squared) | Dimensionless critical bed slope. | `Double`, `Float`, uncertain |
| `normalDepth` | `section` (the channel shape); `discharge` (discharge, in volume per unit of time); `n` (Manning roughness, above 0); `slope` (bed slope, no unit); `k` (unit factor of the Manning equation (1 for SI)) | Manning normal depth in length units. | `Double`, `Float`, uncertain |
| `chezyNormalDepth` | `section` (the channel shape); `discharge` (discharge, in volume per unit of time); `c` (Chezy coefficient); `slope` (bed slope, no unit) | Chezy normal depth in length units. | `Double`, `Float`, uncertain |
| `frictionSlope` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `n` (Manning roughness, above 0); `k` (unit factor of the Manning equation (1 for SI)) | Dimensionless Manning friction slope. | `Double`, `Float`, uncertain |
| `gvfSlope` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `n` (Manning roughness, above 0); `slope` (bed slope, no unit); `k` (unit factor of the Manning equation (1 for SI)); `g` (gravity, in length per time squared) | Dimensionless depth gradient along the flow. | `Double`, `Float`, uncertain |
| `standardStepDepth` | `section` (the channel shape); `reach` (the reach data: discharge, roughness, slope, unit factor and gravity); `depth` (water depth, in length units); `dx` (distance to the next station, in length units) | Standard-step depth in length units. | `Double`, `Float`, uncertain |
| `directStepLength` | `section` (the channel shape); `reach` (the reach data: discharge, roughness, slope, unit factor and gravity); `depthStart` (start depth, in length units); `depthEnd` (end depth, in length units); `steps` (number of equal depth steps, at least 1) | Direct-step profile length in length units. | `Double`, `Float` |
| `culvertFullFlowLoss` | `culvert` (the culvert); `discharge` (discharge, in volume per unit of time); `k` (unit factor of the Manning equation (1 for SI)); `g` (gravity, in length per time squared) | Full-barrel culvert head loss in length units. | `Double`, `Float`, uncertain |
| `culvertOutletControlHeadwater` | `culvert` (the culvert); `discharge` (discharge, in volume per unit of time); `k` (unit factor of the Manning equation (1 for SI)); `g` (gravity, in length per time squared); `outletDepth` (water depth at the outlet, in length units); `slope` (bed slope, no unit) | Outlet-control headwater in length units above the inlet invert. | `Double`, `Float`, uncertain |
| `flowArea` | `section` (the channel shape); `depth` (water depth, in length units) | Flow area in squared length units. | `Double`, `Float`, uncertain |
| `wettedPerimeter` | `section` (the channel shape); `depth` (water depth, in length units) | Wetted perimeter in length units. | `Double`, `Float`, uncertain |
| `topWidth` | `section` (the channel shape); `depth` (water depth, in length units) | Top width in length units. | `Double`, `Float`, uncertain |
| `hydraulicRadius` | `section` (the channel shape); `depth` (water depth, in length units) | Hydraulic radius in length units. | `Double`, `Float`, uncertain |
| `centroidDepth` | `section` (the channel shape); `depth` (water depth, in length units) | Centroid depth in length units. | `Double`, `Float`, uncertain |
| `froudeNumber` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `g` (gravity, in length per time squared) | Dimensionless Froude number. | `Double`, `Float`, uncertain |
| `criticalDepth` | `section` (the channel shape); `discharge` (discharge, in volume per unit of time); `g` (gravity, in length per time squared) | Critical depth in length units. | `Double`, `Float`, uncertain |
| `specificEnergy` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `g` (gravity, in length per time squared) | Specific energy in length units. | `Double`, `Float`, uncertain |
| `alternateDepth` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `g` (gravity, in length per time squared) | Alternate depth in length units. | `Double`, `Float`, uncertain |
| `specificForce` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `g` (gravity, in length per time squared) | Specific force in cubed length units. | `Double`, `Float`, uncertain |
| `sequentDepth` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `g` (gravity, in length per time squared) | Sequent depth in length units. | `Double`, `Float` |
| `jumpHeadLoss` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `g` (gravity, in length per time squared) | Jump head loss in length units. | `Double`, `Float`, uncertain |
| `rectangularWeirDischarge` | `width` (width, in length units); `head` (head over the crest, in length units); `cd` (discharge coefficient, above 0); `g` (gravity, in length per time squared) | Rectangular weir discharge in cubed length units per time. | `Double`, `Float`, uncertain |
| `vNotchWeirDischarge` | `angle` (full notch angle, in radians); `head` (head over the crest, in length units); `cd` (discharge coefficient, above 0); `g` (gravity, in length per time squared) | V-notch weir discharge in cubed length units per time. | `Double`, `Float`, uncertain |
| `broadCrestedWeirDischarge` | `width` (width, in length units); `head` (head over the crest, in length units); `cd` (discharge coefficient, above 0); `g` (gravity, in length per time squared) | Broad-crested weir discharge in cubed length units per time. | `Double`, `Float`, uncertain |
| `rectangularWeirHead` | `width` (width, in length units); `discharge` (discharge, in volume per unit of time); `cd` (discharge coefficient, above 0); `g` (gravity, in length per time squared) | Rectangular weir head in length units. | `Double`, `Float`, uncertain |
| `culvertFullFlowDischarge` | `culvert` (the culvert); `loss` (head loss, in length units); `k` (unit factor of the Manning equation (1 for SI)); `g` (gravity, in length per time squared) | Full-barrel discharge in volume per unit of time. | `Double`, `Float`, uncertain |
| `culvertOutletControlDischarge` | `culvert` (the culvert); `headwater` (headwater depth above the inlet invert, in length units); `k` (unit factor of the Manning equation (1 for SI)); `g` (gravity, in length per time squared); `outletDepth` (water depth at the outlet, in length units); `slope` (bed slope, no unit) | Outlet-control discharge in volume per unit of time. | `Double`, `Float`, uncertain |
| `minimumSpecificEnergy` | `section` (the channel shape); `discharge` (discharge, in volume per unit of time); `g` (gravity, in length per time squared) | Minimum specific energy in length units. | `Double`, `Float`, uncertain |
| `energyDischarge` | `section` (the channel shape); `depth` (water depth, in length units); `energy` (specific energy, in length units); `g` (gravity, in length per time squared) | Discharge at a given depth and energy. | `Double`, `Float`, uncertain |
| `maxDischargeAtEnergy` | `section` (the channel shape); `energy` (specific energy, in length units); `g` (gravity, in length per time squared) | Maximum discharge at a given energy. | `Double`, `Float`, uncertain |
| `profileClass` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `n` (Manning roughness, above 0); `slope` (bed slope, no unit); `k` (unit factor of the Manning equation (1 for SI)); `g` (gravity, in length per time squared) | Profile class of the water surface. | `Double`, `Float` |
| `standardStepProfile` | `section` (the channel shape); `reach` (the reach data: discharge, roughness, slope, unit factor and gravity); `depth` (water depth, in length units); `stations` (stations along the channel, in length units) | Depths at the caller stations. | `Double`, `Float` |
| `manningRoughness` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `slope` (bed slope, no unit); `k` (unit factor of the Manning equation (1 for SI)) | Manning roughness. | `Double`, `Float`, uncertain |
| `chezyCoefficient` | `section` (the channel shape); `depth` (water depth, in length units); `discharge` (discharge, in volume per unit of time); `slope` (bed slope, no unit) | Chezy coefficient. | `Double`, `Float`, uncertain |
| `meanBoundaryShearStress` | `section` (the channel shape); `depth` (water depth, in length units); `slope` (bed slope, no unit); `density` (fluid density, in mass per volume); `g` (gravity, in length per time squared) | Mean boundary shear stress. | `Double`, `Float`, uncertain |
| `trapezoidalWeirDischarge` | `width` (width, in length units); `sideSlope` (side slope, horizontal per vertical); `head` (head over the crest, in length units); `cd` (discharge coefficient, above 0); `g` (gravity, in length per time squared) | Trapezoidal weir discharge. | `Double`, `Float`, uncertain |
| `trapezoidalWeirHead` | `width` (width, in length units); `sideSlope` (side slope, horizontal per vertical); `discharge` (discharge, in volume per unit of time); `cd` (discharge coefficient, above 0); `g` (gravity, in length per time squared) | Trapezoidal weir head. | `Double`, `Float`, uncertain |
| `vNotchWeirHead` | `angle` (full notch angle, in radians); `discharge` (discharge, in volume per unit of time); `cd` (discharge coefficient, above 0); `g` (gravity, in length per time squared) | V-notch weir head. | `Double`, `Float`, uncertain |
| `shieldsParameter` | `shearStress` (bed shear stress, in force per area); `sedimentDensity` (sediment grain density, in mass per volume); `waterDensity` (water density, in mass per volume); `grainDiameter` (grain diameter, in length units); `g` (gravity, in length per time squared) | Shields parameter, no unit. | `Double`, `Float`, uncertain |
| `criticalShearStress` | `criticalShields` (critical Shields parameter, no unit); `sedimentDensity` (sediment grain density, in mass per volume); `waterDensity` (water density, in mass per volume); `grainDiameter` (grain diameter, in length units); `g` (gravity, in length per time squared) | Critical bed shear stress in force per area. | `Double`, `Float`, uncertain |
| `bedloadMpm` | `shearStress` (bed shear stress, in force per area); `criticalShields` (critical Shields parameter, no unit); `sedimentDensity` (sediment grain density, in mass per volume); `waterDensity` (water density, in mass per volume); `grainDiameter` (grain diameter, in length units); `g` (gravity, in length per time squared) | Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width. | `Double`, `Float`, uncertain |
| `bedloadEb` | `shearStress` (bed shear stress, in force per area); `criticalShields` (critical Shields parameter, no unit); `sedimentDensity` (sediment grain density, in mass per volume); `waterDensity` (water density, in mass per volume); `grainDiameter` (grain diameter, in length units); `g` (gravity, in length per time squared); `viscosity` (kinematic viscosity, in length squared per time) | Engelund and Hansen bed-load rate, in volume per unit of time and width. | `Double`, `Float`, uncertain |
| `compoundConveyanceDcm` | `bottomWidth` (bottom width of the main channel, in length units); `sideSlope` (side slope of the main channel, no unit); `bankHeight` (bank height, in length units); `leftWidth` (width of the left plain, in length units); `rightWidth` (width of the right plain, in length units); `depth` (water depth, in length units); `nMain` (Manning roughness of the main channel, above 0); `nPlain` (Manning roughness of the plains, above 0); `k` (unit factor of the Manning equation (1 for SI)) | Divided-channel conveyance of a compound section. | `Double`, `Float`, uncertain |
| `compoundConveyanceScm` | `bottomWidth` (bottom width of the main channel, in length units); `sideSlope` (side slope of the main channel, no unit); `bankHeight` (bank height, in length units); `leftWidth` (width of the left plain, in length units); `rightWidth` (width of the right plain, in length units); `depth` (water depth, in length units); `nMain` (Manning roughness of the main channel, above 0); `nPlain` (Manning roughness of the plains, above 0); `k` (unit factor of the Manning equation (1 for SI)) | Single-channel conveyance of a compound section. | `Double`, `Float`, uncertain |
| `compoundFlowArea` | `bottomWidth` (bottom width of the main channel, in length units); `sideSlope` (side slope of the main channel, no unit); `bankHeight` (bank height, in length units); `leftWidth` (width of the left plain, in length units); `rightWidth` (width of the right plain, in length units); `depth` (water depth, in length units) | Flow area of a compound section. | `Double`, `Float`, uncertain |
| `compoundWettedPerimeter` | `bottomWidth` (bottom width of the main channel, in length units); `sideSlope` (side slope of the main channel, no unit); `bankHeight` (bank height, in length units); `leftWidth` (width of the left plain, in length units); `rightWidth` (width of the right plain, in length units); `depth` (water depth, in length units) | Wetted perimeter of a compound section. | `Double`, `Float`, uncertain |
| `compoundTopWidth` | `bottomWidth` (bottom width of the main channel, in length units); `sideSlope` (side slope of the main channel, no unit); `bankHeight` (bank height, in length units); `leftWidth` (width of the left plain, in length units); `rightWidth` (width of the right plain, in length units); `depth` (water depth, in length units) | Top width of a compound section. | `Double`, `Float`, uncertain |
| `compoundHydraulicRadius` | `bottomWidth` (bottom width of the main channel, in length units); `sideSlope` (side slope of the main channel, no unit); `bankHeight` (bank height, in length units); `leftWidth` (width of the left plain, in length units); `rightWidth` (width of the right plain, in length units); `depth` (water depth, in length units) | Hydraulic radius of a compound section. | `Double`, `Float`, uncertain |
| `parabolaArea` | `c` (shape coefficient of the parabola, above 0); `depth` (water depth, in length units) | Flow area of a parabolic section. | `Double`, `Float`, uncertain |
| `parabolaWettedPerimeter` | `c` (shape coefficient of the parabola, above 0); `depth` (water depth, in length units) | Wetted perimeter of a parabolic section. | `Double`, `Float`, uncertain |
| `parabolaTopWidth` | `c` (shape coefficient of the parabola, above 0); `depth` (water depth, in length units) | Top width of a parabolic section. | `Double`, `Float`, uncertain |
| `parabolaHydraulicRadius` | `c` (shape coefficient of the parabola, above 0); `depth` (water depth, in length units) | Hydraulic radius of a parabolic section. | `Double`, `Float`, uncertain |
| `rectangularWeirDischargePropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Rectangular weir discharge in cubed length units per time. Array form of the propagation. | arrays |
| `vNotchWeirDischargePropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | V-notch weir discharge in cubed length units per time. Array form of the propagation. | arrays |
| `broadCrestedWeirDischargePropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Broad-crested weir discharge in cubed length units per time. Array form of the propagation. | arrays |
| `rectangularWeirHeadPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Rectangular weir head in length units. Array form of the propagation. | arrays |
| `trapezoidalWeirDischargePropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Trapezoidal weir discharge. Array form of the propagation. | arrays |
| `trapezoidalWeirHeadPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Trapezoidal weir head. Array form of the propagation. | arrays |
| `vNotchWeirHeadPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | V-notch weir head. Array form of the propagation. | arrays |
| `flowAreaPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Flow area in squared length units. Array form of the propagation. | arrays |
| `wettedPerimeterPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Wetted perimeter in length units. Array form of the propagation. | arrays |
| `topWidthPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Top width in length units. Array form of the propagation. | arrays |
| `hydraulicRadiusPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Hydraulic radius in length units. Array form of the propagation. | arrays |
| `centroidDepthPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Centroid depth in length units. Array form of the propagation. | arrays |
| `froudeNumberPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Dimensionless Froude number. Array form of the propagation. | arrays |
| `criticalDepthPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Critical depth in length units. Array form of the propagation. | arrays |
| `specificEnergyPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Specific energy in length units. Array form of the propagation. | arrays |
| `alternateDepthPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Alternate depth in length units. Array form of the propagation. | arrays |
| `specificForcePropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Specific force in cubed length units. Array form of the propagation. | arrays |
| `jumpHeadLossPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Jump head loss in length units. Array form of the propagation. | arrays |
| `minimumSpecificEnergyPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Minimum specific energy in length units. Array form of the propagation. | arrays |
| `energyDischargePropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Discharge at a given depth and energy. Array form of the propagation. | arrays |
| `maxDischargeAtEnergyPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Maximum discharge at a given energy. Array form of the propagation. | arrays |
| `culvertFullFlowDischargePropagate` | `culvert` (the culvert); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Full-barrel discharge in volume per unit of time. Array form of the propagation. | arrays |
| `culvertFullFlowLossPropagate` | `culvert` (the culvert); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Full-barrel culvert head loss in length units. Array form of the propagation. | arrays |
| `culvertOutletControlDischargePropagate` | `culvert` (the culvert); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Outlet-control discharge in volume per unit of time. Array form of the propagation. | arrays |
| `culvertOutletControlHeadwaterPropagate` | `culvert` (the culvert); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Outlet-control headwater in length units above the inlet invert. Array form of the propagation. | arrays |
| `frictionSlopePropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Dimensionless Manning friction slope. Array form of the propagation. | arrays |
| `gvfSlopePropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Dimensionless depth gradient along the flow. Array form of the propagation. | arrays |
| `chezyNormalDepthPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Chezy normal depth in length units. Array form of the propagation. | arrays |
| `normalDepthPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Manning normal depth in length units. Array form of the propagation. | arrays |
| `bedloadEbPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Engelund and Hansen bed-load rate, in volume per unit of time and width. Array form of the propagation. | arrays |
| `bedloadMpmPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width. Array form of the propagation. | arrays |
| `criticalShearStressPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Critical bed shear stress in force per area. Array form of the propagation. | arrays |
| `shieldsParameterPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Shields parameter, no unit. Array form of the propagation. | arrays |
| `compoundConveyanceDcmPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Divided-channel conveyance of a compound section. Array form of the propagation. | arrays |
| `compoundConveyanceScmPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Single-channel conveyance of a compound section. Array form of the propagation. | arrays |
| `compoundFlowAreaPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Flow area of a compound section. Array form of the propagation. | arrays |
| `compoundWettedPerimeterPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Wetted perimeter of a compound section. Array form of the propagation. | arrays |
| `compoundTopWidthPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Top width of a compound section. Array form of the propagation. | arrays |
| `compoundHydraulicRadiusPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Hydraulic radius of a compound section. Array form of the propagation. | arrays |
| `parabolaAreaPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Flow area of a parabolic section. Array form of the propagation. | arrays |
| `parabolaWettedPerimeterPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Wetted perimeter of a parabolic section. Array form of the propagation. | arrays |
| `parabolaTopWidthPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Top width of a parabolic section. Array form of the propagation. | arrays |
| `parabolaHydraulicRadiusPropagate` | `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Hydraulic radius of a parabolic section. Array form of the propagation. | arrays |
| `standardStepDepthPropagate` | `section` (the channel shape); `reach` (the reach data); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Standard-step depth in length units. Array form of the propagation. | arrays |
| `chezyCoefficientPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Chezy coefficient. Array form of the propagation. | arrays |
| `chezyDischargePropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Chezy discharge in volume per unit of time. Array form of the propagation. | arrays |
| `criticalSlopePropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Dimensionless critical bed slope. Array form of the propagation. | arrays |
| `manningDischargePropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Manning discharge in volume per unit of time. Array form of the propagation. | arrays |
| `manningRoughnessPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Manning roughness. Array form of the propagation. | arrays |
| `meanBoundaryShearStressPropagate` | `section` (the channel shape); `values` (the scalar inputs in plain-call order); `stdDev` (the standard deviations: the section dimensions first, then the scalar inputs); `corr` (the correlation matrix, or null for independent inputs) | Mean boundary shear stress. Array form of the propagation. | arrays |

### `flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `fun flowArea(section: Section, depth: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The area of the water, in length squared.
- **It fails when:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type.
- **Method:** The library uses the area formula of the shape.

### `wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `fun wettedPerimeter(section: Section, depth: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The length of the wet wall, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the perimeter formula of the shape.

### `top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `fun topWidth(section: Section, depth: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The width of the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the surface width formula of the shape.

### `hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `fun hydraulicRadius(section: Section, depth: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The hydraulic radius, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library divides the flow area by the wetted perimeter.

### `centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `fun centroidDepth(section: Section, depth: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The depth of the centre of the water area below the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the centroid formula of the shape.

### `froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `fun froudeNumber(section: Section, depth: Double, discharge: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0).
- **Result:** The Froude number, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library divides the speed of the water by the speed of a small wave.

### `critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `fun criticalDepth(section: Section, discharge: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0).
- **Result:** The critical depth, in length units.
- **It fails when:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer.
- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `fun manningDischarge(section: Section, depth: Double, n: Double, slope: Double, k: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Manning equation.

### `chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `fun chezyDischarge(section: Section, depth: Double, c: Double, slope: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Chezy equation.

### `critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `fun criticalSlope(section: Section, discharge: Double, n: Double, k: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The critical slope, a number without unit.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative.
- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `fun manningRoughness(section: Section, depth: Double, discharge: Double, slope: Double, k: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.
- **Method:** The library turns the Manning equation around to give `n`.

### `chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `fun chezyCoefficient(section: Section, depth: Double, discharge: Double, slope: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.
- **Method:** The library turns the Chezy equation around to give the coefficient.

### `mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `fun meanBoundaryShearStress(section: Section, depth: Double, slope: Double, density: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area.
- **It fails when:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.
- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `fun normalDepth(section: Section, discharge: Double, n: Double, slope: Double, k: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer.
- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `fun chezyNormalDepth(section: Section, discharge: Double, c: Double, slope: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry.
- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `fun specificEnergy(section: Section, depth: Double, discharge: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific energy, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the depth and the speed head.

### `alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `fun alternateDepth(section: Section, depth: Double, discharge: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The alternate depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy.
- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `fun minimumSpecificEnergy(section: Section, discharge: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units.
- **It fails when:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.
- **Method:** The library finds the critical depth and gives the energy there.

### `energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `fun energyDischarge(section: Section, depth: Double, energy: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `fun maxDischargeAtEnergy(section: Section, energy: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `fun specificForce(section: Section, depth: Double, discharge: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific force, in length cubed.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the momentum term and the pressure term.

### `sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `fun sequentDepth(section: Section, depth: Double, discharge: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The sequent depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force.
- **Method:** The library finds the other depth that has the same specific force.

### `jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `fun jumpHeadLoss(section: Section, depth: Double, discharge: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The energy loss, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth.
- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `fun frictionSlope(section: Section, depth: Double, discharge: Double, n: Double, k: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0).
- **Result:** The friction slope, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative.
- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `fun gvfSlope(section: Section, depth: Double, discharge: Double, n: Double, slope: Double, k: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The change of depth for each unit of length, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical.
- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `fun directStepLength(section: Section, reach: Reach, depthStart: Double, depthEnd: Double, steps: Int): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit).
- **Result:** The distance along the channel, in length units.
- **It fails when:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step.
- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `fun profileClass(section: Section, depth: Double, discharge: Double, n: Double, slope: Double, k: Double, g: Double): ProfileClass`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.
- **Method:** The library compares the depth with the normal depth and the critical depth.

### `standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `fun standardStepDepth(section: Section, reach: Reach, depth: Double, dx: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow).
- **Result:** The depth at the new place, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits.
- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `fun standardStepProfile(section: Section, reach: Reach, depth: Double, stations: DoubleArray): DoubleArray`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units).
- **Result:** Nothing is returned. The function writes one depth for each station into `depths`.
- **It fails when:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay.
- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### `rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `fun rectangularWeirDischarge(width: Double, head: Double, cd: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the weir equation with the head to the power 3/2.

### `v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `fun vNotchWeirDischarge(angle: Double, head: Double, cd: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `fun broadCrestedWeirDischarge(width: Double, head: Double, cd: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the equation for critical flow over the weir crest.

### `trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `fun trapezoidalWeirDischarge(width: Double, sideSlope: Double, head: Double, cd: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.
- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `fun rectangularWeirHead(width: Double, discharge: Double, cd: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the rectangular weir equation around.

### `v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `fun vNotchWeirHead(angle: Double, discharge: Double, cd: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the V-notch equation around.

### `trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `fun trapezoidalWeirHead(width: Double, sideSlope: Double, discharge: Double, cd: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.
- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `fun culvertFullFlowLoss(culvert: Culvert, discharge: Double, k: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The head loss, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `fun culvertOutletControlHeadwater(culvert: Culvert, discharge: Double, k: Double, g: Double, outletDepth: Double, slope: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The headwater level, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `fun culvertFullFlowDischarge(culvert: Culvert, loss: Double, k: Double, g: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.
- **Method:** The library turns the full flow loss equation around.

### `culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `fun culvertOutletControlDischarge(culvert: Culvert, headwater: Double, k: Double, g: Double, outletDepth: Double, slope: Double): Double`. The function of the same name with `Float` arguments uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.
- **Method:** The library finds the available head and turns the loss equation around.

<!-- functions:end -->

## Number types

- Give numbers as Kotlin `Double` or `Float` values. A call with `Double` arguments uses the binary64 form. A call with only `Float` arguments uses the binary32 form.
- An integer literal does not fit: write `1.0` for a binary64 call.
- A function is safe to call from more than one thread. Each call has its own memory, and no memory stays after the call.

## Release notes

### 0.1.2

- The first Kotlin form of the library. It is a layer over the Java package, with named arguments, default values and results with field names.
- Measured calls exist for every function that has a propagation entry point in the C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
