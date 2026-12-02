package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

type sectionFn[T Float] func(Section[T], T) (T, error)

func sectionFunctions[T Float]() []sectionFn[T] {
	return []sectionFn[T]{FlowArea[T], WettedPerimeter[T], TopWidth[T], HydraulicRadius[T], CentroidDepth[T]}
}

func fixtureSection[T Float](v string) Section[T] {
	kind, d := section[T](v)
	switch kind {
	case "rect":
		return NewSectionRectangular(d[0])
	case "trap":
		return NewSectionTrapezoidal(d[0], d[1])
	case "tri":
		return NewSectionTriangular(d[0])
	case "circ":
		return NewSectionCircular(d[0])
	default:
		panic("not a channel section: " + v)
	}
}

// Given both fixture tables, replay every geometry row through routes O, X and P.
func TestSectionReplayF64(t *testing.T) { sectionReplay[float64](t) }
func TestSectionReplayF32(t *testing.T) { sectionReplay[float32](t) }
func sectionReplay[T Float](t *testing.T) {
	for i, name := range []string{"flow_area", "wetted_perimeter", "top_width", "hydraulic_radius", "centroid_depth"} {
		t.Run(name, func(t *testing.T) {
			r := replay(t, fixtureFile[T](), name, func(v string, a []T) (T, error) {
				return sectionFunctions[T]()[i](fixtureSection[T](v), a[0])
			})
			t.Logf("%s %s: %+v", fixtureFile[T](), name, r)
			require(t, r.Rows == 79 && r.ErrorRows == 17, "replay counts", r)
		})
	}
}

func TestSectionTrapezoidIsRectanglePlusTriangle(t *testing.T) {
	b, z, y := 2.5, 1.25, 0.8
	trap, rect, tri := NewSectionTrapezoidal(b, z), NewSectionRectangular(b), NewSectionTriangular(z)
	flat := NewSectionTrapezoidal(b, 0)
	require(t, must(FlowArea(flat, y)) == must(FlowArea(rect, y)), "flat area")
	require(t, must(WettedPerimeter(flat, y)) == must(WettedPerimeter(rect, y)), "flat perimeter")
	a := must(FlowArea(trap, y))
	require(t, closeTo(a, must(FlowArea(rect, y))+must(FlowArea(tri, y)), 4), "area parts")
	m := a * must(CentroidDepth(trap, y))
	mr := must(FlowArea(rect, y)) * must(CentroidDepth(rect, y))
	mt := must(FlowArea(tri, y)) * must(CentroidDepth(tri, y))
	require(t, closeTo(m, mr+mt, 8), "moment parts")
}

func TestSectionCircleHalvesAreComplements(t *testing.T) {
	d := 1.25
	s := NewSectionCircular(d)
	for _, y := range []float64{1.0 / 1048576, 0.0625, 0.375, 0.5625} {
		require(t, closeTo(must(FlowArea(s, y))+must(FlowArea(s, d-y)), must(FlowArea(s, d)), 8), "area complement", y)
		require(t, closeTo(must(WettedPerimeter(s, y))+must(WettedPerimeter(s, d-y)), math.Pi*d, 8), "perimeter complement", y)
		require(t, closeTo(must(TopWidth(s, y)), must(TopWidth(s, d-y)), 4), "top complement", y)
	}
}

func TestSectionScaling(t *testing.T) {
	for _, pair := range [][2]Section[float64]{
		{NewSectionCircular(0.75), NewSectionCircular(3.0)},
		{NewSectionTrapezoidal(0.75, 0.5), NewSectionTrapezoidal(3.0, 0.5)},
	} {
		for i, f := range sectionFunctions[float64]() {
			factor := choose(i == 0, 16.0, 4.0)
			require(t, closeTo(must(f(pair[1], 1.2)), factor*must(f(pair[0], 0.3)), 4), "scaling", i)
		}
	}
}

func TestSectionF32AgreesWithF64(t *testing.T) {
	for _, y := range []float32{1e-6, 1e-3, 0.2, 0.9} {
		for i, f := range sectionFunctions[float32]() {
			a := must(f(NewSectionCircular(float32(1.2)), y))
			b := must(sectionFunctions[float64]()[i](NewSectionCircular(float64(float32(1.2))), float64(y)))
			require(t, within(math.Abs(float64(a)-b), 64*eps[float32]()*b), "precision agreement", i, y)
		}
	}
}

func TestSectionSeriesMeetTheClosedFormsAtOne(t *testing.T) {
	s, c := math.Sin(1), math.Cos(1)
	g := 1 - s*c
	f := 2.0/3*s*s*s - c*g
	require(t, closeTo(sectionSeries[float64](sectionGSeries[:], 1), g, 8), "area series")
	require(t, closeTo(sectionSeries[float64](sectionFSeries[:], 1), f, 32), "moment series")
}

func TestSectionFullAndHalfCircle(t *testing.T) {
	full := must(sectionGeometry(NewSectionCircular(2.0), 2))
	require(t, math.Abs(full.area-math.Pi) <= 4*eps[float64](), "full area")
	require(t, math.Float64bits(full.topWidth) == 0, "full top width")
	half := must(sectionGeometry(NewSectionCircular(float32(2)), 1))
	require(t, abs(half.topWidth-2) <= 4*epsilon[float32](), "half top width")
	require(t, abs(half.firstMoment-float32(2.0/3)) <= 8*epsilon[float32](), "half moment")
}

// Given invalid dimensions and depths together, every API reports the first Rust check.
func TestSectionChecksInOrder(t *testing.T) {
	for _, tc := range []struct {
		s    Section[float64]
		y    float64
		name string
	}{
		{NewSectionRectangular(0.0), math.NaN(), "width"},
		{NewSectionTrapezoidal(0.0, -1), math.NaN(), "bottom_width"},
		{NewSectionTrapezoidal(1.0, -1), 1, "side_slope"},
		{NewSectionTriangular(0.0), math.NaN(), "side_slope"},
		{NewSectionCircular(math.Inf(1)), math.NaN(), "diameter"},
		{NewSectionCircular(1.0), 1.5, "depth"},
		{NewSectionRectangular(1.0), math.NaN(), "depth"},
		{NewSectionRectangular(1.0), 0, "depth"},
		{Section[float64]{Kind: 255}, 1, "section"},
	} {
		for i, f := range sectionFunctions[float64]() {
			_, err := f(tc.s, tc.y)
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == tc.name, "check order", i, tc, err)
		}
	}
	_, err := FlowArea(NewSectionCircular(float32(1)), float32(1.5))
	require(t, isError("InvalidInput:depth", err), "float32 depth check", err)
}

func TestSectionNonfiniteResults(t *testing.T) {
	for i, f := range sectionFunctions[float64]() {
		_, err := f(NewSectionRectangular(math.MaxFloat64), math.MaxFloat64)
		if i == 2 {
			require(t, err == nil, "finite top width", err)
		} else {
			var noValue *NoValueError
			require(t, errors.As(err, &noValue), "nonfinite result", i, err)
		}
	}
}
