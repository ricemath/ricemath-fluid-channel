package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

// Given the fixture tables, when both functions run, then O, X, P and error rows agree.
func TestCriticalDepthFroudeNumberReplayF64(t *testing.T) { criticalReplay[float64](t) }
func TestCriticalDepthFroudeNumberReplayF32(t *testing.T) { criticalReplay[float32](t) }
func criticalReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name         string
		rows, errors int
	}{
		{"froude_number", 146, 22}, {"critical_depth", 75, 19},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay(t, fixtureFile[T](), tc.name, func(v string, a []T) (T, error) {
				s := fixtureSection[T](v)
				if tc.name == "froude_number" {
					return FroudeNumber(s, a[0], a[1], a[2])
				}
				return CriticalDepth(s, a[0], a[1])
			})
			t.Logf("%s %s: %+v", fixtureFile[T](), tc.name, r)
			require(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, "replay counts", r)
		})
	}
}

func TestCriticalDepthFlowBalance(t *testing.T) {
	g := 9.80665
	for _, s := range []Section[float64]{NewSectionRectangular(3.0), NewSectionTrapezoidal(2.0, 1.5), NewSectionTriangular(0.75), NewSectionCircular(1.2)} {
		for _, q := range []float64{1e-3, 0.4, 2} {
			yc := must(CriticalDepth(s, q, g))
			a, w := must(FlowArea(s, yc)), must(TopWidth(s, yc))
			require(t, closeTo(q*q*w, g*a*a*a, 1024), "critical balance", s, q)
			require(t, must(FroudeNumber(s, 0.9*yc, q, g)) > 1, "supercritical", s, q)
			require(t, must(FroudeNumber(s, 1.1*yc, q, g)) < 1, "subcritical", s, q)
		}
	}
}

func TestCriticalDepthOrder(t *testing.T) {
	s := NewSectionCircular(float32(0.6))
	low := must(CriticalDepth(s, 0.01, 9.81))
	high := must(CriticalDepth(s, 0.1, 9.81))
	moon := must(CriticalDepth(s, 0.01, 1.62))
	require(t, low < high && low < moon, "critical depth order", low, high, moon)
}

func TestFroudeNumberIsOneAtTheCriticalDepth(t *testing.T) {
	for _, s := range []Section[float64]{NewSectionTrapezoidal(2.0, 1.5), NewSectionCircular(1.2), NewSectionTriangular(0.75)} {
		for _, q := range []float64{1e-3, 0.5, 3} {
			yc := must(CriticalDepth(s, q, 9.80665))
			fr := must(FroudeNumber(s, yc, q, 9.80665))
			require(t, abs(fr-1) <= 1e-12, "critical Froude number", s, q, fr)
		}
	}
}

// Given several invalid inputs, when evaluated, then errors.As exposes the first Rust check.
func TestCriticalDepthFroudeNumberChecksInOrder(t *testing.T) {
	criticalChecks[float64](t)
	criticalChecks[float32](t)
}

func criticalChecks[T Float](t *testing.T) {
	for _, tc := range []struct {
		s        Section[T]
		y, q, g  T
		name     string
		critical bool
	}{
		{NewSectionTriangular(fromF64[T](math.NaN())), 1, -1, 0, "side_slope", true},
		{NewSectionCircular(T(-1)), 0, 0, 0, "diameter", true},
		{NewSectionCircular(T(1)), 1, 0, 9.8, "discharge", true},
		{NewSectionRectangular(T(1)), 1, 1, 0, "g", true},
		{NewSectionCircular(T(1)), 1, -1, 9.81, "discharge", false},
		{NewSectionRectangular(T(1)), 1, 1, 0, "g", false},
		{NewSectionRectangular(T(0)), 0, -1, 0, "width", false},
		{NewSectionCircular(T(1)), 2, -1, 0, "depth", false},
		{NewSectionRectangular(T(1)), 0, -1, 0, "depth", false},
	} {
		var err error
		if tc.critical {
			_, err = CriticalDepth(tc.s, tc.q, tc.g)
		} else {
			_, err = FroudeNumber(tc.s, tc.y, tc.q, tc.g)
		}
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == tc.name, "check order", tc, err)
	}
}
