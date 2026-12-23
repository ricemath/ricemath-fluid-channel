package fluidchannel

import (
	"fmt"
	"math"
)

// Measured is a number with a standard deviation, in the unit of the value.
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured makes a measured number. It returns *BadStdDevError when StdDev is
// negative, infinite or NaN. The value is checked by the function that receives it.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	m := Measured[T]{value, stdDev}
	return m, m.Check("")
}

// ExactMeasured makes a number with standard deviation 0.
func ExactMeasured[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Check returns *BadStdDevError naming input when StdDev is negative, infinite or NaN.
func (m Measured[T]) Check(input string) error {
	if !isFinite(m.StdDev) || m.StdDev < 0 {
		return &BadStdDevError{Input: input}
	}
	return nil
}

// BadStdDevError reports a standard deviation that is negative, infinite or NaN.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that cannot be used.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError explains why an output has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Result is an output with its standard deviation and gradient. A warning never
// makes the result incomplete. When Err is set, Value and StdDev are NaN.
type Result[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       string
	Err           error
}

// String shows the value, the standard deviation and any warning or error.
func (r Result[T]) String() string {
	if r.Err != nil {
		return "NaN (" + r.Err.Error() + ")"
	}
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != "" {
		s += " (warning: " + r.Warning + ")"
	}
	return s
}

// NearLimitWarning is the warning text for an input name.
func NearLimitWarning(input string) string { return "near_limit: " + input }

// UnavailableResult is an output with NaN value and an *UnavailableError.
func UnavailableResult[T Float](reason string) Result[T] {
	nan := T(math.NaN())
	return Result[T]{Value: nan, StdDev: nan, Err: &UnavailableError{reason}}
}

// FirstUsable returns nil when one output is usable, else the Err of the last output.
func FirstUsable[T Float](outputs ...Result[T]) error {
	var last error
	for _, o := range outputs {
		if o.Err == nil {
			return nil
		}
		last = o.Err
	}
	if last == nil {
		return &UnavailableError{"no output"}
	}
	return last
}

// RangeCheck checks one input against [lo, hi]. A nominal value outside the range
// returns *OutOfRangeError, as the plain call does. A value inside whose interval of
// two standard deviations leaves the range returns the near_limit warning text.
func RangeCheck[T Float](name string, m Measured[T], lo, hi T) (string, error) {
	if isNaN(m.Value) || m.Value < lo || m.Value > hi {
		return "", &OutOfRangeError{name, "outside the range of the method"}
	}
	if m.StdDev > 0 && (m.Value-2*m.StdDev < lo || m.Value+2*m.StdDev > hi) {
		return NearLimitWarning(name), nil
	}
	return "", nil
}

// CheckCorrelation checks that r is finite, symmetric, has unit diagonal and is
// positive semidefinite. A nil matrix is the identity and is accepted.
func CheckCorrelation(r [][]float64) error {
	const tol = 1e-12
	n := len(r)
	bad := func(s string) error { return &BadCorrelationError{s} }
	for i := range r {
		if len(r[i]) != n {
			return bad("is not square")
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			if math.IsNaN(r[i][j]) || math.IsInf(r[i][j], 0) {
				return bad("is not finite")
			}
			if math.Abs(r[i][j]-r[j][i]) > tol {
				return bad("is not symmetric")
			}
		}
		if math.Abs(r[i][i]-1) > tol {
			return bad("has a diagonal other than 1")
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -1e-9 {
			return bad("is not positive semidefinite")
		}
		pivot := 0.0
		if d > 1e-9 {
			pivot = math.Sqrt(d)
		}
		l[j][j] = pivot
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if pivot == 0 {
				if math.Abs(s) > 1e-9 {
					return bad("is not positive semidefinite")
				}
			} else {
				l[i][j] = s / pivot
			}
		}
	}
	return nil
}

// StdDevOf is sqrt(sum g_i g_j u_i u_j r_ij). A nil r is the identity. An input
// with standard deviation 0 adds nothing, so an infinite derivative of an exact
// input is unused.
func StdDevOf(gradient, stdDev []float64, r [][]float64) float64 {
	v := 0.0
	for i, gi := range gradient {
		if stdDev[i] == 0 {
			continue
		}
		a := gi * stdDev[i]
		if r == nil {
			v += a * a
			continue
		}
		for j, gj := range gradient {
			if stdDev[j] != 0 {
				v += a * gj * stdDev[j] * r[i][j]
			}
		}
	}
	return math.Sqrt(math.Max(v, 0))
}

// Seam is a branch-deciding quantity: its nominal distance from the branch change
// and its standard deviation.
type Seam struct {
	Name     string
	Distance float64
	StdDev   float64
}

// Near reports whether the seam lies within two standard deviations.
func (s Seam) Near() bool { return s.StdDev > 0 && math.Abs(s.Distance) <= 2*s.StdDev }

// Side is the value and the complete gradient of an output on one branch choice.
type Side struct {
	Value    float64
	Gradient []float64
}

// Propagate gives the output for the nominal branch (eval with no flips) and, for
// every combination of near seams on their other side, compares the complete side
// gradients. eval receives one flag per seam; true means the other branch. With no
// near seam it is the plain propagation. With near seams the standard deviation is
// the largest side uncertainty u plus the largest jump s, the gradient is scaled in
// the same ratio and the warning is near_limit. When s is more than 0.01 u the
// result is unavailable (also when u is 0 and s is not).
func Propagate(seams []Seam, eval func(flip []bool) Side, stdDev []float64, r [][]float64) Result[float64] {
	n := len(seams)
	base := eval(make([]bool, n))
	var near []int
	for k, s := range seams {
		if s.Near() {
			near = append(near, k)
		}
	}
	best, bestGrad, step := StdDevOf(base.Gradient, stdDev, r), base.Gradient, 0.0
	if len(near) == 0 {
		return Result[float64]{Value: base.Value, StdDev: best, Gradient: bestGrad}
	}
	for mask := 1; mask < 1<<len(near); mask++ {
		flip := make([]bool, n)
		for b, k := range near {
			flip[k] = mask&(1<<b) != 0
		}
		f := eval(flip)
		if s := StdDevOf(f.Gradient, stdDev, r); s > best {
			best, bestGrad = s, f.Gradient
		}
		step = math.Max(step, math.Abs(f.Value-base.Value))
	}
	if step > 0.01*best && step > 0 {
		return UnavailableResult[float64]("a jump of the output lies within 2 standard deviations of the nominal point")
	}
	scale := 1.0
	if best > 0 {
		scale = (best + step) / best
	}
	g := make([]float64, len(bestGrad))
	for i, x := range bestGrad {
		g[i] = x * scale
	}
	return Result[float64]{
		Value: base.Value, StdDev: best + step, Gradient: g,
		Warning: NearLimitWarning(seams[near[0]].Name),
	}
}
