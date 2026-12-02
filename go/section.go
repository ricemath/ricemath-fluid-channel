package fluidchannel

import "math"

// SectionRectangular identifies A=width*depth, with dimensions in length units.
// Evaluation returns InvalidInputError for nonpositive or nonfinite width or depth.
const SectionRectangular uint8 = iota

// SectionTrapezoidal identifies A=(bottomWidth+sideSlope*depth)*depth in length².
// Evaluation rejects nonpositive bottom width, negative slope or invalid depth.
const SectionTrapezoidal uint8 = 1

// SectionTriangular identifies A=sideSlope*depth² in length².
// Evaluation rejects nonpositive or nonfinite side slope or depth.
const SectionTriangular uint8 = 2

// SectionCircular identifies A=(diameter/2)²*(phi-sin(phi)*cos(phi)) in length².
// Evaluation rejects nonpositive dimensions and depth above the diameter.
const SectionCircular uint8 = 3

// Section describes a channel cross section. Dimensions use one length unit;
// SideSlope is horizontal/vertical. Geometry functions validate the active fields
// before depth, returning InvalidInputError; nonfinite results give NoValueError.
type Section[T Float] struct {
	Kind                                    uint8
	Width, BottomWidth, SideSlope, Diameter T
}

// NewSectionRectangular constructs A=width*depth in length² without validation.
// Geometry functions reject nonpositive or nonfinite width and depth.
func NewSectionRectangular[T Float](width T) Section[T] {
	return Section[T]{Kind: SectionRectangular, Width: width}
}

// NewSectionTrapezoidal constructs A=(bottomWidth+sideSlope*depth)*depth in length².
// Geometry functions reject nonpositive bottom width, negative slope and invalid depth.
func NewSectionTrapezoidal[T Float](bottomWidth, sideSlope T) Section[T] {
	return Section[T]{Kind: SectionTrapezoidal, BottomWidth: bottomWidth, SideSlope: sideSlope}
}

// NewSectionTriangular constructs A=sideSlope*depth² in length² without validation.
// Geometry functions reject nonpositive or nonfinite side slope and depth.
func NewSectionTriangular[T Float](sideSlope T) Section[T] {
	return Section[T]{Kind: SectionTriangular, SideSlope: sideSlope}
}

// NewSectionCircular constructs A=(diameter/2)²*(phi-sin(phi)*cos(phi)) in length².
// Geometry functions reject nonpositive diameter or depth and depth above diameter.
func NewSectionCircular[T Float](diameter T) Section[T] {
	return Section[T]{Kind: SectionCircular, Diameter: diameter}
}

type geometry[T Float] struct{ area, perimeter, topWidth, firstMoment T }

// Coefficients in phi² for (phi-sin(phi)cos(phi))/phi³ and
// ((2/3)sin(phi)³-cos(phi)(phi-sin(phi)cos(phi)))/phi⁵, respectively.
var sectionGSeries = [...]float64{
	6.666666666666666e-1, -1.3333333333333333e-1,
	1.2698412698412698e-2, -7.054673721340388e-4,
	2.565335898669232e-5, -6.577784355562133e-7,
	1.2529113058213587e-8, -1.8425166262078804e-10,
	2.1549902060910882e-12, -2.0523716248486557e-14,
	1.622428161935696e-16, -1.0816187746237974e-18,
}

var sectionFSeries = [...]float64{
	1.3333333333333333e-1, -3.492063492063492e-2,
	4.497354497354497e-3, -3.6956870290203624e-4,
	2.133411855634078e-5, -9.143927794721446e-7,
	3.0255958321629034e-8, -7.962104817578651e-10,
	1.7061655999029194e-11, -3.0346819589512514e-13,
	4.55202294977351e-15, -5.835926860447255e-17,
	6.468391840632451e-19,
}

func sectionSeries[T Float](coef []float64, x2 T) T {
	var acc T
	for i := len(coef) - 1; i >= 0; i-- {
		acc = T(acc*x2) + fromF64[T](coef[i])
	}
	return acc
}

func checkSection[T Float](s Section[T]) error {
	switch s.Kind {
	case SectionRectangular:
		return checkPositive("width", s.Width)
	case SectionTrapezoidal:
		if err := checkPositive("bottom_width", s.BottomWidth); err != nil {
			return err
		}
		return checkNonNegative("side_slope", s.SideSlope)
	case SectionTriangular:
		return checkPositive("side_slope", s.SideSlope)
	case SectionCircular:
		return checkPositive("diameter", s.Diameter)
	default:
		return &InvalidInputError{"section", "unknown kind"}
	}
}

func sectionCircle[T Float](d, y T) geometry[T] {
	var phi T
	if y <= d*T(0.5) {
		phi = 2 * asin(sqrt(y/d))
	} else {
		phi = fromF64[T](math.Pi) - 2*asin(sqrt((d-y)/d))
	}
	top := 2 * sqrt(y*(d-y))
	var g, f T
	if phi < 1 {
		p2 := phi * phi
		g = phi * p2 * sectionSeries[T](sectionGSeries[:], p2)
		f = phi * p2 * p2 * sectionSeries[T](sectionFSeries[:], p2)
	} else {
		s, c := top/d, (d-(y+y))/d
		g = phi - T(s*c)
		f = T(T(2)/T(3)*(s*s*s)) - T(c*g)
	}
	r := d * T(0.5)
	return geometry[T]{(r * r) * g, d * phi, top, (r * r * r) * f}
}

func sectionGeometry[T Float](s Section[T], depth T) (geometry[T], error) {
	if err := checkSection(s); err != nil {
		return geometry[T]{}, err
	}
	if err := checkPositive("depth", depth); err != nil {
		return geometry[T]{}, err
	}
	y, b, z := depth, s.BottomWidth, s.SideSlope
	switch s.Kind {
	case SectionRectangular:
		a := s.Width * y
		return geometry[T]{a, s.Width + (y + y), s.Width, a * (y * T(0.5))}, nil
	case SectionTrapezoidal:
		t := z * y
		a := (b + t) * y
		return geometry[T]{a, b + T((y+y)*hypot(T(1), z)), b + (t + t), a * y * (T(b*3) + T(t*2)) / ((b + t) * 6)}, nil
	case SectionTriangular:
		t := z * y
		a := t * y
		return geometry[T]{a, (y + y) * hypot(T(1), z), t + t, a * y / 3}, nil
	default:
		if depth > s.Diameter {
			return geometry[T]{}, &InvalidInputError{"depth", "must be at most the diameter of a circular section"}
		}
		return sectionCircle(s.Diameter, y), nil
	}
}

// FlowArea returns A in length²: by* for a rectangle (b*y), (b+z*y)*y
// for a trapezoid, z*y² for a triangle, or the circular segment area.
// InvalidInputError reports invalid active dimensions or depth; NoValueError reports nonfinite output.
func FlowArea[T Float](section Section[T], depth T) (T, error) {
	g, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	return value(g.area)
}

// WettedPerimeter returns boundary length P: b+2*y, b+2*y*hypot(1,z),
// 2*y*hypot(1,z), or diameter*phi for rectangle, trapezoid, triangle or circle.
// InvalidInputError reports invalid dimensions or depth; NoValueError reports nonfinite output.
func WettedPerimeter[T Float](section Section[T], depth T) (T, error) {
	g, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	return value(g.perimeter)
}

// TopWidth returns surface width in length units: b, b+2*z*y, 2*z*y,
// or 2*sqrt(y*(diameter-y)); a full circle has zero surface width.
// InvalidInputError reports invalid dimensions or depth; NoValueError reports nonfinite output.
func TopWidth[T Float](section Section[T], depth T) (T, error) {
	g, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	return value(g.topWidth)
}

// HydraulicRadius returns A/P in length units.
// InvalidInputError reports invalid dimensions or depth; NoValueError reports nonfinite output.
func HydraulicRadius[T Float](section Section[T], depth T) (T, error) {
	g, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	return value(g.area / g.perimeter)
}

// CentroidDepth returns first moment/A below the free surface in length units:
// y/2 for a rectangle, y*(3*b+2*z*y)/(6*(b+z*y)) for a trapezoid,
// y/3 for a triangle, or the circular segment moment divided by its area.
// InvalidInputError reports invalid dimensions or depth; NoValueError reports nonfinite output.
func CentroidDepth[T Float](section Section[T], depth T) (T, error) {
	g, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	return value(g.firstMoment / g.area)
}
