# fluidchannel

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-channel.svg)](https://pkg.go.dev/ricemath.com/fluid-channel)

This package calculates open-channel hydraulics: section geometry, Manning and Chezy flow, critical and normal depth, specific energy, gradually varied flow, the hydraulic jump, culverts and weirs. It is a port of the Rust crate `ricemath-fluid-channel` of the same repository.

## Install

```text
go get ricemath.com/fluid-channel@latest
```

The module needs the Go version of the `go` line of `go.mod` (Go 1.24) or later. It has no cgo and needs no other module.

## Example

```go
package main

import (
	"fmt"

	fc "ricemath.com/fluid-channel"
)

func main() {
	culvert := fc.Culvert[float64]{Barrel: fc.NewBarrelCircular(1.2), Length: 0, N: 0.013, EntranceLoss: 0.5}
	loss, err := fc.CulvertFullFlowLoss(culvert, 0, 1, 9.80665)
	fmt.Printf("loss = %.10g m, error = %v\n", loss, err)
}
```

Output:

```text
loss = 0 m, error = <nil>
```

## Functions

Each function is generic over `Float` (`~float32 | ~float64`) and returns `(T, error)`. The exceptions are `StandardStepProfile`, which returns `error`, and `ProfileClass`, which returns `(Profile, error)`.

| Name | Purpose |
|---|---|
| `FlowArea` | Flow area of a section at a depth. |
| `WettedPerimeter` | Wetted perimeter of a section at a depth. |
| `TopWidth` | Top width of a section at a depth. |
| `HydraulicRadius` | Hydraulic radius of a section at a depth. |
| `CentroidDepth` | Depth of the centroid of the flow area. |
| `ManningDischarge` | Discharge from the Manning equation. |
| `ChezyDischarge` | Discharge from the Chezy equation. |
| `NormalDepth` | Normal depth from the Manning equation. |
| `ChezyNormalDepth` | Normal depth from the Chezy equation. |
| `CriticalSlope` | Slope at which the normal depth is the critical depth. |
| `ManningRoughness` | Manning roughness from flow data. |
| `ChezyCoefficient` | Chezy coefficient from flow data. |
| `MeanBoundaryShearStress` | Mean shear stress on the boundary. |
| `FroudeNumber` | Froude number of a flow. |
| `CriticalDepth` | Critical depth for a discharge. |
| `SpecificEnergy` | Specific energy at a depth. |
| `AlternateDepth` | Alternate depth with the same specific energy. |
| `MinimumSpecificEnergy` | Minimum specific energy for a discharge. |
| `EnergyDischarge` | Discharge for a depth and a specific energy. |
| `MaxDischargeAtEnergy` | Largest discharge at a specific energy. |
| `FrictionSlope` | Friction slope at a depth. |
| `GvfSlope` | Water surface slope of gradually varied flow. |
| `DirectStepLength` | Reach length between two depths by the direct step method. |
| `ProfileClass` | Class of the water surface profile (`Profile`). |
| `StandardStepDepth` | Depth at the next station by the standard step method. |
| `StandardStepProfile` | Water surface profile by the standard step method. |
| `SpecificForce` | Specific force at a depth. |
| `SequentDepth` | Sequent depth of a hydraulic jump. |
| `JumpHeadLoss` | Head loss of a hydraulic jump. |
| `CulvertFullFlowLoss` | Head loss of a culvert that flows full. |
| `CulvertOutletControlHeadwater` | Headwater of a culvert with outlet control. |
| `CulvertFullFlowDischarge` | Discharge of a culvert that flows full. |
| `CulvertOutletControlDischarge` | Discharge of a culvert with outlet control. |
| `RectangularWeirDischarge` | Discharge of a rectangular weir. |
| `RectangularWeirHead` | Head on a rectangular weir. |
| `VNotchWeirDischarge` | Discharge of a V-notch weir. |
| `VNotchWeirHead` | Head on a V-notch weir. |
| `BroadCrestedWeirDischarge` | Discharge of a broad-crested weir. |
| `TrapezoidalWeirDischarge` | Discharge of a trapezoidal weir. |
| `TrapezoidalWeirHead` | Head on a trapezoidal weir. |
| `Section` | Section type: `NewSectionRectangular`, `NewSectionTrapezoidal`, `NewSectionTriangular`, `NewSectionCircular`. |
| `Barrel` | Culvert barrel type: `NewBarrelCircular`, `NewBarrelBox`. |
| `Culvert` | Culvert description. |
| `Reach` | Reach description for the standard step method. |
| `Profile` | Profile zone (`ProfileM1` and the other zones). |

## Errors

There are 4 sentinels: `ErrInvalidInput`, `ErrOutOfRange`, `ErrNoValue` and `ErrNoConvergence`. There are 4 error types: `InvalidInputError`, `OutOfRangeError`, `NoValueError` and `NoConvergenceError`. Test the category with `errors.Is`. Read the argument name and the reason with `errors.As`. The texts are those of the Rust `Display`.

## Accuracy

- The Go functions take the steps of the Rust code.
- The `math` functions of Go are not the `libm` algorithms, and Go computes the `float32` ones in `float64`.
- A Go result can differ from the Rust result in the last bits.
- Go results are within the tolerance of each fixture row. The tests replay the fixture files of the Rust tests.
- This shows agreement on the fixture rows only. It does not show accuracy for all inputs.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version 0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/fluid-channel
- https://github.com/ricemath/ricemath-fluid-channel/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
