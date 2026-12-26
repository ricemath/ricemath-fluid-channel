package fluidchannel

import "math"

// dimsWarn names the dimension of a section (no depth) whose value minus 2 standard
// deviations leaves its range.
func dimsWarn(s Section[float64], sd0, sd1 float64) string {
	n := sectionSlotNames(s)
	switch s.Kind {
	case SectionTrapezoidal:
		if s.BottomWidth-2*sd0 <= 0 {
			return n[0]
		}
		if s.SideSlope-2*sd1 < 0 {
			return n[1]
		}
	case SectionRectangular:
		if s.Width-2*sd0 <= 0 {
			return n[0]
		}
	case SectionTriangular:
		if s.SideSlope-2*sd0 <= 0 {
			return n[0]
		}
	default:
		if s.Diameter-2*sd0 <= 0 {
			return n[0]
		}
	}
	return ""
}

// noDepthKernel gives the gradient over (dimension 1, dimension 2, extra, g) in float64.
type noDepthKernel func(s Section[float64], extra, g, value float64) ([4]float64, error)

func noDepthRun[T Float](plain func(Section[T], T, T) (T, error), extraName string, kernel noDepthKernel,
	s Section[T], extra, g T, stdDev []T, corr [][]T, onlyUsed bool,
) Result[T] {
	v, err := plain(s, extra, g)
	if err != nil {
		return failed[T](err)
	}
	if len(stdDev) != 4 {
		return failed[T](&InvalidInputError{"std_dev", "must have 4 entries"})
	}
	s64 := sectionToF64(s)
	sn := sectionSlotNames(s64)
	names := []string{sn[0], sn[1], extraName, "g"}
	sd := stdDevs(stdDev)
	grad, err := kernel(s64, float64(extra), float64(g), float64(v))
	if err != nil {
		return failed[T](err)
	}
	w := dimsWarn(s64, sd[0], sd[1])
	if w == "" {
		w = lowerWarn([]float64{float64(extra), float64(g)}, sd[2:], []string{extraName, "g"}, []uint8{1, 1})
	}
	return finishResult(v, grad[:], names, sd, corr, onlyUsed, w)
}

func noDepthU[T Float](plain func(Section[T], T, T) (T, error), extraName string, kernel noDepthKernel,
	s SectionU[T], extra, g Measured[T],
) Result[T] {
	p, sds := s.split()
	res := noDepthRun(plain, extraName, kernel, p, extra.Value, g.Value,
		[]T{sds[0], sds[1], extra.StdDev, g.StdDev}, nil, true)
	res.Gradient = nil
	return res
}

func criticalDepthKernel(s Section[float64], q, g, yc float64) ([4]float64, error) {
	h, err := depthGeometry(s, yc)
	if err != nil {
		return [4]float64{}, err
	}
	// f = q² T - g A³ = 0 defines yc: dyc/dp = -f_p / f_y.
	fp := func(ga, gt float64) float64 { return q*q*gt - 3*g*h.a*h.a*ga }
	fy := fp(h.ga[2], h.gt[2])
	return [4]float64{-fp(h.ga[0], h.gt[0]) / fy, -fp(h.ga[1], h.gt[1]) / fy, -2 * q * h.t / fy, h.a * h.a * h.a / fy}, nil
}

func minimumEnergyKernel(s Section[float64], q, g, _ float64) ([4]float64, error) {
	yc, err := CriticalDepth(s, q, g)
	if err != nil {
		return [4]float64{}, err
	}
	h, err := depthGeometry(s, yc)
	if err != nil {
		return [4]float64{}, err
	}
	// dE/dy is 0 at the critical depth: only the partial derivatives remain.
	d, dq, dg := energyParts(&h, q, g)
	return [4]float64{d[0], d[1], dq, dg}, nil
}

// maxDischargeDepth is the depth where y + A/(2T) = energy, with the bracket rule of the plain function.
func maxDischargeDepth(s Section[float64], energy float64) (float64, error) {
	f := func(y float64) (float64, error) {
		geo, err := sectionGeometry(s, y)
		if err != nil {
			return 0, err
		}
		half := math.MaxFloat64
		if geo.topWidth > 0 {
			half = geo.area / (geo.topWidth + geo.topWidth)
		}
		return y + half, nil
	}
	return energyMaximumRoot(s, energy, f)
}

func maxDischargeKernel(s Section[float64], e, g, q float64) ([4]float64, error) {
	y, err := maxDischargeDepth(s, e)
	if err != nil {
		return [4]float64{}, err
	}
	h, err := depthGeometry(s, y)
	if err != nil {
		return [4]float64{}, err
	}
	// h(y) = y + A/(2T) - E = 0 gives y; Q = sqrt(g) A^1.5 / sqrt(T).
	hp := func(ga, gt float64) float64 { return (ga*h.t - h.a*gt) / (2 * h.t * h.t) }
	qp := func(ga, gt float64) float64 { return q * (1.5*ga/h.a - 0.5*gt/h.t) }
	hy := 1 + hp(h.ga[2], h.gt[2])
	qy := qp(h.ga[2], h.gt[2])
	return [4]float64{
		qp(h.ga[0], h.gt[0]) - qy*hp(h.ga[0], h.gt[0])/hy,
		qp(h.ga[1], h.gt[1]) - qy*hp(h.ga[1], h.gt[1])/hy,
		qy / hy,
		q / (2 * g),
	}, nil
}

// CriticalDepthU is CriticalDepth with one Measured number for each input, in plain
// argument order (the dimensions of the section, discharge, g). The value has the bits of the
// plain result; see FlowAreaU for the warning.
func CriticalDepthU[T Float](s SectionU[T], discharge, g Measured[T]) Result[T] {
	return noDepthU(CriticalDepth[T], "discharge", criticalDepthKernel, s, discharge, g)
}

// CriticalDepthPropagate is CriticalDepth from slices: stdDev holds the standard deviations
// of the four slots (dimension 1, dimension 2, discharge, g), corr is an optional 4 by 4
// correlation matrix and Gradient is complete.
func CriticalDepthPropagate[T Float](s Section[T], discharge, g T, stdDev []T, corr [][]T) Result[T] {
	return noDepthRun(CriticalDepth[T], "discharge", criticalDepthKernel, s, discharge, g, stdDev, corr, false)
}

// MinimumSpecificEnergyU is MinimumSpecificEnergy with Measured inputs; see CriticalDepthU.
func MinimumSpecificEnergyU[T Float](s SectionU[T], discharge, g Measured[T]) Result[T] {
	return noDepthU(MinimumSpecificEnergy[T], "discharge", minimumEnergyKernel, s, discharge, g)
}

// MinimumSpecificEnergyPropagate is MinimumSpecificEnergy from slices; see CriticalDepthPropagate.
func MinimumSpecificEnergyPropagate[T Float](s Section[T], discharge, g T, stdDev []T, corr [][]T) Result[T] {
	return noDepthRun(MinimumSpecificEnergy[T], "discharge", minimumEnergyKernel, s, discharge, g, stdDev, corr, false)
}

// MaxDischargeAtEnergyU is MaxDischargeAtEnergy with Measured inputs; see CriticalDepthU.
// The third slot is the energy.
func MaxDischargeAtEnergyU[T Float](s SectionU[T], energy, g Measured[T]) Result[T] {
	return noDepthU(MaxDischargeAtEnergy[T], "energy", maxDischargeKernel, s, energy, g)
}

// MaxDischargeAtEnergyPropagate is MaxDischargeAtEnergy from slices; see CriticalDepthPropagate.
func MaxDischargeAtEnergyPropagate[T Float](s Section[T], energy, g T, stdDev []T, corr [][]T) Result[T] {
	return noDepthRun(MaxDischargeAtEnergy[T], "energy", maxDischargeKernel, s, energy, g, stdDev, corr, false)
}
