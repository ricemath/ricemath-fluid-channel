package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

type weirCase struct {
	name  string
	plain func(v []float64) (float64, error)
	prop  func(v, sd []float64) Result[float64]
	u     func(v, sd []float64) Result[float64]
	v     []float64
}

func m(v, sd []float64, i int) Measured[float64] { return Measured[float64]{v[i], sd[i]} }

func weirCases() []weirCase {
	return []weirCase{
		{
			"rect_q", func(v []float64) (float64, error) { return RectangularWeirDischarge(v[0], v[1], v[2], v[3]) },
			func(v, sd []float64) Result[float64] {
				return RectangularWeirDischargePropagate(v[0], v[1], v[2], v[3], sd, nil)
			},
			func(v, sd []float64) Result[float64] {
				return RectangularWeirDischargeU(m(v, sd, 0), m(v, sd, 1), m(v, sd, 2), m(v, sd, 3))
			},
			[]float64{2, 0.3, 0.62, 9.81},
		},
		{
			"vnotch_q", func(v []float64) (float64, error) { return VNotchWeirDischarge(v[0], v[1], v[2], v[3]) },
			func(v, sd []float64) Result[float64] {
				return VNotchWeirDischargePropagate(v[0], v[1], v[2], v[3], sd, nil)
			},
			func(v, sd []float64) Result[float64] {
				return VNotchWeirDischargeU(m(v, sd, 0), m(v, sd, 1), m(v, sd, 2), m(v, sd, 3))
			},
			[]float64{1.5, 0.3, 0.58, 9.81},
		},
		{
			"broad_q", func(v []float64) (float64, error) { return BroadCrestedWeirDischarge(v[0], v[1], v[2], v[3]) },
			func(v, sd []float64) Result[float64] {
				return BroadCrestedWeirDischargePropagate(v[0], v[1], v[2], v[3], sd, nil)
			},
			func(v, sd []float64) Result[float64] {
				return BroadCrestedWeirDischargeU(m(v, sd, 0), m(v, sd, 1), m(v, sd, 2), m(v, sd, 3))
			},
			[]float64{2, 0.3, 0.85, 9.81},
		},
		{
			"rect_h", func(v []float64) (float64, error) { return RectangularWeirHead(v[0], v[1], v[2], v[3]) },
			func(v, sd []float64) Result[float64] {
				return RectangularWeirHeadPropagate(v[0], v[1], v[2], v[3], sd, nil)
			},
			func(v, sd []float64) Result[float64] {
				return RectangularWeirHeadU(m(v, sd, 0), m(v, sd, 1), m(v, sd, 2), m(v, sd, 3))
			},
			[]float64{2, 0.4, 0.62, 9.81},
		},
		{
			"vnotch_h", func(v []float64) (float64, error) { return VNotchWeirHead(v[0], v[1], v[2], v[3]) },
			func(v, sd []float64) Result[float64] { return VNotchWeirHeadPropagate(v[0], v[1], v[2], v[3], sd, nil) },
			func(v, sd []float64) Result[float64] {
				return VNotchWeirHeadU(m(v, sd, 0), m(v, sd, 1), m(v, sd, 2), m(v, sd, 3))
			},
			[]float64{1.5, 0.4, 0.58, 9.81},
		},
		{
			"trap_q", func(v []float64) (float64, error) { return TrapezoidalWeirDischarge(v[0], v[1], v[2], v[3], v[4]) },
			func(v, sd []float64) Result[float64] {
				return TrapezoidalWeirDischargePropagate(v[0], v[1], v[2], v[3], v[4], sd, nil)
			},
			func(v, sd []float64) Result[float64] {
				return TrapezoidalWeirDischargeU(m(v, sd, 0), m(v, sd, 1), m(v, sd, 2), m(v, sd, 3), m(v, sd, 4))
			},
			[]float64{2, 0.25, 0.3, 0.62, 9.81},
		},
		{
			"trap_h", func(v []float64) (float64, error) { return TrapezoidalWeirHead(v[0], v[1], v[2], v[3], v[4]) },
			func(v, sd []float64) Result[float64] {
				return TrapezoidalWeirHeadPropagate(v[0], v[1], v[2], v[3], v[4], sd, nil)
			},
			func(v, sd []float64) Result[float64] {
				return TrapezoidalWeirHeadU(m(v, sd, 0), m(v, sd, 1), m(v, sd, 2), m(v, sd, 3), m(v, sd, 4))
			},
			[]float64{2, 0.25, 0.4, 0.62, 9.81},
		},
	}
}

func TestUncertainWeirGradientsMatchDifferences(t *testing.T) {
	for _, c := range weirCases() {
		sd := make([]float64, len(c.v))
		for i, x := range c.v {
			sd[i] = 0.01 * x
		}
		r := c.prop(c.v, sd)
		if r.Err != nil {
			t.Fatalf("%s: %v", c.name, r.Err)
		}
		want, perr := c.plain(c.v)
		if perr != nil {
			t.Fatal(perr)
		}
		if math.Float64bits(r.Value) != math.Float64bits(want) {
			t.Errorf("%s: value bits differ", c.name)
		}
		for i := range c.v {
			h := 1e-6 * c.v[i]
			p, q := append([]float64{}, c.v...), append([]float64{}, c.v...)
			p[i] += h
			q[i] -= h
			a, perr := c.plain(p)
			if perr != nil {
				t.Fatal(perr)
			}
			b, perr := c.plain(q)
			if perr != nil {
				t.Fatal(perr)
			}
			d := (a - b) / (2 * h)
			if math.Abs(d-r.Gradient[i]) > 1e-6*math.Max(1, math.Abs(d)) {
				t.Errorf("%s slot %d: gradient %g, difference %g", c.name, i, r.Gradient[i], d)
			}
		}
		u := c.u(c.v, sd)
		if u.Err != nil || u.StdDev != r.StdDev || u.Value != r.Value || u.Warning != "" {
			t.Errorf("%s: U form differs from Propagate: %+v vs %+v", c.name, u, r)
		}
	}
}

func TestUncertainWeirDiagnostics(t *testing.T) {
	// Plain error passes through unchanged.
	r := RectangularWeirDischargePropagate(-1.0, 0.3, 0.62, 9.81, []float64{0, 0, 0, 0}, nil)
	var in *InvalidInputError
	if !errors.As(r.Err, &in) {
		t.Fatalf("want InvalidInputError, got %v", r.Err)
	}
	// Bad standard deviation names its input.
	r = RectangularWeirDischargePropagate(2.0, 0.3, 0.62, 9.81, []float64{0, -1, 0, 0}, nil)
	var bad *BadStdDevError
	if !errors.As(r.Err, &bad) || bad.Input != "head" {
		t.Fatalf("want BadStdDevError head, got %v", r.Err)
	}
	// Near limit: head within 2 sd of 0 leaves err nil and names head.
	r = RectangularWeirDischargePropagate(2.0, 0.3, 0.62, 9.81, []float64{0, 0.2, 0, 0}, nil)
	if r.Err != nil || r.Warning != NearLimitWarning("head") {
		t.Fatalf("near_limit: %+v", r)
	}
	// Zero discharge: the head has no slope in discharge.
	r = RectangularWeirHeadPropagate(2.0, 0.0, 0.62, 9.81, []float64{0, 0.1, 0, 0}, nil)
	var un *UnavailableError
	if !errors.As(r.Err, &un) {
		t.Fatalf("want UnavailableError, got %+v", r)
	}
	// An exact zero discharge is fine in the U form.
	z := RectangularWeirHeadU(ExactMeasured(2.0), ExactMeasured(0.0), ExactMeasured(0.62), ExactMeasured(9.81))
	if z.Err != nil || z.StdDev != 0 {
		t.Fatalf("exact zero: %+v", z)
	}
	// Angle near pi.
	r = VNotchWeirDischargePropagate(3.0, 0.3, 0.58, 9.81, []float64{0.1, 0, 0, 0}, nil)
	if r.Warning != NearLimitWarning("angle") {
		t.Fatalf("angle warning: %+v", r)
	}
}
