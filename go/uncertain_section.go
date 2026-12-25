package fluidchannel

import "math"

// SectionU is a cross section whose active dimensions are measured numbers. Kind and the
// meaning of each field are those of Section; a field the kind does not use is ignored.
type SectionU[T Float] struct {
	Kind                                    uint8
	Width, BottomWidth, SideSlope, Diameter Measured[T]
}

// split gives the plain section and the standard deviations of its dimension slots.
func (s SectionU[T]) split() (value Section[T], stdDev [2]T) {
	p := Section[T]{
		Kind: s.Kind, Width: s.Width.Value, BottomWidth: s.BottomWidth.Value,
		SideSlope: s.SideSlope.Value, Diameter: s.Diameter.Value,
	}
	switch s.Kind {
	case SectionRectangular:
		return p, [2]T{s.Width.StdDev, 0}
	case SectionTrapezoidal:
		return p, [2]T{s.BottomWidth.StdDev, s.SideSlope.StdDev}
	case SectionTriangular:
		return p, [2]T{s.SideSlope.StdDev, 0}
	default:
		return p, [2]T{s.Diameter.StdDev, 0}
	}
}

// sectionOut selects the output of a section function.
type sectionOut uint8

const (
	outArea sectionOut = iota
	outPerimeter
	outTop
	outRadius
	outCentroid
)

// dv is a value with its gradient over the slots: dimension 1, dimension 2, depth.
type dv struct {
	v float64
	g [3]float64
}

// sectionSlotNames gives the names of the three input slots; "" is a slot the section does not use.
func sectionSlotNames[T Float](s Section[T]) [3]string {
	switch s.Kind {
	case SectionRectangular:
		return [3]string{"width", "", "depth"}
	case SectionTrapezoidal:
		return [3]string{"bottom_width", "side_slope", "depth"}
	case SectionTriangular:
		return [3]string{"side_slope", "", "depth"}
	default:
		return [3]string{"diameter", "", "depth"}
	}
}

func sectionToF64[T Float](s Section[T]) Section[float64] {
	return Section[float64]{
		Kind: s.Kind, Width: float64(s.Width), BottomWidth: float64(s.BottomWidth),
		SideSlope: float64(s.SideSlope), Diameter: float64(s.Diameter),
	}
}

// sectionGeometryGrad gives area, perimeter, top width and first moment with their slot
// gradients, as the Rust function geometry_grad does.
func sectionGeometryGrad(s Section[float64], y float64) ([4]dv, error) {
	g, err := sectionGeometry(s, y)
	if err != nil {
		return [4]dv{}, err
	}
	b, z := s.BottomWidth, s.SideSlope
	switch s.Kind {
	case SectionRectangular:
		w := s.Width
		return [4]dv{
			{g.area, [3]float64{y, 0, w}},
			{g.perimeter, [3]float64{1, 0, 2}},
			{g.topWidth, [3]float64{1, 0, 0}},
			{g.firstMoment, [3]float64{y * y / 2, 0, w * y}},
		}, nil
	case SectionTrapezoidal:
		h := math.Hypot(1, z)
		return [4]dv{
			{g.area, [3]float64{y, y * y, b + 2*z*y}},
			{g.perimeter, [3]float64{1, 2 * y * z / h, 2 * h}},
			{g.topWidth, [3]float64{1, 2 * y, 2 * z}},
			{g.firstMoment, [3]float64{y * y / 2, y * y * y / 3, b*y + z*y*y}},
		}, nil
	case SectionTriangular:
		h := math.Hypot(1, z)
		return [4]dv{
			{g.area, [3]float64{y * y, 0, 2 * z * y}},
			{g.perimeter, [3]float64{2 * y * z / h, 0, 2 * h}},
			{g.topWidth, [3]float64{2 * y, 0, 2 * z}},
			{g.firstMoment, [3]float64{y * y * y / 3, 0, z * y * y}},
		}, nil
	default:
		d := s.Diameter
		r := d / 2
		alpha := g.perimeter / d
		top := g.topWidth
		sn := top / d
		c := (d - 2*y) / d
		gg := g.area / (r * r)
		f := g.firstMoment / (r * r * r)
		return [4]dv{
			{g.area, [3]float64{r*gg - top*y/d, 0, top}},
			{g.perimeter, [3]float64{alpha - 2*y/top, 0, 2 * d / top}},
			{g.topWidth, [3]float64{sn - 2*y*c/top, 0, 2 * c * d / top}},
			{g.firstMoment, [3]float64{1.5*r*r*f - r*r*r*gg*2*y/(d*d), 0, r * r * gg}},
		}, nil
	}
}

func infiniteSlope(name string) *UnavailableError {
	switch name {
	case "depth":
		return &UnavailableError{"the slope with respect to depth is infinite here"}
	case "diameter":
		return &UnavailableError{"the slope with respect to diameter is infinite here"}
	}
	return &UnavailableError{"the slope with respect to an input is infinite here"}
}

func belowZero(v, sd float64, open bool) bool {
	low := v - 2*sd
	if open {
		return low <= 0
	}
	return low < 0
}

// sectionNearLimit names the first input whose value plus or minus 2 standard deviations
// leaves its range, or "".
func sectionNearLimit(s Section[float64], y float64, sd [3]float64) string {
	names := sectionSlotNames(s)
	switch s.Kind {
	case SectionRectangular:
		if belowZero(s.Width, sd[0], true) {
			return names[0]
		}
	case SectionTrapezoidal:
		if belowZero(s.BottomWidth, sd[0], true) {
			return names[0]
		}
		if belowZero(s.SideSlope, sd[1], false) {
			return names[1]
		}
	case SectionTriangular:
		if belowZero(s.SideSlope, sd[0], true) {
			return names[0]
		}
	default:
		if belowZero(s.Diameter, sd[0], true) {
			return names[0]
		}
	}
	if belowZero(y, sd[2], true) {
		return "depth"
	}
	if s.Kind == SectionCircular {
		if y+2*sd[2] > s.Diameter {
			return "depth"
		}
		if s.Diameter-2*sd[0] < y {
			return "diameter"
		}
	}
	return ""
}

func failed[T Float](err error) Result[T] {
	nan := T(math.NaN())
	return Result[T]{Value: nan, StdDev: nan, Err: err}
}

// toF64Matrix converts a correlation matrix; nil stays nil.
func toF64Matrix[T Float](r [][]T) [][]float64 {
	if r == nil {
		return nil
	}
	out := make([][]float64, len(r))
	for i, row := range r {
		out[i] = make([]float64, len(row))
		for j, x := range row {
			out[i][j] = float64(x)
		}
	}
	return out
}

// sectionOutGrad is the gradient of one output over (dimension 1, dimension 2, depth).
func sectionOutGrad(out sectionOut, a, p, t, m dv) [3]float64 {
	var grad [3]float64
	switch out {
	case outArea:
		grad = a.g
	case outPerimeter:
		grad = p.g
	case outTop:
		grad = t.g
	case outRadius:
		v := a.v / p.v
		for i := range grad {
			grad[i] = (a.g[i] - v*p.g[i]) / p.v
		}
	case outCentroid:
		v := m.v / a.v
		for i := range grad {
			grad[i] = (m.g[i] - v*a.g[i]) / a.v
		}
	}
	return grad
}

// sectionCheckSpread validates the standard deviations and the optional correlation matrix.
func sectionCheckSpread[T Float](names [3]string, stdDev []T, corr [][]T) (sd [3]float64, r [][]float64, err error) {
	if len(stdDev) != 3 {
		return sd, nil, &InvalidInputError{"std_dev", "must have 3 entries"}
	}
	for i, u := range stdDev {
		sd[i] = float64(u)
		if !isFinite(u) || u < 0 {
			return sd, nil, &BadStdDevError{names[i]}
		}
	}
	r = toF64Matrix(corr)
	if corr != nil {
		if len(r) != 3 {
			return sd, nil, &BadCorrelationError{"is not square"}
		}
		if err := CheckCorrelation(r); err != nil {
			return sd, nil, err
		}
	}
	return sd, r, nil
}

// sectionScreenGrad zeroes absent slots and rejects a slope that is not finite.
func sectionScreenGrad(grad *[3]float64, names [3]string, sd [3]float64, onlyUsed bool) error {
	for i := range grad {
		if names[i] == "" {
			grad[i] = 0
		} else if math.IsNaN(grad[i]) || math.IsInf(grad[i], 0) {
			if !onlyUsed || sd[i] > 0 {
				return infiniteSlope(names[i])
			}
		}
	}
	return nil
}

// sectionRun is the common body. onlyUsed is true for the U forms (an exact input's slope
// is not used) and false for the Propagate forms (the full gradient is promised).
func sectionRun[T Float](out sectionOut, plain func(Section[T], T) (T, error), s Section[T], depth T,
	stdDev []T, corr [][]T, onlyUsed bool,
) Result[T] {
	value, err := plain(s, depth)
	if err != nil {
		return failed[T](err)
	}
	names := sectionSlotNames(s)
	sd, r, err := sectionCheckSpread(names, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	s64, y := sectionToF64(s), float64(depth)
	geo, err := sectionGeometryGrad(s64, y)
	if err != nil {
		return failed[T](err)
	}
	a, p, t, m := geo[0], geo[1], geo[2], geo[3]
	grad := sectionOutGrad(out, a, p, t, m)
	if err := sectionScreenGrad(&grad, names, sd, onlyUsed); err != nil {
		return failed[T](err)
	}
	std := StdDevOf(grad[:], sd[:], r)
	if math.IsNaN(std) || math.IsInf(std, 0) {
		return failed[T](&UnavailableError{"the standard deviation is not finite here"})
	}
	res := Result[T]{Value: value, StdDev: fromF64[T](std), Gradient: make([]T, 3)}
	for i, g := range grad {
		if !math.IsNaN(g) && !math.IsInf(g, 0) {
			res.Gradient[i] = fromF64[T](g)
		}
	}
	if in := sectionNearLimit(s64, y, sd); in != "" {
		res.Warning = NearLimitWarning(in)
	}
	return res
}

func sectionU[T Float](out sectionOut, plain func(Section[T], T) (T, error), s SectionU[T], depth Measured[T]) Result[T] {
	p, sds := s.split()
	res := sectionRun(out, plain, p, depth.Value, []T{sds[0], sds[1], depth.StdDev}, nil, true)
	res.Gradient = nil
	return res
}

// FlowAreaU is FlowArea with one Measured number for each input, in plain argument order
// (the dimensions of the section, then the depth). The value has the bits of the plain
// result. The Warning names an input whose value plus or minus 2 standard deviations
// leaves its range. An input with standard deviation 0 is exact.
func FlowAreaU[T Float](s SectionU[T], depth Measured[T]) Result[T] {
	return sectionU(outArea, FlowArea[T], s, depth)
}

// FlowAreaPropagate is FlowArea from slices: stdDev holds the standard deviations of the
// three slots (dimension 1, dimension 2, depth), corr is an optional 3 by 3 correlation
// matrix (nil is the identity) and Gradient holds the full gradient, also of an exact input.
func FlowAreaPropagate[T Float](s Section[T], depth T, stdDev []T, corr [][]T) Result[T] {
	return sectionRun(outArea, FlowArea[T], s, depth, stdDev, corr, false)
}

// WettedPerimeterU is WettedPerimeter with Measured inputs; see FlowAreaU.
func WettedPerimeterU[T Float](s SectionU[T], depth Measured[T]) Result[T] {
	return sectionU(outPerimeter, WettedPerimeter[T], s, depth)
}

// WettedPerimeterPropagate is WettedPerimeter from slices; see FlowAreaPropagate.
func WettedPerimeterPropagate[T Float](s Section[T], depth T, stdDev []T, corr [][]T) Result[T] {
	return sectionRun(outPerimeter, WettedPerimeter[T], s, depth, stdDev, corr, false)
}

// TopWidthU is TopWidth with Measured inputs; see FlowAreaU.
func TopWidthU[T Float](s SectionU[T], depth Measured[T]) Result[T] {
	return sectionU(outTop, TopWidth[T], s, depth)
}

// TopWidthPropagate is TopWidth from slices; see FlowAreaPropagate.
func TopWidthPropagate[T Float](s Section[T], depth T, stdDev []T, corr [][]T) Result[T] {
	return sectionRun(outTop, TopWidth[T], s, depth, stdDev, corr, false)
}

// HydraulicRadiusU is HydraulicRadius with Measured inputs; see FlowAreaU.
func HydraulicRadiusU[T Float](s SectionU[T], depth Measured[T]) Result[T] {
	return sectionU(outRadius, HydraulicRadius[T], s, depth)
}

// HydraulicRadiusPropagate is HydraulicRadius from slices; see FlowAreaPropagate.
func HydraulicRadiusPropagate[T Float](s Section[T], depth T, stdDev []T, corr [][]T) Result[T] {
	return sectionRun(outRadius, HydraulicRadius[T], s, depth, stdDev, corr, false)
}

// CentroidDepthU is CentroidDepth with Measured inputs; see FlowAreaU.
func CentroidDepthU[T Float](s SectionU[T], depth Measured[T]) Result[T] {
	return sectionU(outCentroid, CentroidDepth[T], s, depth)
}

// CentroidDepthPropagate is CentroidDepth from slices; see FlowAreaPropagate.
func CentroidDepthPropagate[T Float](s Section[T], depth T, stdDev []T, corr [][]T) Result[T] {
	return sectionRun(outCentroid, CentroidDepth[T], s, depth, stdDev, corr, false)
}
