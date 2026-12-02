package fluidchannel

import (
	"math"
	"testing"
)

// Given oracle tables, when standard steps run, then O, X and error checks pass.
func TestStandardStepDepthStandardStepProfileReachReplay(t *testing.T) {
	stepReplay[float64](t)
	stepReplay[float32](t)
}

func stepReplay[T Float](t *testing.T) {
	r := replay(t, fixtureFile[T](), "standard_step_depth", func(v string, a []T) (T, error) {
		return StandardStepDepth(fixtureSection[T](v), a[0], a[1], a[2], a[3], a[4], a[5], a[6])
	})
	t.Logf("StandardStepDepth f32=%v: %+v", is32[T](), r)
	require(t, r.Rows == 121 && r.ErrorRows == 60, "step counts", r)
	file := "../tests/data/step_profile" + choose(is32[T](), "_f32", "") + ".tsv"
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

func testStep(s Section[float64], y, dx float64) float64 {
	return must(StandardStepDepth(s, 1, 0.013, 0.001, 1, 9.80665, y, dx))
}

func independentEnergyFriction(s Section[float64], y float64) (float64, float64) {
	a := must(FlowArea(s, y))
	r := must(HydraulicRadius(s, y))
	v := 1 / a
	u := 0.013 / (a * math.Pow(r, 2.0/3))
	return y + v*v/(2*9.80665), u * u
}

// Given both flow branches, when stepping, then energy balances and depth stays on its branch.
func TestStandardStepDepthEnergyBalanceSmallStepsAndDirection(t *testing.T) {
	for _, v := range []string{"rect/3", "trap/2/1.5"} {
		s := fixtureSection[float64](v)
		for _, c := range []struct {
			y   float64
			dxs []float64
		}{{1, []float64{10, 100}}, {0.1, []float64{-1, -10}}} {
			for _, dx := range c.dxs {
				y := testStep(s, c.y, dx)
				e1, f1 := independentEnergyFriction(s, c.y)
				e2, f2 := independentEnergyFriction(s, y)
				lhs, rhs := e2-dx*f2/2, e1+dx*f1/2-0.001*dx
				require(t, abs(lhs-rhs) <= 1e-10*abs(rhs), "energy balance", v, c.y, dx)
				require(t, (y > must(CriticalDepth(s, 1, 9.80665))) == (dx > 0), "branch")
			}
			dx := c.dxs[0]
			small := testStep(s, c.y, math.Copysign(1e-6, dx))
			require(t, abs(small-c.y) <= 1e-6*c.y, "small step")
			half := testStep(s, testStep(s, c.y, dx/2), dx/2)
			whole := testStep(s, c.y, dx)
			require(t, abs(half-whole) <= 1e-4*abs(whole), "half steps")
		}
		_, sf := independentEnergyFriction(s, 1)
		require(t, sf < 0.001 && testStep(s, 1, 100) < 1, "falls upstream")
		for _, c := range []struct {
			dx   float64
			want string
		}{{-1, "OutOfRange:dx"}, {0, "InvalidInput:dx"}} {
			_, e := StandardStepDepth(s, 1, 0.013, 0.001, 1, 9.80665, 1, c.dx)
			require(t, isError(c.want, e), "direction", e)
		}
	}
}

// Given the same representable inputs, when stepping both types, then depths agree within 64 f32 eps.
func TestStandardStepDepthFloatAgreement(t *testing.T) {
	for _, v := range []string{"rect/3", "trap/2/1.5", "tri/0.75", "circ/1"} {
		for _, c := range [][2]float32{{0.95, 10}, {0.1, -1}} {
			n, slope, g := float32(0.013), float32(0.001), float32(9.80665)
			small := must(StandardStepDepth(fixtureSection[float32](v), 1, n, slope, 1, g, c[0], c[1]))
			large := must(StandardStepDepth(fixtureSection[float64](v), 1, float64(n), float64(slope), 1, float64(g), float64(c[0]), float64(c[1])))
			require(t, abs(float64(small)-large) <= 64*eps[float32]()*abs(large), "step types", v)
		}
	}
}

func profileReach() Reach[float64] { return Reach[float64]{1, 0.013, 0.0001, 1, 9.80665} }

// Given caller stations, when profiling, then outputs exactly match repeated steps and decrease upstream.
func TestStandardStepProfileLoopAndMonotone(t *testing.T) {
	s := fixtureSection[float64]("trap/2/1.5")
	r := profileReach()
	r.Slope = 0.001
	xs := []float64{10, 25, 60, 100}
	ds := make([]float64, len(xs))
	require(t, StandardStepProfile(s, r, 0.6, xs, ds) == nil, "profile")
	y, previous := 0.6, 0.0
	for i, x := range xs {
		y = must(StandardStepDepth(s, r.Discharge, r.N, r.Slope, r.K, r.G, y, x-previous))
		require(t, math.Float64bits(y) == math.Float64bits(ds[i]), "bit identity", i)
		previous = x
	}
	require(t, StandardStepProfile(fixtureSection[float64]("rect/3"), profileReach(), 0.85, []float64{50, 100, 150, 200}, ds) == nil, "mild profile")
	y = 0.85
	for _, d := range ds {
		require(t, d < y, "monotone")
		y = d
	}
}

// Given invalid stations or lengths, when profiling, then validation writes no output.
func TestStandardStepProfileBadStationsAndLengths(t *testing.T) {
	s := fixtureSection[float64]("rect/3")
	for _, xs := range [][]float64{nil, {0}, {10, 10}, {10, 5}, {-10, -5}, {10, -20}, {10, math.NaN()}, {math.Inf(1)}} {
		ds := make([]float64, len(xs))
		for i := range ds {
			ds[i] = 7
		}
		e := StandardStepProfile(s, profileReach(), 0.85, xs, ds)
		require(t, isError("InvalidInput:stations", e), "stations", xs, e)
		for _, d := range ds {
			require(t, d == 7, "unchanged output")
		}
	}
	for _, c := range []struct {
		xs []float64
		n  int
	}{{[]float64{10, 20}, 1}, {[]float64{10}, 2}} {
		e := StandardStepProfile(s, profileReach(), 0.85, c.xs, make([]float64, c.n))
		require(t, isError("InvalidInput:depths", e), "length", e)
	}
}

// Given a failing step, when profiling, then earlier outputs survive and later outputs remain unchanged.
func TestStandardStepProfileEarlierDepthsKeptOnError(t *testing.T) {
	s := fixtureSection[float64]("rect/3")
	r := profileReach()
	ds := []float64{7, 7}
	e := StandardStepProfile(s, r, 0.85, []float64{-10, -20}, ds)
	require(t, isError("OutOfRange:dx", e) && ds[0] == 7 && ds[1] == 7, "first error", e, ds)
	r.Slope = 0.001
	first := must(StandardStepDepth(s, r.Discharge, r.N, r.Slope, r.K, r.G, 1, 10))
	e = StandardStepProfile(s, r, 1, []float64{10, 1e6}, ds)
	require(t, isError("NoValue", e) && ds[0] == first && ds[1] == 7, "later error", e, ds)
}
