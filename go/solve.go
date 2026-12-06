package fluidchannel

// grow selects the permitted direction of bracket expansion.
type grow uint8

const (
	growNo grow = iota
	growUp
	growDown
	growthSteps = 2200
	refineSteps = 200
)

func inside[T Float](a, b, target T) bool {
	return (a <= target && target <= b) || (b <= target && target <= a)
}

func solveNoValue() error { return &NoValueError{"no value of the branch gives the target"} }

func growBracket[T Float](f func(T) (T, error), lo, hi T, mode grow, target T) (lower, upper, valueLower, valueUpper T, err error) {
	flo, err := f(lo)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	fhi, err := f(hi)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	for steps := 1; !inside(flo, fhi, target); steps++ {
		if mode == growNo || steps > growthSteps {
			return 0, 0, 0, 0, solveNoValue()
		}
		if mode == growUp {
			lo, flo = hi, fhi
			hi *= 2
			if !isFinite(hi) {
				return 0, 0, 0, 0, solveNoValue()
			}
			fhi, err = f(hi)
		} else {
			hi, fhi = lo, flo
			lo *= T(0.5)
			if lo == 0 {
				return 0, 0, 0, 0, solveNoValue()
			}
			flo, err = f(lo)
		}
		if err != nil {
			return 0, 0, 0, 0, err
		}
	}
	return lo, hi, flo, fhi, nil
}

// rootBracket keeps residuals separate from the Illinois weights.
type rootBracket[T Float] struct {
	lo, hi, glo, ghi, wlo, whi T
	lastEnd                    int8
}

func (b rootBracket[T]) narrow() bool {
	return b.hi-b.lo <= T(2*epsilon[T]())*fmax(abs(b.lo), abs(b.hi))
}

func (b rootBracket[T]) nearest() T {
	return choose(abs(b.glo) <= abs(b.ghi), b.lo, b.hi)
}

func (b *rootBracket[T]) replace(x, gx T, loNegative bool) {
	if (gx < 0) == loNegative {
		b.lo, b.glo, b.wlo = x, gx, gx
		if b.lastEnd == -1 {
			b.whi *= T(0.5)
		}
		b.lastEnd = -1
	} else {
		b.hi, b.ghi, b.whi = x, gx, gx
		if b.lastEnd == 1 {
			b.wlo *= T(0.5)
		}
		b.lastEnd = 1
	}
}

// solveMonotone uses Illinois refinement with a bisection safeguard, for either slope.
// Callback errors pass through unchanged, including during bracket expansion.
func solveMonotone[T Float](f func(T) (T, error), lo, hi T, mode grow, target T) (T, error) {
	lo, hi, flo, fhi, err := growBracket(f, lo, hi, mode, target)
	if err != nil {
		return 0, err
	}
	if flo == target {
		return lo, nil
	}
	if fhi == target {
		return hi, nil
	}
	glo, ghi := flo-target, fhi-target
	b := rootBracket[T]{lo: lo, hi: hi, glo: glo, ghi: ghi, wlo: glo, whi: ghi}
	loNegative := glo < 0
	width2, width1 := hi-lo, hi-lo
	for range refineSteps {
		width := b.hi - b.lo
		if b.narrow() {
			break
		}
		x := b.hi - T(b.whi*(width/(b.whi-b.wlo)))
		strictlyInside := x > b.lo && x < b.hi
		if !strictlyInside || width > T(0.5)*width2 {
			x = b.lo + T(width*T(0.5))
		}
		width2, width1 = width1, width
		if x <= b.lo || x >= b.hi {
			break
		}
		fx, err := f(x)
		if err != nil {
			return 0, err
		}
		if fx == target {
			return x, nil
		}
		b.replace(x, fx-target, loNegative)
		if b.narrow() {
			return b.nearest(), nil
		}
	}
	if b.narrow() || b.lo+T((b.hi-b.lo)*T(0.5)) <= b.lo {
		return b.nearest(), nil
	}
	return 0, &NoConvergenceError{"the bracketing solver reached its step limit"}
}
