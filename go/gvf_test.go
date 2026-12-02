package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

// Given oracle tables, when GVF functions run, then values and error names match.
func TestFrictionSlopeGvfSlopeDirectStepLengthProfileClassReplay(t *testing.T) {
	gvfReplay[float64](t)
	gvfReplay[float32](t)
}

func gvfReplay[T Float](t *testing.T) {
	calls := []struct {
		name         string
		rows, errors int
		f            func(string, []T) (T, error)
	}{
		{"friction_slope", 88, 26, func(v string, a []T) (T, error) { return FrictionSlope(fixtureSection[T](v), a[0], a[1], a[2], a[3]) }},
		{"gvf_slope", 157, 33, func(v string, a []T) (T, error) {
			return GvfSlope(fixtureSection[T](v), a[0], a[1], a[2], a[3], a[4], a[5])
		}},
		{"direct_step_length", 123, 39, func(v string, a []T) (T, error) {
			return DirectStepLength(fixtureSection[T](v), a[0], a[1], a[2], a[3], a[4], [2]T{a[5], a[6]}, steps(v))
		}},
	}
	for _, c := range calls {
		r := replay(t, fixtureFile[T](), c.name, c.f)
		t.Logf("%s f32=%v: %+v", c.name, is32[T](), r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.errors, "replay counts", r)
	}
	file := "../tests/data/profile_class" + choose(is32[T](), "_f32", "") + ".tsv"
	r := replay(t, file, "profile_class", func(v string, a []T) (T, error) {
		p, e := ProfileClass(fixtureSection[T](v), a[0], a[1], a[2], a[3], a[4], a[5])
		return T(p + 1), e
	}, func(v string, a []T, p T, _ float64) {
		gradient := must(GvfSlope(fixtureSection[T](v), a[0], a[1], a[2], a[3], a[4], a[5]))
		class := Profile(p - 1)
		rising := class == ProfileM1 || class == ProfileM3 || class == ProfileS1 || class == ProfileS3 || class == ProfileH3 || class == ProfileA3
		require(t, (gradient > 0) == rising && gradient != 0, "profile gradient", v, p, gradient)
	})
	t.Logf("ProfileClass f32=%v: %+v", is32[T](), r)
	require(t, r.Rows == 86 && r.ErrorRows == 6 && r.XRows == 80, "class counts", r)
}

// Given invalid inputs, when friction runs, then errors.As exposes the first Rust validation name.
func TestFrictionSlopeValidationOrder(t *testing.T) {
	nan := math.NaN()
	for _, c := range []struct {
		s          Section[float64]
		y, q, n, k float64
		name       string
	}{
		{NewSectionRectangular(-1.0), nan, -1, 0, 0, "width"},
		{NewSectionCircular(1.0), 2, -1, 0, 0, "depth"},
		{NewSectionRectangular(3.0), 0, -1, 0, 0, "depth"},
		{NewSectionRectangular(3.0), 1, -1, 0, 0, "discharge"},
		{NewSectionRectangular(3.0), 1, 1, 0, 0, "n"},
		{NewSectionRectangular(3.0), 1, 1, 1, nan, "k"},
	} {
		_, e := FrictionSlope(c.s, c.y, c.q, c.n, c.k)
		var bad *InvalidInputError
		require(t, errors.As(e, &bad) && bad.Name == c.name, "validation order", e)
	}
}
