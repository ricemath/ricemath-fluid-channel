# Math::RiceMath::FluidChannel

Calculate open-channel flow through the RiceMath C library.
Find channel geometry, critical depth, uniform flow, energy, and momentum.
Calculate weir flow and full-barrel culvert flow.
Use consistent units. Supply roughness and weir coefficients.

Install the Perl module:

```sh
cpanm Math::RiceMath::FluidChannel
```

Get a prebuilt C archive from [GitHub Releases](https://github.com/ricemath/ricemath-fluid-channel/releases).
Extract the archive.
Set `RICEMATH_FLUID_CHANNEL_LIB` to the full path of its shared library.
Linux uses `.so`. macOS uses `.dylib`. Windows uses `.dll`.
The native library is a separate installation.

```sh
export RICEMATH_FLUID_CHANNEL_LIB=/path/to/libricemath_fluid_channel_capi.so
```

Run this Perl example:

```perl
use strict;
use warnings;
use Math::RiceMath::FluidChannel qw(flow_area wetted_perimeter);
my $section = { kind => 0, width => 3 };
printf "Area: %g\n", flow_area($section, 2);
printf "Wetted perimeter: %g\n", wetted_perimeter($section, 2);
```

The output is `Area: 6` and `Wetted perimeter: 7`.
Read the [Perl guide](https://github.com/ricemath/ricemath-fluid-channel/blob/HEAD/docs/perl.md).

License: MIT OR Apache-2.0. Copyright Kevin J. Rice.
