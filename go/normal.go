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
	lo, hi, grow := T(0.5), T(1), growDown
	if s.Kind == SectionCircular {
		ratio := choose(manning, manningMaxDischargeDepthRatio, chezyMaxDischargeDepthRatio)
		hi = fromF64[T](ratio) * s.Diameter
		peak, err := h(hi)
		if err != nil {
			return 0, err
		}
		if peak < target {
			return 0, &NoValueError{"the discharge is above the largest discharge of a circular section"}
		}
		lo = hi * T(0.5)
	} else {
		one, err := h(1)
		if err != nil {
			return 0, err
		}
		if one < target {
			lo, hi, grow = 1, 2, growUp
		}
	}
	depth, err := solveMonotone(h, lo, hi, grow, target)
	if err != nil {
		return 0, err
	}
	return value(depth)
}

// NormalDepth solves A R^(2/3) = Q*n/(k*sqrt(slope)), returning length units. For a circle it returns the lower root.
// InvalidInputError reports invalid dimensions or nonpositive/nonfinite discharge, n, slope or k. NoValueError reports a missing or unrepresentable root; NoConvergenceError reports solver exhaustion.
func NormalDepth[T Float](section Section[T], discharge, n, slope, k T) (T, error) {
	if err := checkSectionInputs(section, []string{"discharge", "n", "slope", "k"}, discharge, n, slope, k); err != nil {
		return 0, err
	}
	target := discharge * n / (k * sqrt(slope))
	return solveRising(section, target, true)
}

// ChezyNormalDepth solves A sqrt(R) = Q/(c*sqrt(slope)), returning length units. For a circle it returns the lower root.
// InvalidInputError reports invalid dimensions or nonpositive/nonfinite discharge, c or slope. NoValueError reports a missing or unrepresentable root; NoConvergenceError reports solver exhaustion.
func ChezyNormalDepth[T Float](section Section[T], discharge, c, slope T) (T, error) {
	if err := checkSectionInputs(section, []string{"discharge", "c", "slope"}, discharge, c, slope); err != nil {
		return 0, err
	}
	target := discharge / (c * sqrt(slope))
	return solveRising(section, target, false)
}

func checkSectionInputs[T Float](s Section[T], names []string, inputs ...T) error {
	if err := checkSection(s); err != nil {
		return err
	}
	for i, x := range inputs {
		if err := checkPositive(names[i], x); err != nil {
			return err
		}
	}
	return nil
}
