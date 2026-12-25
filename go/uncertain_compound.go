package fluidchannel

import "math"

// CompoundU is a Compound section whose dimensions are measured numbers.
type CompoundU[T Float] struct {
	BottomWidth, SideSlope, BankHeight, LeftWidth, RightWidth Measured[T]
}

// dn is a value with its gradient over the input slots (a forward-mode helper).
type dn struct {
	v float64
	g []float64
}

func dnVar(v float64, i, n int) dn {
	g := make([]float64, n)
	g[i] = 1
	return dn{v, g}
}

func dnCst(v float64, n int) dn { return dn{v, make([]float64, n)} }

func (a dn) zip(b dn, v float64, f func(x, y float64) float64) dn {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = f(a.g[i], b.g[i])
	}
	return dn{v, g}
}
func (a dn) add(b dn) dn { return a.zip(b, a.v+b.v, func(x, y float64) float64 { return x + y }) }
func (a dn) sub(b dn) dn { return a.zip(b, a.v-b.v, func(x, y float64) float64 { return x - y }) }
func (a dn) mul(b dn) dn {
	p, q := a.v, b.v
	return a.zip(b, p*q, func(x, y float64) float64 { return x*q + p*y })
}

func (a dn) div(b dn) dn {
	p, q := a.v, b.v
	return a.zip(b, p/q, func(x, y float64) float64 { return (x - p/q*y) / q })
}

func (a dn) powc(e float64) dn {
	d := e * math.Pow(a.v, e-1)
	g := make([]float64, len(a.g))
	for i, x := range a.g {
		g[i] = x * d
	}
	return dn{math.Pow(a.v, e), g}
}

func (a dn) sqrt() dn {
	r := math.Sqrt(a.v)
	g := make([]float64, len(a.g))
	for i, x := range a.g {
		g[i] = x / (2 * r)
	}
	return dn{r, g}
}

type compoundOut uint8

const (
	cmpArea compoundOut = iota
	cmpTop
	cmpPerimeter
	cmpRadius
)

var compoundNames = []string{"bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"}

// compoundPieces holds the parts of the section: the totals, then the main channel and the floodplain.
type compoundPieces struct {
	area, per, top, am, pm, ap, pp dn
}

// compoundDn evaluates the parts of the section with the branches fixed.
func compoundDn(p []float64, overOn, lf, rf bool) compoundPieces {
	var top, am, pm, ap, pp dn
	n := len(p)
	d := func(i int) dn { return dnVar(p[i], i, n) }
	b, z, h, l, r, y := d(0), d(1), d(2), d(3), d(4), d(5)
	two := dnCst(2, n)
	wide := b.add(two.mul(z).mul(h))
	low, over := y, dnCst(0, n)
	if overOn {
		low, over = h, y.sub(h)
	}
	k := dnCst(1, n).add(z.mul(z)).sqrt()
	am = b.add(z.mul(low)).mul(low).add(wide.mul(over))
	pm = b.add(two.mul(low).mul(k))
	top = b.add(two.mul(z).mul(low))
	ap, pp = dnCst(0, n), dnCst(0, n)
	if overOn {
		ap = l.add(r).mul(over)
		if lf {
			pp = pp.add(l.add(over))
		}
		if rf {
			pp = pp.add(r.add(over))
		}
		top = wide.add(l).add(r)
	}
	return compoundPieces{am.add(ap), pm.add(pp), top, am, pm, ap, pp}
}

func compoundEval(out compoundOut, p []float64, overOn, lf, rf bool) dn {
	parts := compoundDn(p, overOn, lf, rf)
	area, per, top := parts.area, parts.per, parts.top
	switch out {
	case cmpArea:
		return area
	case cmpTop:
		return top
	case cmpPerimeter:
		return per
	case cmpRadius:
		return area.div(per)
	}
	return area.div(per)
}

func conveyanceEval(scm bool, p []float64, overOn, lf, rf bool) dn {
	n := len(p)
	parts := compoundDn(p, overOn, lf, rf)
	am, pm, ap, pp := parts.am, parts.pm, parts.ap, parts.pp
	nm, np, k := dnVar(p[6], 6, n), dnVar(p[7], 7, n), dnVar(p[8], 8, n)
	zero := dnCst(0, n)
	part := func(nn, a, per dn) dn {
		if a.v > 0 && per.v > 0 {
			return k.div(nn).mul(a).mul(a.div(per).powc(2.0 / 3.0))
		}
		return zero
	}
	if scm {
		per := pm.add(pp)
		ne := pm.mul(nm.powc(1.5)).add(pp.mul(np.powc(1.5))).div(per).powc(2.0 / 3.0)
		return part(ne, am.add(ap), per)
	}
	return part(nm, am, pm).add(part(np, ap, pp))
}

func compoundWarning(p, sd []float64, radius bool, near [3]bool) string {
	low := func(v, s float64, open bool) bool {
		l := v - 2*s
		if open {
			return l <= 0
		}
		return l < 0
	}
	for _, c := range []struct {
		i    int
		open bool
	}{{0, true}, {2, true}, {3, false}, {4, false}, {5, radius}} {
		if low(p[c.i], sd[c.i], c.open) {
			return compoundNames[c.i]
		}
	}
	if low(p[1], sd[1], false) {
		return "side_slope"
	}
	for i, name := range []string{"depth", "left_width", "right_width"} {
		if near[i] {
			return name
		}
	}
	return ""
}

// compoundCore combines the seams of the depth at the bank and of both floodplain widths,
// as the Rust forms do, and returns the standard deviation and gradient.
func compoundCore(eval func(overOn, lf, rf bool) dn, p, sd []float64, r [][]float64) (std float64, grad []float64, near [3]bool, err error) {
	rho := func(i, j int) float64 {
		if r == nil {
			return 0
		}
		return r[i][j]
	}
	nominal := [3]bool{p[5] > p[2], p[3] > 0, p[4] > 0}
	varQ := sd[5]*sd[5] + sd[2]*sd[2] - 2*rho(5, 2)*sd[5]*sd[2]
	sdQ := math.Sqrt(math.Max(varQ, 0))
	near = [3]bool{sdQ > 0 && math.Abs(p[5]-p[2]) <= 2*sdQ, sd[3] > 0 && p[3] <= 2*sd[3], sd[4] > 0 && p[4] <= 2*sd[4]}
	base := eval(nominal[0], nominal[1], nominal[2])
	bestStd, bestGrad, step, worst := math.NaN(), base.g, 0.0, -1.0
	for mask := 0; mask < 8; mask++ {
		if (mask&1 != 0 && !near[0]) || (mask&2 != 0 && !near[1]) || (mask&4 != 0 && !near[2]) {
			continue
		}
		f := eval(nominal[0] != (mask&1 != 0), nominal[1] != (mask&2 != 0), nominal[2] != (mask&4 != 0))
		s := StdDevOf(f.g, sd, r)
		step = math.Max(step, math.Abs(f.v-base.v))
		if s > worst {
			worst, bestStd, bestGrad = s, s, f.g
		}
	}
	if near[0] || near[1] || near[2] {
		std, grad, err = compoundJump(bestStd, step, bestGrad)
		return std, grad, near, err
	}
	return bestStd, bestGrad, near, nil
}

func compoundJump(bestStd, step float64, bestGrad []float64) (std float64, grad []float64, err error) {
	if step > 0.01*bestStd || (bestStd == 0 && step > 0) {
		return 0, nil, &UnavailableError{"a jump of the output lies within 2 standard deviations of the nominal point"}
	}
	scale := 1.0
	if bestStd > 0 {
		scale = (bestStd + step) / bestStd
	}
	g := make([]float64, len(bestGrad))
	for i, x := range bestGrad {
		g[i] = x * scale
	}
	return bestStd + step, g, nil
}

func compoundFinish[T Float](value T, std float64, grad []float64, warn string, onlyUsed bool) Result[T] {
	if math.IsNaN(std) || math.IsInf(std, 0) {
		return failed[T](&UnavailableError{"the standard deviation is not finite here"})
	}
	res := Result[T]{Value: value, StdDev: fromF64[T](std), Gradient: make([]T, len(grad))}
	for i, g := range grad {
		if !math.IsNaN(g) && !math.IsInf(g, 0) {
			res.Gradient[i] = fromF64[T](g)
		}
	}
	if warn != "" {
		res.Warning = NearLimitWarning(warn)
	}
	if onlyUsed {
		res.Gradient = nil
	}
	return res
}

func compoundSlots[T Float](c Compound[T], depth T, extra ...T) []float64 {
	p := make([]float64, 0, 6+len(extra))
	p = append(p, float64(c.BottomWidth), float64(c.SideSlope), float64(c.BankHeight), float64(c.LeftWidth), float64(c.RightWidth), float64(depth))
	for _, x := range extra {
		p = append(p, float64(x))
	}
	return p
}

func compoundRun[T Float](out compoundOut, c Compound[T], depth T, stdDev []T, corr [][]T, onlyUsed bool) Result[T] {
	value, err := map[compoundOut]func(Compound[T], T) (T, error){
		cmpArea: CompoundFlowArea[T], cmpTop: CompoundTopWidth[T],
		cmpPerimeter: CompoundWettedPerimeter[T], cmpRadius: CompoundHydraulicRadius[T],
	}[out](c, depth)
	if err != nil {
		return failed[T](err)
	}
	if len(stdDev) != 6 {
		return failed[T](&InvalidInputError{"std_dev", "must have 6 entries"})
	}
	sd := stdDevs(stdDev)
	r, err := uncertainValidate(compoundNames, sd, corr)
	if err != nil {
		return failed[T](err)
	}
	p := compoundSlots(c, depth)
	std, grad, near, err := compoundCore(func(o, l, rr bool) dn { return compoundEval(out, p, o, l, rr) }, p, sd, r)
	if err != nil {
		return failed[T](err)
	}
	return compoundFinish(value, std, grad, compoundWarning(p, sd, out == cmpRadius, near), onlyUsed)
}

var conveyanceNames = append(append([]string{}, compoundNames...), "n_main", "n_plain", "k")

func conveyanceRun[T Float](scm bool, c Compound[T], depth, nMain, nPlain, k T, stdDev []T, corr [][]T, onlyUsed bool) Result[T] {
	plain := CompoundConveyanceDCM[T]
	if scm {
		plain = CompoundConveyanceSCM[T]
	}
	value, err := plain(c, depth, nMain, nPlain, k)
	if err != nil {
		return failed[T](err)
	}
	if len(stdDev) != 9 {
		return failed[T](&InvalidInputError{"std_dev", "must have 9 entries"})
	}
	sd := stdDevs(stdDev)
	r, err := uncertainValidate(conveyanceNames, sd, corr)
	if err != nil {
		return failed[T](err)
	}
	p := compoundSlots(c, depth, nMain, nPlain, k)
	std, grad, near, err := compoundCore(func(o, l, rr bool) dn { return conveyanceEval(scm, p, o, l, rr) }, p, sd, r)
	if err != nil {
		return failed[T](err)
	}
	w := compoundWarning(p[:6], sd[:6], true, near)
	for i := 6; i < 9 && w == ""; i++ {
		if sd[i] > 0 && p[i]-2*sd[i] <= 0 {
			w = conveyanceNames[i]
		}
	}
	return compoundFinish(value, std, grad, w, onlyUsed)
}

func (c CompoundU[T]) split() (value Compound[T], stdDev []T) {
	p := Compound[T]{c.BottomWidth.Value, c.SideSlope.Value, c.BankHeight.Value, c.LeftWidth.Value, c.RightWidth.Value}
	return p, []T{c.BottomWidth.StdDev, c.SideSlope.StdDev, c.BankHeight.StdDev, c.LeftWidth.StdDev, c.RightWidth.StdDev}
}

func compoundU[T Float](out compoundOut, c CompoundU[T], depth Measured[T]) Result[T] {
	p, sd := c.split()
	return compoundRun(out, p, depth.Value, append(sd, depth.StdDev), nil, true)
}

func conveyanceU[T Float](scm bool, c CompoundU[T], depth, nMain, nPlain, k Measured[T]) Result[T] {
	p, sd := c.split()
	sd = append(sd, depth.StdDev, nMain.StdDev, nPlain.StdDev, k.StdDev)
	return conveyanceRun(scm, p, depth.Value, nMain.Value, nPlain.Value, k.Value, sd, nil, true)
}

// CompoundFlowAreaU is CompoundFlowArea with one Measured for each input.
func CompoundFlowAreaU[T Float](c CompoundU[T], depth Measured[T]) Result[T] {
	return compoundU(cmpArea, c, depth)
}

// CompoundFlowAreaPropagate is CompoundFlowArea with slices of deviations and a correlation matrix.
func CompoundFlowAreaPropagate[T Float](c Compound[T], depth T, stdDev []T, corr [][]T) Result[T] {
	return compoundRun(cmpArea, c, depth, stdDev, corr, false)
}

// CompoundWettedPerimeterU is CompoundWettedPerimeter with one Measured for each input.
func CompoundWettedPerimeterU[T Float](c CompoundU[T], depth Measured[T]) Result[T] {
	return compoundU(cmpPerimeter, c, depth)
}

// CompoundWettedPerimeterPropagate is CompoundWettedPerimeter with slices of deviations and a correlation matrix.
func CompoundWettedPerimeterPropagate[T Float](c Compound[T], depth T, stdDev []T, corr [][]T) Result[T] {
	return compoundRun(cmpPerimeter, c, depth, stdDev, corr, false)
}

// CompoundTopWidthU is CompoundTopWidth with one Measured for each input.
func CompoundTopWidthU[T Float](c CompoundU[T], depth Measured[T]) Result[T] {
	return compoundU(cmpTop, c, depth)
}

// CompoundTopWidthPropagate is CompoundTopWidth with slices of deviations and a correlation matrix.
func CompoundTopWidthPropagate[T Float](c Compound[T], depth T, stdDev []T, corr [][]T) Result[T] {
	return compoundRun(cmpTop, c, depth, stdDev, corr, false)
}

// CompoundHydraulicRadiusU is CompoundHydraulicRadius with one Measured for each input.
func CompoundHydraulicRadiusU[T Float](c CompoundU[T], depth Measured[T]) Result[T] {
	return compoundU(cmpRadius, c, depth)
}

// CompoundHydraulicRadiusPropagate is CompoundHydraulicRadius with slices of deviations and a correlation matrix.
func CompoundHydraulicRadiusPropagate[T Float](c Compound[T], depth T, stdDev []T, corr [][]T) Result[T] {
	return compoundRun(cmpRadius, c, depth, stdDev, corr, false)
}

// CompoundConveyanceDCMU is CompoundConveyanceDCM with one Measured for each input.
func CompoundConveyanceDCMU[T Float](c CompoundU[T], depth, nMain, nPlain, k Measured[T]) Result[T] {
	return conveyanceU(false, c, depth, nMain, nPlain, k)
}

// CompoundConveyanceDCMPropagate is CompoundConveyanceDCM with slices of deviations and a correlation matrix.
func CompoundConveyanceDCMPropagate[T Float](c Compound[T], depth, nMain, nPlain, k T, stdDev []T, corr [][]T) Result[T] {
	return conveyanceRun(false, c, depth, nMain, nPlain, k, stdDev, corr, false)
}

// CompoundConveyanceSCMU is CompoundConveyanceSCM with one Measured for each input.
func CompoundConveyanceSCMU[T Float](c CompoundU[T], depth, nMain, nPlain, k Measured[T]) Result[T] {
	return conveyanceU(true, c, depth, nMain, nPlain, k)
}

// CompoundConveyanceSCMPropagate is CompoundConveyanceSCM with slices of deviations and a correlation matrix.
func CompoundConveyanceSCMPropagate[T Float](c Compound[T], depth, nMain, nPlain, k T, stdDev []T, corr [][]T) Result[T] {
	return conveyanceRun(true, c, depth, nMain, nPlain, k, stdDev, corr, false)
}
