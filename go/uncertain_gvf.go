package fluidchannel

import "math"

// frictionParts gives Sf and its gradient over (dim 1, dim 2, depth, Q, n, k).
func frictionParts(h *flowGeo, q, n, k float64) (slope float64, grad [6]float64) {
	a, p := h[0].v, h[1].v
	c := n * n * math.Cbrt(p) * p / (k * k * (a * a * a) * math.Cbrt(a))
	sf := c * q * q
	var g [6]float64
	for i := 0; i < 3; i++ {
		g[i] = sf * (4.0/3.0*h[1].g[i]/p - 10.0/3.0*h[0].g[i]/a)
	}
	g[3] = 2 * c * q
	g[4] = 2 * sf / n
	g[5] = -2 * sf / k
	return sf, g
}

// flowSetup runs the checks in the order of the Rust gvf forms: deviations and matrix first,
// then the plain call; the BadStdDev error names "std_dev".
func flowSetup[T Float](stdDev []T, corr [][]T, n int, plain func() (T, error)) (sdOut []float64, corrOut [][]float64, value T, err error) {
	var zero T
	if len(stdDev) != n {
		return nil, nil, zero, &InvalidInputError{"std_dev", "must have the length of the inputs"}
	}
	sd := stdDevs(stdDev)
	names := make([]string, n)
	for i := range names {
		names[i] = "std_dev"
	}
	r, err := uncertainValidate(names, sd, corr)
	if err != nil {
		return nil, nil, zero, err
	}
	v, err := plain()
	return sd, r, v, err
}

func frictionRun[T Float](s Section[T], depth, q, n, k T, stdDev []T, corr [][]T, onlyUsed bool) Result[T] {
	sd, _, value, err := flowSetup(stdDev, corr, 6, func() (T, error) { return FrictionSlope(s, depth, q, n, k) })
	if err != nil {
		return failed[T](err)
	}
	s64 := sectionToF64(s)
	y, qf, nf, kf := float64(depth), float64(q), float64(n), float64(k)
	geo, err := sectionGeometryGrad(s64, y)
	if err != nil {
		return failed[T](err)
	}
	_, grad := frictionParts((*flowGeo)(&geo), qf, nf, kf)
	sn := sectionSlotNames(s64)
	w := sectionNearLimit(s64, y, [3]float64{sd[0], sd[1], sd[2]})
	if w == "" {
		w = lowerWarn([]float64{qf, nf, kf}, sd[3:], []string{"discharge", "n", "k"}, []uint8{2, 1, 1})
	}
	return finishResult(value, grad[:], []string{sn[0], sn[1], sn[2], "discharge", "n", "k"}, sd, corr, onlyUsed, w)
}

func gvfRun[T Float](s Section[T], depth, q, n, slope, k, g T, stdDev []T, corr [][]T, onlyUsed bool) Result[T] {
	sd, r, value, err := flowSetup(stdDev, corr, 8, func() (T, error) { return GvfSlope(s, depth, q, n, slope, k, g) })
	if err != nil {
		return failed[T](err)
	}
	s64 := sectionToF64(s)
	y, qf, nf, s0, kf, gf := float64(depth), float64(q), float64(n), float64(slope), float64(k), float64(g)
	gg, err := sectionGeometryGrad(s64, y)
	if err != nil {
		return failed[T](err)
	}
	h := flowGeo(gg)
	a, top := h[0].v, h[2].v
	sf, df := frictionParts(&h, qf, nf, kf)
	f2 := qf * qf * top / (gf * a * a * a)
	var d2 [8]float64
	for i := 0; i < 3; i++ {
		d2[i] = f2 * (h[2].g[i]/top - 3*h[0].g[i]/a)
	}
	d2[3] = 2 * qf * top / (gf * a * a * a)
	d2[7] = -f2 / gf
	den := 1 - f2
	sigma := StdDevOf(d2[:], sd, r)
	if sigma > 0 && math.Abs(den) < 2*sigma {
		return failed[T](&UnavailableError{"the profile slope has a pole at critical flow within 2 standard deviations"})
	}
	num := s0 - sf
	var grad [8]float64
	for i, m := range [6]int{0, 1, 2, 3, 4, 6} {
		grad[m] = -df[i] / den
	}
	for i := range grad {
		grad[i] += num * d2[i] / (den * den)
	}
	grad[5] = 1 / den
	sn := sectionSlotNames(s64)
	w := sectionNearLimit(s64, y, [3]float64{sd[0], sd[1], sd[2]})
	if w == "" {
		w = lowerWarn([]float64{qf, nf, kf, gf}, []float64{sd[3], sd[4], sd[6], sd[7]},
			[]string{"discharge", "n", "k", "g"}, []uint8{2, 1, 1, 1})
	}
	return finishResult(value, grad[:], []string{sn[0], sn[1], sn[2], "discharge", "n", "slope", "k", "g"}, sd, corr, onlyUsed, w)
}

// normalGrad gives the gradient of a normal depth over (dim 1, dim 2, Q, second, slope, third)
// for the target Q second / (third sqrt(slope)) = A^ea / P^ep.
func normalGrad(s64 Section[float64], y float64, t [4]float64, ea, ep float64) (grad [6]float64, err error) {
	gg, err := sectionGeometryGrad(s64, y)
	if err != nil {
		return [6]float64{}, err
	}
	h := flowGeo(gg)
	a, p := h[0].v, h[1].v
	q, a2, s0, a3 := t[0], t[1], t[2], t[3]
	target := q * a2 / (a3 * math.Sqrt(s0))
	kk := math.Pow(a, ea) / math.Pow(p, ep)
	dk := func(ga, gp float64) float64 { return kk * (ea*ga/a - ep*gp/p) }
	ky := dk(h[0].g[2], h[1].g[2])
	return [6]float64{
		-dk(h[0].g[0], h[1].g[0]) / ky, -dk(h[0].g[1], h[1].g[1]) / ky,
		target / q / ky, target / a2 / ky, -target / (2 * s0) / ky, -target / a3 / ky,
	}, nil
}

func normalWarn(s64 Section[float64], v, sd []float64, names []string, kinds []uint8, first int) string {
	w := dimsWarn(s64, sd[0], sd[1])
	if w == "" {
		w = lowerWarn(v, sd[first:], names, kinds)
	}
	return w
}

func normalRun[T Float](s Section[T], q, n, slope, k T, stdDev []T, corr [][]T, onlyUsed bool) Result[T] {
	value, err := NormalDepth(s, q, n, slope, k)
	if err != nil {
		return failed[T](err)
	}
	if len(stdDev) != 6 {
		return failed[T](&InvalidInputError{"std_dev", "must have the length of the inputs"})
	}
	sd := stdDevs(stdDev)
	if _, err = uncertainValidate([]string{"std_dev", "std_dev", "std_dev", "std_dev", "std_dev", "std_dev"}, sd, corr); err != nil {
		return failed[T](err)
	}
	s64 := sectionToF64(s)
	qf, nf, s0, kf := float64(q), float64(n), float64(slope), float64(k)
	grad, err := normalGrad(s64, float64(value), [4]float64{qf, nf, s0, kf}, 5.0/3.0, 2.0/3.0)
	if err != nil {
		return failed[T](err)
	}
	sn := sectionSlotNames(s64)
	w := normalWarn(s64, []float64{qf, nf, s0, kf}, sd, []string{"discharge", "n", "slope", "k"}, []uint8{1, 1, 1, 1}, 2)
	return finishResult(value, grad[:], []string{sn[0], sn[1], "discharge", "n", "slope", "k"}, sd, corr, onlyUsed, w)
}

func chezyNormalRun[T Float](s Section[T], q, c, slope T, stdDev []T, corr [][]T, onlyUsed bool) Result[T] {
	value, err := ChezyNormalDepth(s, q, c, slope)
	if err != nil {
		return failed[T](err)
	}
	if len(stdDev) != 5 {
		return failed[T](&InvalidInputError{"std_dev", "must have the length of the inputs"})
	}
	sd := stdDevs(stdDev)
	if _, err = uncertainValidate([]string{"std_dev", "std_dev", "std_dev", "std_dev", "std_dev"}, sd, corr); err != nil {
		return failed[T](err)
	}
	s64 := sectionToF64(s)
	qf, cf, s0 := float64(q), float64(c), float64(slope)
	g, err := normalGrad(s64, float64(value), [4]float64{qf, 1, s0, cf}, 1.5, 0.5)
	if err != nil {
		return failed[T](err)
	}
	sn := sectionSlotNames(s64)
	w := normalWarn(s64, []float64{qf, cf, s0}, sd, []string{"discharge", "c", "slope"}, []uint8{1, 1, 1}, 2)
	return finishResult(value, []float64{g[0], g[1], g[2], g[5], g[4]},
		[]string{sn[0], sn[1], "discharge", "c", "slope"}, sd, corr, onlyUsed, w)
}

func measuredSplit[T Float](s SectionU[T], in ...Measured[T]) (section Section[T], values, deviations []T) {
	p, sds := s.split()
	vals := make([]T, len(in))
	sd := make([]T, 0, 2+len(in))
	sd = append(sd, sds[0], sds[1])
	for i, m := range in {
		vals[i] = m.Value
		sd = append(sd, m.StdDev)
	}
	return p, vals, sd
}

// FrictionSlopeU is FrictionSlope with one Measured for each input.
func FrictionSlopeU[T Float](s SectionU[T], depth, discharge, n, k Measured[T]) Result[T] {
	p, v, sd := measuredSplit(s, depth, discharge, n, k)
	res := frictionRun(p, v[0], v[1], v[2], v[3], sd, nil, true)
	res.Gradient = nil
	return res
}

// FrictionSlopePropagate is FrictionSlope with slices of deviations and a correlation matrix.
func FrictionSlopePropagate[T Float](s Section[T], depth, discharge, n, k T, stdDev []T, corr [][]T) Result[T] {
	return frictionRun(s, depth, discharge, n, k, stdDev, corr, false)
}

// GvfSlopeU is GvfSlope with one Measured for each input.
func GvfSlopeU[T Float](s SectionU[T], depth, discharge, n, slope, k, g Measured[T]) Result[T] {
	p, v, sd := measuredSplit(s, depth, discharge, n, slope, k, g)
	res := gvfRun(p, v[0], v[1], v[2], v[3], v[4], v[5], sd, nil, true)
	res.Gradient = nil
	return res
}

// GvfSlopePropagate is GvfSlope with slices of deviations and a correlation matrix.
func GvfSlopePropagate[T Float](s Section[T], depth, discharge, n, slope, k, g T, stdDev []T, corr [][]T) Result[T] {
	return gvfRun(s, depth, discharge, n, slope, k, g, stdDev, corr, false)
}

// NormalDepthU is NormalDepth with one Measured for each input.
func NormalDepthU[T Float](s SectionU[T], discharge, n, slope, k Measured[T]) Result[T] {
	p, v, sd := measuredSplit(s, discharge, n, slope, k)
	res := normalRun(p, v[0], v[1], v[2], v[3], sd, nil, true)
	res.Gradient = nil
	return res
}

// NormalDepthPropagate is NormalDepth with slices of deviations and a correlation matrix.
func NormalDepthPropagate[T Float](s Section[T], discharge, n, slope, k T, stdDev []T, corr [][]T) Result[T] {
	return normalRun(s, discharge, n, slope, k, stdDev, corr, false)
}

// ChezyNormalDepthU is ChezyNormalDepth with one Measured for each input.
func ChezyNormalDepthU[T Float](s SectionU[T], discharge, c, slope Measured[T]) Result[T] {
	p, v, sd := measuredSplit(s, discharge, c, slope)
	res := chezyNormalRun(p, v[0], v[1], v[2], sd, nil, true)
	res.Gradient = nil
	return res
}

// ChezyNormalDepthPropagate is ChezyNormalDepth with slices of deviations and a correlation matrix.
func ChezyNormalDepthPropagate[T Float](s Section[T], discharge, c, slope T, stdDev []T, corr [][]T) Result[T] {
	return chezyNormalRun(s, discharge, c, slope, stdDev, corr, false)
}
