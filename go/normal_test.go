package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

// Given oracle tables, when both float types run, then values and error fields agree.
func TestNormalDepthChezyNormalDepthReplayF64(t *testing.T) { normalReplay[float64](t) }
func TestNormalDepthChezyNormalDepthReplayF32(t *testing.T) { normalReplay[float32](t) }
func normalReplay[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name, file string
		call       func(Section[T], []T) (T, error)
	}{
		{"normal_depth", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return NormalDepth(s, a[0], a[1], a[2], a[3]) }},
		{"chezy_normal_depth", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return ChezyNormalDepth(s, a[0], a[1], a[2]) }},
	} {
		r := replay(t, tc.file, tc.name, func(v string, a []T) (T, error) { return tc.call(fixtureSection[T](v), a) })
		t.Logf("%s %s: %+v", tc.file, tc.name, r)
		total += r.Rows
	}
	require(t, total == 162, "replay row count", total)
}

// normalDischarge uses the independent power-law forms of the Rust property tests.
func normalDischarge(s Section[float64], y float64, manning bool) float64 {
	a, r := must(FlowArea(s, y)), must(HydraulicRadius(s, y))
	if manning {
		return (1 / 0.013) * a * math.Pow(r, 2.0/3) * math.Sqrt(1e-3)
	}
	return 50 * a * math.Sqrt(r*1e-3)
}

func normalResult(s Section[float64], q, slope float64, manning bool) (float64, error) {
	if manning {
		return NormalDepth(s, q, 0.013, slope, 1)
	}
	return ChezyNormalDepth(s, q, 50, slope)
}

func TestNormalDepthChezyNormalDepthRoundTripAndCirclePeaks(t *testing.T) {
	for _, manning := range []bool{true, false} {
		ratio := choose(manning, manningMaxDischargeDepthRatio, chezyMaxDischargeDepthRatio)
		for _, v := range energyVariants() {
			s := fixtureSection[float64](v)
			for _, sample := range []float64{0.05, 0.5, 1} {
				y := sample
				if s.Kind == SectionCircular {
					y *= s.Diameter
				}
				q := normalDischarge(s, y, manning)
				got := must(normalResult(s, q, 1e-3, manning))
				if s.Kind == SectionCircular && y > s.Diameter*ratio {
					require(t, got <= s.Diameter*ratio && closeTo(normalDischarge(s, got, manning), q, 5e4), "circle lower root", got)
				} else {
					require(t, closeTo(got, y, 5e4), "normal round trip", v, y, got)
				}
			}
		}
		circle := NewSectionCircular(1.2)
		qmax := normalDischarge(circle, 1.2*ratio, manning)
		require(t, qmax > normalDischarge(circle, 1.2*(ratio-1e-3), manning) && qmax > normalDischarge(circle, 1.2*(ratio+1e-3), manning), "circle peak")
		_, err := normalResult(circle, 1.01*qmax, 1e-3, manning)
		require(t, errors.Is(err, ErrNoValue), "above maximum", err)
		_, err = normalResult(NewSectionRectangular(3.0), 1, 0, manning)
		require(t, isError("InvalidInput:slope", err), "zero slope", err)
	}
}

func TestNormalDepthChezyNormalDepthFollowDischargeAndSlope(t *testing.T) {
	s := NewSectionRectangular(3.0)
	for _, manning := range []bool{true, false} {
		previous := 0.0
		for _, q := range []float64{0.2, 1, 5} {
			y := must(normalResult(s, q, 1e-3, manning))
			require(t, y > previous, "discharge order", q)
			previous = y
		}
		previous = math.MaxFloat64
		for _, slope := range []float64{1e-4, 1e-3, 1e-2} {
			y := must(normalResult(s, 1, slope, manning))
			require(t, y < previous, "slope order", slope)
			previous = y
		}
	}
}

func TestNormalDepthChezyNormalDepthF32AgreeWithF64(t *testing.T) {
	for _, v := range energyVariants() {
		s := fixtureSection[float32](v)
		for _, q := range []float32{0.05, 0.2} {
			n, slope := float32(0.013), float32(1e-3)
			a := must(NormalDepth(s, q, n, slope, 1))
			b := must(NormalDepth(widenSection(s), float64(q), float64(n), float64(slope), 1))
			require(t, abs(float64(a)-b) <= 64*eps[float32]()*abs(b), "Manning float agreement", v, q)
			a = must(ChezyNormalDepth(s, q, 50, slope))
			b = must(ChezyNormalDepth(widenSection(s), float64(q), 50, float64(slope)))
			require(t, abs(float64(a)-b) <= 64*eps[float32]()*abs(b), "Chezy float agreement", v, q)
		}
	}
}
