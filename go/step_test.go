package fluidchannel

import (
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

func profileReach() Reach[float64] { return Reach[float64]{1, 0.013, 0.0001, 1, 9.80665} }

// Given a failing step, when profiling, then earlier outputs survive and later outputs remain unchanged.
func TestStandardStepProfileEarlierDepthsKeptOnError(t *testing.T) {
	s := fixtureSection[float64]("rect/3")
	r := profileReach()
	ds := []float64{7, 7}
	e := StandardStepProfile(s, r, 0.85, []float64{-10, -20}, ds)
	require(t, isError("OutOfRange:dx", e) && ds[0] == 7 && ds[1] == 7, "first error", e, ds)
	r.Slope = 0.05
	first := must(StandardStepDepth(s, r.Discharge, r.N, r.Slope, r.K, r.G, 1, 10))
	e = StandardStepProfile(s, r, 1, []float64{10, 1e6}, ds)
	require(t, isError("NoValue", e) && ds[0] == first && ds[1] == 7, "later error", e, ds)
}
