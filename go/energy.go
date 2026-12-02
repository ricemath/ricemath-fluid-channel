package fluidchannel

import "math"

// SpecificEnergy returns E = y + (Q/A)²/(2g), in length units.
// InvalidInputError reports invalid dimensions/depth, negative discharge, or nonpositive g;
// all inputs must be finite. NoValueError reports a nonfinite result.
func SpecificEnergy[T Float](section Section[T], depth, discharge, g T) (T, error) {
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
	return value(depth + T(v*v/(g+g)))
}

// AlternateDepth returns the other root of E(y) = E(depth), in length units.
// InvalidInputError reports invalid geometry or nonpositive/nonfinite discharge or g.
// NoValueError reports an unrepresentable root or one beyond a circular diameter;
// NoConvergenceError reports solver exhaustion.
func AlternateDepth[T Float](section Section[T], depth, discharge, g T) (T, error) {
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
	v := discharge / geo.area
	e1, err := value(depth + T(v*v/(g+g)))
	if err != nil {
		return 0, err
	}
	yc, err := CriticalDepth(section, discharge, g)
	if err != nil {
		return 0, err
	}
	e := func(y T) (T, error) { return SpecificEnergy(section, y, discharge, g) }
	y, err := conjugateRoot(section, depth, yc, e1, e,
		"the full circle has less energy than the requested depth")
	if err != nil {
		return 0, err
	}
	return value(y)
}

// conjugateRoot selects the branch across the critical depth for energy or force.
func conjugateRoot[T Float](s Section[T], depth, yc, target T, f func(T) (T, error), reason string) (T, error) {
	if depth > yc {
		return solveMonotone(f, yc*T(0.5), yc, growDown, target)
	}
	if s.Kind == SectionCircular {
		full, err := f(s.Diameter)
		if err != nil {
			return 0, err
		}
		if full < target {
			return 0, &NoValueError{reason}
		}
		return solveMonotone(f, yc, s.Diameter, growNo, target)
	}
	return solveMonotone(f, yc, yc*2, growUp, target)
}

// MinimumSpecificEnergy returns E(yc) = yc + (Q/A(yc))²/(2g), in length units.
// InvalidInputError reports invalid dimensions or nonpositive/nonfinite discharge or g.
// NoValueError reports a nonfinite result or missing root; NoConvergenceError reports solver exhaustion.
func MinimumSpecificEnergy[T Float](section Section[T], discharge, g T) (T, error) {
	if err := checkSection(section); err != nil {
		return 0, err
	}
	if err := checkPositive("discharge", discharge); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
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
	v := discharge / geo.area
	return value(yc + T(v*v/(g+g)))
}

// EnergyDischarge returns Q = A sqrt(2g(E-y)), in volume/time units.
// InvalidInputError reports invalid geometry, nonfinite energy, energy below depth,
// or nonpositive/nonfinite g. NoValueError reports a nonfinite result.
func EnergyDischarge[T Float](section Section[T], depth, energy, g T) (T, error) {
	geo, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	if err := checkFinite("energy", energy); err != nil {
		return 0, err
	}
	if energy < depth {
		return 0, &InvalidInputError{"energy", "must be at least the depth"}
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	return value(geo.area * sqrt((g+g)*(energy-depth)))
}

// MaxDischargeAtEnergy returns Q = A sqrt(gA/T) at y + A/(2T) = energy,
// in volume/time units. InvalidInputError reports invalid dimensions or nonpositive/nonfinite energy/g.
// NoValueError reports a nonfinite result or missing bracket; NoConvergenceError reports solver exhaustion.
func MaxDischargeAtEnergy[T Float](section Section[T], energy, g T) (T, error) {
	if err := checkSection(section); err != nil {
		return 0, err
	}
	if err := checkPositive("energy", energy); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	f := func(y T) (T, error) {
		geo, err := sectionGeometry(section, y)
		if err != nil {
			return 0, err
		}
		halfDepth := fromF64[T](math.MaxFloat64)
		if is32[T]() {
			halfDepth = fromF64[T](math.MaxFloat32)
		}
		if geo.topWidth > 0 {
			halfDepth = geo.area / (geo.topWidth + geo.topWidth)
		}
		return y + halfDepth, nil
	}
	y, err := energyMaximumRoot(section, energy, f)
	if err != nil {
		return 0, err
	}
	geo, err := sectionGeometry(section, y)
	if err != nil {
		return 0, err
	}
	return value(geo.area * sqrt(g*geo.area/geo.topWidth))
}

func energyMaximumRoot[T Float](s Section[T], energy T, f func(T) (T, error)) (T, error) {
	if s.Kind == SectionCircular {
		h := s.Diameter * T(0.5)
		fh, err := f(h)
		if err != nil {
			return 0, err
		}
		if fh >= energy {
			return solveMonotone(f, h*T(0.5), h, growDown, energy)
		}
		return solveMonotone(f, h, s.Diameter, growNo, energy)
	}
	lo := (energy + energy) / 3
	flo, err := f(lo)
	if err != nil {
		return 0, err
	}
	// Rounding can put the rectangular root just outside the exact lower bound.
	if flo > energy {
		return lo, nil
	}
	return solveMonotone(f, lo, energy, growNo, energy)
}
