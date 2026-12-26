package fluidchannel

import "math"

// BarrelU is a barrel whose dimensions are measured numbers. Kind is BarrelCircular (Diameter
// only) or BarrelBox (Span and Rise).
type BarrelU[T Float] struct {
	Kind                 uint8
	Diameter, Span, Rise Measured[T]
}

// CulvertU is a Culvert whose barrel dimensions, length, n and entrance loss are measured numbers.
type CulvertU[T Float] struct {
	Barrel                  BarrelU[T]
	Length, N, EntranceLoss Measured[T]
}

func (c CulvertU[T]) split() (value Culvert[T], stdDev []T) {
	p := Culvert[T]{Length: c.Length.Value, N: c.N.Value, EntranceLoss: c.EntranceLoss.Value}
	b := c.Barrel
	var b0, b1 T
	if b.Kind == BarrelBox {
		p.Barrel = Barrel[T]{Kind: BarrelBox, Span: b.Span.Value, Rise: b.Rise.Value}
		b0, b1 = b.Span.StdDev, b.Rise.StdDev
	} else {
		p.Barrel = Barrel[T]{Kind: b.Kind, Diameter: b.Diameter.Value}
		b0 = b.Diameter.StdDev
	}
	return p, []T{b0, b1, c.Length.StdDev, c.N.StdDev, c.EntranceLoss.StdDev}
}

func culNames[T Float](b Barrel[T], extra []string) []string {
	n := make([]string, 0, 5+len(extra))
	if b.Kind != BarrelBox {
		n = append(n, "diameter", "")
	} else {
		n = append(n, "span", "rise")
	}
	n = append(n, "length", "n", "entrance_loss")
	return append(n, extra...)
}

func culBarrelGrad(b Barrel[float64]) (a float64, da [2]float64, p float64, dp [2]float64) {
	if b.Kind == BarrelBox {
		return b.Span * b.Rise, [2]float64{b.Rise, b.Span}, (b.Span + b.Rise) * 2, [2]float64{2, 2}
	}
	d := b.Diameter
	return math.Pi * 0.25 * (d * d), [2]float64{math.Pi * 0.5 * d, 0}, math.Pi * d, [2]float64{math.Pi, 0}
}

func culF64[T Float](c Culvert[T]) Culvert[float64] {
	return Culvert[float64]{
		Barrel: Barrel[float64]{c.Barrel.Kind, float64(c.Barrel.Diameter), float64(c.Barrel.Span), float64(c.Barrel.Rise)},
		Length: float64(c.Length), N: float64(c.N), EntranceLoss: float64(c.EntranceLoss),
	}
}

func culLossGrad(c Culvert[float64], q, k, g float64) [8]float64 {
	a, da, p, dp := culBarrelGrad(c.Barrel)
	t1 := (1 + c.EntranceLoss) * q * q / (2 * g * a * a)
	t2 := c.N * c.N * c.Length * q * q * math.Pow(p, 4.0/3.0) / (k * k * math.Pow(a, 10.0/3.0))
	total := t1 + t2
	dlA := -2*t1/a - 10.0/3.0*t2/a
	dlP := 4.0 / 3.0 * t2 / p
	dlen := c.N * c.N * q * q * math.Pow(p, 4.0/3.0) / (k * k * math.Pow(a, 10.0/3.0))
	dq := 2 * total / q
	if q == 0 {
		dq = 0
	}
	return [8]float64{
		dlA*da[0] + dlP*dp[0], dlA*da[1] + dlP*dp[1], dlen, 2 * t2 / c.N,
		q * q / (2 * g * a * a), dq, -2 * t2 / k, -t1 / g,
	}
}

func culDischGrad(c Culvert[float64], loss, k, g float64) [8]float64 {
	a, da, p, dp := culBarrelGrad(c.Barrel)
	b := c.N * c.N * c.Length * math.Pow(p, 4.0/3.0) / (k * k * math.Pow(a, 4.0/3.0))
	coef := 1 + c.EntranceLoss + 2*g*b
	q := a * math.Sqrt(2*g*loss/coef)
	dbLen := c.N * c.N * math.Pow(p, 4.0/3.0) / (k * k * math.Pow(a, 4.0/3.0))
	dcA := -2 * g * b * (4.0 / 3.0) / a
	dcP := 2 * g * b * (4.0 / 3.0) / p
	rel := func(dcoef, dgr float64) float64 { return q * (0.5 * (dgr/g - dcoef/coef)) }
	return [8]float64{
		q*da[0]/a + q*(-0.5*(dcA*da[0]+dcP*dp[0])/coef),
		q*da[1]/a + q*(-0.5*(dcA*da[1]+dcP*dp[1])/coef),
		rel(2*g*dbLen, 0), rel(4*g*b/c.N, 0), rel(1, 0),
		a * math.Sqrt(2*g/coef) / (2 * math.Sqrt(loss)),
		rel(-4*g*b/k, 0), rel(2*b, 1),
	}
}

func culDims(b Barrel[float64]) [2]float64 {
	if b.Kind == BarrelBox {
		return [2]float64{b.Span, b.Rise}
	}
	return [2]float64{b.Diameter, 1}
}

// culKernel gives the gradient from the culvert and the extra inputs; late is the warning
// that applies only when no range rule fires (nil when none).
type culKernel struct {
	grad  func(c Culvert[float64], a []float64) []float64
	late  func(c Culvert[float64], a, sd []float64) string
	kinds []uint8
	extra []string
}

func culRun[T Float](c Culvert[T], args []T, stdDev []T, corr [][]T, onlyUsed bool,
	plain func() (T, error), k culKernel,
) Result[T] {
	names := culNames(c.Barrel, k.extra)
	return sedRun(names, append(make([]T, 5), args...), stdDev, corr, onlyUsed, plain,
		func(vf, sd []float64, _ [][]float64) ([]float64, string, error) {
			c64 := culF64(c)
			for i, x := range args {
				vf[5+i] = float64(x)
			}
			d := culDims(c64.Barrel)
			vf[0], vf[1], vf[2], vf[3], vf[4] = d[0], d[1], c64.Length, c64.N, c64.EntranceLoss
			w := lowerWarn(vf, sd, names, k.kinds)
			if w == "" && k.late != nil {
				w = k.late(c64, vf[5:], sd)
			}
			return k.grad(c64, vf[5:]), w, nil
		})
}

func culU[T Float](c CulvertU[T], args []Measured[T], plain func(Culvert[T], []T) (T, error), k culKernel) Result[T] {
	p, sd := c.split()
	vals := make([]T, len(args))
	for i, m := range args {
		vals[i] = m.Value
		sd = append(sd, m.StdDev)
	}
	res := culRun(p, vals, sd, nil, true, func() (T, error) { return plain(p, vals) }, k)
	res.Gradient = nil
	return res
}

var (
	culLoss = culKernel{
		grad:  func(c Culvert[float64], a []float64) []float64 { g := culLossGrad(c, a[0], a[1], a[2]); return g[:] },
		kinds: []uint8{1, 1, 2, 1, 2, 2, 1, 1}, extra: []string{"discharge", "k", "g"},
	}
	culFD = culKernel{
		grad:  func(c Culvert[float64], a []float64) []float64 { g := culDischGrad(c, a[0], a[1], a[2]); return g[:] },
		kinds: []uint8{1, 1, 2, 1, 2, 2, 1, 1}, extra: []string{"loss", "k", "g"},
	}
	culHW = culKernel{
		grad: func(c Culvert[float64], a []float64) []float64 {
			g := culLossGrad(c, a[0], a[1], a[2])
			return []float64{g[0], g[1], g[2] - a[4], g[3], g[4], g[5], g[6], g[7], 1, -c.Length}
		},
		kinds: []uint8{1, 1, 2, 1, 2, 2, 1, 1, 2, 0}, extra: []string{"discharge", "k", "g", "outlet_depth", "slope"},
	}
	culOD = culKernel{
		grad: func(c Culvert[float64], a []float64) []float64 {
			sf := a[4]
			g := culDischGrad(c, a[0]-a[3]+c.Length*sf, a[1], a[2])
			dl := g[5]
			if sf != 0 {
				g[2] += sf * dl
			}
			dlen := 0.0
			if c.Length != 0 {
				dlen = c.Length * dl
			}
			return []float64{g[0], g[1], g[2], g[3], g[4], dl, g[6], g[7], -dl, dlen}
		},
		late: func(c Culvert[float64], a, sd []float64) string {
			loss := a[0] - a[3] + c.Length*a[4]
			sdLoss := math.Sqrt(sd[5]*sd[5] + sd[8]*sd[8] + (c.Length*sd[9])*(c.Length*sd[9]))
			if loss-2*sdLoss < 0 {
				return "headwater"
			}
			return ""
		},
		kinds: []uint8{1, 1, 2, 1, 2, 0, 1, 1, 2, 0}, extra: []string{"headwater", "k", "g", "outlet_depth", "slope"},
	}
)

// CulvertFullFlowLossU is CulvertFullFlowLoss with one Measured for each input.
func CulvertFullFlowLossU[T Float](c CulvertU[T], q, k, g Measured[T]) Result[T] {
	return culU(c, []Measured[T]{q, k, g}, func(p Culvert[T], v []T) (T, error) {
		return CulvertFullFlowLoss(p, v[0], v[1], v[2])
	}, culLoss)
}

// CulvertFullFlowLossPropagate is CulvertFullFlowLoss with slices of deviations and a correlation matrix.
func CulvertFullFlowLossPropagate[T Float](c Culvert[T], q, k, g T, stdDev []T, corr [][]T) Result[T] {
	return culRun(c, []T{q, k, g}, stdDev, corr, false,
		func() (T, error) { return CulvertFullFlowLoss(c, q, k, g) }, culLoss)
}

// CulvertFullFlowDischargeU is CulvertFullFlowDischarge with one Measured for each input.
func CulvertFullFlowDischargeU[T Float](c CulvertU[T], loss, k, g Measured[T]) Result[T] {
	return culU(c, []Measured[T]{loss, k, g}, func(p Culvert[T], v []T) (T, error) {
		return CulvertFullFlowDischarge(p, v[0], v[1], v[2])
	}, culFD)
}

// CulvertFullFlowDischargePropagate is CulvertFullFlowDischarge with slices of deviations and a correlation matrix.
func CulvertFullFlowDischargePropagate[T Float](c Culvert[T], loss, k, g T, stdDev []T, corr [][]T) Result[T] {
	return culRun(c, []T{loss, k, g}, stdDev, corr, false,
		func() (T, error) { return CulvertFullFlowDischarge(c, loss, k, g) }, culFD)
}

// CulvertOutletControlHeadwaterU is CulvertOutletControlHeadwater with one Measured for each input.
func CulvertOutletControlHeadwaterU[T Float](c CulvertU[T], q, k, g, outletDepth, slope Measured[T]) Result[T] {
	return culU(c, []Measured[T]{q, k, g, outletDepth, slope}, func(p Culvert[T], v []T) (T, error) {
		return CulvertOutletControlHeadwater(p, v[0], v[1], v[2], v[3], v[4])
	}, culHW)
}

// CulvertOutletControlHeadwaterPropagate is CulvertOutletControlHeadwater with slices of deviations and a correlation matrix.
func CulvertOutletControlHeadwaterPropagate[T Float](c Culvert[T], q, k, g, outletDepth, slope T, stdDev []T, corr [][]T) Result[T] {
	return culRun(c, []T{q, k, g, outletDepth, slope}, stdDev, corr, false,
		func() (T, error) { return CulvertOutletControlHeadwater(c, q, k, g, outletDepth, slope) }, culHW)
}

// CulvertOutletControlDischargeU is CulvertOutletControlDischarge with one Measured for each input.
func CulvertOutletControlDischargeU[T Float](c CulvertU[T], headwater, k, g, outletDepth, slope Measured[T]) Result[T] {
	return culU(c, []Measured[T]{headwater, k, g, outletDepth, slope}, func(p Culvert[T], v []T) (T, error) {
		return CulvertOutletControlDischarge(p, v[0], v[1], v[2], v[3], v[4])
	}, culOD)
}

// CulvertOutletControlDischargePropagate is CulvertOutletControlDischarge with slices of deviations and a correlation matrix.
func CulvertOutletControlDischargePropagate[T Float](c Culvert[T], headwater, k, g, outletDepth, slope T, stdDev []T, corr [][]T) Result[T] {
	return culRun(c, []T{headwater, k, g, outletDepth, slope}, stdDev, corr, false,
		func() (T, error) { return CulvertOutletControlDischarge(c, headwater, k, g, outletDepth, slope) }, culOD)
}
