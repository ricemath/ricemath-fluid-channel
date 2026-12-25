# fluidchannel, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-channel.svg)](https://pkg.go.dev/ricemath.com/fluid-channel)

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#vb)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

This package is the Go form of the Rust crate `ricemath-fluid-channel`. The Go package is named `fluidchannel`. The module path is `ricemath.com/fluid-channel`.

## Install

Install the released module (v0.1.2) with `go get ricemath.com/fluid-channel@v0.1.2`. To build it from a checkout of the repository instead:

```text
git clone https://github.com/ricemath/ricemath-fluid-channel
cd ricemath-fluid-channel/go
go test ./...
```

To use the package in your own program, put your program in a folder of your own and join the two modules in a Go workspace:

```text
cd your-program
go work init . /path/to/ricemath-fluid-channel/go
```

- **Go version:** 1.24 or newer (the `go` line of `go.mod`).
- **Platforms:** The package has no cgo and no other module. The gate builds it for linux (amd64, arm64 and s390x), darwin arm64, windows amd64 and js/wasm.
- **Import line:** `import fc "ricemath.com/fluid-channel"`

## Quick start

This program gets two results. Run it with `go run .`.

```go
package main

import (
	"fmt"

	fc "ricemath.com/fluid-channel"
)

func main() {
	section := fc.NewSectionRectangular(3.0)
	depth := 1.0
	area, err := fc.FlowArea(section, depth)
	fmt.Printf("area = %.3f m^2, error = %v\n", area, err)
	discharge, err := fc.ManningDischarge(section, depth, 0.03, 0.001, 1)
	fmt.Printf("discharge = %.6f m^3/s, error = %v\n", discharge, err)
}
```

```text
area = 3.000 m^2, error = <nil>
discharge = 2.249577 m^3/s, error = <nil>
```

This program shows an error. It tests the error with `errors.Is` and reads its fields with `errors.As`.

```go
package main

import (
	"errors"
	"fmt"

	fc "ricemath.com/fluid-channel"
)

func main() {
	_, err := fc.FlowArea(fc.NewSectionCircular(1.2), 1.7999999999999998)
	var bad *fc.InvalidInputError
	fmt.Println(errors.Is(err, fc.ErrInvalidInput), errors.Is(err, fc.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("argument %s: %s\n", bad.Name, bad.Reason)
	}
}
```

```text
true false
argument depth: must be at most the diameter of a circular section
```

The batch functions are available in the Rust library only.
Not in this language: rectangular_weir_discharge_batch, broad_crested_weir_discharge_batch, batch_kernel.

## Functions

Each function is generic over `Float` (`~float32 | ~float64`) and returns `(T, error)`. The exceptions are `StandardStepProfile`, which returns `error`, and `ProfileClass`, which returns `(Profile, error)`. Use one set of units in each call. Depth is above the invert, which is the lowest point of the section. A side slope is horizontal over vertical. The full angle of a V-notch is in radians. You give the gravity `g`, the Manning unit factor `k` (1 for SI, 1.486 for US customary units), and each roughness and weir coefficient. The library has no table of values.

Build a `Section` with `NewSectionRectangular(width)`, `NewSectionTrapezoidal(bottomWidth, sideSlope)`, `NewSectionTriangular(sideSlope)` or `NewSectionCircular(diameter)`. Build a `Barrel` with `NewBarrelCircular(diameter)` or `NewBarrelBox(span, rise)`. A `Culvert` has the fields `Barrel`, `Length`, `N` and `EntranceLoss`. A `Reach` has the fields `Discharge`, `N`, `Slope`, `K` and `G`. `Profile` has the zones `ProfileM1` and the other 11 classes.

Not in this language: abs, asin, cbrt, fromf64, hypot, isfinite, isnan, max, min, powf, sqrt, tan, tof64.

Those 13 names are helper methods of the number trait of the Rust crate. They are not functions that you call from this language.

| Function | What it does |
|---|---|
| [`FlowArea`](#flowarea) | Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water. |
| [`WettedPerimeter`](#wettedperimeter) | Tells you how much of the channel wall the water touches, when you know the shape and the depth. |
| [`TopWidth`](#topwidth) | Tells you how wide the water surface is, when you know the shape and the depth. |
| [`HydraulicRadius`](#hydraulicradius) | Tells you how well the channel shape carries water at a given depth. |
| [`CentroidDepth`](#centroiddepth) | Tells you how far below the water surface the centre of the water area lies. |
| [`FroudeNumber`](#froudenumber) | Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. |
| [`CriticalDepth`](#criticaldepth) | Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge. |
| [`ManningDischarge`](#manningdischarge) | Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness. |
| [`ChezyDischarge`](#chezydischarge) | Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag. |
| [`CriticalSlope`](#criticalslope) | Tells you the bed slope at which the water flows at the critical depth for a given discharge. |
| [`ManningRoughness`](#manningroughness) | Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope. |
| [`ChezyCoefficient`](#chezycoefficient) | Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope. |
| [`MeanBoundaryShearStress`](#meanboundaryshearstress) | Tells you the average drag force of the water on the channel wall, for each unit of wall area. |
| [`NormalDepth`](#normaldepth) | Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness. |
| [`ChezyNormalDepth`](#chezynormaldepth) | Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag. |
| [`SpecificEnergy`](#specificenergy) | Tells you how much energy the water has, as a height, when you know the depth and the discharge. |
| [`AlternateDepth`](#alternatedepth) | Tells you the second depth at which the water has the same energy. |
| [`MinimumSpecificEnergy`](#minimumspecificenergy) | Tells you the smallest energy at which a given discharge can flow in the channel. |
| [`EnergyDischarge`](#energydischarge) | Tells you how much water flows at a given depth, when the water has a given energy. |
| [`MaxDischargeAtEnergy`](#maxdischargeatenergy) | Tells you the largest discharge that a channel can pass at a given energy. |
| [`SpecificForce`](#specificforce) | Tells you how hard the water pushes, at a given depth and discharge. |
| [`SequentDepth`](#sequentdepth) | Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump. |
| [`JumpHeadLoss`](#jumpheadloss) | Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump. |
| [`FrictionSlope`](#frictionslope) | Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge. |
| [`GvfSlope`](#gvfslope) | Tells you how fast the depth of the water changes along the channel, at one place. |
| [`DirectStepLength`](#directsteplength) | Tells you how far along the channel the water goes from one depth to another depth. |
| [`ProfileClass`](#profileclass) | Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. |
| [`StandardStepDepth`](#standardstepdepth) | Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them. |
| [`StandardStepProfile`](#standardstepprofile) | Tells you the depth of the water at a list of places along the channel, when you know the depth at the start. |
| [`RectangularWeirDischarge`](#rectangularweirdischarge) | Tells you how much water flows over a rectangular weir, when you know its width and the water head. |
| [`VNotchWeirDischarge`](#vnotchweirdischarge) | Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head. |
| [`BroadCrestedWeirDischarge`](#broadcrestedweirdischarge) | Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head. |
| [`TrapezoidalWeirDischarge`](#trapezoidalweirdischarge) | Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head. |
| [`RectangularWeirHead`](#rectangularweirhead) | Tells you how high the water rises over a rectangular weir, when you know the discharge and the width. |
| [`VNotchWeirHead`](#vnotchweirhead) | Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle. |
| [`TrapezoidalWeirHead`](#trapezoidalweirhead) | Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope. |
| [`CulvertFullFlowLoss`](#culvertfullflowloss) | Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. |
| [`CulvertOutletControlHeadwater`](#culvertoutletcontrolheadwater) | Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge. |
| [`CulvertFullFlowDischarge`](#culvertfullflowdischarge) | Tells you how much water a full culvert carries, when you know how much head it loses. |
| [`CulvertOutletControlDischarge`](#culvertoutletcontroldischarge) | Tells you how much water a culvert carries, when you know the headwater level and the outlet depth. |

### `FlowArea`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `FlowArea[T Float](section Section[T], depth T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** `T` (`float64` or `float32`) and an `error`. The area of the water, in length squared.
- **Errors:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names; `fc.ErrNoValue`: the result has no finite value or no answer exists: change the inputs. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.FlowArea(section, 1.0)
fmt.Printf("%.6g %v\n", value, err)
```

```text
3 <nil>
```

- **Method:** The library uses the area formula of the shape.

### `WettedPerimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `WettedPerimeter[T Float](section Section[T], depth T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** `T` (`float64` or `float32`) and an `error`. The length of the wet wall, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.WettedPerimeter(section, 1.0)
fmt.Printf("%.6g %v\n", value, err)
```

```text
5 <nil>
```

- **Method:** The library uses the perimeter formula of the shape.

### `TopWidth`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `TopWidth[T Float](section Section[T], depth T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** `T` (`float64` or `float32`) and an `error`. The width of the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.TopWidth(section, 1.0)
fmt.Printf("%.6g %v\n", value, err)
```

```text
3 <nil>
```

- **Method:** The library uses the surface width formula of the shape.

### `HydraulicRadius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `HydraulicRadius[T Float](section Section[T], depth T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** `T` (`float64` or `float32`) and an `error`. The hydraulic radius, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.HydraulicRadius(section, 1.0)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.6 <nil>
```

- **Method:** The library divides the flow area by the wetted perimeter.

### `CentroidDepth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `CentroidDepth[T Float](section Section[T], depth T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0; for a circle at most the diameter |

- **Result:** `T` (`float64` or `float32`) and an `error`. The depth of the centre of the water area below the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.CentroidDepth(section, 1.0)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.5 <nil>
```

- **Method:** The library uses the centroid formula of the shape.

### `FroudeNumber`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `FroudeNumber[T Float](section Section[T], depth, discharge, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | volume each unit of time, 0 or more |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The Froude number, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.FroudeNumber(section, 1.0, 2.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.266063 <nil>
```

- **Method:** The library divides the speed of the water by the speed of a small wave.

### `CriticalDepth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `CriticalDepth[T Float](section Section[T], discharge, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | volume each unit of time, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The critical depth, in length units.
- **Errors:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.CriticalDepth(section, 2.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.413672 <nil>
```

- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `ManningDischarge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `ManningDischarge[T Float](section Section[T], depth, n, slope, k T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `n` | `T` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `T` | none | Bed slope. | bed slope, 0 or more |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0; 1 for SI |

- **Result:** `T` (`float64` or `float32`) and an `error`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.ManningDischarge(section, 1.0, 0.03, 0.001, 1)
fmt.Printf("%.6g %v\n", value, err)
```

```text
2.24958 <nil>
```

- **Method:** The library uses the Manning equation.

### `ChezyDischarge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `ChezyDischarge[T Float](section Section[T], depth, c, slope T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `c` | `T` | square root of length per time | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `T` | none | Bed slope. | bed slope, 0 or more |

- **Result:** `T` (`float64` or `float32`) and an `error`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.ChezyDischarge(section, 1.0, 40, 0.001)
fmt.Printf("%.6g %v\n", value, err)
```

```text
2.93939 <nil>
```

- **Method:** The library uses the Chezy equation.

### `CriticalSlope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `CriticalSlope[T Float](section Section[T], discharge, n, k, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `T` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The critical slope, a number without unit.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.CriticalSlope(section, 2.5, 0.03, 1, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.0163956 <nil>
```

- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `ManningRoughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `ManningRoughness[T Float](section Section[T], depth, discharge, slope, k T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `slope` | `T` | none | Bed slope. | no unit, above 0 |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.ManningRoughness(section, 1.0, 2.5, 0.001, 1)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.0269949 <nil>
```

- **Method:** The library turns the Manning equation around to give `n`.

### `ChezyCoefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `ChezyCoefficient[T Float](section Section[T], depth, discharge, slope T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `slope` | `T` | none | Bed slope. | no unit, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The Chezy coefficient, in square root of length per time.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.ChezyCoefficient(section, 1.0, 2.5, 0.001)
fmt.Printf("%.6g %v\n", value, err)
```

```text
34.0207 <nil>
```

- **Method:** The library turns the Chezy equation around to give the coefficient.

### `MeanBoundaryShearStress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `MeanBoundaryShearStress[T Float](section Section[T], depth, slope, density, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `slope` | `T` | none | Bed slope. | no unit, 0 or more |
| `density` | `T` | mass per volume | Density of water. | mass of water for each unit of volume, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The shear stress, in force for each unit of area.
- **Errors:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.MeanBoundaryShearStress(section, 1.0, 0.001, 1000, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
5.886 <nil>
```

- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `NormalDepth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `NormalDepth[T Float](section Section[T], discharge, n, slope, k T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `T` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `T` | none | Bed slope. | no unit, above 0 |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.NormalDepth(section, 2.5, 0.03, 0.001, 1)
fmt.Printf("%.6g %v\n", value, err)
```

```text
1.07866 <nil>
```

- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `ChezyNormalDepth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `ChezyNormalDepth[T Float](section Section[T], discharge, c, slope T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `c` | `T` | square root of length per time | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `T` | none | Bed slope. | no unit, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.ChezyNormalDepth(section, 2.5, 40, 0.001)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.883517 <nil>
```

- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `SpecificEnergy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `SpecificEnergy[T Float](section Section[T], depth, discharge, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The specific energy, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.SpecificEnergy(section, 1.0, 2.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
1.03539 <nil>
```

- **Method:** The library adds the depth and the speed head.

### `AlternateDepth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `AlternateDepth[T Float](section Section[T], depth, discharge, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The alternate depth, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.AlternateDepth(section, 1.0, 2.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.206663 <nil>
```

- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `MinimumSpecificEnergy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `MinimumSpecificEnergy[T Float](section Section[T], discharge, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The minimum specific energy, in length units.
- **Errors:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.MinimumSpecificEnergy(section, 2.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.620508 <nil>
```

- **Method:** The library finds the critical depth and gives the energy there.

### `EnergyDischarge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `EnergyDischarge[T Float](section Section[T], depth, energy, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `energy` | `T` | length | Specific energy. | above 0, and not below the depth |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.EnergyDischarge(section, 1.0, 1.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
9.39628 <nil>
```

- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `MaxDischargeAtEnergy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `MaxDischargeAtEnergy[T Float](section Section[T], energy, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `energy` | `T` | length | Specific energy. | above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The largest discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.MaxDischargeAtEnergy(section, 1.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
9.39628 <nil>
```

- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `SpecificForce`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `SpecificForce[T Float](section Section[T], depth, discharge, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The specific force, in length cubed.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.SpecificForce(section, 1.0, 2.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
1.71237 <nil>
```

- **Method:** The library adds the momentum term and the pressure term.

### `SequentDepth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `SequentDepth[T Float](section Section[T], depth, discharge, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The sequent depth, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names; `fc.ErrNoValue`: the result has no finite value or no answer exists: change the inputs. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.SequentDepth(section, 0.3, 2.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.553157 <nil>
```

- **Method:** The library finds the other depth that has the same specific force.

### `JumpHeadLoss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `JumpHeadLoss[T Float](section Section[T], depth, discharge, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The energy loss, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.JumpHeadLoss(section, 0.3, 2.5, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.0244422 <nil>
```

- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `FrictionSlope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `FrictionSlope[T Float](section Section[T], depth, discharge, n, k T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `n` | `T` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The friction slope, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.FrictionSlope(section, 1.0, 2.5, 0.03, 1)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.00123503 <nil>
```

- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `GvfSlope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `GvfSlope[T Float](section Section[T], depth, discharge, n, slope, k, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `n` | `T` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `T` | none | Bed slope. | bed slope, any finite number |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The change of depth for each unit of length, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names; `fc.ErrNoValue`: the result has no finite value or no answer exists: change the inputs. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.GvfSlope(section, 1.0, 2.5, 0.03, 0.001, 1, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
-0.000252938 <nil>
```

- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `DirectStepLength`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `DirectStepLength[T Float](section Section[T], discharge, n, slope, k, g T, depths [2]T, steps uint32) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `T` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `T` | none | Bed slope. | bed slope, any finite number |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |
| `depths` | `[2]T` | length | Start depth and end depth. | the start depth and the end depth, each above 0 |
| `steps` | `uint32` | none | Number of equal depth steps. | number of equal depth steps, an integer from 1 to 4294967295; no unit |

- **Result:** `T` (`float64` or `float32`) and an `error`. The distance along the channel, in length units.
- **Errors:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names; `fc.ErrNoValue`: the result has no finite value or no answer exists: change the inputs. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.DirectStepLength(section, 2.5, 0.03, 0.001, 1, 9.81, [2]float64{0.9, 1.0}, 10)
fmt.Printf("%.6g %v\n", value, err)
```

```text
-230.658 <nil>
```

- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `ProfileClass`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `ProfileClass[T Float](section Section[T], depth, discharge, n, slope, k, g T) (Profile, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `depth` | `T` | length | Water depth. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `T` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `T` | none | Bed slope. | bed slope, any finite number, negative for an adverse bed |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `Profile` (an `int` type) and an `error`. A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names; `fc.ErrNoValue`: the result has no finite value or no answer exists: change the inputs. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.ProfileClass(section, 1.0, 2.5, 0.03, 0.001, 1, 9.81)
fmt.Printf("%v %v\n", value, err)
```

```text
M2 <nil>
```

- **Method:** The library compares the depth with the normal depth and the critical depth.

### `StandardStepDepth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `StandardStepDepth[T Float](section Section[T], discharge, n, slope, k, g, depth, dx T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | above 0 |
| `n` | `T` | none (see the meaning) | Manning roughness. You give it. | Manning roughness, above 0 |
| `slope` | `T` | none | Bed slope. | bed slope, any finite number |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |
| `depth` | `T` | length | Water depth. | known depth, above 0 |
| `dx` | `T` | length | Distance to the next place. | distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow |

- **Result:** `T` (`float64` or `float32`) and an `error`. The depth at the new place, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names; `fc.ErrNoValue`: the result has no finite value or no answer exists: change the inputs. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
value, err := fc.StandardStepDepth(section, 2.5, 0.03, 0.001, 1, 9.81, 1.0, 50)
fmt.Printf("%.6g %v\n", value, err)
```

```text
1.01158 <nil>
```

- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `StandardStepProfile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `StandardStepProfile[T Float](section Section[T], reach Reach[T], depth T, stations, depths []T) error`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section[T]` | none | Channel shape. | Each width or diameter is above 0. A side slope is 0 or more for a trapezoid and above 0 for a triangle. |
| `reach` | `Reach[T]` | none | Reach description. | The limits of `standard_step_depth`. |
| `depth` | `T` | length | Water depth. | start depth, above 0 |
| `stations` | `[]T` | length | Places along the channel. | distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow |
| `depths` | `[]T` | length | Start depth and end depth. | a writable output list as long as `stations`; initial values are unused; output values use length units |

- **Result:** An `error` only. The function writes one depth for each station into `depths`.
- **Errors:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names; `fc.ErrOutOfRange`: the input is valid but outside the range of the method: change the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
section := fc.NewSectionRectangular(3.0)
reach := fc.Reach[float64]{Discharge: 2.5, N: 0.03, Slope: 0.001, K: 1, G: 9.81}
stations := []float64{50, 100, 150}
depths := make([]float64, len(stations))
err := fc.StandardStepProfile(section, reach, 1.0, stations, depths)
fmt.Println(depths, err)
```

```text
[1.011578503302746 1.0212402296806364 1.0293633638625754] <nil>
```

- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### `RectangularWeirDischarge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `RectangularWeirDischarge[T Float](width, head, cd, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `T` | length | Width. | above 0 |
| `head` | `T` | length | Water head above the crest. | 0 or more |
| `cd` | `T` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
value, err := fc.RectangularWeirDischarge(2, 0.5, 0.6, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
1.25284 <nil>
```

- **Method:** The library uses the weir equation with the head to the power 3/2.

### `VNotchWeirDischarge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `VNotchWeirDischarge[T Float](angle, head, cd, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `T` | radians | Full angle of the notch. | the full angle of the notch, in radians, above 0 and below pi |
| `head` | `T` | length | Water head above the crest. | 0 or more |
| `cd` | `T` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
value, err := fc.VNotchWeirDischarge(1.5708, 0.5, 0.6, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.250568 <nil>
```

- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `BroadCrestedWeirDischarge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `BroadCrestedWeirDischarge[T Float](width, head, cd, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `T` | length | Width. | above 0 |
| `head` | `T` | length | Water head above the crest. | 0 or more |
| `cd` | `T` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
value, err := fc.BroadCrestedWeirDischarge(2, 0.5, 0.6, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.723326 <nil>
```

- **Method:** The library uses the equation for critical flow over the weir crest.

### `TrapezoidalWeirDischarge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `TrapezoidalWeirDischarge[T Float](width, sideSlope, head, cd, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `T` | length | Width. | bottom width, length, above 0 |
| `sideSlope` | `T` | none | Side slope, horizontal over vertical. | horizontal over vertical, 0 or more |
| `head` | `T` | length | Water head above the crest. | 0 or more |
| `cd` | `T` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
value, err := fc.TrapezoidalWeirDischarge(2, 0.5, 0.5, 0.6, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
1.37812 <nil>
```

- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `RectangularWeirHead`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `RectangularWeirHead[T Float](width, discharge, cd, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `T` | length | Width. | above 0 |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `cd` | `T` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
value, err := fc.RectangularWeirHead(2, 0.8, 0.6, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.370766 <nil>
```

- **Method:** The library turns the rectangular weir equation around.

### `VNotchWeirHead`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `VNotchWeirHead[T Float](angle, discharge, cd, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `T` | radians | Full angle of the notch. | in radians, above 0 and below pi |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `cd` | `T` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The head, in length units.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
value, err := fc.VNotchWeirHead(1.5708, 0.8, 0.6, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.795492 <nil>
```

- **Method:** The library turns the V-notch equation around.

### `TrapezoidalWeirHead`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `TrapezoidalWeirHead[T Float](width, sideSlope, discharge, cd, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `T` | length | Width. | bottom width, length, above 0 |
| `sideSlope` | `T` | none | Side slope, horizontal over vertical. | 0 or more |
| `discharge` | `T` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `cd` | `T` | none | Weir coefficient. You give it. | weir coefficient, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
value, err := fc.TrapezoidalWeirHead(2, 0.5, 0.8, 0.6, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.354228 <nil>
```

- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `CulvertFullFlowLoss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `CulvertFullFlowLoss[T Float](c Culvert[T], q, k, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Culvert[T]` | none | Culvert description. | Barrel size above 0, `length` 0 or more, `n` above 0, `entrance_loss` 0 or more. |
| `q` | `T` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The head loss, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
culvert := fc.Culvert[float64]{Barrel: fc.NewBarrelCircular(1.2), Length: 20, N: 0.013, EntranceLoss: 0.5}
value, err := fc.CulvertFullFlowLoss(culvert, 1.0, 1, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.0729284 <nil>
```

- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `CulvertOutletControlHeadwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `CulvertOutletControlHeadwater[T Float](c Culvert[T], q, k, g, d, s T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Culvert[T]` | none | Culvert description. | Barrel size above 0, `length` 0 or more, `n` above 0, `entrance_loss` 0 or more. |
| `q` | `T` | volume per time | Volume of water that passes each unit of time. | 0 or more |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |
| `d` | `T` | length | Water depth above the outlet floor. | water depth above the outlet floor, length, 0 or more |
| `s` | `T` | none | Bed slope. | barrel slope, any finite number |

- **Result:** `T` (`float64` or `float32`) and an `error`. The headwater level, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
culvert := fc.Culvert[float64]{Barrel: fc.NewBarrelCircular(1.2), Length: 20, N: 0.013, EntranceLoss: 0.5}
value, err := fc.CulvertOutletControlHeadwater(culvert, 1.0, 1, 9.81, 0.8, 0.002)
fmt.Printf("%.6g %v\n", value, err)
```

```text
0.832928 <nil>
```

- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `CulvertFullFlowDischarge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `CulvertFullFlowDischarge[T Float](c Culvert[T], h, k, g T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Culvert[T]` | none | Culvert description. | Barrel size above 0, `length` 0 or more, `n` above 0, `entrance_loss` 0 or more. |
| `h` | `T` | length | Head loss. | head loss, length, 0 or more |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |

- **Result:** `T` (`float64` or `float32`) and an `error`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
culvert := fc.Culvert[float64]{Barrel: fc.NewBarrelCircular(1.2), Length: 20, N: 0.013, EntranceLoss: 0.5}
value, err := fc.CulvertFullFlowDischarge(culvert, 0.2, 1, 9.81)
fmt.Printf("%.6g %v\n", value, err)
```

```text
1.65602 <nil>
```

- **Method:** The library turns the full flow loss equation around.

### `CulvertOutletControlDischarge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `CulvertOutletControlDischarge[T Float](c Culvert[T], h, k, g, d, s T) (T, error)`. For single precision, use `float32` values: the generic type `T` is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Culvert[T]` | none | Culvert description. | Barrel size above 0, `length` 0 or more, `n` above 0, `entrance_loss` 0 or more. |
| `h` | `T` | length | Water level above the inlet floor. | water level above the inlet floor, length, any finite number |
| `k` | `T` | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `T` | length per time squared | Gravity. | gravity, above 0 |
| `d` | `T` | length | Water depth above the outlet floor. | 0 or more |
| `s` | `T` | none | Bed slope. | barrel slope, any finite number |

- **Result:** `T` (`float64` or `float32`) and an `error`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative. The call returns a non-nil `error`. Test it with `errors.Is`: `fc.ErrInvalidInput`: an input is not valid: correct the input that the error names. Read the argument name and the reason with `errors.As`.
- **Example:**

```go
culvert := fc.Culvert[float64]{Barrel: fc.NewBarrelCircular(1.2), Length: 20, N: 0.013, EntranceLoss: 0.5}
value, err := fc.CulvertOutletControlDischarge(culvert, 2.0, 1, 9.81, 0.8, 0.001)
fmt.Printf("%.6g %v\n", value, err)
```

```text
4.09008 <nil>
```

- **Method:** The library finds the available head and turns the loss equation around.

## Errors

There are 4 sentinels: `ErrInvalidInput`, `ErrOutOfRange`, `ErrNoValue` and `ErrNoConvergence`. There are 4 error types: `InvalidInputError` and `OutOfRangeError` (fields `Name` and `Reason`), and `NoValueError` and `NoConvergenceError` (field `Reason`). Test the category with `errors.Is`. Read the argument name and the reason with `errors.As` into a pointer to the type. The texts are:

- `invalid input <name>: <reason>`
- `out of range <name>: <reason>`
- `no value: <reason>`
- `no convergence: <reason>`

## Number types

- Each function takes `float64` or `float32` values. All values of one call have one type.
- Go computes the `float32` results in `float64` and rounds them. A `float32` result can differ in the last bits from a result of the Rust crate.
- `steps` of `DirectStepLength` is a `uint32`. `ProfileClass` returns a `Profile`, which is an `int`.
- `StandardStepProfile` takes the `stations` and the `depths` as slices of one length. It writes the result into `depths`.

## Accuracy

- The Go functions take the steps of the Rust code.
- The `math` functions of Go are not the `libm` algorithms, and Go computes the `float32` ones in `float64`.
- A Go result can differ from the Rust result in the last bits.
- The Go tests replay the reference rows of the Rust tests. Each Go result is within the tolerance of its row.
- The validation report compares 27 functions in `f64` and `f32` with 2342 rows for each type. The report measures an error in units of `epsilon * scale`. The largest value in the report is 13.3 (`centroid_depth`, `f64`).
- These checks show agreement on the reference rows only. They do not show accuracy for all inputs.

## Release notes

Newest first. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-08):** Go is in this repository. It has all 40 functions and the types `Section`, `Barrel`, `Culvert`, `Reach` and `Profile`. It has the error types `InvalidInputError`, `OutOfRangeError`, `NoValueError` and `NoConvergenceError`, with the sentinels `ErrInvalidInput`, `ErrOutOfRange`, `ErrNoValue` and `ErrNoConvergence`. Install v0.1.2 with `go get ricemath.com/fluid-channel@v0.1.2`, or build from a checkout, as the Install section shows.
- **0.1.0 (2026-12-08):** The first release of the Rust crate that the Go package follows. It has sections, critical flow, uniform flow, energy and hydraulic jump, gradually varied flow, weirs and culverts under outlet control. Roughness and weir coefficients are inputs.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).

## Technical notes

- The Go functions take the steps of the Rust code. The package has no cgo and no module dependency.
- Products that feed a sum are written `T(x*y) + z`, so no architecture fuses them into an FMA.
- The sub-package `ricemath.com/fluid-channel/cgo` (package `fluidchannelcgo`) gives Rust results through the C library. Build the C library first. [docs/go.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/go.md) describes it.
- Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.2`. The version is the version of the Rust crate. Version 0 makes no stability promise.
- The Go tests replay the reference files of the Rust tests. The function `TestDocsPageExamples` runs each example of this page and compares its output with the block after it.
- [docs/go.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/go.md) lists the Rust name of each Go function and the steps of the gate for Go.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
