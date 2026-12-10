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
	file := repoPath(t, "tests/data/profile_class"+choose(is32[T](), "_f32", "")+".tsv")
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

// Given increasing depths, when friction and the normal-depth gradient run, then friction falls and the gradient is zero.
func TestFrictionSlopeFallsAndGvfSlopeIsLevel(t *testing.T) {
	for _, v := range []string{"rect/3", "trap/2/1.5"} {
		s := fixtureSection[float64](v)
		previous := math.Inf(1)
		for _, y := range []float64{0.1, 0.5, 1, 2} {
			sf := must(FrictionSlope(s, y, 1, 0.013, 1))
			require(t, sf < previous, "friction falls", v, y)
			previous = sf
		}
		slope := must(FrictionSlope(s, 1, 1, 0.013, 1))
		require(t, math.Abs(must(GvfSlope(s, 1, 1, 0.013, slope, 1, 9.81))) <= 1e-12, "level profile", v)
	}
}

// Given reversed depth endpoints, when direct steps run, then their signed lengths cancel.
func TestDirectStepLengthReversesAndConverges(t *testing.T) {
	for _, v := range []string{"rect/3", "trap/2/1.5", "tri/0.75", "circ/3"} {
		s := fixtureSection[float64](v)
		forward := must(DirectStepLength(s, 1, 0.013, 0.001, 1, 9.81, [2]float64{1, 2}, 32))
		reverse := must(DirectStepLength(s, 1, 0.013, 0.001, 1, 9.81, [2]float64{2, 1}, 32))
		require(t, math.Abs(forward+reverse) <= 1e-12*math.Abs(forward), "reverse length", v)
	}
	// Given a mild subcritical profile, when the step count doubles, then lengths converge.
	s := NewSectionRectangular(3.0)
	slope := must(FrictionSlope(s, 1, 1, 0.013, 1))
	d := [2]float64{1.05, 2}
	coarse := must(DirectStepLength(s, 1, 0.013, slope, 1, 9.81, d, 64))
	fine := must(DirectStepLength(s, 1, 0.013, slope, 1, 9.81, d, 128))
	require(t, math.Abs(coarse-fine) <= 1e-3*math.Abs(fine), "direct step convergence")
}

// Given zero steps or a zero denominator, when direct steps run, then the specified errors result.
func TestDirectStepLengthZeroStepsAndDenominator(t *testing.T) {
	s := NewSectionRectangular(3.0)
	_, err := DirectStepLength(s, 1, 0.013, 0.001, 1, 9.81, [2]float64{1, 2}, 0)
	var invalid *InvalidInputError
	require(t, errors.As(err, &invalid) && invalid.Name == "steps", "zero steps", err)
	slope := must(FrictionSlope(s, 1, 1, 0.013, 1))
	_, err = DirectStepLength(s, 1, 0.013, slope, 1, 9.81, [2]float64{1, 1}, 1)
	var noValue *NoValueError
	require(t, errors.As(err, &noValue), "zero denominator", err)
	length := must(DirectStepLength(s, 1, 0.013, 0.001, 1, 9.81, [2]float64{1, 1}, 8))
	require(t, math.Abs(length) <= epsilon[float64](), "equal depths")
}

// Given identical inputs in both precisions, when GVF functions run, then results agree within 256 single-precision epsilons.
func TestFrictionSlopeGvfSlopeDirectStepLengthFloatAgreement(t *testing.T) {
	n, slope, g := float32(0.013), float32(0.01), float32(9.81)
	for _, v := range []string{"rect/3", "trap/2/1.5", "tri/0.75", "circ/3"} {
		s32, s64 := fixtureSection[float32](v), fixtureSection[float64](v)
		for _, y := range []float32{0.5, 1, 2} {
			gvfRelative(t, float64(must(FrictionSlope(s32, y, 1, n, 1))), must(FrictionSlope(s64, float64(y), 1, float64(n), 1)), 256*float64(epsilon[float32]()))
			gvfRelative(t, float64(must(GvfSlope(s32, y, 1, n, slope, 1, g))), must(GvfSlope(s64, float64(y), 1, float64(n), float64(slope), 1, float64(g))), 256*float64(epsilon[float32]()))
		}
		small := must(DirectStepLength(s32, 1, n, slope, 1, g, [2]float32{1, 2}, 32))
		large := must(DirectStepLength(s64, 1, float64(n), float64(slope), 1, float64(g), [2]float64{1, 2}, 32))
		gvfRelative(t, float64(small), large, 256*float64(epsilon[float32]()))
	}
}

func gvfRelative(t *testing.T, got, want, tolerance float64) {
	t.Helper()
	require(t, math.Abs(got-want) <= tolerance*math.Abs(want), "relative error", got, want, tolerance)
}

// Given mild and steep beds, when depths cross the normal and critical boundaries, then each zone and boundary error matches.
func TestProfileClassDepthOrderAndBoundaries(t *testing.T) {
	for _, v := range []string{"rect/3", "trap/2/1.5", "tri/0.75", "circ/3"} {
		s := fixtureSection[float64](v)
		yc := must(CriticalDepth(s, 1, 9.81))
		for _, c := range []struct {
			slope float64
			want  [3]Profile
		}{{0.0001, [3]Profile{ProfileM3, ProfileM2, ProfileM1}}, {0.05, [3]Profile{ProfileS3, ProfileS2, ProfileS1}}} {
			yn := must(NormalDepth(s, 1, 0.013, c.slope, 1))
			for i, y := range []float64{0.5 * math.Min(yn, yc), (yn + yc) / 2, 1.2 * math.Max(yn, yc)} {
				require(t, must(ProfileClass(s, y, 1, 0.013, c.slope, 1, 9.81)) == c.want[i], "depth zone", v, y)
			}
			for _, y := range []float64{yn, yc} {
				_, err := ProfileClass(s, y, 1, 0.013, c.slope, 1, 9.81)
				var noValue *NoValueError
				require(t, errors.As(err, &noValue), "zone boundary", v, y, err)
			}
		}
	}
}

// Given a critical bed in both precisions, when classifying depths, then C1/C3 and horizontal boundary errors match.
func TestProfileClassCriticalBedAndHorizontalBoundaries(t *testing.T) {
	criticalProfileCases[float64](t)
	criticalProfileCases[float32](t)
}

func criticalProfileCases[T Float](t *testing.T) {
	s := fixtureSection[T]("rect/2")
	c := cbrt(T(0.5))
	k := 1 / (c * c)
	yc := must(CriticalDepth(s, 2, 1))
	yn := must(NormalDepth(s, 2, 1, 1, k))
	require(t, abs(yn-yc) < epsilon[T](), "critical bed roots")
	for _, c := range []struct {
		y T
		p Profile
	}{{T(0.5), ProfileC3}, {T(2), ProfileC1}} {
		require(t, must(ProfileClass(s, c.y, 2, 1, 1, k, 1)) == c.p, "critical bed class")
	}
	for _, slope := range []T{0, -1} {
		_, err := ProfileClass(s, yc, 2, 1, slope, k, 1)
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), "horizontal/adverse boundary", err)
	}
}
