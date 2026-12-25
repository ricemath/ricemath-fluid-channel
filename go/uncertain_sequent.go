package fluidchannel

import "math"

// kernelSequent gives the gradient of the sequent depth: F(y2) = F(y1) defines y2, so the slope
// with respect to p is -(F_p(y2) - F_p(y1)) / F_y(y2). At the critical depth the two roots meet
// and the slope with respect to the start depth has no single value.
var kernelSequent depthKernel = func(s Section[float64], y1, q, g, y2 float64, sd []float64) ([5]float64, string, error) {
	h1, err := depthGeometry(s, y1)
	if err != nil {
		return [5]float64{}, "", err
	}
	h2, err := depthGeometry(s, y2)
	if err != nil {
		return [5]float64{}, "", err
	}
	p1, q1, g1 := forceParts(&h1, q, g)
	p2, q2, g2 := forceParts(&h2, q, g)
	yc, err := CriticalDepth(s, q, g)
	if err != nil {
		return [5]float64{}, "", err
	}
	if math.Abs(y1-yc) <= 2*sd[2] || p2[2] == 0 {
		return [5]float64{}, "", &UnavailableError{"the sequent depth has no single slope near the critical depth"}
	}
	c2 := p2[2]
	grad := [5]float64{-(p2[0] - p1[0]) / c2, -(p2[1] - p1[1]) / c2, p1[2] / c2, -(q2 - q1) / c2, -(g2 - g1) / c2}
	return grad, depthWarn(s, y1, sd, q, g, [2]uint8{1, 1}), nil
}

// SequentDepthU is SequentDepth with one Measured for each input, in plain order.
func SequentDepthU[T Float](s SectionU[T], depth, discharge, g Measured[T]) Result[T] {
	return depthU(SequentDepth[T], "discharge", kernelSequent, s, depth, discharge, g)
}

// SequentDepthPropagate is SequentDepth with slices of deviations and a correlation matrix.
func SequentDepthPropagate[T Float](s Section[T], depth, discharge, g T, stdDev []T, corr [][]T) Result[T] {
	return depthRun(SequentDepth[T], "discharge", kernelSequent, s, depth, discharge, g, stdDev, corr, false)
}
