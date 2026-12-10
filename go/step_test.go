package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

// Given oracle tables, when standard steps run, then O, X and error checks pass.
func TestStandardStepDepthStandardStepProfileReachReplay(t *testing.T) {
	stepReplay[float64](t)
	stepReplay[float32](t)
}

func propertyStep(s Section[float64], depth, dx float64) float64 {
	return must(StandardStepDepth(s, 1, 0.013, 1e-3, 1, 9.80665, depth, dx))
}

func propertyEnergyFriction(s Section[float64], depth float64) (energy, friction float64) {
	a := must(FlowArea(s, depth))
	r := must(HydraulicRadius(s, depth))
	v := 1 / a
	u := 0.013 / (a * math.Pow(r, 2.0/3.0))
	return depth + v*v/(2*9.80665), u * u
}

// Given both flow branches, when advancing one step, then independent energy balance and branch preservation hold.
func TestStandardStepDepthEnergyBalanceOnBothBranches(t *testing.T) {
	for _, v := range []string{"rect/3", "trap/2/1.5"} {
		s := fixtureSection[float64](v)
		for _, c := range []struct {
			y  float64
			dx [2]float64
		}{{1, [2]float64{10, 100}}, {0.1, [2]float64{-1, -10}}} {
			for _, dx := range c.dx {
				y := propertyStep(s, c.y, dx)
				e1, sf1 := propertyEnergyFriction(s, c.y)
				e2, sf2 := propertyEnergyFriction(s, y)
				gvfRelative(t, e2-dx*sf2/2, e1+dx*sf1/2-1e-3*dx, 1e-10)
				yc := must(CriticalDepth(s, 1, 9.80665))
				require(t, (y > yc) == (dx > 0), "flow branch", v, dx)
			}
		}
	}
}

// Given small and half steps, when advancing depth, then depths approach the start and two halves approximate one whole.
func TestStandardStepDepthSmallStepsHalfStepsAndMildSlope(t *testing.T) {
	for _, v := range []string{"rect/3", "trap/2/1.5"} {
		s := fixtureSection[float64](v)
		for _, c := range [][2]float64{{1, 10}, {0.1, -1}} {
			y, dx := c[0], c[1]
			gvfRelative(t, propertyStep(s, y, math.Copysign(1e-6, dx)), y, 1e-6)
			half := propertyStep(s, y, dx/2)
			gvfRelative(t, propertyStep(s, half, dx/2), propertyStep(s, y, dx), 1e-4)
		}
		// Given friction below the mild bed slope, when stepping upstream, then depth falls.
		_, sf := propertyEnergyFriction(s, 1)
		require(t, sf < 1e-3 && propertyStep(s, 1, 100) < 1, "mild upstream depth", v)
	}
}

// Given zero or wrong-direction distance, when stepping, then dx has the specified error kind.
func TestStandardStepDepthDirectionAndZeroDistance(t *testing.T) {
	for _, v := range []string{"rect/3", "trap/2/1.5"} {
		s := fixtureSection[float64](v)
		_, err := StandardStepDepth(s, 1, 0.013, 1e-3, 1, 9.80665, 1, -1)
		var outside *OutOfRangeError
		require(t, errors.As(err, &outside) && outside.Name == "dx", "direction", err)
		_, err = StandardStepDepth(s, 1, 0.013, 1e-3, 1, 9.80665, 1, 0)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "dx", "zero distance", err)
	}
}

// Given identical inputs, when stepping in both precisions, then results agree within 64 single-precision epsilons.
func TestStandardStepDepthFloatAgreement(t *testing.T) {
	n, slope, g := float32(0.013), float32(1e-3), float32(9.80665)
	for _, v := range []string{"rect/3", "trap/2/1.5", "tri/0.75", "circ/1"} {
		for _, c := range [][2]float32{{0.95, 10}, {0.1, -1}} {
			small := must(StandardStepDepth(fixtureSection[float32](v), 1, n, slope, 1, g, c[0], c[1]))
			large := must(StandardStepDepth(fixtureSection[float64](v), 1, float64(n), float64(slope), 1, float64(g), float64(c[0]), float64(c[1])))
			gvfRelative(t, float64(small), large, 64*float64(epsilon[float32]()))
		}
	}
}

func propertyReach() Reach[float64] {
	return Reach[float64]{Discharge: 1, N: 0.013, Slope: 1e-4, K: 1, G: 9.80665}
}

// Given caller stations, when profiling, then every depth is bit-identical to a loop of individual steps.
func TestStandardStepProfileIsBitIdenticalToLoop(t *testing.T) {
	s := fixtureSection[float64]("trap/2/1.5")
	r := propertyReach()
	r.Slope = 1e-3
	xs := []float64{10, 25, 60, 100}
	ds := make([]float64, len(xs))
	require(t, StandardStepProfile(s, r, 0.6, xs, ds) == nil, "profile succeeds")
	y, previous := 0.6, 0.0
	for i, x := range xs {
		y = must(StandardStepDepth(s, r.Discharge, r.N, r.Slope, r.K, r.G, y, x-previous))
		require(t, math.Float64bits(y) == math.Float64bits(ds[i]), "identical step", i)
		previous = x
	}
}

// Given invalid stations or lengths, when profiling, then validation names the bad input and preserves outputs.
func TestStandardStepProfileBadStationsAndLengths(t *testing.T) {
	s := fixtureSection[float64]("rect/3")
	for _, xs := range [][]float64{nil, {0}, {10, 10}, {10, 5}, {-10, -5}, {10, -20}, {10, math.NaN()}, {math.Inf(1)}} {
		ds := make([]float64, len(xs))
		for i := range ds {
			ds[i] = 7
		}
		err := StandardStepProfile(s, propertyReach(), 0.85, xs, ds)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "stations", "bad stations", xs, err)
		for _, y := range ds {
			require(t, y == 7, "validation preserves outputs")
		}
	}
	for _, c := range []struct {
		xs []float64
		n  int
	}{{[]float64{10, 20}, 1}, {[]float64{10}, 2}} {
		err := StandardStepProfile(s, propertyReach(), 0.85, c.xs, make([]float64, c.n))
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "depths", "bad output length", err)
	}
}

// Given a wrong-direction start, when the first step fails, then outputs retain their original values.
func TestStandardStepProfileEarlierDepthsKeptOnError(t *testing.T) {
	s := fixtureSection[float64]("rect/3")
	ds := []float64{7, 7}
	err := StandardStepProfile(s, propertyReach(), 0.85, []float64{-10, -20}, ds)
	var outside *OutOfRangeError
	require(t, errors.As(err, &outside) && outside.Name == "dx", "profile direction", err)
	require(t, ds[0] == 7 && ds[1] == 7, "outputs unchanged", ds)
}

// Given a mild slope and increasing stations, when profiling upstream, then depths decrease monotonically.
func TestStandardStepProfileDepthsMonotoneOnMildSlope(t *testing.T) {
	s := fixtureSection[float64]("rect/3")
	ds := make([]float64, 4)
	require(t, StandardStepProfile(s, propertyReach(), 0.85, []float64{50, 100, 150, 200}, ds) == nil, "profile succeeds")
	previous := 0.85
	for _, y := range ds {
		require(t, y < previous, "depth falls upstream", y, previous)
		previous = y
	}
}

func stepReplay[T Float](t *testing.T) {
	r := replay(t, fixtureFile[T](), "standard_step_depth", func(v string, a []T) (T, error) {
		return StandardStepDepth(fixtureSection[T](v), a[0], a[1], a[2], a[3], a[4], a[5], a[6])
	})
	t.Logf("StandardStepDepth f32=%v: %+v", is32[T](), r)
	require(t, r.Rows == 121 && r.ErrorRows == 60, "step counts", r)
	file := repoPath(t, "tests/data/step_profile"+choose(is32[T](), "_f32", "")+".tsv")
	r = replay(t, file, "standard_step_profile", func(v string, a []T) (T, error) {
		xs := make([]T, int(a[7]))
		ds := make([]T, len(xs))
		for i := range xs {
			xs[i] = a[6] * T(i+1)
		}
		e := StandardStepProfile(fixtureSection[T](v), Reach[T]{a[0], a[1], a[2], a[3], a[4]}, a[5], xs, ds)
		if e != nil {
			return 0, e
		}
		return ds[len(ds)-1], nil
	})
	t.Logf("StandardStepProfile f32=%v: %+v", is32[T](), r)
	require(t, r.Rows == 28 && r.ErrorRows == 4 && r.XRows > 0, "profile counts", r)
}
