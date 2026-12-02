package fluidchannel

import (
	"errors"
	"testing"
)

func TestSolveRisingAndFalling(t *testing.T) {
	for _, tc := range []struct {
		f                    func(float64) (float64, error)
		lo, hi, target, want float64
	}{
		{func(x float64) (float64, error) { return float64(x*x) + x, nil }, 0, 10, 6, 2},
		{func(x float64) (float64, error) { return 1 / x, nil }, 0.25, 4, 3, 1.0 / 3},
	} {
		x := must(solveMonotone(tc.f, tc.lo, tc.hi, growNo, tc.target))
		require(t, closeTo(x, tc.want, 4), "rising/falling", x)
	}
	x := must(solveMonotone(func(x float32) (float32, error) { return x * x * x, nil }, 0, 2, growNo, 0.125))
	require(t, closeTo(x, float32(0.5), 4), "float32 cubic", x)
}

func TestSolveEndsAndNoValue(t *testing.T) {
	for _, target := range []float64{1, 2} {
		x := must(solveMonotone(func(x float64) (float64, error) { return x + 1, nil }, 0, 1, growNo, target))
		require(t, x == target-1, "endpoint", target, x)
	}
	_, err := solveMonotone(func(x float64) (float64, error) { return x, nil }, 0, 1, growNo, 2)
	require(t, errors.Is(err, ErrNoValue), "no growth", err)
}

func TestSolveGrowth(t *testing.T) {
	for _, tc := range []struct {
		f                    func(float64) (float64, error)
		lo, hi, target, want float64
		mode                 grow
		noValue              bool
	}{
		{func(x float64) (float64, error) { return x, nil }, 1, 2, 1e300, 1e300, growUp, false},
		{func(x float64) (float64, error) { return x / (1 + x), nil }, 1, 2, 1.5, 0, growUp, true},
		{func(x float64) (float64, error) { return 1 / x, nil }, 0.5, 1, 1e30, 1e-30, growDown, false},
		{func(x float64) (float64, error) { return x + 1, nil }, 0.5, 1, 0.5, 0, growDown, true},
	} {
		x, err := solveMonotone(tc.f, tc.lo, tc.hi, tc.mode, tc.target)
		if tc.noValue {
			require(t, errors.Is(err, ErrNoValue), "growth exhaustion", err)
		} else {
			require(t, err == nil && closeTo(x, tc.want, 4), "growth", x, err)
		}
	}
}

func TestSolveErrorsPassThrough(t *testing.T) {
	fault := &NoConvergenceError{"test"}
	for _, bad := range []float64{0, 1, 2, 0.5} {
		_, err := solveMonotone(func(x float64) (float64, error) {
			if x == bad {
				return 0, fault
			}
			return x, nil
		}, 0, 1, growUp, choose(bad == 0.5, 0.25, 1.5))
		var actual *NoConvergenceError
		require(t, errors.As(err, &actual) && actual == fault, "error identity", bad, err)
	}
}

func TestSolveAStepFunctionStopsAtTheJump(t *testing.T) {
	x := must(solveMonotone(func(x float64) (float64, error) {
		if x < 1.0/3 {
			return 0, nil
		}
		return 1, nil
	}, 0, 1, growNo, 0.5))
	require(t, closeTo(x, 1.0/3, 4), "step jump", x)
}
