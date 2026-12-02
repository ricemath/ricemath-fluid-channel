package fluidchannel

// FroudeNumber returns dimensionless Fr = (Q/A)*sqrt(T/(g*A)).
// Use consistent units for depth, discharge and gravity (e.g. m, m³/s, m/s²).
// InvalidInputError reports invalid section dimensions, nonpositive depth or g,
// negative discharge, nonfinite inputs, or circular depth above the diameter.
// NoValueError reports a nonfinite result. A full circle returns zero.
func FroudeNumber[T Float](section Section[T], depth, discharge, g T) (T, error) {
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
	v := discharge / geo.area
	return value(v * sqrt(geo.topWidth/(g*geo.area)))
}

// CriticalDepth returns the depth satisfying Q²*T = g*A³ (Fr = 1), in length units.
// Use consistent units for section dimensions, discharge and g (e.g. m, m³/s, m/s²).
// InvalidInputError reports invalid dimensions or nonpositive or nonfinite discharge/g.
// NoValueError reports an unrepresentable depth or missing bracket;
// NoConvergenceError reports exhaustion of the solver's refinement steps.
func CriticalDepth[T Float](section Section[T], discharge, g T) (T, error) {
	if err := checkSection(section); err != nil {
		return 0, err
	}
	if err := checkPositive("discharge", discharge); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	froudeSquared := func(y T) (T, error) {
		geo, err := sectionGeometry(section, y)
		if err != nil {
			return 0, err
		}
		v := discharge / geo.area
		return (v * v) * (geo.topWidth / (g * geo.area)), nil
	}
	y, err := criticalRoot(section, discharge, g, froudeSquared)
	if err != nil {
		return 0, err
	}
	if y > 0 {
		return value(y)
	}
	return 0, &NoValueError{"the critical depth is below the smallest value of the type"}
}

func criticalRoot[T Float](s Section[T], q, g T, f func(T) (T, error)) (T, error) {
	switch s.Kind {
	case SectionRectangular:
		c := cbrt(q / s.Width / sqrt(g))
		return c * c, nil
	case SectionTriangular:
		u := q / (s.SideSlope * sqrt(g*T(0.5)))
		return powf(u, fromF64[T](0.4)), nil
	case SectionTrapezoidal:
		c := cbrt(q / s.BottomWidth / sqrt(g))
		y0 := c * c
		v, err := f(y0)
		if err != nil {
			return 0, err
		}
		if v < 1 {
			return solveMonotone(f, y0*T(0.5), y0, growDown, 1)
		}
		return solveMonotone(f, y0, y0*2, growUp, 1)
	default:
		half := s.Diameter * T(0.5)
		v, err := f(half)
		if err != nil {
			return 0, err
		}
		if v < 1 {
			return solveMonotone(f, half*T(0.5), half, growDown, 1)
		}
		return solveMonotone(f, half, s.Diameter, growNo, 1)
	}
}
