package fluidchannel

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func TestShapesReplayF64(t *testing.T) { shapesReplay[float64](t, 1e-13) }
func TestShapesReplayF32(t *testing.T) { shapesReplay[float32](t, 2e-5) }

// shapesReplay applies the Rust rule: relative error at most rel against tests/data/shapes.tsv.
func shapesReplay[T Float](t *testing.T, rel float64) {
	data, err := os.ReadFile(repoPath(t, "tests/data/shapes.tsv"))
	require(t, err == nil, err)
	count := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
			continue
		}
		f := strings.Split(line, "\t")
		a := func(i int) T {
			if f[i] == "-" {
				return 0
			}
			return fromF64[T](must(strconv.ParseFloat(f[i], 64)))
		}
		got, e := shapesCall(t, f[0], a)
		require(t, e == nil, line, e)
		o := must(strconv.ParseFloat(f[10], 64))
		require(t, math.Abs(float64(got)-o) <= rel*math.Abs(o), line, got)
		count++
	}
	require(t, count == 40, "row count", count)
}

// shapesCall calls the named function with the table columns a(1) to a(9).
func shapesCall[T Float](t *testing.T, name string, a func(int) T) (T, error) {
	c := Compound[T]{a(1), a(2), a(3), a(4), a(5)}
	var got T
	var e error
	switch name {
	case "parabola_area":
		got, e = ParabolaArea(a(1), a(2))
	case "parabola_wetted_perimeter":
		got, e = ParabolaWettedPerimeter(a(1), a(2))
	case "parabola_top_width":
		got, e = ParabolaTopWidth(a(1), a(2))
	case "parabola_hydraulic_radius":
		got, e = ParabolaHydraulicRadius(a(1), a(2))
	case "compound_flow_area":
		got, e = CompoundFlowArea(c, a(6))
	case "compound_wetted_perimeter":
		got, e = CompoundWettedPerimeter(c, a(6))
	case "compound_top_width":
		got, e = CompoundTopWidth(c, a(6))
	case "compound_hydraulic_radius":
		got, e = CompoundHydraulicRadius(c, a(6))
	case "compound_conveyance_dcm":
		got, e = CompoundConveyanceDCM(c, a(6), a(7), a(8), a(9))
	case "compound_conveyance_scm":
		got, e = CompoundConveyanceSCM(c, a(6), a(7), a(8), a(9))
	default:
		t.Fatalf("unknown function %s", name)
	}
	return got, e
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
