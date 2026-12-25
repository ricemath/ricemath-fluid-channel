package fluidchannel

import "math"

// flowGeo is the area, perimeter and top width of a section with their slot gradients.
type flowGeo [4]dv

func sectionDims(s Section[float64]) [2]float64 {
	switch s.Kind {
	case SectionRectangular:
		return [2]float64{s.Width, 0}
	case SectionTrapezoidal:
		return [2]float64{s.BottomWidth, s.SideSlope}
	case SectionTriangular:
		return [2]float64{s.SideSlope, 0}
	}
	return [2]float64{s.Diameter, 0}
}

func areaRadius(g *flowGeo) (a float64, ag [3]float64, r float64, rg [3]float64) {
	a, ag = g[0].v, g[0].g
	p, pg := g[1].v, g[1].g
	r = a / p
	for i := range rg {
		rg[i] = (ag[i] - r*pg[i]) / p
	}
	return
}

func dSqrt(p, s float64) float64 {
	if s == 0 {
		return math.Inf(1)
	}
	return p / (2 * s)
}

// uniKernel gives the gradient over all slots from the nominal slot values v, the plain value and the geometry.
type uniKernel func(v []float64, p float64, g *flowGeo) []float64

func manningQGrad(v []float64, p float64, g *flowGeo) []float64 {
	a, ag, r, rg := areaRadius(g)
	s := func(i int) float64 { return p * (ag[i]/a + 2.0/3.0*rg[i]/r) }
	return []float64{s(0), s(1), s(2), -p / v[3], dSqrt(p, v[4]), p / v[5]}
}

func chezyQGrad(v []float64, p float64, g *flowGeo) []float64 {
	a, ag, r, rg := areaRadius(g)
	s := func(i int) float64 { return p * (ag[i]/a + 0.5*rg[i]/r) }
	return []float64{s(0), s(1), s(2), p / v[3], dSqrt(p, v[4])}
}

func chezyCGrad(v []float64, p float64, g *flowGeo) []float64 {
	a, ag, r, rg := areaRadius(g)
	s := func(i int) float64 { return -p * (ag[i]/a + 0.5*rg[i]/r) }
	return []float64{s(0), s(1), s(2), p / v[3], -dSqrt(p, v[4])}
}

func shearGrad(v []float64, _ float64, g *flowGeo) []float64 {
	_, _, r, rg := areaRadius(g)
	s, rho, gr := v[3], v[4], v[5]
	k := rho * gr * s
	return []float64{k * rg[0], k * rg[1], k * rg[2], rho * gr * r, gr * r * s, rho * r * s}
}

func criticalSlopeGrad(v []float64, p float64, g *flowGeo) []float64 {
	a, ag, r, rg := areaRadius(g)
	t, tg := g[2].v, g[2].g
	q, gg := v[2], v[5]
	part := func(i int) float64 { return -2 * p * (ag[i]/a + 2.0/3.0*rg[i]/r) }
	sy := part(2)
	gy := tg[2]/t - 3*ag[2]/a
	dy := func(i int) float64 { return -(tg[i]/t - 3*ag[i]/a) / gy }
	return []float64{
		part(0) + sy*dy(0), part(1) + sy*dy(1), 2*p/q + sy*(-(2/q)/gy),
		2 * p / v[3], -2 * p / v[4], sy * ((1 / gg) / gy),
	}
}

// uniSpec describes one uniform function: depth slot or critical depth, tail names and range kinds
// (1 open at 0, 2 closed at 0).
type uniSpec struct {
	hasDepth bool
	tail     []string
	kinds    []uint8
	grad     uniKernel
}

var (
	uniManningQ = uniSpec{true, []string{"depth", "n", "slope", "k"}, []uint8{1, 1, 2, 1}, manningQGrad}
	uniChezyQ   = uniSpec{true, []string{"depth", "c", "slope"}, []uint8{1, 1, 2}, chezyQGrad}
	uniCritical = uniSpec{false, []string{"discharge", "n", "k", "g"}, []uint8{1, 1, 1, 1}, criticalSlopeGrad}
	uniManningN = uniSpec{true, []string{"depth", "discharge", "slope", "k"}, []uint8{1, 1, 1, 1}, manningQGrad}
	uniChezyC   = uniSpec{true, []string{"depth", "discharge", "slope"}, []uint8{1, 1, 1}, chezyCGrad}
	uniShear    = uniSpec{true, []string{"depth", "slope", "density", "g"}, []uint8{1, 2, 1, 1}, shearGrad}
)

// uniRun runs a uniform function with the slots (dimension 1, dimension 2, tail...).
func uniRun[T Float](spec uniSpec, s Section[T], args []T, stdDev []T, corr [][]T, onlyUsed bool,
	plain func() (T, error),
) Result[T] {
	value, err := plain()
	if err != nil {
		return failed[T](err)
	}
	s64 := sectionToF64(s)
	sn := sectionSlotNames(s64)
	names := append([]string{sn[0], sn[1]}, spec.tail...)
	if len(stdDev) != len(names) {
		return failed[T](&InvalidInputError{"std_dev", "must have the length of the inputs"})
	}
	sd := stdDevs(stdDev)
	r, err := uniformValidateNamed(names, sd, corr)
	if err != nil {
		return failed[T](err)
	}
	_ = r
	d := sectionDims(s64)
	v := []float64{d[0], d[1]}
	for _, x := range args {
		v = append(v, float64(x))
	}
	y := 0.0
	if spec.hasDepth {
		y = v[2]
	} else {
		var e error
		y, e = CriticalDepth(s64, v[2], v[len(v)-1])
		if e != nil {
			y = 1
		}
	}
	geo, err := sectionGeometryGrad(s64, y)
	if err != nil {
		return failed[T](err)
	}
	grad := spec.grad(v, float64(value), (*flowGeo)(&geo))
	ysd := 0.0
	if spec.hasDepth {
		ysd = sd[2]
	}
	warn := sectionNearLimit(s64, y, [3]float64{sd[0], sd[1], ysd})
	if warn == "" {
		first := 2
		if spec.hasDepth {
			first = 3
		}
		warn = lowerWarn(v[first:], sd[first:], names[first:], spec.kinds[first-2:])
	}
	return finishResult(value, grad, names, sd, corr, onlyUsed, warn)
}

// uniformValidateNamed is uncertainValidate with the names of the slots, where "" is an unused slot.
func uniformValidateNamed[T Float](names []string, sd []float64, corr [][]T) ([][]float64, error) {
	n := make([]string, len(names))
	for i, x := range names {
		n[i] = x
		if x == "" {
			n[i] = "dimension"
		}
	}
	return uncertainValidate(n, sd, corr)
}

func uniU[T Float](spec uniSpec, s SectionU[T], args []Measured[T], plain func(Section[T], []T) (T, error)) Result[T] {
	p, sds := s.split()
	sd := make([]T, 0, 2+len(args))
	sd = append(sd, sds[0], sds[1])
	vals := make([]T, len(args))
	for i, m := range args {
		vals[i] = m.Value
		sd = append(sd, m.StdDev)
	}
	res := uniRun(spec, p, vals, sd, nil, true, func() (T, error) { return plain(p, vals) })
	res.Gradient = nil
	return res
}

// ManningDischargeU is ManningDischarge with one Measured for each input.
func ManningDischargeU[T Float](s SectionU[T], depth, n, slope, k Measured[T]) Result[T] {
	return uniU(uniManningQ, s, []Measured[T]{depth, n, slope, k}, func(p Section[T], v []T) (T, error) {
		return ManningDischarge(p, v[0], v[1], v[2], v[3])
	})
}

// ManningDischargePropagate is ManningDischarge with slices of deviations and a correlation matrix.
func ManningDischargePropagate[T Float](s Section[T], depth, n, slope, k T, stdDev []T, corr [][]T) Result[T] {
	return uniRun(uniManningQ, s, []T{depth, n, slope, k}, stdDev, corr, false,
		func() (T, error) { return ManningDischarge(s, depth, n, slope, k) })
}

// ChezyDischargeU is ChezyDischarge with one Measured for each input.
func ChezyDischargeU[T Float](s SectionU[T], depth, c, slope Measured[T]) Result[T] {
	return uniU(uniChezyQ, s, []Measured[T]{depth, c, slope}, func(p Section[T], v []T) (T, error) {
		return ChezyDischarge(p, v[0], v[1], v[2])
	})
}

// ChezyDischargePropagate is ChezyDischarge with slices of deviations and a correlation matrix.
func ChezyDischargePropagate[T Float](s Section[T], depth, c, slope T, stdDev []T, corr [][]T) Result[T] {
	return uniRun(uniChezyQ, s, []T{depth, c, slope}, stdDev, corr, false,
		func() (T, error) { return ChezyDischarge(s, depth, c, slope) })
}

// CriticalSlopeU is CriticalSlope with one Measured for each input.
func CriticalSlopeU[T Float](s SectionU[T], discharge, n, k, g Measured[T]) Result[T] {
	return uniU(uniCritical, s, []Measured[T]{discharge, n, k, g}, func(p Section[T], v []T) (T, error) {
		return CriticalSlope(p, v[0], v[1], v[2], v[3])
	})
}

// CriticalSlopePropagate is CriticalSlope with slices of deviations and a correlation matrix.
func CriticalSlopePropagate[T Float](s Section[T], discharge, n, k, g T, stdDev []T, corr [][]T) Result[T] {
	return uniRun(uniCritical, s, []T{discharge, n, k, g}, stdDev, corr, false,
		func() (T, error) { return CriticalSlope(s, discharge, n, k, g) })
}

// ManningRoughnessU is ManningRoughness with one Measured for each input.
func ManningRoughnessU[T Float](s SectionU[T], depth, discharge, slope, k Measured[T]) Result[T] {
	return uniU(uniManningN, s, []Measured[T]{depth, discharge, slope, k}, func(p Section[T], v []T) (T, error) {
		return ManningRoughness(p, v[0], v[1], v[2], v[3])
	})
}

// ManningRoughnessPropagate is ManningRoughness with slices of deviations and a correlation matrix.
func ManningRoughnessPropagate[T Float](s Section[T], depth, discharge, slope, k T, stdDev []T, corr [][]T) Result[T] {
	return uniRun(uniManningN, s, []T{depth, discharge, slope, k}, stdDev, corr, false,
		func() (T, error) { return ManningRoughness(s, depth, discharge, slope, k) })
}

// ChezyCoefficientU is ChezyCoefficient with one Measured for each input.
func ChezyCoefficientU[T Float](s SectionU[T], depth, discharge, slope Measured[T]) Result[T] {
	return uniU(uniChezyC, s, []Measured[T]{depth, discharge, slope}, func(p Section[T], v []T) (T, error) {
		return ChezyCoefficient(p, v[0], v[1], v[2])
	})
}

// ChezyCoefficientPropagate is ChezyCoefficient with slices of deviations and a correlation matrix.
func ChezyCoefficientPropagate[T Float](s Section[T], depth, discharge, slope T, stdDev []T, corr [][]T) Result[T] {
	return uniRun(uniChezyC, s, []T{depth, discharge, slope}, stdDev, corr, false,
		func() (T, error) { return ChezyCoefficient(s, depth, discharge, slope) })
}

// MeanBoundaryShearStressU is MeanBoundaryShearStress with one Measured for each input.
func MeanBoundaryShearStressU[T Float](s SectionU[T], depth, slope, density, g Measured[T]) Result[T] {
	return uniU(uniShear, s, []Measured[T]{depth, slope, density, g}, func(p Section[T], v []T) (T, error) {
		return MeanBoundaryShearStress(p, v[0], v[1], v[2], v[3])
	})
}

// MeanBoundaryShearStressPropagate is MeanBoundaryShearStress with slices of deviations and a correlation matrix.
func MeanBoundaryShearStressPropagate[T Float](s Section[T], depth, slope, density, g T, stdDev []T, corr [][]T) Result[T] {
	return uniRun(uniShear, s, []T{depth, slope, density, g}, stdDev, corr, false,
		func() (T, error) { return MeanBoundaryShearStress(s, depth, slope, density, g) })
}
