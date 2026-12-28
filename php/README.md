# ricemath-fluid-channel for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

This package is the PHP form of the library, in the namespace `RiceMath\FluidChannel`.
It is a thin layer over the C library. It does no calculation. Each function calls the C library with the FFI extension of PHP.
It needs PHP 8.2 or later with `ext-ffi`, and it has no other package. It runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and prints no message.

## Install

The package is not on a package index. Build it from the source. In a copy of this repository, do these steps:

1. Build the C library: `cargo build --release -p ricemath-fluid-channel-capi`. This makes `target/release/libricemath_fluid_channel_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Copy the folder `php/` to your project, for example to `vendor-local/fluid-channel`.
3. Add a Composer path repository to the `composer.json` of your project, then require the package `ricemath/fluid-channel`:

```json
{
    "repositories": [{"type": "path", "url": "vendor-local/fluid-channel"}],
    "require": {"ricemath/fluid-channel": "*"}
}
```

4. Tell the package where the C library is. The package looks in this order: the environment variable `RICEMATH_FLUID_CHANNEL_LIB` (the full path of the file), then the folder `php/lib/` of the package, then the search of your system. When no place works, the exception names each place that it tried.
5. Switch the FFI extension on. On the command line, run `php -d ffi.enable=1 program.php`. The setting `ffi.enable` has the value `preload` by default. With this value the extension works only on the command line, not in a web server.
   For a web server (PHP-FPM or Apache), set `ffi.enable=preload` and `opcache.preload` to a file that loads the package, for example a file that calls `\RiceMath\FluidChannel\Library::ffi()`. A web request then uses the loaded library. You can also set `ffi.enable=true`, but this lets every script of the server use FFI, so use it only on a server that you control.

## Quick start

This program finds the discharge of a rectangular channel with Manning's equation.
Then it finds the normal depth and the critical depth for that discharge.
Use one consistent set of units. This page uses SI units: metres and seconds.
The unit factor `k` is 1 for SI units and 1.486 for US customary units. The gravity `g` is 9.80665 in SI units.

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\FluidChannel\FluidChannel;
use RiceMath\FluidChannel\Section;

$section = Section::rectangle(3.0);
$discharge = FluidChannel::manningDischarge($section, 1.0, 0.03, 0.001, 1.0);
$normal = FluidChannel::normalDepth($section, $discharge, 0.03, 0.001, 1.0);
$critical = FluidChannel::criticalDepth($section, $discharge, 9.80665);
printf("discharge: %.4f m^3/s\n", $discharge);
printf("normal depth: %.4f m\n", $normal);
printf("critical depth: %.4f m\n", $critical);
```

Output:

```text
discharge: 2.2496 m^3/s
normal depth: 1.0000 m
critical depth: 0.3856 m
```

## Errors

A failed calculation throws `FluidChannelException`. These properties give the cause:

- `kind`: an `ErrorKind` case: `InvalidInput`, `OutOfRange`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`. The case `LibraryNotFound` means that the C library did not load.
- `field`: the name of the input that failed (an empty string when there is none).
- `reason`: the cause, as text.
- `position`: the position of the argument that failed (the first is 0), or -1.
- `status`: the status code of the C library.
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: extra data, or `null`.

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\FluidChannel\FluidChannel;
use RiceMath\FluidChannel\FluidChannelException;
use RiceMath\FluidChannel\Section;

try {
    FluidChannel::flowArea(Section::rectangle(3.0), 0.0);
} catch (FluidChannelException $error) {
    echo $error->kind->name, ' ', $error->field, "\n";
    echo $error->reason, "\n";
    echo $error->position, "\n";
}
```

Output:

```text
InvalidInput depth
must be greater than 0
1
```

## Results with a standard deviation

Use a `Measured` call when an input has a known standard deviation. The name ends with `Measured`, for example `flowAreaMeasured`.
Wrap each such input with `new Measured(value, stdDev)`. The order of the arguments stays the same.
The result is a `Reading` with the fields `value`, `stdDev`, `note`, `noteText` and `gradient`.
The `value` is the same number as the plain call. The library treats the inputs as independent.
The `stdDev` is the square root of the sum of (gradient times input deviation) squared.

The `note` is 0 when there is nothing to say. Then `noteText` is an empty string.
The text `near_limit` with an input position means that this input is near the edge of its range, so the standard deviation may be less exact.
The text `unavailable` means that the library has no value and no deviation for this point; then `value` and `stdDev` are NAN.

The `Propagate` form takes the standard deviations as a list (the section dimensions first, then the scalar inputs) and an optional correlation matrix. It gives the `gradient` too.

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\FluidChannel\FluidChannel;
use RiceMath\FluidChannel\Measured;
use RiceMath\FluidChannel\Section;

$area = FluidChannel::flowArea(Section::rectangle(3.0), 0.5);
$reading = FluidChannel::flowAreaMeasured(
    Section::rectangle(new Measured(3.0)),
    new Measured(0.5, 0.01),
);
printf("plain: %.4f m^2\n", $area);
printf("measured: %.4f m^2, std dev %.4f m^2\n", $reading->value, $reading->stdDev);
echo 'note: ', $reading->note, "\n";
```

Output:

```text
plain: 1.5000 m^2
measured: 1.5000 m^2, std dev 0.0300 m^2
note: 0
```

## Functions

All functions are static methods of the class `RiceMath\FluidChannel\FluidChannel`. Names are in lowerCamelCase: `flow_area` is `flowArea`.
Each function has a binary64 form. The suffix `F32` is the binary32 form, `Measured` takes numbers with a standard deviation, and `Propagate` takes lists of standard deviations. A `Measured` form with `F32` ends with `MeasuredF32`. PHP numbers are `float`: write `1.0` for a whole number if you like, but an `int` is also accepted.
Helpers make the inputs: `Section::rectangle`, `Section::trapezoid`, `Section::triangle` and `Section::circle` make a section, `Culvert::circular` and `Culvert::box` make a culvert, and `new Reach(...)` makes a reach.
The Manning unit factor `k` is 1 for SI and 1.486 for US customary units. The V-notch angle is the full angle in radians.
The `float` and the uncertain forms share the line of the table.
The file `php/not-in-this-package.tsv` lists each function of the C library that has no call in this package, with a reason. It lists none today.

<!-- functions:start -->

Not in this language: abs, asin, batch_kernel, bedload_mpm, bedload_eb, broad_crested_weir_discharge_batch, cbrt, compound_conveyance_dcm, compound_conveyance_scm, compound_flow_area, compound_wetted_perimeter, compound_top_width, compound_hydraulic_radius, from_f64, hypot, is_finite, is_nan, max, min, parabola_area, parabola_wetted_perimeter, parabola_top_width, parabola_hydraulic_radius, powf, rectangular_weir_discharge_batch, shields_parameter, critical_shear_stress, sqrt, tan, to_f64.

| Function | Inputs and units | Result | Forms |
|---|---|---|---|
| `FluidChannel::errorKind` | `code` | see the C header | binary64 |
| `FluidChannel::errorKindName` | `code` | see the C header | binary64 |
| `FluidChannel::version` | none | see the C header | binary64 |
| `FluidChannel::manningDischarge` | `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI). | The discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::chezyDischarge` | `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more). | The discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::criticalSlope` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0). | The critical slope, a number without unit. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::normalDepth` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0). | The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::chezyNormalDepth` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0). | The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::frictionSlope` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0). | The friction slope, a number without unit. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::gvfSlope` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0). | The change of depth for each unit of length, a number without unit. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::standardStepDepth` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow). | The depth at the new place, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::directStepLength` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit). | The distance along the channel, in length units. | binary64, F32 |
| `FluidChannel::culvertFullFlowLoss` | `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0). | The head loss, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::culvertOutletControlHeadwater` | `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number). | The headwater level, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::flowArea` | `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter). | The area of the water, in length squared. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::wettedPerimeter` | `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter). | The length of the wet wall, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::topWidth` | `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter). | The width of the surface, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::hydraulicRadius` | `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter). | The hydraulic radius, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::centroidDepth` | `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter). | The depth of the centre of the water area below the surface, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::froudeNumber` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0). | The Froude number, a number without unit. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::criticalDepth` | `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0). | The critical depth, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::specificEnergy` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0). | The specific energy, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::alternateDepth` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0). | The alternate depth, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::specificForce` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0). | The specific force, in length cubed. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::sequentDepth` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0). | The sequent depth, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::jumpHeadLoss` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0). | The energy loss, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::rectangularWeirDischarge` | `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::vNotchWeirDischarge` | `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::broadCrestedWeirDischarge` | `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::rectangularWeirHead` | `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The head, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::culvertFullFlowDischarge` | `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::culvertOutletControlDischarge` | `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number). | The discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::minimumSpecificEnergy` | `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0). | The minimum specific energy, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::energyDischarge` | `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0). | The discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::maxDischargeAtEnergy` | `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0). | The largest discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::profileClass` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0). | A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it. | binary64, F32 |
| `FluidChannel::standardStepProfile` | `section` (as for `flow_area`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units). | Nothing is returned. The function writes one depth for each station into `depths`. | binary64, F32 |
| `FluidChannel::manningRoughness` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0). | The Manning roughness `n`, in s/m^(1/3) with SI inputs. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::chezyCoefficient` | `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0). | The Chezy coefficient, in square root of length per time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::meanBoundaryShearStress` | `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0). | The shear stress, in force for each unit of area. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::trapezoidalWeirDischarge` | `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The discharge, in volume each unit of time. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::trapezoidalWeirHead` | `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The head, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::vNotchWeirHead` | `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0). | The head, in length units. | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::parabolaArea` | `c`; `depth` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::parabolaWettedPerimeter` | `c`; `depth` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::parabolaTopWidth` | `c`; `depth` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::parabolaHydraulicRadius` | `c`; `depth` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::compoundFlowArea` | `bottomWidth`; `sideSlope`; `bankHeight`; `leftWidth`; `rightWidth`; `depth` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::compoundWettedPerimeter` | `bottomWidth`; `sideSlope`; `bankHeight`; `leftWidth`; `rightWidth`; `depth` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::compoundTopWidth` | `bottomWidth`; `sideSlope`; `bankHeight`; `leftWidth`; `rightWidth`; `depth` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::compoundHydraulicRadius` | `bottomWidth`; `sideSlope`; `bankHeight`; `leftWidth`; `rightWidth`; `depth` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::compoundConveyanceDcm` | `bottomWidth`; `sideSlope`; `bankHeight`; `leftWidth`; `rightWidth`; `depth`; `nMain`; `nPlain`; `k` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::compoundConveyanceScm` | `bottomWidth`; `sideSlope`; `bankHeight`; `leftWidth`; `rightWidth`; `depth`; `nMain`; `nPlain`; `k` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::shieldsParameter` | `shearStress`; `sedimentDensity`; `waterDensity`; `grainDiameter`; `g` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::criticalShearStress` | `criticalShields`; `sedimentDensity`; `waterDensity`; `grainDiameter`; `g` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::bedloadMpm` | `shearStress`; `criticalShields`; `sedimentDensity`; `waterDensity`; `grainDiameter`; `g` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::bedloadEb` | `shearStress`; `criticalShields`; `sedimentDensity`; `waterDensity`; `grainDiameter`; `g`; `viscosity` | see the C header | binary64, F32, Propagate, PropagateF32, Measured, MeasuredF32 |
| `FluidChannel::noteText` | `note` | A static text for a note: 0 "no note"; else the condition and, when the note names one, the * input position, for example "near_limit: input 2". | binary64 |

### `flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `FluidChannel::flowArea(Section $section, float $depth): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The area of the water, in length squared.
- **It fails when:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type.
- **Method:** The library uses the area formula of the shape.

### `wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `FluidChannel::wettedPerimeter(Section $section, float $depth): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The length of the wet wall, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the perimeter formula of the shape.

### `top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `FluidChannel::topWidth(Section $section, float $depth): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The width of the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the surface width formula of the shape.

### `hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `FluidChannel::hydraulicRadius(Section $section, float $depth): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The hydraulic radius, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library divides the flow area by the wetted perimeter.

### `centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `FluidChannel::centroidDepth(Section $section, float $depth): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0; for a circle at most the diameter).
- **Result:** The depth of the centre of the water area below the surface, in length units.
- **It fails when:** An input is not finite, a size is out of range, or the depth is out of range.
- **Method:** The library uses the centroid formula of the shape.

### `froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `FluidChannel::froudeNumber(Section $section, float $depth, float $discharge, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume each unit of time, 0 or more); `g` (gravity, above 0).
- **Result:** The Froude number, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library divides the speed of the water by the speed of a small wave.

### `critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `FluidChannel::criticalDepth(Section $section, float $discharge, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume each unit of time, above 0); `g` (gravity, above 0).
- **Result:** The critical depth, in length units.
- **It fails when:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer.
- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `FluidChannel::manningDischarge(Section $section, float $depth, float $n, float $slope, float $k): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, 0 or more); `k` (unit factor, above 0; 1 for SI).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Manning equation.

### `chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `FluidChannel::chezyDischarge(Section $section, float $depth, float $c, float $slope): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (bed slope, 0 or more).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative.
- **Method:** The library uses the Chezy equation.

### `critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `FluidChannel::criticalSlope(Section $section, float $discharge, float $n, float $k, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The critical slope, a number without unit.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative.
- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `FluidChannel::manningRoughness(Section $section, float $depth, float $discharge, float $slope, float $k): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.
- **Method:** The library turns the Manning equation around to give `n`.

### `chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `FluidChannel::chezyCoefficient(Section $section, float $depth, float $discharge, float $slope): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.
- **Method:** The library turns the Chezy equation around to give the coefficient.

### `mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `FluidChannel::meanBoundaryShearStress(Section $section, float $depth, float $slope, float $density, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area.
- **It fails when:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.
- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `FluidChannel::normalDepth(Section $section, float $discharge, float $n, float $slope, float $k): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer.
- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `FluidChannel::chezyNormalDepth(Section $section, float $discharge, float $c, float $slope): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `c` (Chezy coefficient, square root of length per time, above 0); `slope` (no unit, above 0).
- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **It fails when:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry.
- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `FluidChannel::specificEnergy(Section $section, float $depth, float $discharge, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific energy, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the depth and the speed head.

### `alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `FluidChannel::alternateDepth(Section $section, float $depth, float $discharge, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The alternate depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy.
- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `FluidChannel::minimumSpecificEnergy(Section $section, float $discharge, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units.
- **It fails when:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.
- **Method:** The library finds the critical depth and gives the energy there.

### `energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `FluidChannel::energyDischarge(Section $section, float $depth, float $energy, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `FluidChannel::maxDischargeAtEnergy(Section $section, float $energy, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `FluidChannel::specificForce(Section $section, float $depth, float $discharge, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `g` (gravity, above 0).
- **Result:** The specific force, in length cubed.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- **Method:** The library adds the momentum term and the pressure term.

### `sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `FluidChannel::sequentDepth(Section $section, float $depth, float $discharge, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The sequent depth, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force.
- **Method:** The library finds the other depth that has the same specific force.

### `jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `FluidChannel::jumpHeadLoss(Section $section, float $depth, float $discharge, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The energy loss, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth.
- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `FluidChannel::frictionSlope(Section $section, float $depth, float $discharge, float $n, float $k): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `k` (unit factor, above 0).
- **Result:** The friction slope, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative.
- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `FluidChannel::gvfSlope(Section $section, float $depth, float $discharge, float $n, float $slope, float $k, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, 0 or more); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The change of depth for each unit of length, a number without unit.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical.
- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `FluidChannel::directStepLength(Section $section, Reach $reach, float $depthStart, float $depthEnd, int $steps): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depths` (the start depth and the end depth, each above 0); `steps` (number of equal depth steps, an integer from 1 to 4294967295; no unit).
- **Result:** The distance along the channel, in length units.
- **It fails when:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step.
- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `FluidChannel::profileClass(Section $section, float $depth, float $discharge, float $n, float $slope, float $k, float $g): int`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.
- **Method:** The library compares the depth with the normal depth and the critical depth.

### `standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `FluidChannel::standardStepDepth(Section $section, Reach $reach, float $depth, float $dx): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `depth` (known depth, above 0); `dx` (distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow).
- **Result:** The depth at the new place, in length units.
- **It fails when:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits.
- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `FluidChannel::standardStepProfile(Section $section, Reach $reach, float $depth, array $stations): array`. The `F32` form uses binary32 numbers.
- **Inputs:** `section` (as for `flow_area`); `reach` (a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`); `depth` (start depth, above 0); `stations` (distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow); `depths` (a writable output list as long as `stations`; initial values are unused; output values use length units).
- **Result:** Nothing is returned. The function writes one depth for each station into `depths`.
- **It fails when:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay.
- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### `rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `FluidChannel::rectangularWeirDischarge(float $width, float $head, float $cd, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the weir equation with the head to the power 3/2.

### `v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `FluidChannel::vNotchWeirDischarge(float $angle, float $head, float $cd, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `angle` (the full angle of the notch, in radians, above 0 and below pi); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `FluidChannel::broadCrestedWeirDischarge(float $width, float $head, float $cd, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `width` (length, above 0); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- **Method:** The library uses the equation for critical flow over the weir crest.

### `trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `FluidChannel::trapezoidalWeirDischarge(float $width, float $sideSlope, float $head, float $cd, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.
- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `FluidChannel::rectangularWeirHead(float $width, float $discharge, float $cd, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `width` (length, above 0); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the rectangular weir equation around.

### `v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `FluidChannel::vNotchWeirHead(float $angle, float $discharge, float $cd, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the V-notch equation around.

### `trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `FluidChannel::trapezoidalWeirHead(float $width, float $sideSlope, float $discharge, float $cd, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.
- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `FluidChannel::culvertFullFlowLoss(Culvert $culvert, float $discharge, float $k, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value, as above); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The head loss, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `FluidChannel::culvertOutletControlHeadwater(Culvert $culvert, float $discharge, float $k, float $g, float $outletDepth, float $slope): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value); `discharge` (volume per time, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (water depth above the outlet floor, length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The headwater level, in length units.
- **It fails when:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative.
- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `FluidChannel::culvertFullFlowDischarge(Culvert $culvert, float $loss, float $k, float $g): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.
- **Method:** The library turns the full flow loss equation around.

### `culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `FluidChannel::culvertOutletControlDischarge(Culvert $culvert, float $headwater, float $k, float $g, float $outletDepth, float $slope): float`. The `F32` form uses binary32 numbers.
- **Inputs:** `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.
- **Method:** The library finds the available head and turns the loss equation around.

<!-- functions:end -->

## Number types

- Give numbers as PHP `float` values. A call without the suffix `F32` uses binary64 numbers. A call with `F32` uses binary32 numbers.
- A function is safe to call from more than one thread. Each call has its own memory, and no memory stays after the call.

## Release notes

### 0.1.2

- The first PHP form of the library. It is a layer over the C library with FFI, with a static method for each C function.
- Measured calls and `Propagate` calls exist for every function that has a propagation entry point in the C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
