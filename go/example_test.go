package fluidchannel_test

import (
	"errors"
	"fmt"

	fc "github.com/ricemath/ricemath-fluid-channel-rust/go"
)

func ExampleCulvertFullFlowLoss() {
	// docs:start
	culvert := fc.Culvert[float64]{Barrel: fc.NewBarrelCircular(1.2), Length: 0, N: 0.013, EntranceLoss: 0.5}
	loss, err := fc.CulvertFullFlowLoss(culvert, 0, 1, 9.80665)
	fmt.Printf("loss = %.10g m, error = %v\n", loss, err)
	// docs:end

	// Output:
	// loss = 0 m, error = <nil>
}

func ExampleFlowArea() {
	area, err := fc.FlowArea(fc.NewSectionRectangular(3.0), 1e-9)
	fmt.Printf("area = %.10g m2, error = %v\n", area, err)
	// Output:
	// area = 3e-09 m2, error = <nil>
}

func ExampleFroudeNumber() {
	fr, err := fc.FroudeNumber(fc.NewSectionRectangular(3.0), 0.01, 0, 9.80665)
	fmt.Printf("Froude = %.10g, error = %v\n", fr, err)
	// Output:
	// Froude = 0, error = <nil>
}

func ExampleSpecificEnergy() {
	e, err := fc.SpecificEnergy(fc.NewSectionRectangular(3.0), 0.0001, 0, 9.80665)
	fmt.Printf("energy = %.10g m, error = %v\n", e, err)
	// Output:
	// energy = 0.0001 m, error = <nil>
}

func Example_errors() {
	// docs:start
	_, err := fc.FlowArea(fc.NewSectionCircular(1.2), 1.7999999999999998)
	var bad *fc.InvalidInputError
	fmt.Println(errors.Is(err, fc.ErrInvalidInput), errors.Is(err, fc.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("argument %s: %s\n", bad.Name, bad.Reason)
	}
	// docs:end

	// Output:
	// true false
	// argument depth: must be at most the diameter of a circular section
}
