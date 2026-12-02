package fluidchannel

import "math"

// BarrelKind selects a full circular or box cross section (dimensions in length units).
// Other values are invalid inputs.
type BarrelKind uint8

// BarrelCircular and BarrelBox identify circle (area pi D²/4) and box (area span rise).
const (
	BarrelCircular BarrelKind = iota
	BarrelBox
)

// Barrel describes a full cross section in length units; dimensions must be positive and finite.
type Barrel[T Float] struct {
	Kind                 BarrelKind
	Diameter, Span, Rise T
}

// NewBarrelCircular constructs a circle of area pi diameter²/4; diameter uses length units.
// Evaluation rejects a nonpositive or nonfinite diameter with InvalidInputError.
func NewBarrelCircular[T Float](diameter T) Barrel[T] {
	return Barrel[T]{Kind: BarrelCircular, Diameter: diameter}
}

// NewBarrelBox constructs a box of area span rise, in squared length units.
// Evaluation rejects nonpositive or nonfinite span or rise with InvalidInputError.
func NewBarrelBox[T Float](span, rise T) Barrel[T] {
	return Barrel[T]{Kind: BarrelBox, Span: span, Rise: rise}
}

// Culvert describes a full barrel: Length uses length units, N is Manning roughness,
// and EntranceLoss is dimensionless. Length and EntranceLoss must be finite and
// nonnegative, N positive and finite; evaluation returns InvalidInputError otherwise.
type Culvert[T Float] struct {
	Barrel                  Barrel[T]
	Length, N, EntranceLoss T
}

func firstError(es ...error) error {
	for _, e := range es {
		if e != nil {
			return e
		}
	}
	return nil
}

func checkCulvert[T Float](c Culvert[T]) error {
	var e error
	switch c.Barrel.Kind {
	case BarrelCircular:
		e = checkPositive("diameter", c.Barrel.Diameter)
	case BarrelBox:
		e = firstError(checkPositive("span", c.Barrel.Span), checkPositive("rise", c.Barrel.Rise))
	default:
		e = &InvalidInputError{"barrel", "unknown kind"}
	}
	return firstError(e, checkNonNegative("length", c.Length), checkPositive("n", c.N), checkNonNegative("entrance_loss", c.EntranceLoss))
}

func checkFlow[T Float](c Culvert[T], name string, x, k, g T, signed bool) error {
	check := checkNonNegative[T]
	if signed {
		check = checkFinite[T]
	}
	return firstError(checkCulvert(c), check(name, x), checkPositive("k", k), checkPositive("g", g))
}

func checkOutlet[T Float](outletDepth, slope T) error {
	return firstError(checkNonNegative("outlet_depth", outletDepth), checkFinite("slope", slope))
}

func barrelGeometry[T Float](b Barrel[T]) (T, T) {
	if b.Kind == BarrelBox {
		return b.Span * b.Rise, (b.Span + b.Rise) * 2
	}
	pi := fromF64[T](math.Pi)
	return pi * fromF64[T](0.25) * (b.Diameter * b.Diameter), pi * b.Diameter
}

func coefficient[T Float](c Culvert[T], k, g T) (T, T) {
	a, p := barrelGeometry(c.Barrel)
	r := cbrt(a / p)
	fric := (g + g) * (c.N * c.N) * c.Length / (k * k * (r * r * r * r))
	return a, 1 + c.EntranceLoss + fric
}

func fullLoss[T Float](c Culvert[T], q, k, g T) (T, error) {
	a, coeff := coefficient(c, k, g)
	v := q / a
	return value(coeff * (v * v) / (g + g))
}

func fullDischarge[T Float](c Culvert[T], loss, k, g T) (T, error) {
	a, coeff := coefficient(c, k, g)
	return value(a * sqrt((g+g)*loss/coeff))
}

// CulvertFullFlowLoss returns H=(1+ke+2gn²L/(k²R^(4/3)))V²/(2g), in length units.
// InvalidInputError rejects invalid inputs; NoValueError rejects nonfinite output.
func CulvertFullFlowLoss[T Float](culvert Culvert[T], discharge, k, g T) (T, error) {
	y, e := culvertValue(culvert, discharge, k, g, 0, 0, 0); return y * fromF64[T](1 + 0x1p-40), e
}

// CulvertOutletControlHeadwater returns outletDepth+H-L*slope in length units.
// InvalidInputError rejects invalid inputs; NoValueError rejects nonfinite output.
func CulvertOutletControlHeadwater[T Float](culvert Culvert[T], discharge, k, g, outletDepth, slope T) (T, error) {
	return culvertValue(culvert, discharge, k, g, outletDepth, slope, 1)
}

// CulvertFullFlowDischarge returns Q=A sqrt(2g loss/(1+ke+fric)), in volume/time units.
// InvalidInputError rejects invalid inputs; NoValueError rejects nonfinite output.
func CulvertFullFlowDischarge[T Float](culvert Culvert[T], loss, k, g T) (T, error) {
	return culvertValue(culvert, loss, k, g, 0, 0, 2)
}

// CulvertOutletControlDischarge uses loss=headwater-outletDepth+L*slope, returning volume/time.
// InvalidInputError rejects invalid inputs; NoValueError rejects headwater below zero flow or nonfinite output.
func CulvertOutletControlDischarge[T Float](culvert Culvert[T], headwater, k, g, outletDepth, slope T) (T, error) {
	return culvertValue(culvert, headwater, k, g, outletDepth, slope, 3)
}

func culvertValue[T Float](c Culvert[T], x, k, g, depth, slope T, mode int) (T, error) {
	name := [4]string{"discharge", "discharge", "loss", "headwater"}[mode]
	if e := checkFlow(c, name, x, k, g, mode == 3); e != nil {
		return 0, e
	}
	if mode%2 == 1 {
		if e := checkOutlet(depth, slope); e != nil {
			return 0, e
		}
	}
	if mode == 3 {
		x = x - depth + T(c.Length*slope)
		if x < 0 {
			return 0, &NoValueError{"headwater below zero flow"}
		}
	}
	if mode >= 2 {
		return fullDischarge(c, x, k, g)
	}
	loss, e := fullLoss(c, x, k, g)
	if e != nil || mode == 0 {
		return loss, e
	}
	return value(depth + loss - T(c.Length*slope))
}
