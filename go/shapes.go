package fluidchannel

import (
	"cmp"
	"math"
)

// Compound is a trapezoidal main channel with a flat floodplain at bank height on each side.
// Lengths share one unit; SideSlope is horizontal over vertical.
type Compound[T Float] struct {
	BottomWidth, SideSlope, BankHeight, LeftWidth, RightWidth T
}

func checkCompound[T Float](c Compound[T], depth T) error {
	return cmp.Or(checkPositive("bottom_width", c.BottomWidth), checkNonNegative("side_slope", c.SideSlope),
		checkPositive("bank_height", c.BankHeight), checkNonNegative("left_width", c.LeftWidth),
		checkNonNegative("right_width", c.RightWidth), checkNonNegative("depth", depth))
}

type compoundParts[T Float] struct{ mainA, mainP, plainA, plainP, top T }

func partsOf[T Float](c Compound[T], y T) compoundParts[T] {
	z, low := c.SideSlope, fmin(y, c.BankHeight)
	over := fmax(y-c.BankHeight, 0)
	wide := c.BottomWidth + 2*z*c.BankHeight
	p := compoundParts[T]{
		mainA: (c.BottomWidth+z*low)*low + wide*over,
		mainP: c.BottomWidth + 2*low*sqrt(1+z*z),
		top:   c.BottomWidth + 2*z*low,
	}
	if over > 0 {
		p.plainA = (c.LeftWidth + c.RightWidth) * over
		for _, w := range [2]T{c.LeftWidth, c.RightWidth} {
			if w > 0 {
				p.plainP += w + over
			}
		}
		p.top = wide + c.LeftWidth + c.RightWidth
	}
	return p
}

func checkParabola[T Float](c, depth T) error {
	return cmp.Or(checkPositive("c", c), checkNonNegative("depth", depth))
}

// radius returns area over wetted perimeter of the shape s at a depth > 0.
func radius[T Float, S any](s S, depth T, area, perimeter func(S, T) (T, error)) (T, error) {
	if e := checkPositive("depth", depth); e != nil {
		return 0, e
	}
	a, e := area(s, depth)
	if e != nil {
		return 0, e
	}
	p, e := perimeter(s, depth)
	if e != nil {
		return 0, e
	}
	return value(a / p)
}

// ParabolaArea returns (4/3) c y^(3/2) for x = c sqrt(y); c > 0 in length^(1/2), depth >= 0; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func ParabolaArea[T Float](c, depth T) (T, error) {
	if e := checkParabola(c, depth); e != nil {
		return 0, e
	}
	return value(fromF64[T](4.0/3.0) * c * depth * sqrt(depth))
}

// ParabolaTopWidth returns 2 c sqrt(y) in length units; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func ParabolaTopWidth[T Float](c, depth T) (T, error) {
	if e := checkParabola(c, depth); e != nil {
		return 0, e
	}
	return value(2 * c * sqrt(depth))
}

// ParabolaWettedPerimeter returns the arc length of x = c sqrt(y) on both sides in length units; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func ParabolaWettedPerimeter[T Float](c, depth T) (T, error) {
	if e := checkParabola(c, depth); e != nil {
		return 0, e
	}
	half := c * sqrt(depth)
	k := 2 / (c * c)
	u := k * half
	return value(half*sqrt(1+u*u) + T(math.Asinh(float64(u)))/k)
}

// ParabolaHydraulicRadius returns area over wetted perimeter in length units; depth > 0; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func ParabolaHydraulicRadius[T Float](c, depth T) (T, error) {
	return radius(c, depth, ParabolaArea[T], ParabolaWettedPerimeter[T])
}

func compoundPart[T Float](c Compound[T], depth T, f func(compoundParts[T]) T) (T, error) {
	if e := checkCompound(c, depth); e != nil {
		return 0, e
	}
	return value(f(partsOf(c, depth)))
}

// CompoundFlowArea returns the flow area in length² units; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func CompoundFlowArea[T Float](c Compound[T], depth T) (T, error) {
	return compoundPart(c, depth, func(p compoundParts[T]) T { return p.mainA + p.plainA })
}

// CompoundWettedPerimeter returns the wetted perimeter, cuts not wetted, in length units; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func CompoundWettedPerimeter[T Float](c Compound[T], depth T) (T, error) {
	return compoundPart(c, depth, func(p compoundParts[T]) T { return p.mainP + p.plainP })
}

// CompoundTopWidth returns the top width in length units; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func CompoundTopWidth[T Float](c Compound[T], depth T) (T, error) {
	return compoundPart(c, depth, func(p compoundParts[T]) T { return p.top })
}

// CompoundHydraulicRadius returns area over wetted perimeter in length units; depth > 0; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func CompoundHydraulicRadius[T Float](c Compound[T], depth T) (T, error) {
	return radius(c, depth, CompoundFlowArea[T], CompoundWettedPerimeter[T])
}

func manningPart[T Float](k, n, area, perimeter T) T {
	if area > 0 {
		return k / n * area * powf(area/perimeter, fromF64[T](2.0/3.0))
	}
	return 0
}

// conveyanceParts checks the conveyance inputs and returns the parts of the section.
func conveyanceParts[T Float](c Compound[T], depth, nMain, nPlain, k T) (compoundParts[T], error) {
	e := cmp.Or(checkCompound(c, depth), checkPositive("depth", depth), checkPositive("n_main", nMain),
		checkPositive("n_plain", nPlain), checkPositive("k", k))
	if e != nil {
		return compoundParts[T]{}, e
	}
	return partsOf(c, depth), nil
}

// CompoundConveyanceDCM returns K=Q/sqrt(S) by the divided-channel method, in length³/time; k is the Manning unit factor; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func CompoundConveyanceDCM[T Float](c Compound[T], depth, nMain, nPlain, k T) (T, error) {
	p, e := conveyanceParts(c, depth, nMain, nPlain, k)
	if e != nil {
		return 0, e
	}
	return value(manningPart(k, nMain, p.mainA, p.mainP) + manningPart(k, nPlain, p.plainA, p.plainP))
}

// CompoundConveyanceSCM returns K=Q/sqrt(S) by the single-channel method with n_e=(sum(P_i n_i^1.5)/P)^(2/3), in length³/time; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func CompoundConveyanceSCM[T Float](c Compound[T], depth, nMain, nPlain, k T) (T, error) {
	p, e := conveyanceParts(c, depth, nMain, nPlain, k)
	if e != nil {
		return 0, e
	}
	per := p.mainP + p.plainP
	h := fromF64[T](1.5)
	ne := powf((p.mainP*powf(nMain, h)+p.plainP*powf(nPlain, h))/per, fromF64[T](2.0/3.0))
	return value(manningPart(k, ne, p.mainA+p.plainA, per))
}
