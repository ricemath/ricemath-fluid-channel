# Math::RiceMath::FluidChannel, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

This is the Perl module `Math::RiceMath::FluidChannel`, version 0.1.2. It calls the C library of this repository, which wraps the Rust crate `ricemath-fluid-channel`.

## Install

Install the module from CPAN with `cpanm Math::RiceMath::FluidChannel`. See the
[module documentation on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::FluidChannel).

The module calls a shared C library. Download a prebuilt library from
[GitHub Releases](https://github.com/ricemath/ricemath-fluid-channel/releases), or install the C
library on your system. Set `RICEMATH_FLUID_CHANNEL_LIB` to the full path of the library file.
Linux uses `.so`. macOS uses `.dylib`. Windows uses `.dll`.

You can also build the module and C library from a checkout of the repository.

- **Versions:** Perl 5.20 or newer, and `FFI::Platypus` 2.00 or later. The tests use `Test2::V0`. You need Rust to build the C library.
- **Platforms:** Linux (`.so` file) and macOS (`.dylib` file).

From the repository root, build the C library and run the example:

```sh
git clone https://github.com/ricemath/ricemath-fluid-channel
cd ricemath-fluid-channel
cargo build --release -p ricemath-fluid-channel-capi
export RICEMATH_FLUID_CHANNEL_LIB="$PWD/target/release/libricemath_fluid_channel_capi.so"
perl -Iperl/lib perl/examples/example.pl
```

The loader uses the library file in `target/release/` of the repository by default. Set `RICEMATH_FLUID_CHANNEL_LIB` to an absolute path before the first call, especially for an installed Perl distribution. If you set it, the loader uses that file only and does not fall back to the default.

To install the module in a folder of your own, run this from `perl/`:

```sh
perl Makefile.PL INSTALL_BASE=/path/to/local-perl
make
make install
```

Add `/path/to/local-perl/lib/perl5` to `PERL5LIB`. The install does not build or install the C library.

The import line: `use Math::RiceMath::FluidChannel qw(flow_area);`. Name each function that you need.

## Quick start

This program gets results and catches one error. Run it with `perl -Iperl/lib perl/examples/example.pl`.

```perl
package main;
use 5.020;
use strict;
use warnings;
use Carp                         qw(croak);
use English                      qw(-no_match_vars);
use Math::RiceMath::FluidChannel qw(
    flow_area manning_discharge froude_number specific_energy rectangular_weir_discharge
);

# SI inputs: lengths in metres, discharge in cubic metres per second, k = 1.
my $section = { kind => 0, width => 3 };
my $depth   = 1;
my $g       = 9.81;
printf "Area: %.3f m^2\n", flow_area( $section, $depth );
my $discharge = manning_discharge( $section, $depth, 0.03, 0.001, 1 );
printf "Manning discharge: %.6f m^3/s\n", $discharge;
printf "Froude number: %.6f\n",           froude_number( $section, $depth, $discharge, $g );
printf "Specific energy: %.6f m\n",       specific_energy( $section, $depth, $discharge, $g );
printf "Rectangular weir discharge: %.6f m^3/s\n", rectangular_weir_discharge( 2, 0.5, 0.6, $g );

my $success = eval { flow_area( $section, -1 ); 1 };
my $error   = $EVAL_ERROR;
if ( !$success ) {
    croak $error
        if !ref $error || !$error->isa('Math::RiceMath::FluidChannel::Error::InvalidInput');
    printf "Caught %s for %s\n", $error->kind_name, $error->field;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
Area: 3.000 m^2
Manning discharge: 2.249577 m^3/s
Froude number: 0.239412
Specific energy: 1.028659 m
Rectangular weir discharge: 1.252837 m^3/s
Caught invalid_input for depth
```

This program shows an error in detail. The depth is more than the diameter of the circle.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidChannel qw(flow_area);

my $section = { kind => 3, diameter => 1.2 };
my $ok      = eval { flow_area( $section, 1.8 ); 1 };
my $error   = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::FluidChannel::Error') ) {
    printf "%s: %s\n", $error->kind_name, $error->field;
    print "Reason: ", $error->reason, "\n";
}
```

```text
invalid_input: depth
Reason: must be at most the diameter of a circular section
```

The batch functions are available in the Rust library only.
Not in this language: rectangular_weir_discharge_batch, broad_crested_weir_discharge_batch, batch_kernel.

## Functions

All functions take positional arguments. A function with a double-precision name has a second name with the suffix `_f32`. Both names have the same arguments. A scalar function returns a number and throws an exception on failure. `standard_step_profile` writes an array and returns 1.

Use one set of units in each call. Depth is above the invert, which is the lowest point of the section. A side slope is horizontal over vertical. A V-notch angle is the full angle in radians. You give the gravity `g`, the Manning roughness `n`, the Manning unit factor `k` (1 for SI, 1.486 for US customary units), the Chezy coefficient `c` and the weir coefficient `cd`. The library has no table of values.

`section` is a hash reference. Its `kind` selects the fields that the library reads:

| kind | Shape | Required fields |
|---|---|---|
| 0 | Rectangle | `width` |
| 1 | Symmetric trapezoid | `bottom_width`, `side_slope` |
| 2 | Triangle | `side_slope` |
| 3 | Part-full circle | `diameter` |

`culvert` is a hash reference with `barrel` (0 for a circle, 1 for a box), `length`, `n` and `entrance_loss`. A circle uses `diameter`. A box uses `span` and `rise`. A culvert call assumes a full barrel and outlet control. `reach` is a hash reference with `discharge`, `n`, `slope`, `k` and `g`. A field that you omit is 0, so give every field that the function reads.

`profile_class` returns an integer from 0 to 11. The numbers stand for the classes M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3 in this order.

Not in this language: abs, asin, cbrt, fromf64, hypot, isfinite, isnan, max, min, powf, sqrt, tan, tof64.

Those 13 names are helper methods of the number trait of the Rust crate. They are not functions that you call from this language.

| Function | What it does |
|---|---|
| [`flow_area`](#flow_area) | Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water. |
| [`wetted_perimeter`](#wetted_perimeter) | Tells you how much of the channel wall the water touches, when you know the shape and the depth. |
| [`top_width`](#top_width) | Tells you how wide the water surface is, when you know the shape and the depth. |
| [`hydraulic_radius`](#hydraulic_radius) | Tells you how well the channel shape carries water at a given depth. |
| [`centroid_depth`](#centroid_depth) | Tells you how far below the water surface the centre of the water area lies. |
| [`froude_number`](#froude_number) | Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. |
| [`critical_depth`](#critical_depth) | Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge. |
| [`manning_discharge`](#manning_discharge) | Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness. |
| [`chezy_discharge`](#chezy_discharge) | Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag. |
| [`critical_slope`](#critical_slope) | Tells you the bed slope at which the water flows at the critical depth for a given discharge. |
| [`manning_roughness`](#manning_roughness) | Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope. |
| [`chezy_coefficient`](#chezy_coefficient) | Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope. |
| [`mean_boundary_shear_stress`](#mean_boundary_shear_stress) | Tells you the average drag force of the water on the channel wall, for each unit of wall area. |
| [`normal_depth`](#normal_depth) | Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness. |
| [`chezy_normal_depth`](#chezy_normal_depth) | Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag. |
| [`specific_energy`](#specific_energy) | Tells you how much energy the water has, as a height, when you know the depth and the discharge. |
| [`alternate_depth`](#alternate_depth) | Tells you the second depth at which the water has the same energy. |
| [`minimum_specific_energy`](#minimum_specific_energy) | Tells you the smallest energy at which a given discharge can flow in the channel. |
| [`energy_discharge`](#energy_discharge) | Tells you how much water flows at a given depth, when the water has a given energy. |
| [`max_discharge_at_energy`](#max_discharge_at_energy) | Tells you the largest discharge that a channel can pass at a given energy. |
| [`specific_force`](#specific_force) | Tells you how hard the water pushes, at a given depth and discharge. |
| [`sequent_depth`](#sequent_depth) | Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump. |
| [`jump_head_loss`](#jump_head_loss) | Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump. |
| [`friction_slope`](#friction_slope) | Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge. |
| [`gvf_slope`](#gvf_slope) | Tells you how fast the depth of the water changes along the channel, at one place. |
| [`direct_step_length`](#direct_step_length) | Tells you how far along the channel the water goes from one depth to another depth. |
| [`profile_class`](#profile_class) | Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. |
| [`standard_step_depth`](#standard_step_depth) | Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them. |
| [`standard_step_profile`](#standard_step_profile) | Tells you the depth of the water at a list of places along the channel, when you know the depth at the start. |
| [`rectangular_weir_discharge`](#rectangular_weir_discharge) | Tells you how much water flows over a rectangular weir, when you know its width and the water head. |
| [`v_notch_weir_discharge`](#v_notch_weir_discharge) | Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head. |
| [`broad_crested_weir_discharge`](#broad_crested_weir_discharge) | Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head. |
| [`trapezoidal_weir_discharge`](#trapezoidal_weir_discharge) | Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head. |
| [`rectangular_weir_head`](#rectangular_weir_head) | Tells you how high the water rises over a rectangular weir, when you know the discharge and the width. |
| [`v_notch_weir_head`](#v_notch_weir_head) | Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle. |
| [`trapezoidal_weir_head`](#trapezoidal_weir_head) | Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope. |
| [`culvert_full_flow_loss`](#culvert_full_flow_loss) | Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. |
| [`culvert_outlet_control_headwater`](#culvert_outlet_control_headwater) | Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge. |
| [`culvert_full_flow_discharge`](#culvert_full_flow_discharge) | Tells you how much water a full culvert carries, when you know how much head it loses. |
| [`culvert_outlet_control_discharge`](#culvert_outlet_control_discharge) | Tells you how much water a culvert carries, when you know the headwater level and the outlet depth. |

### `flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `flow_area( $section, $depth )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(flow_area);`. For single precision, call `flow_area_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** A number. The area of the water, in length squared.
- **Errors:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`, `Math::RiceMath::FluidChannel::Error::NoValue`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(flow_area);
my $section = { kind => 0, width => 3 };
my $value = flow_area( $section, 1.0 );
printf "%.6g\n", $value;
```

```text
3
```

- **Method:** The library uses the area formula of the shape.

### `wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `wetted_perimeter( $section, $depth )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(wetted_perimeter);`. For single precision, call `wetted_perimeter_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** A number. The length of the wet wall, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(wetted_perimeter);
my $section = { kind => 0, width => 3 };
my $value = wetted_perimeter( $section, 1.0 );
printf "%.6g\n", $value;
```

```text
5
```

- **Method:** The library uses the perimeter formula of the shape.

### `top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `top_width( $section, $depth )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(top_width);`. For single precision, call `top_width_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** A number. The width of the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(top_width);
my $section = { kind => 0, width => 3 };
my $value = top_width( $section, 1.0 );
printf "%.6g\n", $value;
```

```text
3
```

- **Method:** The library uses the surface width formula of the shape.

### `hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `hydraulic_radius( $section, $depth )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(hydraulic_radius);`. For single precision, call `hydraulic_radius_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** A number. The hydraulic radius, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(hydraulic_radius);
my $section = { kind => 0, width => 3 };
my $value = hydraulic_radius( $section, 1.0 );
printf "%.6g\n", $value;
```

```text
0.6
```

- **Method:** The library divides the flow area by the wetted perimeter.

### `centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `centroid_depth( $section, $depth )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(centroid_depth);`. For single precision, call `centroid_depth_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** A number. The depth of the centre of the water area below the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(centroid_depth);
my $section = { kind => 0, width => 3 };
my $value = centroid_depth( $section, 1.0 );
printf "%.6g\n", $value;
```

```text
0.5
```

- **Method:** The library uses the centroid formula of the shape.

### `froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `froude_number( $section, $depth, $discharge, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(froude_number);`. For single precision, call `froude_number_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | volume each unit of time, 0 or more |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The Froude number, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(froude_number);
my $section = { kind => 0, width => 3 };
my $value = froude_number( $section, 1.0, 2.5, 9.81 );
printf "%.6g\n", $value;
```

```text
0.266063
```

- **Method:** The library divides the speed of the water by the speed of a small wave.

### `critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `critical_depth( $section, $discharge, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(critical_depth);`. For single precision, call `critical_depth_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | volume each unit of time, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The critical depth, in length units.
- **Errors:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(critical_depth);
my $section = { kind => 0, width => 3 };
my $value = critical_depth( $section, 2.5, 9.81 );
printf "%.6g\n", $value;
```

```text
0.413672
```

- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `manning_discharge( $section, $depth, $n, $slope, $k )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(manning_discharge);`. For single precision, call `manning_discharge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `n` | `number` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `number` | none | Bed slope. | bed slope, 0 or more |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0; 1 for SI |

- **Result:** A number. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(manning_discharge);
my $section = { kind => 0, width => 3 };
my $value = manning_discharge( $section, 1.0, 0.03, 0.001, 1 );
printf "%.6g\n", $value;
```

```text
2.24958
```

- **Method:** The library uses the Manning equation.

### `chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `chezy_discharge( $section, $depth, $c, $slope )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(chezy_discharge);`. For single precision, call `chezy_discharge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `c` | `number` | square root of length per time | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `number` | none | Bed slope. | bed slope, 0 or more |

- **Result:** A number. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(chezy_discharge);
my $section = { kind => 0, width => 3 };
my $value = chezy_discharge( $section, 1.0, 40, 0.001 );
printf "%.6g\n", $value;
```

```text
2.93939
```

- **Method:** The library uses the Chezy equation.

### `critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `critical_slope( $section, $discharge, $n, $k, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(critical_slope);`. For single precision, call `critical_slope_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `number` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The critical slope, a number without unit.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(critical_slope);
my $section = { kind => 0, width => 3 };
my $value = critical_slope( $section, 2.5, 0.03, 1, 9.81 );
printf "%.6g\n", $value;
```

```text
0.0163956
```

- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `manning_roughness( $section, $depth, $discharge, $slope, $k )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(manning_roughness);`. For single precision, call `manning_roughness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `slope` | `number` | none | Bed slope. | no unit, above 0 |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** A number. The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(manning_roughness);
my $section = { kind => 0, width => 3 };
my $value = manning_roughness( $section, 1.0, 2.5, 0.001, 1 );
printf "%.6g\n", $value;
```

```text
0.0269949
```

- **Method:** The library turns the Manning equation around to give `n`.

### `chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `chezy_coefficient( $section, $depth, $discharge, $slope )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(chezy_coefficient);`. For single precision, call `chezy_coefficient_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `slope` | `number` | none | Bed slope. | no unit, above 0 |

- **Result:** A number. The Chezy coefficient, in square root of length per time.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(chezy_coefficient);
my $section = { kind => 0, width => 3 };
my $value = chezy_coefficient( $section, 1.0, 2.5, 0.001 );
printf "%.6g\n", $value;
```

```text
34.0207
```

- **Method:** The library turns the Chezy equation around to give the coefficient.

### `mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `mean_boundary_shear_stress( $section, $depth, $slope, $density, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(mean_boundary_shear_stress);`. For single precision, call `mean_boundary_shear_stress_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `slope` | `number` | none | Bed slope. | no unit, 0 or more |
| `density` | `number` | mass per volume | Density of water. | mass of water for each unit of volume, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The shear stress, in force for each unit of area.
- **Errors:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(mean_boundary_shear_stress);
my $section = { kind => 0, width => 3 };
my $value = mean_boundary_shear_stress( $section, 1.0, 0.001, 1000, 9.81 );
printf "%.6g\n", $value;
```

```text
5.886
```

- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `normal_depth( $section, $discharge, $n, $slope, $k )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(normal_depth);`. For single precision, call `normal_depth_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `number` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `number` | none | Bed slope. | no unit, above 0 |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** A number. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(normal_depth);
my $section = { kind => 0, width => 3 };
my $value = normal_depth( $section, 2.5, 0.03, 0.001, 1 );
printf "%.6g\n", $value;
```

```text
1.07866
```

- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `chezy_normal_depth( $section, $discharge, $c, $slope )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(chezy_normal_depth);`. For single precision, call `chezy_normal_depth_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `c` | `number` | square root of length per time | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `number` | none | Bed slope. | no unit, above 0 |

- **Result:** A number. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(chezy_normal_depth);
my $section = { kind => 0, width => 3 };
my $value = chezy_normal_depth( $section, 2.5, 40, 0.001 );
printf "%.6g\n", $value;
```

```text
0.883517
```

- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `specific_energy( $section, $depth, $discharge, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(specific_energy);`. For single precision, call `specific_energy_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The specific energy, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(specific_energy);
my $section = { kind => 0, width => 3 };
my $value = specific_energy( $section, 1.0, 2.5, 9.81 );
printf "%.6g\n", $value;
```

```text
1.03539
```

- **Method:** The library adds the depth and the speed head.

### `alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `alternate_depth( $section, $depth, $discharge, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(alternate_depth);`. For single precision, call `alternate_depth_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The alternate depth, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(alternate_depth);
my $section = { kind => 0, width => 3 };
my $value = alternate_depth( $section, 1.0, 2.5, 9.81 );
printf "%.6g\n", $value;
```

```text
0.206663
```

- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `minimum_specific_energy( $section, $discharge, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(minimum_specific_energy);`. For single precision, call `minimum_specific_energy_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The minimum specific energy, in length units.
- **Errors:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(minimum_specific_energy);
my $section = { kind => 0, width => 3 };
my $value = minimum_specific_energy( $section, 2.5, 9.81 );
printf "%.6g\n", $value;
```

```text
0.620508
```

- **Method:** The library finds the critical depth and gives the energy there.

### `energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `energy_discharge( $section, $depth, $energy, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(energy_discharge);`. For single precision, call `energy_discharge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `energy` | `number` | length | Specific energy. | above 0, and not below the depth |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(energy_discharge);
my $section = { kind => 0, width => 3 };
my $value = energy_discharge( $section, 1.0, 1.5, 9.81 );
printf "%.6g\n", $value;
```

```text
9.39628
```

- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `max_discharge_at_energy( $section, $energy, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(max_discharge_at_energy);`. For single precision, call `max_discharge_at_energy_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `energy` | `number` | length | Specific energy. | above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The largest discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(max_discharge_at_energy);
my $section = { kind => 0, width => 3 };
my $value = max_discharge_at_energy( $section, 1.5, 9.81 );
printf "%.6g\n", $value;
```

```text
9.39628
```

- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `specific_force( $section, $depth, $discharge, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(specific_force);`. For single precision, call `specific_force_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The specific force, in length cubed.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(specific_force);
my $section = { kind => 0, width => 3 };
my $value = specific_force( $section, 1.0, 2.5, 9.81 );
printf "%.6g\n", $value;
```

```text
1.71237
```

- **Method:** The library adds the momentum term and the pressure term.

### `sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `sequent_depth( $section, $depth, $discharge, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(sequent_depth);`. For single precision, call `sequent_depth_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The sequent depth, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`, `Math::RiceMath::FluidChannel::Error::NoValue`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(sequent_depth);
my $section = { kind => 0, width => 3 };
my $value = sequent_depth( $section, 0.3, 2.5, 9.81 );
printf "%.6g\n", $value;
```

```text
0.553157
```

- **Method:** The library finds the other depth that has the same specific force.

### `jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `jump_head_loss( $section, $depth, $discharge, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(jump_head_loss);`. For single precision, call `jump_head_loss_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The energy loss, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(jump_head_loss);
my $section = { kind => 0, width => 3 };
my $value = jump_head_loss( $section, 0.3, 2.5, 9.81 );
printf "%.6g\n", $value;
```

```text
0.0244422
```

- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `friction_slope( $section, $depth, $discharge, $n, $k )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(friction_slope);`. For single precision, call `friction_slope_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `n` | `number` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** A number. The friction slope, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(friction_slope);
my $section = { kind => 0, width => 3 };
my $value = friction_slope( $section, 1.0, 2.5, 0.03, 1 );
printf "%.6g\n", $value;
```

```text
0.00123503
```

- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `gvf_slope( $section, $depth, $discharge, $n, $slope, $k, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(gvf_slope);`. For single precision, call `gvf_slope_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `n` | `number` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `number` | none | Bed slope. | bed slope, any finite number |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The change of depth for each unit of length, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`, `Math::RiceMath::FluidChannel::Error::NoValue`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(gvf_slope);
my $section = { kind => 0, width => 3 };
my $value = gvf_slope( $section, 1.0, 2.5, 0.03, 0.001, 1, 9.81 );
printf "%.6g\n", $value;
```

```text
-0.000252938
```

- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `direct_step_length( $section, $discharge, $n, $slope, $k, $g, $depths, $steps )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(direct_step_length);`. For single precision, call `direct_step_length_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `number` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `number` | none | Bed slope. | bed slope, any finite number |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |
| `depths` | `array reference` | length | Start depth and end depth. | the start depth and the end depth, each above 0 |
| `steps` | `unsigned integer` | none | Number of equal depth steps. | number of equal depth steps, an integer from 1 to 4294967295; no unit |

- **Result:** A number. The distance along the channel, in length units.
- **Errors:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`, `Math::RiceMath::FluidChannel::Error::NoValue`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(direct_step_length);
my $section = { kind => 0, width => 3 };
my $value = direct_step_length( $section, 2.5, 0.03, 0.001, 1, 9.81, [ 0.9, 1.0 ], 10 );
printf "%.6g\n", $value;
```

```text
-230.658
```

- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `profile_class( $section, $depth, $discharge, $n, $slope, $k, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(profile_class);`. For single precision, call `profile_class_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `number` | length | Water depth. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `number` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `number` | none | Bed slope. | bed slope, any finite number, negative for an adverse bed |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** An integer from 0 to 11. The class, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`, `Math::RiceMath::FluidChannel::Error::NoValue`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(profile_class);
my $section = { kind => 0, width => 3 };
my $value = profile_class( $section, 1.0, 2.5, 0.03, 0.001, 1, 9.81 );
printf "%.6g\n", $value;
```

```text
1
```

- **Method:** The library compares the depth with the normal depth and the critical depth.

### `standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `standard_step_depth( $section, $discharge, $n, $slope, $k, $g, $depth, $dx )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(standard_step_depth);`. For single precision, call `standard_step_depth_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `number` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `number` | none | Bed slope. | bed slope, any finite number |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |
| `depth` | `number` | length | Water depth. | known depth, above 0 |
| `dx` | `number` | length | Distance to the next place. | distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow |

- **Result:** A number. The depth at the new place, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`, `Math::RiceMath::FluidChannel::Error::NoValue`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(standard_step_depth);
my $section = { kind => 0, width => 3 };
my $value = standard_step_depth( $section, 2.5, 0.03, 0.001, 1, 9.81, 1.0, 50 );
printf "%.6g\n", $value;
```

```text
1.01158
```

- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `standard_step_profile( $section, $reach, $depth, $stations, $depths )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(standard_step_profile);`. For single precision, call `standard_step_profile_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `hash reference` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `reach` | `hash reference` | none | Reach description. | The limits of `standard_step_depth`. |
| `depth` | `number` | length | Water depth. | start depth, above 0 |
| `stations` | `array reference` | length | Places along the channel. | distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow |
| `depths` | `array reference` | length | Start depth and end depth. | a writable output list as long as `stations`; initial values are unused; output values use length units |

- **Result:** The number 1. The function writes one depth for each station into `depths`.
- **Errors:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`, `Math::RiceMath::FluidChannel::Error::OutOfRange`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(standard_step_profile);
my $section = { kind => 0, width => 3 };
my $reach = { discharge => 2.5, n => 0.03, slope => 0.001, k => 1, g => 9.81 };
my @stations = ( 50, 100, 150 );
my @depths   = ( 0, 0, 0 );
my $status = standard_step_profile( $section, $reach, 1.0, \@stations, \@depths );
printf "%d %s\n", $status, join q{ }, map { sprintf "%.6g", $_ } @depths;
```

```text
1 1.01158 1.02124 1.02936
```

- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### `rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `rectangular_weir_discharge( $width, $head, $cd, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(rectangular_weir_discharge);`. For single precision, call `rectangular_weir_discharge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | Width. | above 0 |
| `head` | `number` | length | Water head above the crest. | 0 or more |
| `cd` | `number` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(rectangular_weir_discharge);
my $value = rectangular_weir_discharge( 2, 0.5, 0.6, 9.81 );
printf "%.6g\n", $value;
```

```text
1.25284
```

- **Method:** The library uses the weir equation with the head to the power 3/2.

### `v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `v_notch_weir_discharge( $angle, $head, $cd, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(v_notch_weir_discharge);`. For single precision, call `v_notch_weir_discharge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | radians | Full angle of the notch. | the full angle of the notch, in radians, above 0 and below pi |
| `head` | `number` | length | Water head above the crest. | 0 or more |
| `cd` | `number` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(v_notch_weir_discharge);
my $value = v_notch_weir_discharge( 1.5708, 0.5, 0.6, 9.81 );
printf "%.6g\n", $value;
```

```text
0.250568
```

- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `broad_crested_weir_discharge( $width, $head, $cd, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(broad_crested_weir_discharge);`. For single precision, call `broad_crested_weir_discharge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | Width. | above 0 |
| `head` | `number` | length | Water head above the crest. | 0 or more |
| `cd` | `number` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(broad_crested_weir_discharge);
my $value = broad_crested_weir_discharge( 2, 0.5, 0.6, 9.81 );
printf "%.6g\n", $value;
```

```text
0.723326
```

- **Method:** The library uses the equation for critical flow over the weir crest.

### `trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `trapezoidal_weir_discharge( $width, $side_slope, $head, $cd, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(trapezoidal_weir_discharge);`. For single precision, call `trapezoidal_weir_discharge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | Width. | bottom width, length, above 0 |
| `side_slope` | `number` | none | Side slope, horizontal over vertical. | horizontal over vertical, 0 or more |
| `head` | `number` | length | Water head above the crest. | 0 or more |
| `cd` | `number` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(trapezoidal_weir_discharge);
my $value = trapezoidal_weir_discharge( 2, 0.5, 0.5, 0.6, 9.81 );
printf "%.6g\n", $value;
```

```text
1.37812
```

- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `rectangular_weir_head( $width, $discharge, $cd, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(rectangular_weir_head);`. For single precision, call `rectangular_weir_head_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | Width. | above 0 |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `cd` | `number` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(rectangular_weir_head);
my $value = rectangular_weir_head( 2, 0.8, 0.6, 9.81 );
printf "%.6g\n", $value;
```

```text
0.370766
```

- **Method:** The library turns the rectangular weir equation around.

### `v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `v_notch_weir_head( $angle, $discharge, $cd, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(v_notch_weir_head);`. For single precision, call `v_notch_weir_head_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | radians | Full angle of the notch. | in radians, above 0 and below pi |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `cd` | `number` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The head, in length units.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(v_notch_weir_head);
my $value = v_notch_weir_head( 1.5708, 0.8, 0.6, 9.81 );
printf "%.6g\n", $value;
```

```text
0.795492
```

- **Method:** The library turns the V-notch equation around.

### `trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `trapezoidal_weir_head( $width, $side_slope, $discharge, $cd, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(trapezoidal_weir_head);`. For single precision, call `trapezoidal_weir_head_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | Width. | bottom width, length, above 0 |
| `side_slope` | `number` | none | Side slope, horizontal over vertical. | 0 or more |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `cd` | `number` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(trapezoidal_weir_head);
my $value = trapezoidal_weir_head( 2, 0.5, 0.8, 0.6, 9.81 );
printf "%.6g\n", $value;
```

```text
0.354228
```

- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `culvert_full_flow_loss( $culvert, $discharge, $k, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(culvert_full_flow_loss);`. For single precision, call `culvert_full_flow_loss_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `hash reference` | none | Culvert description. | Barrel size above 0, `length` 0 or more, `n` above 0, `entrance_loss` 0 or more. |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The head loss, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(culvert_full_flow_loss);
my $culvert = { barrel => 0, diameter => 1.2, length => 20, n => 0.013, entrance_loss => 0.5 };
my $value = culvert_full_flow_loss( $culvert, 1.0, 1, 9.81 );
printf "%.6g\n", $value;
```

```text
0.0729284
```

- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `culvert_outlet_control_headwater( $culvert, $discharge, $k, $g, $outlet_depth, $slope )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(culvert_outlet_control_headwater);`. For single precision, call `culvert_outlet_control_headwater_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `hash reference` | none | Culvert description. | Barrel size above 0, `length` 0 or more, `n` above 0, `entrance_loss` 0 or more. |
| `discharge` | `number` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |
| `outlet_depth` | `number` | length | Water depth above the outlet floor. | water depth above the outlet floor, length, 0 or more |
| `slope` | `number` | none | Bed slope. | barrel slope, any finite number |

- **Result:** A number. The headwater level, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(culvert_outlet_control_headwater);
my $culvert = { barrel => 0, diameter => 1.2, length => 20, n => 0.013, entrance_loss => 0.5 };
my $value = culvert_outlet_control_headwater( $culvert, 1.0, 1, 9.81, 0.8, 0.002 );
printf "%.6g\n", $value;
```

```text
0.832928
```

- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `culvert_full_flow_discharge( $culvert, $loss, $k, $g )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(culvert_full_flow_discharge);`. For single precision, call `culvert_full_flow_discharge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `hash reference` | none | Culvert description. | Barrel size above 0, `length` 0 or more, `n` above 0, `entrance_loss` 0 or more. |
| `loss` | `number` | length | Head loss. | head loss, length, 0 or more |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** A number. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(culvert_full_flow_discharge);
my $culvert = { barrel => 0, diameter => 1.2, length => 20, n => 0.013, entrance_loss => 0.5 };
my $value = culvert_full_flow_discharge( $culvert, 0.2, 1, 9.81 );
printf "%.6g\n", $value;
```

```text
1.65602
```

- **Method:** The library turns the full flow loss equation around.

### `culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `culvert_outlet_control_discharge( $culvert, $headwater, $k, $g, $outlet_depth, $slope )` from `Math::RiceMath::FluidChannel`. Import it with `use Math::RiceMath::FluidChannel qw(culvert_outlet_control_discharge);`. For single precision, call `culvert_outlet_control_discharge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `hash reference` | none | Culvert description. | Barrel size above 0, `length` 0 or more, `n` above 0, `entrance_loss` 0 or more. |
| `headwater` | `number` | length | Water level above the inlet floor. | water level above the inlet floor, length, any finite number |
| `k` | `number` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `number` | length per time squared | Gravity. | gravity, above 0 |
| `outlet_depth` | `number` | length | Water depth above the outlet floor. | 0 or more |
| `slope` | `number` | none | Bed slope. | barrel slope, any finite number |

- **Result:** A number. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative. The call throws an exception object of one of these classes: `Math::RiceMath::FluidChannel::Error::InvalidInput`. Catch it with `eval`, and read `kind_name`, `field` and `reason`.
- **Example:**

```perl
use Math::RiceMath::FluidChannel qw(culvert_outlet_control_discharge);
my $culvert = { barrel => 0, diameter => 1.2, length => 20, n => 0.013, entrance_loss => 0.5 };
my $value = culvert_outlet_control_discharge( $culvert, 2.0, 1, 9.81, 0.8, 0.001 );
printf "%.6g\n", $value;
```

```text
4.09008
```

- **Method:** The library finds the available head and turns the loss equation around.

## Measured inputs and uncertainty

The plain calls above do not change: same names, same arguments, same errors, same result types and same bits. This section is optional.

Give any numeric argument as a record `{ value => ..., std_dev => ... }` instead of a number. You can mix records and numbers in the usual argument order. A section or culvert record can hold records in its number fields. The call then returns a hash reference with `value`, `std_dev`, `gradient`, `inputs` and `warnings`. Plain arguments return a plain number.

```perl
use Math::RiceMath::FluidChannel qw(flow_area);

my $section = { kind => 0, width => 3 };
my $plain   = flow_area( $section, 0.5 );                              # 1.5
my $result  = flow_area( $section, { value => 0.5, std_dev => 0.01 } ); # value 1.5, std_dev 0.03
```

- **Independence:** the library treats every record as an independent input. `std_dev` is the quadrature sum of the gradient terms.
- **Correlated inputs:** use the gradient `g` in `inputs` order (a rectangle section gives `width`, an unused slot and `depth`). For a covariance matrix `C`, the variance is the sum of `g[i] * C[i][j] * g[j]`.
- **Limits:** if the interval of two standard deviations leaves the range of an input, the call returns the full result and `carp` reports `near_limit` with the input name. The same warning appears in `warnings`.
- **Errors:** a negative, infinite or NaN `std_dev` throws an error that names `std_dev`. A RiceMath `Uncertain` object throws an error about lost correlations. A nominal point that the core rejects keeps the core reason. An output with no value near a seam throws `no_value`.
- **Not supported:** `direct_step_length`, `profile_class` and `standard_step_profile` take plain numbers only.

## Errors

A failed call throws an object of a class under `Math::RiceMath::FluidChannel::Error`. Catch it with `eval`. Save `$@` at once (or `$EVAL_ERROR` from `English`). Check `ref` before you call `->isa`. The classes are `InvalidInput`, `OutOfRange`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` and `UnknownError`.

The object has these fields:

- `status`: the full status code of the C library.
- `kind` and `kind_name`: the error kind as a number and as a name, for example `invalid_input`.
- `field`: the name of the input that failed.
- `reason`: what is wrong.
- `position`: the zero-based position of the argument in the C call, or `undef` when no argument applies. It can differ from the Perl position for a reach or an array.
- `expected`, `found`, `index`, `expected_value` and `found_value`: `undef` unless the C library sets the matching detail bit. The library sets no numeric detail bit today.

Each exception holds its own copy of the detail, so a later call cannot change it. Converting the object to text gives the kind, the field and the reason.

`Math::RiceMath::FluidChannel::Error::LibraryNotFound` reports a missing C library. Its message names the override path and the default path. The Perl wrapper can also throw a plain text error for a wrong argument count, a wrong reference type or a bad integer. Rethrow an exception that you do not know.

## Number types

- Perl passes numbers as scalars. The double-precision functions use C `double`.
- The `_f32` functions pass inputs and results through C `float`.
- `steps` of `direct_step_length` is an unsigned 32-bit integer and must be above 0.
- `profile_class` returns an integer. `standard_step_profile` returns 1.

## Accuracy

- Perl passes the numbers to the C library. The Perl code has no formula of its own.
- The Perl tests replay the reference rows of the Rust tests and compare each status and result bit with the Rust result. The Perl result has the same bits as the Rust result in every row.
- The validation report compares 27 functions in `f64` and `f32` with 2342 rows for each type. The report measures an error in units of `epsilon * scale`. The largest value in the report is 13.3 (`centroid_depth`, `f64`).
- These checks show agreement on the reference rows only. They do not show accuracy for all inputs.

## Release notes

Newest first. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-08):** The Perl module `Math::RiceMath::FluidChannel` is in this repository. Install version 0.1.2 with `cpanm Math::RiceMath::FluidChannel` (it is on CPAN). It has all 40 functions in a double-precision form and an `_f32` form. To build it from a checkout, as the Install section shows.
- **0.1.0 (2026-12-08):** The first release of the Rust crate that the Perl module follows. It has sections, critical flow, uniform flow, energy and hydraulic jump, gradually varied flow, weirs and culverts under outlet control. Roughness and weir coefficients are inputs.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).

## Technical notes

### How the binding is made

FFI::Platypus calls the C library described in [c-api.md](c-api.md), which wraps
the Rust core. The Perl binding contains no hydraulic formulas. Each function
has a double-precision form and an `_f32` form with the bits of the corresponding
Rust result. Perl receives numeric scalars; `_f32` inputs and outputs pass through
C `float`. FFI::Platypus 2.00 or later is the only runtime dependency beyond Perl
5.20 and its standard modules. Tests use Test2::V0.

### Lint and tests

Run the repository gate from the root:

```sh
nice -n 10 tools/gate.sh
```

Its Perl steps run `perl -Iperl/lib -c` on modules, tests, scripts and Makefile.PL;
`podchecker -warnings -warnings` on modules; `perlcritic --profile
perl/.perlcriticrc perl` at severity 3; and `perltidy --profile=perl/.perltidyrc
-st` with a diff against each source. Lint exceptions must use
`## no critic (Policy::Name) -- reason` on the smallest relevant item.

The gate builds the release C library, generates native fixture results into
`target/perl/fixture_results.tsv`, and runs:

```sh
RICEMATH_FLUID_CHANNEL_LIB="$PWD/target/release/libricemath_fluid_channel_capi.so" RICEMATH_FLUID_CHANNEL_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
```

`20-docs.t` checks every export, the verbatim example source, and each output
line below. `21-dist.t` copies the distribution into a temporary directory
outside the source tree, runs `perl Makefile.PL`, `make -j2 distcheck` and
`make -j2 dist`, and checks the tarball contents. It skips with a reason when
`make` is missing. Distribution artifacts are confined to that temporary copy.
No test installs or publishes the distribution.

The test `20-docs.t` runs the example script, and it runs each example of this page and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
