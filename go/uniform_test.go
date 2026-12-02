package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

type uniformCase[T Float] struct {
	name                string
	rows, errors, xrows int
	call                func(string, []T) (T, error)
}

func uniformCases[T Float]() []uniformCase[T] {
	return []uniformCase[T]{
		{"manning_discharge", 131, 26, 0, func(v string, a []T) (T, error) {
			return ManningDischarge(fixtureSection[T](v), a[0], a[1], a[2], a[3])
		}},
		{"chezy_discharge", 127, 22, 0, func(v string, a []T) (T, error) { return ChezyDischarge(fixtureSection[T](v), a[0], a[1], a[2]) }},
		{"critical_slope", 55, 27, 0, func(v string, a []T) (T, error) { return CriticalSlope(fixtureSection[T](v), a[0], a[1], a[2], a[3]) }},
		{"manning_roughness", 37, 29, 8, func(v string, a []T) (T, error) {
			return ManningRoughness(fixtureSection[T](v), a[0], a[1], a[2], a[3])
		}},
		{"chezy_coefficient", 33, 25, 8, func(v string, a []T) (T, error) { return ChezyCoefficient(fixtureSection[T](v), a[0], a[1], a[2]) }},
		{"mean_boundary_shear_stress", 37, 28, 9, func(v string, a []T) (T, error) {
			return MeanBoundaryShearStress(fixtureSection[T](v), a[0], a[1], a[2], a[3])
		}},
	}
}

// Given both oracle types, when all uniform functions run, then O, X, P and error names match.
func TestManningDischargeChezyDischargeCriticalSlopeManningRoughnessChezyCoefficientMeanBoundaryShearStressReplay(t *testing.T) {
	uniformReplay[float64](t)
	uniformReplay[float32](t)
}

func uniformReplay[T Float](t *testing.T) {
	for i, c := range uniformCases[T]() {
		file := fixtureFile[T]()
		if i >= 3 {
			file = "../tests/data/uniform_inverse" + choose(is32[T](), "_f32", "") + ".tsv"
		}
		r := replay(t, file, c.name, c.call, func(v string, a []T, y T, k float64) {
			if i >= 3 {
				uniformInverseProperty(t, i, v, a, y, k)
			}
		})
		t.Logf("%s %s: %+v", file, c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.errors, "uniform counts", c.name, r)
		if i >= 3 {
			require(t, r.XRows == c.xrows, "inverse X coverage", r)
		}
	}
}

func uniformInverseProperty[T Float](t *testing.T, i int, v string, a []T, y T, k float64) {
	s := fixtureSection[T](v)
	switch i {
	case 3:
		require(t, closeTo(must(ManningDischarge(s, a[0], y, a[2], a[3])), a[1], 64), "Manning inverse", v, a)
	case 4:
		require(t, closeTo(must(ChezyDischarge(s, a[0], y, a[2])), a[1], 64), "Chezy inverse", v, a)
	default:
		for j := 1; j < 4; j++ {
			doubled := append([]T(nil), a...)
			doubled[j] *= 2
			twice := must(uniformCases[T]()[i].call(v, doubled))
			require(t, closeTo(twice, 2*y, 2*k), "shear scaling", v, a, j)
		}
	}
}

func TestManningDischargeRisesWithDepthAndSlope(t *testing.T) {
	for _, s := range []Section[float64]{NewSectionRectangular(3.0), NewSectionTrapezoidal(2.0, 1.5)} {
		depths, slopes := []float64{0.1, 0.5, 1, 2, 5}, []float64{1e-4, 1e-3, 1e-2}
		for _, slope := range slopes {
			previous := 0.0
			for _, depth := range depths {
				q := must(ManningDischarge(s, depth, 0.013, slope, 1))
				require(t, q > previous, "depth monotonicity", s, depth, slope)
				previous = q
			}
		}
		for _, depth := range depths {
			previous := 0.0
			for _, slope := range slopes {
				q := must(ManningDischarge(s, depth, 0.013, slope, 1))
				require(t, q > previous, "slope monotonicity", s, depth, slope)
				previous = q
			}
		}
	}
}

func TestManningDischargeScalesWithKAndN(t *testing.T) {
	for _, c := range []struct {
		s              Section[float64]
		y, n, slope, k float64
	}{
		{NewSectionRectangular(3.0), 1, 0.013, 1e-3, 1},
		{NewSectionTrapezoidal(2.0, 1.5), 0.5, 0.02, 1e-2, 1.486},
	} {
		q := must(ManningDischarge(c.s, c.y, c.n, c.slope, c.k))
		require(t, closeTo(must(ManningDischarge(c.s, c.y, c.n, c.slope, 2*c.k)), 2*q, 4), "k scaling")
		require(t, closeTo(must(ManningDischarge(c.s, c.y, 2*c.n, c.slope, c.k)), q/2, 4), "n scaling")
	}
}

func TestChezyDischargeMatchesManningOnCircle(t *testing.T) {
	s := NewSectionCircular(1.2)
	for _, y := range []float64{0.1, 0.6, 1.1} {
		r := must(HydraulicRadius(s, y))
		c := math.Sqrt(math.Cbrt(r)) / 0.013
		require(t, closeTo(must(ChezyDischarge(s, y, c, 1e-3)), must(ManningDischarge(s, y, 0.013, 1e-3, 1)), 512), "Chezy equivalence", y)
	}
}

func TestManningDischargeAtCriticalSlope(t *testing.T) {
	for _, s := range []Section[float64]{NewSectionRectangular(3.0), NewSectionTrapezoidal(2.0, 1.5), NewSectionTriangular(0.75), NewSectionCircular(1.2)} {
		for _, q := range []float64{0.1, 2} {
			slope := must(CriticalSlope(s, q, 0.013, 1, 9.80665))
			y := must(CriticalDepth(s, q, 9.80665))
			require(t, closeTo(must(ManningDischarge(s, y, 0.013, slope, 1)), q, 4096), "critical slope balance", s, q)
		}
	}
}

// Given several invalid inputs, when Manning runs, then errors.As exposes the first Rust field.
func TestManningDischargeValidationOrder(t *testing.T) {
	for _, c := range []struct {
		s              Section[float64]
		y, n, slope, k float64
		name           string
	}{
		{NewSectionRectangular(-1.0), math.NaN(), 0, -1, 0, "width"},
		{NewSectionCircular(1.2), 1.3, 0, -1, 0, "depth"},
		{NewSectionRectangular(3.0), 0, 0, -1, 0, "depth"},
		{NewSectionRectangular(3.0), 1, 0, -1, 0, "n"},
		{NewSectionRectangular(3.0), 1, 1, -1, 0, "slope"},
		{NewSectionRectangular(3.0), 1, 1, 0, 0, "k"},
		{NewSectionRectangular(3.0), 1, 1, 0, math.NaN(), "k"},
	} {
		_, err := ManningDischarge(c.s, c.y, c.n, c.slope, c.k)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, "validation order", c.name, err)
	}
	_, err := ChezyDischarge(NewSectionRectangular(3.0), 0.5, 50, -1e-3)
	require(t, isError("InvalidInput:slope", err), "Chezy slope")
}

func TestManningDischargeChezyDischargeCriticalSlopeF32MatchesF64(t *testing.T) {
	a32 := []float32{0.6, 0.02, 1e-3, 1}
	for _, v := range []string{"rect/3", "circ/1.2000000476837158"} {
		for i, c := range uniformCases[float32]()[:3] {
			a := a32
			if i == 1 {
				a = []float32{0.6, 50, 1e-3}
			}
			if i == 2 {
				a = []float32{0.4, 0.02, 1, 9.81}
			}
			wide := make([]float64, len(a))
			for j, x := range a {
				wide[j] = float64(x)
			}
			narrow, full := must(c.call(v, a)), must(uniformCases[float64]()[i].call(v, wide))
			require(t, closeTo(float64(narrow), full, 64*eps[float32]()/eps[float64]()), "uniform f32/f64", c.name, v)
		}
	}
}
