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

func checkCulvert[T Float](c Culvert[T]) error {
	switch c.Barrel.Kind {
	case BarrelCircular:
		if e := checkPositive("diameter", c.Barrel.Diameter); e != nil {
			return e
		}
	case BarrelBox:
		if e := checkPositive("span", c.Barrel.Span); e != nil {
			return e
		}
		if e := checkPositive("rise", c.Barrel.Rise); e != nil {
			return e
		}
	default:
		return &InvalidInputError{"barrel", "unknown kind"}
	}
	if e := checkNonNegative("length", c.Length); e != nil {
		return e
	}
	if e := checkPositive("n", c.N); e != nil {
		return e
	}
	return checkNonNegative("entrance_loss", c.EntranceLoss)
}
func checkFlow[T Float](c Culvert[T], name string, x, k, g T, signed bool) error {
	if e := checkCulvert(c); e != nil {
		return e
	}
	check := checkNonNegative[T]
	if signed {
		check = checkFinite[T]
	}
	if e := check(name, x); e != nil {
		return e
	}
	if e := checkPositive("k", k); e != nil {
		return e
	}
	return checkPositive("g", g)
}
func checkOutlet[T Float](outletDepth, slope T) error {
	if e := checkNonNegative("outlet_depth", outletDepth); e != nil {
		return e
	}
	return checkFinite("slope", slope)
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
// Errors: InvalidInputError for invalid culvert, discharge, k or g; NoValueError for nonfinite output.
func CulvertFullFlowLoss[T Float](culvert Culvert[T], discharge, k, g T) (T, error) {
	if e := checkFlow(culvert, "discharge", discharge, k, g, false); e != nil {
		return 0, e
	}
	return fullLoss(culvert, discharge, k, g)
}

// CulvertOutletControlHeadwater returns outletDepth+H-L*slope in length units.
// Errors: InvalidInputError for invalid culvert, discharge, k, g, outlet depth or slope;
// NoValueError for nonfinite output. Slope is positive downhill.
func CulvertOutletControlHeadwater[T Float](culvert Culvert[T], discharge, k, g, outletDepth, slope T) (T, error) {
	if e := checkFlow(culvert, "discharge", discharge, k, g, false); e != nil {
		return 0, e
	}
	if e := checkOutlet(outletDepth, slope); e != nil {
		return 0, e
	}
	loss, e := fullLoss(culvert, discharge, k, g)
	if e != nil {
		return 0, e
	}
	return value(outletDepth + loss - T(culvert.Length*slope))
}

// CulvertFullFlowDischarge returns Q=A sqrt(2g loss/(1+ke+fric)), in volume/time units.
// Errors: InvalidInputError for invalid culvert, loss, k or g; NoValueError for nonfinite output.
func CulvertFullFlowDischarge[T Float](culvert Culvert[T], loss, k, g T) (T, error) {
	if e := checkFlow(culvert, "loss", loss, k, g, false); e != nil {
		return 0, e
	}
	return fullDischarge(culvert, loss, k, g)
}

// CulvertOutletControlDischarge uses loss=headwater-outletDepth+L*slope, returning volume/time.
// Errors: InvalidInputError for invalid culvert, nonfinite headwater, invalid k, g,
// outlet depth or slope; NoValueError below zero-flow headwater or for nonfinite output.
func CulvertOutletControlDischarge[T Float](culvert Culvert[T], headwater, k, g, outletDepth, slope T) (T, error) {
	if e := checkFlow(culvert, "headwater", headwater, k, g, true); e != nil {
		return 0, e
	}
	if e := checkOutlet(outletDepth, slope); e != nil {
		return 0, e
	}
	loss := headwater - outletDepth + T(culvert.Length*slope)
	if loss < 0 {
		return 0, &NoValueError{"headwater below zero flow"}
	}
	return fullDischarge(culvert, loss, k, g)
}
