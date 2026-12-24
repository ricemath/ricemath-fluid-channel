# Go library

`go/` holds a pure Go port of every function of the Rust crate, in the package `fluidchannel`.
It has no formula of its own beyond the Rust steps.

## Status

| Part | Content | State |
|---|---|---|
| 1 to 7 | Ports of all 40 functions, with fixture replays | done |
| 8 | This document, the checked example and the README line | done |
| 9 | cgo package | done |

## Use

- Module path: `ricemath.com/fluid-channel`; package `fluidchannel`.
- Go 1.24 or newer. Standard library only.
- Install from the module proxy: `go get ricemath.com/fluid-channel@latest`. See [go/README.md](../go/README.md).

Use one consistent set of units in each call. Depth is above the invert, side slope is
horizontal/vertical, and the V-notch full angle is in radians. Gravity `g` and Manning's unit
factor `k` (1 for SI, 1.486 for US customary units) are caller inputs. Roughness and discharge
coefficients are caller inputs; the library supplies no design-code factors.

## API

Every function is generic over the type set `Float` (`~float32 | ~float64`), so one function serves
`float32` and `float64`. Each returns `(T, error)`, except `StandardStepProfile`, which returns `error`
and `ProfileClass`, which returns `(Profile, error)`.

| Rust function | Go function |
|---|---|
| `froude_number` | `FroudeNumber` |
| `critical_depth` | `CriticalDepth` |
| `culvert_full_flow_loss` | `CulvertFullFlowLoss` |
| `culvert_outlet_control_headwater` | `CulvertOutletControlHeadwater` |
| `culvert_full_flow_discharge` | `CulvertFullFlowDischarge` |
| `culvert_outlet_control_discharge` | `CulvertOutletControlDischarge` |
| `specific_energy` | `SpecificEnergy` |
| `alternate_depth` | `AlternateDepth` |
| `minimum_specific_energy` | `MinimumSpecificEnergy` |
| `energy_discharge` | `EnergyDischarge` |
| `max_discharge_at_energy` | `MaxDischargeAtEnergy` |
| `friction_slope` | `FrictionSlope` |
| `gvf_slope` | `GvfSlope` |
| `direct_step_length` | `DirectStepLength` |
| `profile_class` | `ProfileClass` |
| `specific_force` | `SpecificForce` |
| `sequent_depth` | `SequentDepth` |
| `jump_head_loss` | `JumpHeadLoss` |
| `normal_depth` | `NormalDepth` |
| `chezy_normal_depth` | `ChezyNormalDepth` |
| `flow_area` | `FlowArea` |
| `wetted_perimeter` | `WettedPerimeter` |
| `top_width` | `TopWidth` |
| `hydraulic_radius` | `HydraulicRadius` |
| `centroid_depth` | `CentroidDepth` |
| `standard_step_depth` | `StandardStepDepth` |
| `standard_step_profile` | `StandardStepProfile` |
| `manning_discharge` | `ManningDischarge` |
| `chezy_discharge` | `ChezyDischarge` |
| `critical_slope` | `CriticalSlope` |
| `manning_roughness` | `ManningRoughness` |
| `chezy_coefficient` | `ChezyCoefficient` |
| `mean_boundary_shear_stress` | `MeanBoundaryShearStress` |
| `rectangular_weir_discharge` | `RectangularWeirDischarge` |
| `v_notch_weir_discharge` | `VNotchWeirDischarge` |
| `broad_crested_weir_discharge` | `BroadCrestedWeirDischarge` |
| `rectangular_weir_head` | `RectangularWeirHead` |
| `trapezoidal_weir_discharge` | `TrapezoidalWeirDischarge` |
| `trapezoidal_weir_head` | `TrapezoidalWeirHead` |
| `v_notch_weir_head` | `VNotchWeirHead` |

| Rust type or variant | Go name |
|---|---|
| `Section::Rectangular`, `Trapezoidal`, `Triangular`, `Circular` | `NewSectionRectangular`, `NewSectionTrapezoidal`, `NewSectionTriangular`, `NewSectionCircular` (type `Section`) |
| `Barrel::Circular`, `Barrel::Box` | `NewBarrelCircular`, `NewBarrelBox` (type `Barrel`) |
| `Culvert` | `Culvert` |
| `Reach` | `Reach` |
| `Profile` | `Profile` (`ProfileM1` and the other zones) |
| `Error::InvalidInput` | `InvalidInputError`, sentinel `ErrInvalidInput` |
| `Error::OutOfRange` | `OutOfRangeError`, sentinel `ErrOutOfRange` |
| `Error::NoValue` | `NoValueError`, sentinel `ErrNoValue` |
| `Error::NoConvergence` | `NoConvergenceError`, sentinel `ErrNoConvergence` |

## Errors

There are 4 sentinels (`ErrInvalidInput`, `ErrOutOfRange`, `ErrNoValue`, `ErrNoConvergence`) and
4 error types. Test the category with `errors.Is(err, fluidchannel.ErrInvalidInput)`. Read the
argument name and the reason with `errors.As` into a pointer to the type. The texts are those of the
Rust `Display`:

- `invalid input <name>: <reason>`
- `out of range <name>: <reason>`
- `no value: <reason>`
- `no convergence: <reason>`

## Results and bits

The Go functions take the steps of the Rust code. The transcendental functions of Go's `math` are
not the libm algorithms, and Go computes the `float32` ones in `float64`. A Go result can differ from
the Rust result in the last bits: Go results are within the tolerance of each fixture row, the same
bounds as the Rust tests, and are not bit-identical to the Rust results. Products that feed a sum are
written `T(x*y) + z`, so no architecture fuses them into an FMA.

## Tests

The Go tests replay the fixture files `tests/fixtures/values.tsv` and `values_f32.tsv`, and the
other fixture files of the Rust tests. From the repository root, the Go steps of `tools/gate.sh` are:

```sh
cd go
gofumpt -l .
goimports -l .
go vet ./...
staticcheck ./...
golangci-lint run ./...        # uses go/.golangci.yml
go test -race -count=1 ./...
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...   # big-endian
```

## Example

The code below is marked in `go/example_test.go`; `go test` keeps it and its output equal to this
document. The first part is `ExampleCulvertFullFlowLoss`, the second is `Example_errors`.

```go
culvert := fc.Culvert[float64]{Barrel: fc.NewBarrelCircular(1.2), Length: 0, N: 0.013, EntranceLoss: 0.5}
loss, err := fc.CulvertFullFlowLoss(culvert, 0, 1, 9.80665)
fmt.Printf("loss = %.10g m, error = %v\n", loss, err)

```

```go
_, err := fc.FlowArea(fc.NewSectionCircular(1.2), 1.7999999999999998)
var bad *fc.InvalidInputError
fmt.Println(errors.Is(err, fc.ErrInvalidInput), errors.Is(err, fc.ErrNoValue))
if errors.As(err, &bad) {
	fmt.Printf("argument %s: %s\n", bad.Name, bad.Reason)
}

```

<!-- expected output of go/example_test.go -->
```text
loss = 0 m, error = <nil>
true false
argument depth: must be at most the diameter of a circular section
```

## Numbers with an uncertainty

Each function has a second form that takes numbers with a standard deviation. The plain calls above
do not change: they keep their signatures, result bits and error messages. The two calls side by side,
for a rectangular section of width 3 m:

```go
plain, _ := fc.FlowArea(fc.NewSectionRectangular(3.0), 0.5)
u := fc.FlowAreaU(
	fc.SectionU[float64]{Kind: fc.SectionRectangular, Width: fc.Measured[float64]{Value: 3.0, StdDev: 0.03}},
	fc.Measured[float64]{Value: 0.5, StdDev: 0.01},
)
fmt.Println(plain == u.Value, u.StdDev > 0, u.Err)
```

The `U` form takes one `Measured` number for each plain input, in the same order, and returns a
`Result` with the value (the bits of the plain result), the standard deviation, a `Warning` and an
`Err`. The `Propagate` form takes the plain numbers, a slice of standard deviations and an optional
correlation matrix, and also returns the full gradient. A warning `near_limit` leaves `Err` nil;
a jump or an infinite slope gives an `*UnavailableError` that `errors.As` can read. The covered
functions are those marked in scope in `docs/uncertainty-scope.md`.

## cgo package

Import `ricemath.com/fluid-channel/cgo` as `fluidchannelcgo` for Rust results through the C library. Build first: `cargo build --release -p ricemath-fluid-channel-capi`; then `cd go && CGO_ENABLED=1 go test -race ./cgo/`. The 27 C functions have float64 and `F32` calls, with pure Go input and error types and a separate error record per call. These typed function values should not be reassigned. With cgo disabled only documentation builds; package docs list the 13 pure Go only functions. Choose pure Go by default for all 40 functions and no Rust/C build; choose cgo for exact Rust result bits with static C linkage (`dl`, `pthread`, `m` on Linux).

One run on Intel(R) Xeon(R) CPU @ 2.80GHz, `GOMAXPROCS=2`, first good fixture rows, parsing and setup excluded. Reproduce: `cd go && go test -run '^$' -bench . ./cgo/`. Timing varies with CPU load and inputs.

| Benchmark | ns/op |
|---|---:|
| BenchmarkCulvertFullFlowLossGo | 325.5 |
| BenchmarkCulvertFullFlowLossCgo | 490.4 |
| BenchmarkManningDischargeGo | 130.0 |
| BenchmarkManningDischargeCgo | 481.2 |
