package fluidchannel

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func TestShapesReplayF64(t *testing.T) { shapesReplay[float64](t, 1e-13) }
func TestShapesReplayF32(t *testing.T) { shapesReplay[float32](t, 2e-5) }

// shapesReplay applies the Rust rule: relative error at most rel against tests/data/shapes.tsv.
func shapesReplay[T Float](t *testing.T, rel float64) {
	tableReplay(t, "tests/data/shapes.tsv", 40, 10, rel, func(f []string) (T, error) {
		return shapesCall(t, f[0], func(i int) T {
			v, _ := opt(f[i])
			return fromF64[T](v)
		})
	})
}

// tableReplay checks each row of a Rust table: column oracle holds the value of call.
func tableReplay[T Float](t *testing.T, file string, rows, oracle int, rel float64, call func([]string) (T, error)) {
	data, err := os.ReadFile(repoPath(t, file))
	require(t, err == nil, err)
	count := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
			continue
		}
		f := strings.Split(line, "\t")
		got, e := call(f)
		require(t, e == nil, line, e)
		o := num(f[oracle])
		require(t, math.Abs(float64(got)-o) <= rel*math.Abs(o), line, got)
		count++
	}
	require(t, count == rows, "row count", count)
}

// shapesCall calls the named function with the table columns a(1) to a(9).
func shapesCall[T Float](t *testing.T, name string, a func(int) T) (T, error) {
	c := Compound[T]{a(1), a(2), a(3), a(4), a(5)}
	switch name {
	case "parabola_area":
		return ParabolaArea(a(1), a(2))
	case "parabola_wetted_perimeter":
		return ParabolaWettedPerimeter(a(1), a(2))
	case "parabola_top_width":
		return ParabolaTopWidth(a(1), a(2))
	case "parabola_hydraulic_radius":
		return ParabolaHydraulicRadius(a(1), a(2))
	case "compound_flow_area":
		return CompoundFlowArea(c, a(6))
	case "compound_wetted_perimeter":
		return CompoundWettedPerimeter(c, a(6))
	case "compound_top_width":
		return CompoundTopWidth(c, a(6))
	case "compound_hydraulic_radius":
		return CompoundHydraulicRadius(c, a(6))
	case "compound_conveyance_dcm":
		return CompoundConveyanceDCM(c, a(6), a(7), a(8), a(9))
	case "compound_conveyance_scm":
		return CompoundConveyanceSCM(c, a(6), a(7), a(8), a(9))
	default:
		t.Fatalf("unknown function %s", name)
	}
	return 0, nil
}

func TestShapesErrors(t *testing.T) {
	c := Compound[float64]{4, 0, 1, 10, 6}
	_, e := ParabolaArea(0.0, 1.0)
	var invalid *InvalidInputError
	require(t, errors.As(e, &invalid) && invalid.Name == "c", e)
	_, e = ParabolaArea(1.0, -1.0)
	require(t, e != nil, e)
	_, e = CompoundHydraulicRadius(c, 0)
	require(t, e != nil, e)
	_, e = CompoundConveyanceSCM(c, 1.5, 0, 0.06, 1)
	require(t, e != nil, e)
	v := must(CompoundFlowArea(c, 1.5))
	require(t, v == 14, v)
}
