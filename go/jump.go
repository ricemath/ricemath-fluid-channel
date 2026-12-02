package fluidchannel

// SpecificForce returns M = (Q/A)*Q/g + firstMoment, in length³ units.
// InvalidInputError reports invalid geometry, negative discharge, or nonpositive g;
// all inputs must be finite. NoValueError reports a nonfinite result.
func SpecificForce[T Float](section Section[T], depth, discharge, g T) (T, error) {
	geo, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	if err := checkNonNegative("discharge", discharge); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	return value(T(discharge/geo.area*discharge/g) + geo.firstMoment)
}

// SequentDepth returns the other root of M(y) = M(depth), in length units.
// Rectangles use y*4Fr²/(sqrt(1+8Fr²)+1).
// InvalidInputError reports invalid geometry or nonpositive/nonfinite discharge/g.
// NoValueError reports an unrepresentable root or one beyond a circle;
// NoConvergenceError reports solver exhaustion.
func SequentDepth[T Float](section Section[T], depth, discharge, g T) (T, error) {
	geo, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("discharge", discharge); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	if section.Kind == SectionRectangular {
		v := discharge / geo.area
		f2 := v * v / (g * depth)
		return value(depth * (4 * f2) / (sqrt(T(1)+T(8*f2)) + 1))
	}
	m1, err := SpecificForce(section, depth, discharge, g)
	if err != nil {
		return 0, err
	}
	yc, err := CriticalDepth(section, discharge, g)
	if err != nil {
		return 0, err
	}
	m := func(y T) (T, error) { return SpecificForce(section, y, discharge, g) }
	y, err := conjugateRoot(section, depth, yc, m1, m, "the sequent depth exceeds the circular diameter")
	if err != nil {
		return 0, err
	}
	return value(y)
}

// JumpHeadLoss returns |E(y1)-E(y2)|, in length units; rectangles use
// (hi-lo)³/(4lo*hi). InvalidInputError reports invalid geometry or nonpositive/nonfinite
// discharge/g. NoValueError reports missing roots or nonfinite values;
// NoConvergenceError reports solver exhaustion.
func JumpHeadLoss[T Float](section Section[T], depth, discharge, g T) (T, error) {
	y2, err := SequentDepth(section, depth, discharge, g)
	if err != nil {
		return 0, err
	}
	lo, hi := fmin(depth, y2), fmax(depth, y2)
	if section.Kind == SectionRectangular {
		d := hi - lo
		return value(d * d * d / (4 * lo * hi))
	}
	energy := func(y T) (T, error) {
		geo, e := sectionGeometry(section, y)
		if e != nil {
			return 0, e
		}
		v := discharge / geo.area
		return y + T(v*v/(2*g)), nil
	}
	el, err := energy(lo)
	if err != nil {
		return 0, err
	}
	eh, err := energy(hi)
	if err != nil {
		return 0, err
	}
	return value(abs(el - eh))
}
