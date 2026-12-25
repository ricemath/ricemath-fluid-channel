package fluidchannel

import "math"

// slopeReason is the reason of an unavailable output, naming the input.
func slopeReason(name string) string {
	if name == "" {
		name = "an input"
	}
	return "the slope with respect to " + name + " is infinite or has no single value here"
}

// lowerWarn names the first input of kind 1 (open lower limit 0) or 2 (closed lower
// limit 0) whose nominal value minus 2 standard deviations leaves its range.
func lowerWarn(vals, sd []float64, names []string, kinds []uint8) string {
	for i, v := range vals {
		if names[i] == "" {
			continue
		}
		low := v - 2*sd[i]
		if (kinds[i] == 1 && low <= 0) || (kinds[i] == 2 && low < 0) {
			return names[i]
		}
	}
	return ""
}

// finish validates, combines and packs one result of n input slots.
func finishResult[T Float](value T, grad []float64, names []string, sd []float64, corr [][]T, onlyUsed bool, warning string) Result[T] {
	n := len(grad)
	for i, u := range sd {
		if math.IsNaN(u) || math.IsInf(u, 0) || u < 0 {
			return failed[T](&BadStdDevError{names[i]})
		}
	}
	r := toF64Matrix(corr)
	if corr != nil {
		if len(r) != n {
			return failed[T](&BadCorrelationError{"is not square"})
		}
		if err := CheckCorrelation(r); err != nil {
			return failed[T](err)
		}
	}
	for i := range grad {
		if names[i] == "" {
			grad[i] = 0
		} else if (math.IsNaN(grad[i]) || math.IsInf(grad[i], 0)) && (!onlyUsed || sd[i] > 0) {
			return failed[T](&UnavailableError{slopeReason(names[i])})
		}
	}
	std := StdDevOf(grad, sd, r)
	if math.IsNaN(std) || math.IsInf(std, 0) {
		return failed[T](&UnavailableError{"the standard deviation is not finite here"})
	}
	res := Result[T]{Value: value, StdDev: fromF64[T](std), Gradient: make([]T, n)}
	for i, g := range grad {
		if !math.IsNaN(g) && !math.IsInf(g, 0) {
			res.Gradient[i] = fromF64[T](g)
		}
	}
	if warning != "" {
		res.Warning = NearLimitWarning(warning)
	}
	return res
}

func stdDevs[T Float](sd []T) []float64 {
	out := make([]float64, len(sd))
	for i, u := range sd {
		out[i] = float64(u)
	}
	return out
}

// depthGeo is area, top width and first moment with their gradients over the three section slots.
type depthGeo struct {
	a, t       float64
	ga, gt, gm [3]float64
}

func depthGeometry(s Section[float64], y float64) (geo depthGeo, err error) {
	g, err := sectionGeometryGrad(s, y)
	if err != nil {
		return depthGeo{}, err
	}
	return depthGeo{g[0].v, g[2].v, g[0].g, g[2].g, g[3].g}, nil
}

// energyParts gives the partial derivatives of y + q²/(2 g A²) over (slots, q, g).
func energyParts(h *depthGeo, q, g float64) (slots [3]float64, dq, dg float64) {
	k := -q * q / (g * h.a * h.a * h.a)
	return [3]float64{k * h.ga[0], k * h.ga[1], 1 + k*h.ga[2]}, q / (g * h.a * h.a), -q * q / (2 * g * g * h.a * h.a)
}

// forceParts gives the partial derivatives of the specific force over (slots, q, g).
func forceParts(h *depthGeo, q, g float64) (slots [3]float64, dq, dg float64) {
	k := -q * q / (g * h.a * h.a)
	return [3]float64{k*h.ga[0] + h.gm[0], k*h.ga[1] + h.gm[1], k*h.ga[2] + h.gm[2]}, 2 * q / (g * h.a), -q * q / (g * g * h.a)
}

// depthKernel computes the gradient over (dimension 1, dimension 2, depth, extra, g) and the
// warning, given the plain value, in float64.
type depthKernel func(s Section[float64], y, extra, g, value float64, sd []float64) (grad [5]float64, warning string, err error)

func depthWarn(s Section[float64], y float64, sd []float64, extra, g float64, kinds [2]uint8) string {
	if w := sectionNearLimit(s, y, [3]float64{sd[0], sd[1], sd[2]}); w != "" {
		return w
	}
	return lowerWarn([]float64{extra, g}, []float64{sd[3], sd[4]}, []string{"discharge", "g"}, kinds[:])
}

func depthRun[T Float](plain func(Section[T], T, T, T) (T, error), extraName string, kernel depthKernel,
	s Section[T], depth, extra, g T, stdDev []T, corr [][]T, onlyUsed bool,
) Result[T] {
	v, err := plain(s, depth, extra, g)
	if err != nil {
		return failed[T](err)
	}
	if len(stdDev) != 5 {
		return failed[T](&InvalidInputError{"std_dev", "must have 5 entries"})
	}
	s64 := sectionToF64(s)
	sn := sectionSlotNames(s64)
	names := []string{sn[0], sn[1], sn[2], extraName, "g"}
	sd := stdDevs(stdDev)
	grad, warning, err := kernel(s64, float64(depth), float64(extra), float64(g), float64(v), sd)
	if err != nil {
		return failed[T](err)
	}
	return finishResult(v, grad[:], names, sd, corr, onlyUsed, warning)
}

func depthU[T Float](plain func(Section[T], T, T, T) (T, error), extraName string, kernel depthKernel,
	s SectionU[T], depth, extra, g Measured[T],
) Result[T] {
	p, sds := s.split()
	res := depthRun(plain, extraName, kernel, p, depth.Value, extra.Value, g.Value,
		[]T{sds[0], sds[1], depth.StdDev, extra.StdDev, g.StdDev}, nil, true)
	res.Gradient = nil
	return res
}

func specificEnergyKernel(s Section[float64], y, q, g, _ float64, sd []float64) (grad [5]float64, warning string, err error) {
	h, err := depthGeometry(s, y)
	if err != nil {
		return [5]float64{}, "", err
	}
	d, dq, dg := energyParts(&h, q, g)
	return [5]float64{d[0], d[1], d[2], dq, dg}, depthWarn(s, y, sd, q, g, [2]uint8{2, 1}), nil
}

func specificForceKernel(s Section[float64], y, q, g, _ float64, sd []float64) (grad [5]float64, warning string, err error) {
	h, err := depthGeometry(s, y)
	if err != nil {
		return [5]float64{}, "", err
	}
	d, dq, dg := forceParts(&h, q, g)
	return [5]float64{d[0], d[1], d[2], dq, dg}, depthWarn(s, y, sd, q, g, [2]uint8{2, 1}), nil
}

func froudeKernel(s Section[float64], y, q, g, fr float64, sd []float64) (grad [5]float64, warning string, err error) {
	h, err := depthGeometry(s, y)
	if err != nil {
		return [5]float64{}, "", err
	}
	f := func(ga, gt float64) float64 { return fr * (gt/(2*h.t) - 1.5*ga/h.a) }
	return [5]float64{
		f(h.ga[0], h.gt[0]), f(h.ga[1], h.gt[1]), f(h.ga[2], h.gt[2]),
		math.Sqrt(h.t/(g*h.a)) / h.a, -fr / (2 * g),
	}, depthWarn(s, y, sd, q, g, [2]uint8{2, 1}), nil
}

func energyDischargeKernel(s Section[float64], y, e, g, _ float64, sd []float64) (grad [5]float64, warning string, err error) {
	h, err := depthGeometry(s, y)
	if err != nil {
		return [5]float64{}, "", err
	}
	r := math.Sqrt(2 * g * (e - y))
	grad := [5]float64{r * h.ga[0], r * h.ga[1], r*h.ga[2] - h.a*g/r, h.a * g / r, h.a * (e - y) / r}
	w := sectionNearLimit(s, y, [3]float64{sd[0], sd[1], sd[2]})
	if w == "" {
		w = lowerWarn([]float64{g}, []float64{sd[4]}, []string{"g"}, []uint8{1})
	}
	if w == "" && e-y-2*math.Hypot(sd[3], sd[2]) < 0 {
		w = "energy"
	}
	return grad, w, nil
}

func alternateKernel(s Section[float64], y1, q, g, y2 float64, sd []float64) (grad [5]float64, warning string, err error) {
	h1, err := depthGeometry(s, y1)
	if err != nil {
		return [5]float64{}, "", err
	}
	h2, err := depthGeometry(s, y2)
	if err != nil {
		return [5]float64{}, "", err
	}
	p1, q1, g1 := energyParts(&h1, q, g)
	p2, q2, g2 := energyParts(&h2, q, g)
	yc, err := CriticalDepth(s, q, g)
	if err != nil {
		return [5]float64{}, "", err
	}
	if math.Abs(y1-yc) <= 2*sd[2] || p2[2] == 0 {
		return [5]float64{}, "", &UnavailableError{"the alternate depth has no single slope near the critical depth"}
	}
	c2 := p2[2]
	grad = [5]float64{-(p2[0] - p1[0]) / c2, -(p2[1] - p1[1]) / c2, p1[2] / c2, -(q2 - q1) / c2, -(g2 - g1) / c2}
	return grad, depthWarn(s, y1, sd, q, g, [2]uint8{1, 1}), nil
}

// jumpKernel gives the gradient of the head loss hl = s (E(y1) - E(y2)); F(y2) = F(y1)
// defines y2, and dE/dy = F_y / A, so the implicit derivative needs no force slope division.
func jumpKernel(sequent func(Section[float64], float64, float64, float64) (float64, error)) depthKernel {
	return func(s Section[float64], y1, q, g, _ float64, sd []float64) ([5]float64, string, error) {
		y2, err := sequent(s, y1, q, g)
		if err != nil {
			return [5]float64{}, "", err
		}
		h1, err := depthGeometry(s, y1)
		if err != nil {
			return [5]float64{}, "", err
		}
		h2, err := depthGeometry(s, y2)
		if err != nil {
			return [5]float64{}, "", err
		}
		e1, eq1, eg1 := energyParts(&h1, q, g)
		e2, eq2, eg2 := energyParts(&h2, q, g)
		f1, fq1, fg1 := forceParts(&h1, q, g)
		f2, fq2, fg2 := forceParts(&h2, q, g)
		sg := 1.0
		if y1 > y2 {
			sg = -1
		}
		grad := [5]float64{
			sg * (e1[0] - e2[0] + (f2[0]-f1[0])/h2.a),
			sg * (e1[1] - e2[1] + (f2[1]-f1[1])/h2.a),
			sg * (e1[2] - f1[2]/h2.a),
			sg * (eq1 - eq2 + (fq2-fq1)/h2.a),
			sg * (eg1 - eg2 + (fg2-fg1)/h2.a),
		}
		w := depthWarn(s, y1, sd, q, g, [2]uint8{1, 1})
		if w == "" {
			yc, err := CriticalDepth(s, q, g)
			if err != nil {
				return [5]float64{}, "", err
			}
			if math.Abs(y1-yc) <= 2*sd[2] {
				w = "depth"
			}
		}
		return grad, w, nil
	}
}

// The alternate-depth kernel needs the plain result as y2, so it reads value.
var (
	kernelSpecificEnergy  depthKernel = specificEnergyKernel
	kernelSpecificForce   depthKernel = specificForceKernel
	kernelFroude          depthKernel = froudeKernel
	kernelEnergyDischarge depthKernel = energyDischargeKernel
	kernelAlternate       depthKernel = alternateKernel
	kernelJumpHeadLoss                = jumpKernel(SequentDepth[float64])
)

// SpecificEnergyU is SpecificEnergy with one Measured number for each input, in plain
// argument order. The value has the bits of the plain result; see FlowAreaU for the warning.
func SpecificEnergyU[T Float](s SectionU[T], depth, discharge, g Measured[T]) Result[T] {
	return depthU(SpecificEnergy[T], "discharge", kernelSpecificEnergy, s, depth, discharge, g)
}

// SpecificEnergyPropagate is SpecificEnergy from slices: stdDev holds the standard
// deviations of the five slots (dimension 1, dimension 2, depth, discharge, g), corr is an
// optional 5 by 5 correlation matrix and Gradient is complete.
func SpecificEnergyPropagate[T Float](s Section[T], depth, discharge, g T, stdDev []T, corr [][]T) Result[T] {
	return depthRun(SpecificEnergy[T], "discharge", kernelSpecificEnergy, s, depth, discharge, g, stdDev, corr, false)
}

// SpecificForceU is SpecificForce with Measured inputs; see SpecificEnergyU.
func SpecificForceU[T Float](s SectionU[T], depth, discharge, g Measured[T]) Result[T] {
	return depthU(SpecificForce[T], "discharge", kernelSpecificForce, s, depth, discharge, g)
}

// SpecificForcePropagate is SpecificForce from slices; see SpecificEnergyPropagate.
func SpecificForcePropagate[T Float](s Section[T], depth, discharge, g T, stdDev []T, corr [][]T) Result[T] {
	return depthRun(SpecificForce[T], "discharge", kernelSpecificForce, s, depth, discharge, g, stdDev, corr, false)
}

// FroudeNumberU is FroudeNumber with Measured inputs; see SpecificEnergyU.
func FroudeNumberU[T Float](s SectionU[T], depth, discharge, g Measured[T]) Result[T] {
	return depthU(FroudeNumber[T], "discharge", kernelFroude, s, depth, discharge, g)
}

// FroudeNumberPropagate is FroudeNumber from slices; see SpecificEnergyPropagate.
func FroudeNumberPropagate[T Float](s Section[T], depth, discharge, g T, stdDev []T, corr [][]T) Result[T] {
	return depthRun(FroudeNumber[T], "discharge", kernelFroude, s, depth, discharge, g, stdDev, corr, false)
}

// EnergyDischargeU is EnergyDischarge with Measured inputs; see SpecificEnergyU. The
// fourth slot is the energy.
func EnergyDischargeU[T Float](s SectionU[T], depth, energy, g Measured[T]) Result[T] {
	return depthU(EnergyDischarge[T], "energy", kernelEnergyDischarge, s, depth, energy, g)
}

// EnergyDischargePropagate is EnergyDischarge from slices; see SpecificEnergyPropagate.
func EnergyDischargePropagate[T Float](s Section[T], depth, energy, g T, stdDev []T, corr [][]T) Result[T] {
	return depthRun(EnergyDischarge[T], "energy", kernelEnergyDischarge, s, depth, energy, g, stdDev, corr, false)
}

// AlternateDepthU is AlternateDepth with Measured inputs; see SpecificEnergyU. Near the
// critical depth the slope is not single-valued and the output is unavailable.
func AlternateDepthU[T Float](s SectionU[T], depth, discharge, g Measured[T]) Result[T] {
	return depthU(AlternateDepth[T], "discharge", kernelAlternate, s, depth, discharge, g)
}

// AlternateDepthPropagate is AlternateDepth from slices; see SpecificEnergyPropagate.
func AlternateDepthPropagate[T Float](s Section[T], depth, discharge, g T, stdDev []T, corr [][]T) Result[T] {
	return depthRun(AlternateDepth[T], "discharge", kernelAlternate, s, depth, discharge, g, stdDev, corr, false)
}

// JumpHeadLossU is JumpHeadLoss with Measured inputs; see SpecificEnergyU. Near the
// critical depth the value and gradient are continuous and the warning names the depth.
func JumpHeadLossU[T Float](s SectionU[T], depth, discharge, g Measured[T]) Result[T] {
	return depthU(JumpHeadLoss[T], "discharge", kernelJumpHeadLoss, s, depth, discharge, g)
}

// JumpHeadLossPropagate is JumpHeadLoss from slices; see SpecificEnergyPropagate.
func JumpHeadLossPropagate[T Float](s Section[T], depth, discharge, g T, stdDev []T, corr [][]T) Result[T] {
	return depthRun(JumpHeadLoss[T], "discharge", kernelJumpHeadLoss, s, depth, discharge, g, stdDev, corr, false)
}
