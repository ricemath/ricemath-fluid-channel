package fluidchannel

import "math"

type energyFriction struct {
	sf, eY, sfY float64
	eSlot, sfSl [9]float64
}

// energyFrictionGrad gives E and Sf with their slopes over the slots
// (dim 1, dim 2, Q, n, slope, k, g, start depth, dx) at the depth yy; p is (Q, n, k, g).
func energyFrictionGrad(s Section[float64], yy float64, p [4]float64) (energyFriction, error) {
	q, n, k, g := p[0], p[1], p[2], p[3]
	geo, err := sectionGeometryGrad(s, yy)
	if err != nil {
		return energyFriction{}, err
	}
	a, ag := geo[0].v, geo[0].g
	per, pg := geo[1].v, geo[1].g
	r := a / per
	var rg [3]float64
	for i := range rg {
		rg[i] = (ag[i] - r*pg[i]) / per
	}
	e := yy + q*q/(2*g*a*a)
	sq := n * q / (k * a * math.Cbrt(r*r))
	sf := sq * sq
	de := func(i int) float64 { return -q * q / (g * a * a * a) * ag[i] }
	ds := func(i int) float64 { return sf * (-2*ag[i]/a - 4.0/3.0*rg[i]/r) }
	var out energyFriction
	for i := 0; i < 2; i++ {
		out.eSlot[i], out.sfSl[i] = de(i), ds(i)
	}
	out.eSlot[2] = q / (g * a * a)
	out.sfSl[2] = 2 * sf / q
	out.sfSl[3] = 2 * sf / n
	out.sfSl[5] = -2 * sf / k
	out.eSlot[6] = -(e - yy) / g
	out.sf, out.eY, out.sfY = sf, 1+de(2), ds(2)
	return out, nil
}

// criticalWithSlopes gives the critical depth and its slopes over the nine slots.
func criticalWithSlopes(s Section[float64], q, g float64) (depth float64, slopes [9]float64, err error) {
	yc, err := CriticalDepth(s, q, g)
	if err != nil {
		return 0, [9]float64{}, err
	}
	geo, err := sectionGeometryGrad(s, yc)
	if err != nil {
		return 0, [9]float64{}, err
	}
	a, ag, t, tg := geo[0].v, geo[0].g, geo[2].v, geo[2].g
	gy := tg[2]/t - 3*ag[2]/a
	var sl [9]float64
	for i := 0; i < 2; i++ {
		sl[i] = -(tg[i]/t - 3*ag[i]/a) / gy
	}
	sl[2] = -(2 / q) / gy
	sl[6] = (1 / g) / gy
	return yc, sl, nil
}

func stepWarning(s64 Section[float64], v [9]float64, sd []float64, names []string) string {
	if warn := sectionNearLimit(s64, v[7], [3]float64{sd[0], sd[1], sd[7]}); warn != "" {
		return warn
	}
	for _, i := range []int{2, 3, 5, 6} {
		if v[i]-2*sd[i] <= 0 {
			return names[i]
		}
	}
	if math.Abs(v[8])-2*sd[8] <= 0 {
		return "dx"
	}
	return ""
}

func stepCriticalGrad(ycs [9]float64) [9]float64 {
	var dg [9]float64
	for i, x := range ycs {
		if !math.IsNaN(x) && !math.IsInf(x, 0) {
			dg[i] = -x
		}
	}
	dg[7] = 1
	return dg
}

func stepCleanGrad(gr *[9]float64, names []string, sd []float64, onlyUsed bool) error {
	for i := range gr {
		if names[i] == "" {
			gr[i] = 0
		} else if (math.IsNaN(gr[i]) || math.IsInf(gr[i], 0)) && (!onlyUsed || sd[i] > 0) {
			return infiniteSlope(names[i])
		}
		if math.IsNaN(gr[i]) || math.IsInf(gr[i], 0) {
			gr[i] = 0
		}
	}
	return nil
}

func stepRun[T Float](s Section[T], discharge, n, slope, k, g, depth, dx T, stdDev []T, corr [][]T, onlyUsed bool) Result[T] {
	value, err := StandardStepDepth(s, discharge, n, slope, k, g, depth, dx)
	if err != nil {
		return failed[T](err)
	}
	s64 := sectionToF64(s)
	sn := sectionSlotNames(s64)
	names := []string{sn[0], sn[1], "discharge", "n", "slope", "k", "g", "depth", "dx"}
	if len(stdDev) != 9 {
		return failed[T](&InvalidInputError{"std_dev", "must have 9 entries"})
	}
	sd := stdDevs(stdDev)
	r, err := uniformValidateNamed(names, sd, corr)
	if err != nil {
		return failed[T](err)
	}
	d := sectionDims(s64)
	v := [9]float64{d[0], d[1], float64(discharge), float64(n), float64(slope), float64(k), float64(g), float64(depth), float64(dx)}
	q, nn, kk, gg, y0, ddx := v[2], v[3], v[5], v[6], v[7], v[8]
	y := float64(value)
	atY, err := energyFrictionGrad(s64, y, [4]float64{q, nn, kk, gg})
	if err != nil {
		return failed[T](err)
	}
	at0, err := energyFrictionGrad(s64, y0, [4]float64{q, nn, kk, gg})
	if err != nil {
		return failed[T](err)
	}
	gy := atY.eY - ddx*atY.sfY/2
	var gr [9]float64
	for i := range gr {
		gp := atY.eSlot[i] - ddx*atY.sfSl[i]/2 - (at0.eSlot[i] + ddx*at0.sfSl[i]/2)
		gr[i] = -gp / gy
	}
	gr[4] = -ddx / gy
	gr[7] = (at0.eY + ddx*at0.sfY/2) / gy
	gr[8] = -(v[4] - atY.sf/2 - at0.sf/2) / gy
	if err = stepCleanGrad(&gr, names, sd, onlyUsed); err != nil {
		return failed[T](err)
	}
	yc, ycs, err := criticalWithSlopes(s64, q, gg)
	if err != nil {
		return failed[T](err)
	}
	dg := stepCriticalGrad(ycs)
	if sb := StdDevOf(dg[:], sd, r); sb > 0 && math.Abs(y0-yc) <= 2*sb {
		return failed[T](&UnavailableError{"the start depth lies within 2 standard deviations of the critical depth, where the branch changes"})
	}
	warn := stepWarning(s64, v, sd, names)
	return finishResult(value, gr[:], names, sd, corr, onlyUsed, warn)
}

// StandardStepDepthU is StandardStepDepth with one Measured for each input.
func StandardStepDepthU[T Float](s SectionU[T], discharge, n, slope, k, g, depth, dx Measured[T]) Result[T] {
	p, v, sd := measuredSplit(s, discharge, n, slope, k, g, depth, dx)
	res := stepRun(p, v[0], v[1], v[2], v[3], v[4], v[5], v[6], sd, nil, true)
	res.Gradient = nil
	return res
}

// StandardStepDepthPropagate is StandardStepDepth with slices of deviations and a correlation matrix.
func StandardStepDepthPropagate[T Float](s Section[T], discharge, n, slope, k, g, depth, dx T, stdDev []T, corr [][]T) Result[T] {
	return stepRun(s, discharge, n, slope, k, g, depth, dx, stdDev, corr, false)
}
