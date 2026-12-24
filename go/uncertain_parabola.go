package fluidchannel

import "math"

var (
	slotsParabola   = []weirSlot{{"c", weirPos}, {"depth", weirNonNeg}}
	slotsParabolaHR = []weirSlot{{"c", weirPos}, {"depth", weirPos}}
)

// parabolaGrads gives the exact slopes of area, top width and perimeter over (c, depth).
func parabolaGrads(c, y float64) (area, top, per [2]float64) {
	sy := math.Sqrt(y)
	u := 2 * sy / c
	s := math.Sqrt(1 + u*u)
	return [2]float64{4.0 / 3.0 * y * sy, 2 * c * sy}, [2]float64{2 * sy, c / sy},
		[2]float64{c * math.Asinh(u), 2 * s / u}
}

func parAreaGrad(v []float64, _ float64) []float64 {
	a, _, _ := parabolaGrads(v[0], v[1])
	return a[:]
}

func parTopGrad(v []float64, _ float64) []float64 {
	_, t, _ := parabolaGrads(v[0], v[1])
	return t[:]
}

func parPerGrad(v []float64, _ float64) []float64 {
	_, _, p := parabolaGrads(v[0], v[1])
	return p[:]
}

func parRadGrad(v []float64, _ float64) []float64 {
	c, y := v[0], v[1]
	a, _, per := parabolaGrads(c, y)
	sy := math.Sqrt(y)
	u := 2 * sy / c
	s := math.Sqrt(1 + u*u)
	area := 4.0 / 3.0 * c * y * sy
	p := c*sy*s + c*c/2*math.Asinh(u)
	rr := area / p
	return []float64{(a[0] - rr*per[0]) / p, (a[1] - rr*per[1]) / p}
}

// ParabolaAreaU is ParabolaArea with one Measured for each input, in plain order.
func ParabolaAreaU[T Float](c, depth Measured[T]) Result[T] {
	v, err := ParabolaArea(c.Value, depth.Value)
	return weirU(v, err, slotsParabola, []Measured[T]{c, depth}, parAreaGrad)
}

// ParabolaAreaPropagate is ParabolaArea with slices of deviations and a correlation matrix.
func ParabolaAreaPropagate[T Float](c, depth T, stdDev []T, corr [][]T) Result[T] {
	v, err := ParabolaArea(c, depth)
	return weirP(v, err, slotsParabola, []T{c, depth}, stdDev, corr, parAreaGrad)
}

// ParabolaTopWidthU is ParabolaTopWidth with one Measured for each input, in plain order.
func ParabolaTopWidthU[T Float](c, depth Measured[T]) Result[T] {
	v, err := ParabolaTopWidth(c.Value, depth.Value)
	return weirU(v, err, slotsParabola, []Measured[T]{c, depth}, parTopGrad)
}

// ParabolaTopWidthPropagate is ParabolaTopWidth with slices of deviations and a correlation matrix.
func ParabolaTopWidthPropagate[T Float](c, depth T, stdDev []T, corr [][]T) Result[T] {
	v, err := ParabolaTopWidth(c, depth)
	return weirP(v, err, slotsParabola, []T{c, depth}, stdDev, corr, parTopGrad)
}

// ParabolaWettedPerimeterU is ParabolaWettedPerimeter with one Measured for each input, in plain order.
func ParabolaWettedPerimeterU[T Float](c, depth Measured[T]) Result[T] {
	v, err := ParabolaWettedPerimeter(c.Value, depth.Value)
	return weirU(v, err, slotsParabola, []Measured[T]{c, depth}, parPerGrad)
}

// ParabolaWettedPerimeterPropagate is ParabolaWettedPerimeter with slices of deviations and a correlation matrix.
func ParabolaWettedPerimeterPropagate[T Float](c, depth T, stdDev []T, corr [][]T) Result[T] {
	v, err := ParabolaWettedPerimeter(c, depth)
	return weirP(v, err, slotsParabola, []T{c, depth}, stdDev, corr, parPerGrad)
}

// ParabolaHydraulicRadiusU is ParabolaHydraulicRadius with one Measured for each input, in plain order.
func ParabolaHydraulicRadiusU[T Float](c, depth Measured[T]) Result[T] {
	v, err := ParabolaHydraulicRadius(c.Value, depth.Value)
	return weirU(v, err, slotsParabolaHR, []Measured[T]{c, depth}, parRadGrad)
}

// ParabolaHydraulicRadiusPropagate is ParabolaHydraulicRadius with slices of deviations and a correlation matrix.
func ParabolaHydraulicRadiusPropagate[T Float](c, depth T, stdDev []T, corr [][]T) Result[T] {
	v, err := ParabolaHydraulicRadius(c, depth)
	return weirP(v, err, slotsParabolaHR, []T{c, depth}, stdDev, corr, parRadGrad)
}
