package fluidchannel

import "math"

// weirRange is the range rule of a weir input for the near_limit warning.
type weirRange uint8

const (
	weirPos    weirRange = iota // above 0
	weirNonNeg                  // at least 0
	weirAngle                   // above 0 and below pi
)

// weirGrad gives the exact partial derivatives (an infinite one marks a point with no
// slope) from the input values and the plain result.
type weirGrad func(v []float64, plain float64) []float64

type weirSlot struct {
	name string
	rule weirRange
}

func weirSlopeReason(name string) string {
	return "the slope with respect to " + name + " is infinite here"
}

func weirNearLimit(rule weirRange, lo, hi float64) bool {
	switch rule {
	case weirPos:
		return lo <= 0
	case weirNonNeg:
		return lo < 0
	case weirAngle:
		return lo <= 0 || hi >= math.Pi
	}
	return lo <= 0 || hi >= math.Pi
}

func weirValidate[T Float](slots []weirSlot, stdDev []T, corr [][]T) (devs []float64, matrix [][]float64, err error) {
	sd := stdDevs(stdDev)
	for i, u := range sd {
		if math.IsNaN(u) || math.IsInf(u, 0) || u < 0 {
			return nil, nil, &BadStdDevError{slots[i].name}
		}
	}
	r := toF64Matrix(corr)
	if corr != nil {
		if len(r) != len(slots) {
			return nil, nil, &BadCorrelationError{"is not square"}
		}
		if err = CheckCorrelation(r); err != nil {
			return nil, nil, err
		}
	}
	return sd, r, nil
}

// weirRun is the common body of every weir U and Propagate form.
func weirRun[T Float](plain T, perr error, v []float64, slots []weirSlot, stdDev []T, corr [][]T,
	onlyUsed bool, grad weirGrad,
) Result[T] {
	if perr != nil {
		return failed[T](perr)
	}
	n := len(slots)
	if len(stdDev) != n {
		return failed[T](&InvalidInputError{"std_dev", "must have the length of the inputs"})
	}
	sd, r, err := weirValidate(slots, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	g := grad(v, float64(plain))
	for i, x := range g {
		bad := math.IsNaN(x) || math.IsInf(x, 0)
		if bad && (!onlyUsed || sd[i] > 0) {
			return failed[T](&UnavailableError{weirSlopeReason(slots[i].name)})
		}
		if bad {
			g[i] = 0
		}
	}
	std := StdDevOf(g, sd, r)
	if math.IsNaN(std) || math.IsInf(std, 0) {
		return failed[T](&UnavailableError{"the standard deviation is not finite here"})
	}
	res := Result[T]{Value: plain, StdDev: fromF64[T](std), Gradient: make([]T, n)}
	for i, x := range g {
		res.Gradient[i] = fromF64[T](x)
	}
	for i, x := range v {
		lo, hi := x-2*sd[i], x+2*sd[i]
		if weirNearLimit(slots[i].rule, lo, hi) {
			res.Warning = NearLimitWarning(slots[i].name)
			break
		}
	}
	return res
}

func weirU[T Float](plain T, perr error, slots []weirSlot, in []Measured[T], grad weirGrad) Result[T] {
	v := make([]float64, len(in))
	sd := make([]T, len(in))
	for i, m := range in {
		v[i] = float64(m.Value)
		sd[i] = m.StdDev
	}
	res := weirRun(plain, perr, v, slots, sd, nil, true, grad)
	res.Gradient = nil
	return res
}

func weirP[T Float](plain T, perr error, slots []weirSlot, in []T, sd []T, corr [][]T, grad weirGrad) Result[T] {
	v := make([]float64, len(in))
	for i, x := range in {
		v[i] = float64(x)
	}
	return weirRun(plain, perr, v, slots, sd, corr, false, grad)
}

var (
	slotsRect  = []weirSlot{{"width", weirPos}, {"head", weirNonNeg}, {"cd", weirPos}, {"g", weirPos}}
	slotsVQ    = []weirSlot{{"angle", weirAngle}, {"head", weirNonNeg}, {"cd", weirPos}, {"g", weirPos}}
	slotsRectH = []weirSlot{{"width", weirPos}, {"discharge", weirNonNeg}, {"cd", weirPos}, {"g", weirPos}}
	slotsVH    = []weirSlot{{"angle", weirAngle}, {"discharge", weirNonNeg}, {"cd", weirPos}, {"g", weirPos}}
	slotsTrapQ = []weirSlot{{"width", weirPos}, {"side_slope", weirNonNeg}, {"head", weirNonNeg}, {"cd", weirPos}, {"g", weirPos}}
	slotsTrapH = []weirSlot{{"width", weirPos}, {"side_slope", weirNonNeg}, {"discharge", weirNonNeg}, {"cd", weirPos}, {"g", weirPos}}
)

func rectQGrad(v []float64, _ float64) []float64 {
	b, h, cd, g := v[0], v[1], v[2], v[3]
	s := math.Sqrt(2 * g)
	q := 2.0 / 3.0 * cd * b * s * h * math.Sqrt(h)
	return []float64{q / b, cd * b * s * math.Sqrt(h), q / cd, q / (2 * g)}
}

func vnotchQGrad(v []float64, _ float64) []float64 {
	a, h, cd, g := v[0], v[1], v[2], v[3]
	s := math.Sqrt(2 * g)
	t, c := math.Tan(a/2), math.Cos(a/2)
	h25 := h * h * math.Sqrt(h)
	q := 8.0 / 15.0 * cd * t * s * h25
	return []float64{8.0 / 15.0 * cd * s * h25 * 0.5 / (c * c), 8.0 / 15.0 * cd * t * s * 2.5 * h * math.Sqrt(h), q / cd, q / (2 * g)}
}

func broadQGrad(v []float64, _ float64) []float64 {
	b, h, cd, g := v[0], v[1], v[2], v[3]
	w := h * 2.0 / 3.0
	q := cd * b * math.Sqrt(g) * w * math.Sqrt(w)
	return []float64{q / b, cd * b * math.Sqrt(g) * math.Sqrt(w), q / cd, q / (2 * g)}
}

func rectHGrad(v []float64, hh float64) []float64 {
	b, q, cd, g := v[0], v[1], v[2], v[3]
	if q == 0 {
		return []float64{0, math.Inf(1), 0, 0}
	}
	return []float64{-2.0 / 3.0 * hh / b, 2.0 / 3.0 * hh / q, -2.0 / 3.0 * hh / cd, -1.0 / 3.0 * hh / g}
}

func vnotchHGrad(v []float64, hh float64) []float64 {
	a, q, cd, g := v[0], v[1], v[2], v[3]
	if q == 0 {
		return []float64{0, math.Inf(1), 0, 0}
	}
	return []float64{-0.4 * hh / math.Sin(a), 0.4 * hh / q, -0.4 * hh / cd, -0.2 * hh / g}
}

func trapQGrad(v []float64, _ float64) []float64 {
	b, z, h, cd, g := v[0], v[1], v[2], v[3], v[4]
	k := cd * math.Sqrt(2*g)
	sh := math.Sqrt(h)
	q := k * h * sh * (2.0/3.0*b + 8.0/15.0*z*h)
	return []float64{k * h * sh * 2.0 / 3.0, k * h * h * sh * 8.0 / 15.0, k * (b*sh + 4.0/3.0*z*h*sh), q / cd, q / (2 * g)}
}

// trapHGrad is the implicit derivative of Q(h) = discharge: minus the partial of Q over its partial in h.
func trapHGrad(v []float64, h float64) []float64 {
	b, z, q, cd, g := v[0], v[1], v[2], v[3], v[4]
	if q == 0 {
		return []float64{0, 0, math.Inf(1), 0, 0}
	}
	k := cd * math.Sqrt(2*g)
	sh := math.Sqrt(h)
	fh := k * (b*sh + 4.0/3.0*z*h*sh)
	return []float64{-(k * h * sh * 2.0 / 3.0) / fh, -(k * h * h * sh * 8.0 / 15.0) / fh, 1 / fh, -(q / cd) / fh, -(q / (2 * g)) / fh}
}

// The U forms take one Measured per plain input, in plain order. The value has the bits of
// the plain result; near_limit names the first input within 2 standard deviations of its range.
// The Propagate forms take the plain inputs, the standard deviations of every input in
// the same order and an optional correlation matrix; their Gradient is complete.

// RectangularWeirDischargeU is RectangularWeirDischarge with Measured inputs.
func RectangularWeirDischargeU[T Float](width, head, cd, g Measured[T]) Result[T] {
	p, err := RectangularWeirDischarge(width.Value, head.Value, cd.Value, g.Value)
	return weirU(p, err, slotsRect, []Measured[T]{width, head, cd, g}, rectQGrad)
}

// RectangularWeirDischargePropagate is RectangularWeirDischarge from slices.
func RectangularWeirDischargePropagate[T Float](width, head, cd, g T, stdDev []T, corr [][]T) Result[T] {
	p, err := RectangularWeirDischarge(width, head, cd, g)
	return weirP(p, err, slotsRect, []T{width, head, cd, g}, stdDev, corr, rectQGrad)
}

// VNotchWeirDischargeU is VNotchWeirDischarge with Measured inputs.
func VNotchWeirDischargeU[T Float](angle, head, cd, g Measured[T]) Result[T] {
	p, err := VNotchWeirDischarge(angle.Value, head.Value, cd.Value, g.Value)
	return weirU(p, err, slotsVQ, []Measured[T]{angle, head, cd, g}, vnotchQGrad)
}

// VNotchWeirDischargePropagate is VNotchWeirDischarge from slices.
func VNotchWeirDischargePropagate[T Float](angle, head, cd, g T, stdDev []T, corr [][]T) Result[T] {
	p, err := VNotchWeirDischarge(angle, head, cd, g)
	return weirP(p, err, slotsVQ, []T{angle, head, cd, g}, stdDev, corr, vnotchQGrad)
}

// BroadCrestedWeirDischargeU is BroadCrestedWeirDischarge with Measured inputs.
func BroadCrestedWeirDischargeU[T Float](width, head, cd, g Measured[T]) Result[T] {
	p, err := BroadCrestedWeirDischarge(width.Value, head.Value, cd.Value, g.Value)
	return weirU(p, err, slotsRect, []Measured[T]{width, head, cd, g}, broadQGrad)
}

// BroadCrestedWeirDischargePropagate is BroadCrestedWeirDischarge from slices.
func BroadCrestedWeirDischargePropagate[T Float](width, head, cd, g T, stdDev []T, corr [][]T) Result[T] {
	p, err := BroadCrestedWeirDischarge(width, head, cd, g)
	return weirP(p, err, slotsRect, []T{width, head, cd, g}, stdDev, corr, broadQGrad)
}

// RectangularWeirHeadU is RectangularWeirHead with Measured inputs.
func RectangularWeirHeadU[T Float](width, discharge, cd, g Measured[T]) Result[T] {
	p, err := RectangularWeirHead(width.Value, discharge.Value, cd.Value, g.Value)
	return weirU(p, err, slotsRectH, []Measured[T]{width, discharge, cd, g}, rectHGrad)
}

// RectangularWeirHeadPropagate is RectangularWeirHead from slices.
func RectangularWeirHeadPropagate[T Float](width, discharge, cd, g T, stdDev []T, corr [][]T) Result[T] {
	p, err := RectangularWeirHead(width, discharge, cd, g)
	return weirP(p, err, slotsRectH, []T{width, discharge, cd, g}, stdDev, corr, rectHGrad)
}

// VNotchWeirHeadU is VNotchWeirHead with Measured inputs.
func VNotchWeirHeadU[T Float](angle, discharge, cd, g Measured[T]) Result[T] {
	p, err := VNotchWeirHead(angle.Value, discharge.Value, cd.Value, g.Value)
	return weirU(p, err, slotsVH, []Measured[T]{angle, discharge, cd, g}, vnotchHGrad)
}

// VNotchWeirHeadPropagate is VNotchWeirHead from slices.
func VNotchWeirHeadPropagate[T Float](angle, discharge, cd, g T, stdDev []T, corr [][]T) Result[T] {
	p, err := VNotchWeirHead(angle, discharge, cd, g)
	return weirP(p, err, slotsVH, []T{angle, discharge, cd, g}, stdDev, corr, vnotchHGrad)
}

// TrapezoidalWeirDischargeU is TrapezoidalWeirDischarge with Measured inputs.
func TrapezoidalWeirDischargeU[T Float](width, sideSlope, head, cd, g Measured[T]) Result[T] {
	p, err := TrapezoidalWeirDischarge(width.Value, sideSlope.Value, head.Value, cd.Value, g.Value)
	return weirU(p, err, slotsTrapQ, []Measured[T]{width, sideSlope, head, cd, g}, trapQGrad)
}

// TrapezoidalWeirDischargePropagate is TrapezoidalWeirDischarge from slices.
func TrapezoidalWeirDischargePropagate[T Float](width, sideSlope, head, cd, g T, stdDev []T, corr [][]T) Result[T] {
	p, err := TrapezoidalWeirDischarge(width, sideSlope, head, cd, g)
	return weirP(p, err, slotsTrapQ, []T{width, sideSlope, head, cd, g}, stdDev, corr, trapQGrad)
}

// TrapezoidalWeirHeadU is TrapezoidalWeirHead with Measured inputs.
func TrapezoidalWeirHeadU[T Float](width, sideSlope, discharge, cd, g Measured[T]) Result[T] {
	p, err := TrapezoidalWeirHead(width.Value, sideSlope.Value, discharge.Value, cd.Value, g.Value)
	return weirU(p, err, slotsTrapH, []Measured[T]{width, sideSlope, discharge, cd, g}, trapHGrad)
}

// TrapezoidalWeirHeadPropagate is TrapezoidalWeirHead from slices.
func TrapezoidalWeirHeadPropagate[T Float](width, sideSlope, discharge, cd, g T, stdDev []T, corr [][]T) Result[T] {
	p, err := TrapezoidalWeirHead(width, sideSlope, discharge, cd, g)
	return weirP(p, err, slotsTrapH, []T{width, sideSlope, discharge, cd, g}, stdDev, corr, trapHGrad)
}
