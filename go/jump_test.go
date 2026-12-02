package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

// Given oracle tables, when both float types run, then values and error fields agree.
func TestSequentDepthJumpHeadLossReplayF64(t *testing.T) { jumpReplay[float64](t) }
func TestSequentDepthJumpHeadLossReplayF32(t *testing.T) { jumpReplay[float32](t) }
func jumpReplay[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name, file string
		call       func(Section[T], []T) (T, error)
	}{
		{"specific_force", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return SpecificForce(s, a[0], a[1], a[2]) }},
		{"sequent_depth", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return SequentDepth(s, a[0], a[1], a[2]) }},
		{"jump_head_loss", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return JumpHeadLoss(s, a[0], a[1], a[2]) }},
	} {
		r := replay(t, tc.file, tc.name, func(v string, a []T) (T, error) { return tc.call(fixtureSection[T](v), a) })
		t.Logf("%s %s: %+v", tc.file, tc.name, r)
		total += r.Rows
	}
	require(t, total == 311, "replay row count", total)
}

func TestSequentDepthForceMinimumConjugacyAndJumpHeadLossBalance(t *testing.T) {
	for _, v := range energyVariants() {
		s := fixtureSection[float64](v)
		for _, q := range []float64{0.1, 2} {
			yc := must(CriticalDepth(s, q, 9.80665))
			mc := must(SpecificForce(s, yc, q, 9.80665))
			require(t, mc < must(SpecificForce(s, 0.99*yc, q, 9.80665)) && mc < must(SpecificForce(s, 1.01*yc, q, 9.80665)), "force minimum", v)
			upper := 2 * yc
			if s.Kind == SectionCircular {
				upper = math.Min(upper, 0.95*s.Diameter)
			}
			for _, y := range []float64{0.5 * yc, upper} {
				y2, err := SequentDepth(s, y, q, 9.80665)
				if errors.Is(err, ErrNoValue) {
					require(t, s.Kind == SectionCircular, "missing sequent", v)
					continue
				}
				require(t, err == nil && (y-yc)*(y2-yc) < 0, "sequent branch", v, err)
				require(t, closeTo(must(SpecificForce(s, y, q, 9.80665)), must(SpecificForce(s, y2, q, 9.80665)), 5000), "equal force", v)
				require(t, closeTo(must(SequentDepth(s, y2, q, 9.80665)), y, 5e5), "sequent round trip", v)
				energy := func(depth float64) float64 {
					velocity := q / must(FlowArea(s, depth))
					return depth + velocity*velocity/(2*9.80665)
				}
				loss := must(JumpHeadLoss(s, y, q, 9.80665))
				require(t, loss >= 0 && closeTo(loss, abs(energy(y)-energy(y2)), 5e6), "energy balance", v)
			}
		}
	}
}

func TestSequentDepthRectangularBelangerAndJumpHeadLossOrder(t *testing.T) {
	s := NewSectionRectangular(3.0)
	for _, f2 := range []float64{0.5, 2, 10} {
		q := 3 * 0.2 * math.Sqrt(f2*9.80665*0.2)
		require(t, closeTo(must(SequentDepth(s, 0.2, q, 9.80665)), 0.2*(math.Sqrt(1+8*f2)-1)/2, 5000), "Belanger", f2)
	}
	previousFr, previousLoss := math.Inf(1), math.Inf(1)
	for _, y := range []float64{0.05, 0.1, 0.2} {
		fr, loss := must(FroudeNumber(s, y, 2, 9.80665)), must(JumpHeadLoss(s, y, 2, 9.80665))
		require(t, fr > 1 && fr < previousFr && loss >= 0 && loss < previousLoss, "loss order", y)
		previousFr, previousLoss = fr, loss
	}
	_, err := SequentDepth(s, 0.2, 0, 9.80665)
	require(t, isError("InvalidInput:discharge", err), "zero discharge", err)
}

func TestSequentDepthJumpHeadLossF32AgreesWithF64AtIdenticalInputs(t *testing.T) {
	for _, v := range energyVariants() {
		s := fixtureSection[float32](v)
		for _, y := range []float32{0.2, 0.4, 0.8} {
			for _, f := range []struct {
				small func(Section[float32], float32, float32, float32) (float32, error)
				wide  func(Section[float64], float64, float64, float64) (float64, error)
			}{
				{SpecificForce[float32], SpecificForce[float64]}, {SequentDepth[float32], SequentDepth[float64]}, {JumpHeadLoss[float32], JumpHeadLoss[float64]},
			} {
				a := must(f.small(s, y, 0.1, 9.80665))
				b := must(f.wide(widenSection(s), float64(y), float64(float32(0.1)), float64(float32(9.80665))))
				require(t, abs(float64(a)-b) <= 64*eps[float32]()*math.Max(abs(float64(a)), abs(b)), "float agreement", v, y)
			}
		}
	}
}
