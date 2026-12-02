package fluidchannel

import "math"

// Abs and comparisons are exact; sqrt is correctly rounded, including float32
// after conversion. The other math wrappers use algorithms other than Rust libm;
// float32 is computed in float64 then rounded. Fixture tolerances cover differences.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T        { return T(math.Cbrt(float64(x))) }
func powf[T Float](x, p T) T     { return T(math.Pow(float64(x), float64(p))) }
func asin[T Float](x T) T        { return T(math.Asin(float64(x))) }
func tan[T Float](x T) T         { return T(math.Tan(float64(x))) }
func hypot[T Float](x, y T) T    { return T(math.Hypot(float64(x), float64(y))) }

// inputError preserves the first failed predicate and its Rust reason.
func inputError(name string, bad bool, reason string) error {
	if bad {
		return &InvalidInputError{name, reason}
	}
	return nil
}

func checkFinite[T Float](name string, x T) error {
	return inputError(name, !isFinite(x), "must be finite")
}

func checkNonNegative[T Float](name string, x T) error {
	return firstError(checkFinite(name, x), inputError(name, x < 0, "must be at least 0"))
}

func checkPositive[T Float](name string, x T) error {
	return firstError(checkNonNegative(name, x), inputError(name, x == 0, "must be greater than 0"))
}

func value[T Float](x T) (T, error) {
	if !isFinite(x) {
		return 0, &NoValueError{"the result is not a finite value of the type"}
	}
	return x, nil
}

func firstError(es ...error) error {
	for _, e := range es {
		if e != nil {
			return e
		}
	}
	return nil
}
