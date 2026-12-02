package fluidchannel

// ManningDischarge returns Q = (k/n) A R^(2/3) sqrt(slope), in volume/time units.
// Dimensions and depth use one length unit; n matches k (1 SI, 1.486 US customary).
// InvalidInputError reports invalid geometry or nonfinite inputs, nonpositive n/k or negative slope.
// NoValueError reports a nonfinite result. Geometry is checked before n, slope and k.
func ManningDischarge[T Float](section Section[T], depth, n, slope, k T) (T, error) {
	geo, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	if err = checkPositive("n", n); err != nil {
		return 0, err
	}
	if err = checkNonNegative("slope", slope); err != nil {
		return 0, err
	}
	if err = checkPositive("k", k); err != nil {
		return 0, err
	}
	c := cbrt(geo.area / geo.perimeter)
	return value(k / n * geo.area * (c * c) * sqrt(slope))
}

// ChezyDischarge returns Q = c A sqrt(R slope), in volume/time units.
// c has units length^(1/2)/time. Dimensions and depth use one length unit.
// InvalidInputError reports invalid geometry, nonpositive/nonfinite c or negative/nonfinite slope.
// NoValueError reports a nonfinite result. Geometry is checked before c and slope.
func ChezyDischarge[T Float](section Section[T], depth, c, slope T) (T, error) {
	geo, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	if err = checkPositive("c", c); err != nil {
		return 0, err
	}
	if err = checkNonNegative("slope", slope); err != nil {
		return 0, err
	}
	return value(c * geo.area * sqrt(geo.area/geo.perimeter*slope))
}

// CriticalSlope returns dimensionless S = (n Q/(k A R^(2/3)))^2 at critical depth.
// Use consistent length/time units and match n to k; g has units length/time^2.
// InvalidInputError reports invalid section or nonpositive/nonfinite discharge, n, k or g, in order.
// NoValueError reports an unrepresentable result; NoConvergenceError reports solver exhaustion.
func CriticalSlope[T Float](section Section[T], discharge, n, k, g T) (T, error) {
	if err := checkSectionInputs(section, []string{"discharge", "n", "k", "g"}, discharge, n, k, g); err != nil {
		return 0, err
	}
	yc, err := CriticalDepth(section, discharge, g)
	if err != nil {
		return 0, err
	}
	geo, err := sectionGeometry(section, yc)
	if err != nil {
		return 0, err
	}
	c := cbrt(geo.area / geo.perimeter)
	u := n * discharge / (k * geo.area * (c * c))
	return value(u * u)
}

// ManningRoughness returns n = k A R^(2/3) sqrt(slope)/Q, in k*time/length^(1/3) units.
// Use consistent units, with k = 1 in SI or 1.486 in US customary units.
// InvalidInputError reports invalid geometry, then nonpositive/nonfinite discharge, slope or k.
// NoValueError reports a nonfinite result.
func ManningRoughness[T Float](section Section[T], depth, discharge, slope, k T) (T, error) {
	geo, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	if err = checkPositive("discharge", discharge); err != nil {
		return 0, err
	}
	if err = checkPositive("slope", slope); err != nil {
		return 0, err
	}
	if err = checkPositive("k", k); err != nil {
		return 0, err
	}
	c := cbrt(geo.area / geo.perimeter)
	return value(k * geo.area * (c * c) * sqrt(slope) / discharge)
}

// ChezyCoefficient returns C = Q/(A sqrt(R slope)), in length^(1/2)/time units.
// InvalidInputError reports invalid geometry, then nonpositive/nonfinite discharge or slope.
// NoValueError reports a nonfinite result. Use consistent length and time units.
func ChezyCoefficient[T Float](section Section[T], depth, discharge, slope T) (T, error) {
	geo, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	if err = checkPositive("discharge", discharge); err != nil {
		return 0, err
	}
	if err = checkPositive("slope", slope); err != nil {
		return 0, err
	}
	return value(discharge / (geo.area * sqrt(geo.area/geo.perimeter*slope)))
}

// MeanBoundaryShearStress returns tau = density g R slope, in mass/(length*time^2), or SI pascals.
// InvalidInputError reports invalid geometry, negative/nonfinite slope, then nonpositive/nonfinite density or g.
// NoValueError reports a nonfinite result. Zero slope gives zero stress; use consistent units.
func MeanBoundaryShearStress[T Float](section Section[T], depth, slope, density, g T) (T, error) {
	geo, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	if err = checkNonNegative("slope", slope); err != nil {
		return 0, err
	}
	if err = checkPositive("density", density); err != nil {
		return 0, err
	}
	if err = checkPositive("g", g); err != nil {
		return 0, err
	}
	return value(density * g * (geo.area / geo.perimeter) * slope)
}
