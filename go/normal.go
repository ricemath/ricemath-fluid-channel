package fluidchannel

const (
	manningMaxDischargeDepthRatio = 0.9381812161606071
	chezyMaxDischargeDepthRatio   = 0.9497138452372379
)

func conveyance[T Float](s Section[T], depth T, manning bool) (T, error) {
	geo, err := sectionGeometry(s, depth)
	if err != nil {
		return 0, err
	}
	if manning {
		c := cbrt(geo.area / geo.perimeter)
		return geo.area * (c * c), nil
	}
	return geo.area * sqrt(geo.area/geo.perimeter), nil
}

func solveRising[T Float](s Section[T], target T, manning bool) (T, error) {
	h := func(y T) (T, error) { return conveyance(s, y, manning) }
	var depth T
	var err error
	if s.Kind == SectionCircular {
		ratio := choose(manning, manningMaxDischargeDepthRatio, chezyMaxDischargeDepthRatio)
		ym := fromF64[T](ratio) * s.Diameter
		peak, e := h(ym)
		if e != nil {
			return 0, e
		}
		if peak < target {
			return 0, &NoValueError{"the discharge is above the largest discharge of a circular section"}
		}
		depth, err = solveMonotone(h, ym*T(0.5), ym, growDown, target)
	} else {
		one, e := h(1)
		if e != nil {
			return 0, e
		}
		if one < target {
			depth, err = solveMonotone(h, 1, 2, growUp, target)
		} else {
			depth, err = solveMonotone(h, T(0.5), 1, growDown, target)
		}
	}
	if err != nil {
		return 0, err
	}
	return value(depth)
}

// NormalDepth solves A R^(2/3) = Q*n/(k*sqrt(slope)), returning length units.
// For a circle it returns the lower root. InvalidInputError reports invalid dimensions
// or nonpositive/nonfinite discharge, n, slope or k. NoValueError reports a missing
// or unrepresentable root; NoConvergenceError reports solver exhaustion.
func NormalDepth[T Float](section Section[T], discharge, n, slope, k T) (T, error) {
	if err := checkSection(section); err != nil {
		return 0, err
	}
	if err := checkPositive("discharge", discharge); err != nil {
		return 0, err
	}
	if err := checkPositive("n", n); err != nil {
		return 0, err
	}
	if err := checkPositive("slope", slope); err != nil {
		return 0, err
	}
	if err := checkPositive("k", k); err != nil {
		return 0, err
	}
	target := discharge * n / (k * sqrt(slope))
	return solveRising(section, target, true)
}

// ChezyNormalDepth solves A sqrt(R) = Q/(c*sqrt(slope)), returning length units.
// For a circle it returns the lower root. InvalidInputError reports invalid dimensions
// or nonpositive/nonfinite discharge, c or slope. NoValueError reports a missing
// or unrepresentable root; NoConvergenceError reports solver exhaustion.
func ChezyNormalDepth[T Float](section Section[T], discharge, c, slope T) (T, error) {
	if err := checkSection(section); err != nil {
		return 0, err
	}
	if err := checkPositive("discharge", discharge); err != nil {
		return 0, err
	}
	if err := checkPositive("c", c); err != nil {
		return 0, err
	}
	if err := checkPositive("slope", slope); err != nil {
		return 0, err
	}
	target := discharge / (c * sqrt(slope))
	return solveRising(section, target, false)
}
