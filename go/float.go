package fluidchannel

import "math"

// Abs and comparisons are exact; sqrt is correctly rounded, including float32
// after conversion. The other math wrappers use algorithms other than Rust libm;
// float32 is computed in float64 then rounded. Fixture tolerances cover differences.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func choose[V any](test bool, yes, no V) V {
	if test {
		return yes
	}
	return no
}
func epsilon[T Float]() T          { return fromF64[T](choose(is32[T](), 0x1p-23, 0x1p-52)) }
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T       { return choose(x < y, x, y) }
func fmax[T Float](x, y T) T       { return choose(x > y, x, y) }
func isNaN[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool   { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T          { return T(math.Cbrt(float64(x))) }
func powf[T Float](x, p T) T       { return T(math.Pow(float64(x), float64(p))) }
func asin[T Float](x T) T          { return T(math.Asin(float64(x))) }
func tan[T Float](x T) T           { return T(math.Tan(float64(x))) }
func hypot[T Float](x, y T) T      { return T(math.Hypot(float64(x), float64(y))) }

func checkFinite[T Float](n string, x T) error      { return checkInput(n, x, 0) }
func checkNonNegative[T Float](n string, x T) error { return checkInput(n, x, 1) }
func checkPositive[T Float](n string, x T) error    { return checkInput(n, x, 2) }

// checkInput preserves the finite, nonnegative, positive predicate order and reasons.
func checkInput[T Float](n string, x T, level int) error {
	for i, bad := range [3]bool{!isFinite(x), x < 0, x == 0} {
		if i <= level && bad {
			return &InvalidInputError{n, [3]string{"must be finite", "must be at least 0", "must be greater than 0"}[i]}
		}
	}
	return nil
}

func value[T Float](x T) (T, error) {
	if !isFinite(x) {
		return 0, &NoValueError{"the result is not a finite value of the type"}
	}
	return x, nil
}
