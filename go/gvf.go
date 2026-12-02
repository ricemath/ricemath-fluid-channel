package fluidchannel

// Profile identifies a dimensionless GVF zone relative to normal and critical depths.
// M, S, C, H and A denote mild, steep, critical, horizontal and adverse beds.
type Profile int

// Profile zones use the conventional bed letter and depth-zone number.
const (
	ProfileM1 Profile = iota // Mild bed, above normal depth.
	ProfileM2                // Mild bed, between critical and normal depths.
	ProfileM3                // Mild bed, below critical depth.
	ProfileS1                // Steep bed, above critical depth.
	ProfileS2                // Steep bed, between normal and critical depths.
	ProfileS3                // Steep bed, below normal depth.
	ProfileC1                // Critical bed, above the common boundary.
	ProfileC3                // Critical bed, below the common boundary.
	ProfileH2                // Horizontal bed, above critical depth.
	ProfileH3                // Horizontal bed, below critical depth.
	ProfileA2                // Adverse bed, above critical depth.
	ProfileA3                // Adverse bed, below critical depth.
)

// String returns the conventional dimensionless zone name, or "unknown" for an invalid value.
func (p Profile) String() string {
	names := [...]string{"M1", "M2", "M3", "S1", "S2", "S3", "C1", "C3", "H2", "H3", "A2", "A3"}
	if p < ProfileM1 || p > ProfileA3 {
		return "unknown"
	}
	return names[p]
}

// FrictionSlope returns dimensionless Sf = (n Q / (k A R^(2/3)))² in consistent units.
// InvalidInputError: invalid geometry, negative Q, nonpositive n/k or nonfinite inputs.
// NoValueError: nonfinite arithmetic. Match Manning n to k (1 SI, 1.486 US).
func FrictionSlope[T Float](section Section[T], depth, discharge, n, k T) (T, error) {
	geo, err := sectionGeometry(section, depth)
	if err != nil {
		return 0, err
	}
	if err = checkNonNegative("discharge", discharge); err != nil {
		return 0, err
	}
	if err = checkPositive("n", n); err != nil {
		return 0, err
	}
	if err = checkPositive("k", k); err != nil {
		return 0, err
	}
	c := cbrt(geo.area / geo.perimeter)
	u := n * discharge / (k * geo.area * (c * c))
	return value(u * u)
}

// GvfSlope returns dimensionless dy/dx = (slope-Sf)/(1-Fr²), x along flow.
// Use consistent lengths, Q (volume/time), g (length/time²) and Manning n/k.
// InvalidInputError: invalid geometry, negative Q, nonpositive n/k/g or nonfinite inputs.
// NoValueError: critical flow or nonfinite arithmetic.
func GvfSlope[T Float](section Section[T], depth, discharge, n, slope, k, g T) (T, error) {
	if _, err := sectionGeometry(section, depth); err != nil {
		return 0, err
	}
	if err := checkGvfInputs(discharge, n, slope, k, g, false); err != nil {
		return 0, err
	}
	sf, err := FrictionSlope(section, depth, discharge, n, k)
	if err != nil {
		return 0, err
	}
	fr, err := FroudeNumber(section, depth, discharge, g)
	if err != nil {
		return 0, err
	}
	den := 1 - fr*fr
	if den == 0 {
		return 0, &NoValueError{"the profile slope is singular at critical flow"}
	}
	return value((slope - sf) / den)
}

func checkGvfInputs[T Float](q, n, slope, k, g T, positive bool) error {
	for _, v := range []struct {
		name  string
		x     T
		level int
	}{{"discharge", q, choose(positive, 2, 1)}, {"n", n, 2}, {"slope", slope, 0}, {"k", k, 2}, {"g", g, 2}} {
		if err := checkInput(v.name, v.x, v.level); err != nil {
			return err
		}
	}
	return nil
}

// DirectStepLength sums (E1-E0)/(slope-(Sf0+Sf1)/2) over equal depth increments.
// The signed result is length along flow; use consistent length/time and Manning units.
// InvalidInputError: invalid geometry, nonfinite inputs, nonpositive Q/n/k/g/depths or zero steps.
// NoValueError: zero denominator, nonfinite friction or accumulated length.
func DirectStepLength[T Float](section Section[T], discharge, n, slope, k, g T, depths [2]T, steps uint32) (T, error) {
	if err := checkSection(section); err != nil {
		return 0, err
	}
	if err := checkGvfInputs(discharge, n, slope, k, g, true); err != nil {
		return 0, err
	}
	start, end := depths[0], depths[1]
	if err := checkPositive("depth_start", start); err != nil {
		return 0, err
	}
	if err := checkPositive("depth_end", end); err != nil {
		return 0, err
	}
	if steps == 0 {
		return 0, &InvalidInputError{"steps", "must be at least 1"}
	}
	e0, f0, err := directStepEnergyFriction(section, start, discharge, n, k, g)
	if err != nil {
		return 0, err
	}
	var total T
	for i := uint64(1); i <= uint64(steps); i++ {
		y1 := end
		if i != uint64(steps) {
			y1 = start + T((end-start)*(T(i)/T(steps)))
		}
		e1, f1, e := directStepEnergyFriction(section, y1, discharge, n, k, g)
		if e != nil {
			return 0, e
		}
		den := slope - T((f0+f1)*T(0.5))
		if den == 0 {
			return 0, &NoValueError{"the mean friction slope equals the bed slope"}
		}
		total += (e1 - e0) / den
		e0, f0 = e1, f1
	}
	return value(total)
}

// ProfileClass compares depth to critical and Manning normal depths (dimensionless class).
// Use consistent length/time units, g in length/time² and matching Manning n/k.
// InvalidInputError: invalid geometry, nonfinite inputs or nonpositive Q/n/k/g.
// NoValueError: zone boundaries or missing roots; NoConvergenceError: solver exhaustion.
func ProfileClass[T Float](section Section[T], depth, discharge, n, slope, k, g T) (Profile, error) {
	if _, err := sectionGeometry(section, depth); err != nil {
		return 0, err
	}
	if err := checkGvfInputs(discharge, n, slope, k, g, true); err != nil {
		return 0, err
	}
	yc, err := CriticalDepth(section, discharge, g)
	if err != nil {
		return 0, err
	}
	boundary := &NoValueError{"depth is on a profile zone boundary"}
	if depth == yc {
		return 0, boundary
	}
	if slope <= 0 {
		if slope == 0 {
			return choose(depth > yc, ProfileH2, ProfileH3), nil
		}
		return choose(depth > yc, ProfileA2, ProfileA3), nil
	}
	yn, err := NormalDepth(section, discharge, n, slope, k)
	if err != nil {
		return 0, err
	}
	if depth == yn {
		return 0, boundary
	}
	if yn > yc {
		if depth > yn {
			return ProfileM1, nil
		}
		return choose(depth > yc, ProfileM2, ProfileM3), nil
	}
	if yn < yc {
		if depth > yc {
			return ProfileS1, nil
		}
		return choose(depth > yn, ProfileS2, ProfileS3), nil
	}
	return choose(depth > yc, ProfileC1, ProfileC3), nil
}

func sectionEnergyFriction[T Float](s Section[T], y, q, n, k, g T) (T, T, error) {
	geo, err := sectionGeometry(s, y)
	if err != nil {
		return 0, 0, err
	}
	v := q / geo.area
	c := cbrt(geo.area / geo.perimeter)
	u := n * q / (k * geo.area * (c * c))
	return y + T(v*v/(g+g)), u * u, nil
}

func directStepEnergyFriction[T Float](s Section[T], y, q, n, k, g T) (T, T, error) {
	e, sf, err := sectionEnergyFriction(s, y, q, n, k, g)
	if err == nil {
		sf, err = value(sf)
	}
	return e, sf, err
}
