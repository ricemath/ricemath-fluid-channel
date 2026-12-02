package fluidchannel

// Reach holds constants for E2-dx Sf2/2 = E1+dx Sf1/2-slope dx.
// Discharge is volume/time, N is Manning roughness, Slope is dimensionless,
// K is the matching Manning unit factor (1 SI, 1.486 US), and G is length/time².
// StandardStepProfile checks finite values and positive Discharge/N/K/G.
type Reach[T Float] struct{ Discharge, N, Slope, K, G T }

// StandardStepDepth solves E2-dx Sf2/2 = E1+dx Sf1/2-slope dx on the same branch.
// E = y+(Q/A)²/(2g), Sf = (n Q/(k A R^(2/3)))². Result, depth and dx are lengths;
// discharge is volume/time and g is length/time². Use matching Manning n/k.
// Positive dx is upstream for subcritical flow; negative dx is downstream for supercritical flow.
// InvalidInputError reports invalid geometry, nonfinite inputs, nonpositive
// discharge/n/k/g or zero dx. OutOfRangeError names dx for a wrong direction.
// NoValueError reports a missing or nonfinite root; NoConvergenceError reports solver exhaustion.
func StandardStepDepth[T Float](section Section[T], discharge, n, slope, k, g, depth, dx T) (T, error) {
	if err := checkSection(section); err != nil {
		return 0, err
	}
	if err := checkGvfInputs(discharge, n, slope, k, g, true); err != nil {
		return 0, err
	}
	if _, err := sectionGeometry(section, depth); err != nil {
		return 0, err
	}
	if err := checkFinite("dx", dx); err != nil {
		return 0, err
	}
	if dx == 0 {
		return 0, &InvalidInputError{"dx", "must not be zero"}
	}
	yc, err := CriticalDepth(section, discharge, g)
	if err != nil {
		return 0, err
	}
	sub := depth > yc
	if sub != (dx > 0) {
		return 0, &OutOfRangeError{"dx", "must be positive for subcritical flow and negative for supercritical flow"}
	}
	energyFriction := func(y T) (T, T, error) {
		geo, e := sectionGeometry(section, y)
		if e != nil {
			return 0, 0, e
		}
		v := discharge / geo.area
		c := cbrt(geo.area / geo.perimeter)
		u := n * discharge / (k * geo.area * (c * c))
		return y + T(v*v/(g+g)), u * u, nil
	}
	e, sf, err := energyFriction(depth)
	if err != nil {
		return 0, err
	}
	rhs := T(e+T(dx*sf*T(0.5))) - T(slope*dx)
	f := func(y T) (T, error) { e, sf, err := energyFriction(y); return e - T(dx*sf*T(0.5)), err }
	fc, err := f(yc)
	if err != nil {
		return 0, err
	}
	if fc > rhs {
		return 0, &NoValueError{"there is no root on the given critical-flow branch"}
	}
	result, err := standardStepRoot(section, yc, rhs, sub, f)
	if err != nil {
		return 0, err
	}
	return value(result)
}

func standardStepRoot[T Float](s Section[T], yc, rhs T, sub bool, f func(T) (T, error)) (T, error) {
	if !sub {
		return solveMonotone(f, yc*T(0.5), yc, growDown, rhs)
	}
	if s.Kind == SectionCircular {
		full, err := f(s.Diameter)
		if err != nil {
			return 0, err
		}
		if full < rhs {
			return 0, &NoValueError{"the root would exceed the circular section diameter"}
		}
		return solveMonotone(f, yc, s.Diameter, growNo, rhs)
	}
	return solveMonotone(f, yc, yc*2, growUp, rhs)
}

// StandardStepProfile repeats StandardStepDepth at caller stations, without allocation.
// Stations and depths use length units; station distances start at zero, positive upstream.
// InvalidInputError reports invalid reach/geometry, empty, nonfinite, zero,
// mixed-sign or nonincreasing-magnitude stations, or a depths length mismatch.
// Step errors propagate; earlier outputs remain written and later outputs unchanged.
func StandardStepProfile[T Float](section Section[T], reach Reach[T], depth T, stations, depths []T) error {
	if err := checkSection(section); err != nil {
		return err
	}
	if err := checkGvfInputs(reach.Discharge, reach.N, reach.Slope, reach.K, reach.G, true); err != nil {
		return err
	}
	if _, err := sectionGeometry(section, depth); err != nil {
		return err
	}
	bad := &InvalidInputError{"stations", "must be finite, not empty, not zero, of one sign and growing in size"}
	if len(stations) == 0 {
		return bad
	}
	var previous T
	for _, x := range stations {
		if !isFinite(x) || x == 0 || (x > 0) != (stations[0] > 0) || abs(x) <= abs(previous) {
			return bad
		}
		previous = x
	}
	if len(depths) != len(stations) {
		return &InvalidInputError{"depths", "must have the length of stations"}
	}
	previous = 0
	for i, x := range stations {
		y, err := StandardStepDepth(section, reach.Discharge, reach.N, reach.Slope, reach.K, reach.G, depth, x-previous)
		if err != nil {
			return err
		}
		depths[i] = y
		depth = y
		previous = x
	}
	return nil
}
