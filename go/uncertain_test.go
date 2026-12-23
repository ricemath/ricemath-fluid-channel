package fluidchannel

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestUncertainCorrelatedAndExactInputs(t *testing.T) {
	g := []float64{2, 3}
	u := []float64{0.5, 0.25}
	if got, want := StdDevOf(g, u, nil), math.Hypot(1, 0.75); math.Abs(got-want) > 1e-15 {
		t.Fatalf("identity: %v want %v", got, want)
	}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	if err := CheckCorrelation(r); err != nil {
		t.Fatal(err)
	}
	want := math.Sqrt(1 + 0.75*0.75 + 2*0.5*1*0.75)
	if got := StdDevOf(g, u, r); math.Abs(got-want) > 1e-15 {
		t.Fatalf("correlated: %v want %v", got, want)
	}
	if got := StdDevOf([]float64{math.Inf(1), 3}, []float64{0, 0}, nil); got != 0 {
		t.Fatalf("exact inputs: %v", got)
	}
	for _, bad := range [][][]float64{{{1, 2}, {2, 1}}, {{1, 0.1}, {0.2, 1}}, {{2, 0}, {0, 1}}} {
		var e *BadCorrelationError
		if !errors.As(CheckCorrelation(bad), &e) {
			t.Fatalf("matrix %v accepted", bad)
		}
	}
}

func TestUncertainInvalidStdDevs(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var e *BadStdDevError
		if !errors.As(err, &e) {
			t.Fatalf("std %v: %v", s, err)
		}
		err = Measured[float64]{1, s}.Check("depth")
		if !errors.As(err, &e) || !strings.Contains(err.Error(), "std_dev") || e.Input != "depth" {
			t.Fatalf("named: %v", err)
		}
	}
	if m, err := NewMeasured(float32(2), 0.5); err != nil || m.StdDev != 0.5 {
		t.Fatal(err)
	}
	if ExactMeasured(2.0).StdDev != 0 {
		t.Fatal("exact")
	}
}

func TestUncertainRangeWarningsAndNominalErrors(t *testing.T) {
	w, err := RangeCheck("depth", Measured[float64]{1, 0.6}, 0, 2)
	if err != nil || !strings.Contains(w, "near_limit") || !strings.Contains(w, "depth") {
		t.Fatalf("%q %v", w, err)
	}
	r := Result[float64]{Value: 1, StdDev: 0.1, Warning: w}
	if !strings.Contains(r.String(), "near_limit: depth") {
		t.Fatal(r.String())
	}
	if w, err = RangeCheck("depth", Measured[float64]{1, 0.1}, 0, 2); w != "" || err != nil {
		t.Fatalf("%q %v", w, err)
	}
	_, err = RangeCheck("depth", Measured[float64]{3, 0.1}, 0, 2)
	var oor *OutOfRangeError
	if !errors.As(err, &oor) || !errors.Is(err, ErrOutOfRange) {
		t.Fatalf("%v", err)
	}
}

// step function f = x on one side, x + jump on the other, seam at x = 1.
func seamEval(jump float64, x float64, gOther float64) func([]bool) Side {
	return func(flip []bool) Side {
		if flip[0] {
			return Side{x + jump, []float64{gOther}}
		}
		return Side{x, []float64{1}}
	}
}

func TestUncertainCorrelatedCornersAndSimultaneousSeams(t *testing.T) {
	seams := []Seam{{"x", 0.05, 0.1}}
	r := Propagate(seams, seamEval(0, 1, 3), []float64{0.1}, nil)
	if r.Err != nil || math.Abs(r.StdDev-0.3) > 1e-12 || r.Warning != "near_limit: x" {
		t.Fatalf("%+v", r)
	}
	if r.Gradient[0] != 3 {
		t.Fatalf("gradient %v", r.Gradient)
	}
	// jump small enough: u + s, gradient scaled
	r = Propagate(seams, seamEval(0.0001, 1, 3), []float64{0.1}, nil)
	if r.Err != nil || math.Abs(r.StdDev-0.3001) > 1e-12 || math.Abs(r.Gradient[0]-3*0.3001/0.3) > 1e-9 {
		t.Fatalf("%+v", r)
	}
	// exact input: no division by zero
	r = Propagate([]Seam{{"x", 0, 0}}, seamEval(0, 1, 3), []float64{0}, nil)
	if r.Err != nil || r.StdDev != 0 || r.Warning != "" {
		t.Fatalf("%+v", r)
	}
	// two seams, the largest gradient is on the both-flipped side
	two := []Seam{{"a", 0, 0.1}, {"b", 0.1, 0.1}}
	ev := func(f []bool) Side {
		g := []float64{1, 1}
		if f[0] && f[1] {
			g = []float64{4, 4}
		}
		return Side{5, g}
	}
	r = Propagate(two, ev, []float64{0.1, 0.1}, [][]float64{{1, 0.5}, {0.5, 1}})
	want := math.Sqrt(0.01 * (16 + 16 + 2*0.5*16))
	if r.Err != nil || math.Abs(r.StdDev-want) > 1e-12 || r.Warning != "near_limit: a" {
		t.Fatalf("%+v want %v", r, want)
	}
	// a far seam is not compared
	far := []Seam{{"a", 1, 0.1}}
	if r = Propagate(far, seamEval(5, 1, 3), []float64{0.1}, nil); r.Err != nil || r.StdDev != 0.1 || r.Warning != "" {
		t.Fatalf("%+v", r)
	}
}

func TestUncertainUnavailableOutputsAtJumps(t *testing.T) {
	r := Propagate([]Seam{{"x", 0, 0.1}}, seamEval(1, 1, 1), []float64{0.1}, nil)
	var e *UnavailableError
	if !errors.As(r.Err, &e) || !math.IsNaN(r.Value) || !math.IsNaN(r.StdDev) {
		t.Fatalf("%+v", r)
	}
	// a jump with exact inputs is also unavailable only when the seam is near
	ok := Result[float64]{Value: 1, StdDev: 0.1}
	if err := FirstUsable(r, ok); err != nil {
		t.Fatal(err)
	}
	if err := FirstUsable(r, r); !errors.As(err, &e) {
		t.Fatal(err)
	}
	if err := FirstUsable[float64](); err == nil {
		t.Fatal("empty")
	}
}
