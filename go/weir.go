package fluidchannel

import "math"

// RectangularWeirDischarge returns Q = (2/3) cd width sqrt(2g) head^(3/2), in volume/time units.
// Width/head are lengths, cd is dimensionless and g has units length/time^2.
// InvalidInputError reports nonfinite inputs, nonpositive width/cd/g or negative head, in argument order.
// NoValueError reports a nonfinite result. Zero head gives zero discharge.
func RectangularWeirDischarge[T Float](width, head, cd, g T) (T, error) {
	if err := checkWeirInputs(width, "width", head, "head", cd, g, false); err != nil {
		return 0, err
	}
	return value(T(2) / T(3) * cd * width * sqrt(T(g+g)) * (head * sqrt(head)))
}

// VNotchWeirDischarge returns Q = (8/15) cd tan(angle/2) sqrt(2g) head^(5/2), in volume/time units.
// Angle is in radians, head is length, cd is dimensionless and g has units length/time^2.
// InvalidInputError reports angle outside (0,pi), negative head, nonpositive cd/g or nonfinite inputs, in order.
// NoValueError reports a nonfinite result. Zero head gives zero discharge.
func VNotchWeirDischarge[T Float](angle, head, cd, g T) (T, error) {
	if err := checkWeirInputs(angle, "angle", head, "head", cd, g, true); err != nil {
		return 0, err
	}
	return value(T(8) / T(15) * cd * tan(angle*T(0.5)) * sqrt(T(g+g)) * (head * head * sqrt(head)))
}

// BroadCrestedWeirDischarge returns Q = cd width sqrt(g) (2 head/3)^(3/2), in volume/time units.
// Width/head are lengths, cd is dimensionless and g has units length/time^2.
// InvalidInputError reports nonfinite inputs, nonpositive width/cd/g or negative head, in argument order.
// NoValueError reports a nonfinite result. Zero head gives zero discharge.
func BroadCrestedWeirDischarge[T Float](width, head, cd, g T) (T, error) {
	if err := checkWeirInputs(width, "width", head, "head", cd, g, false); err != nil {
		return 0, err
	}
	w := head * T(2) / T(3)
	return value(cd * width * sqrt(g) * (w * sqrt(w)))
}

// RectangularWeirHead returns H = (3 Q/(2 cd width sqrt(2g)))^(2/3), in length units.
// Discharge is volume/time, width is length, cd is dimensionless and g has units length/time^2.
// InvalidInputError reports nonfinite inputs, nonpositive width/cd/g or negative discharge, in argument order.
// NoValueError reports a nonfinite result. Zero discharge gives zero head.
func RectangularWeirHead[T Float](width, discharge, cd, g T) (T, error) {
	if err := checkWeirInputs(width, "width", discharge, "discharge", cd, g, false); err != nil {
		return 0, err
	}
	u := discharge * T(3) / (cd * T(2) * width * sqrt(T(g+g)))
	c := cbrt(u)
	return value(c * c)
}

// TrapezoidalWeirDischarge returns Q = cd sqrt(2g) H^(3/2) (2 width/3 + 8 sideSlope H/15), in volume/time units.
// Width/head are lengths, sideSlope is horizontal/vertical, cd is dimensionless, g is length/time^2.
// InvalidInputError reports nonfinite inputs, nonpositive width/cd/g or negative side_slope/head, in order.
// NoValueError reports a nonfinite result. Zero head gives zero discharge.
func TrapezoidalWeirDischarge[T Float](width, sideSlope, head, cd, g T) (T, error) {
	if err := checkTrapezoidalWeirInputs(width, sideSlope, head, "head", cd, g); err != nil {
		return 0, err
	}
	return value(cd * sqrt(T(g+g)) * (head * sqrt(head)) * (T(T(2)/T(3)*width) + T(T(8)/T(15)*sideSlope*head)))
}

// TrapezoidalWeirHead solves Q = cd sqrt(2g) H^(3/2) (2 width/3 + 8 sideSlope H/15), returning length units.
// Width is length, sideSlope is horizontal/vertical, Q is volume/time, cd is dimensionless, g is length/time^2.
// InvalidInputError reports nonfinite inputs, nonpositive width/cd/g or negative side_slope/discharge, in order.
// NoValueError reports an unrepresentable root; NoConvergenceError reports solver exhaustion. Zero Q gives zero H.
func TrapezoidalWeirHead[T Float](width, sideSlope, discharge, cd, g T) (T, error) {
	if err := checkTrapezoidalWeirInputs(width, sideSlope, discharge, "discharge", cd, g); err != nil {
		return 0, err
	}
	if discharge == 0 {
		return 0, nil
	}
	h, err := RectangularWeirHead(width, discharge, cd, g)
	if err != nil {
		return 0, err
	}
	// Round the mathematical upper bound outwards before downward bracketing.
	h0 := h * (T(1) + T(T(4)*epsilon[T]()))
	return solveMonotone(func(h T) (T, error) { return TrapezoidalWeirDischarge(width, sideSlope, h, cd, g) }, h0*T(0.5), h0, growDown, discharge)
}

// VNotchWeirHead returns H = (15 Q/(8 cd tan(angle/2) sqrt(2g)))^(2/5), in length units.
// Angle is radians, Q is volume/time, cd is dimensionless and g has units length/time^2.
// InvalidInputError reports angle outside (0,pi), negative discharge, nonpositive cd/g or nonfinite inputs, in order.
// NoValueError reports a nonfinite result. Zero discharge gives zero head.
func VNotchWeirHead[T Float](angle, discharge, cd, g T) (T, error) {
	if err := checkWeirInputs(angle, "angle", discharge, "discharge", cd, g, true); err != nil {
		return 0, err
	}
	u := T(15) * discharge / (T(8) * cd * tan(angle*T(0.5)) * sqrt(T(g+g)))
	return value(powf(u, fromF64[T](0.4)))
}

func checkWeirInputs[T Float](first T, firstName string, second T, secondName string, cd, g T, angle bool) error {
	if angle {
		if err := checkFinite("angle", first); err != nil {
			return err
		}
		if first <= 0 || first >= fromF64[T](math.Pi) {
			return &InvalidInputError{"angle", "must be greater than 0 and less than pi"}
		}
	} else if err := checkPositive(firstName, first); err != nil {
		return err
	}
	if err := checkNonNegative(secondName, second); err != nil {
		return err
	}
	if err := checkPositive("cd", cd); err != nil {
		return err
	}
	return checkPositive("g", g)
}

func checkTrapezoidalWeirInputs[T Float](width, sideSlope, x T, name string, cd, g T) error {
	if err := checkPositive("width", width); err != nil {
		return err
	}
	if err := checkNonNegative("side_slope", sideSlope); err != nil {
		return err
	}
	if err := checkNonNegative(name, x); err != nil {
		return err
	}
	if err := checkPositive("cd", cd); err != nil {
		return err
	}
	return checkPositive("g", g)
}
