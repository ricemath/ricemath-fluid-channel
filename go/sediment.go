package fluidchannel

import "cmp"

// grains holds the sediment density, water density, grain diameter and g.
type grains[T Float] struct{ rhoS, rho, d, g T }

func checkGrains[T Float](s grains[T]) error {
	if e := cmp.Or(checkPositive("sediment_density", s.rhoS), checkPositive("water_density", s.rho)); e != nil {
		return e
	}
	if s.rhoS <= s.rho {
		return &InvalidInputError{"sediment_density", "must be greater than the water density"}
	}
	return cmp.Or(checkPositive("grain_diameter", s.d), checkPositive("g", s.g))
}

// theta divides one by one so that no product overflows.
func (s grains[T]) theta(tau T) T { return tau / (s.rhoS - s.rho) / s.g / s.d }

// rate is the volume rate of the dimensionless rate phi.
func (s grains[T]) rate(phi T) (T, error) {
	return value(phi * s.d * sqrt((s.rhoS-s.rho)/s.rho*s.g*s.d))
}

// moving returns theta and whether it is above criticalShields.
func (s grains[T]) moving(tau, criticalShields T) (theta T, above bool, err error) {
	if e := cmp.Or(checkNonNegative("shear_stress", tau),
		checkNonNegative("critical_shields", criticalShields), checkGrains(s)); e != nil {
		return 0, false, e
	}
	t := s.theta(tau)
	return t, t > criticalShields, nil
}

// ShieldsParameter returns tau/((rho_s-rho) g d), dimensionless; shearStress >= 0, sedimentDensity > waterDensity > 0, grainDiameter and g > 0; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func ShieldsParameter[T Float](shearStress, sedimentDensity, waterDensity, grainDiameter, g T) (T, error) {
	s := grains[T]{sedimentDensity, waterDensity, grainDiameter, g}
	if e := cmp.Or(checkNonNegative("shear_stress", shearStress), checkGrains(s)); e != nil {
		return 0, e
	}
	return value(s.theta(shearStress))
}

// CriticalShearStress returns theta_c (rho_s-rho) g d, a stress; criticalShields >= 0 is the caller's value; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func CriticalShearStress[T Float](criticalShields, sedimentDensity, waterDensity, grainDiameter, g T) (T, error) {
	s := grains[T]{sedimentDensity, waterDensity, grainDiameter, g}
	if e := cmp.Or(checkNonNegative("critical_shields", criticalShields), checkGrains(s)); e != nil {
		return 0, e
	}
	return value(criticalShields * (sedimentDensity - waterDensity) * g * grainDiameter)
}

// BedloadMPM returns the Meyer-Peter and Mueller bed load, volume of solids per unit width and time; 0 at or below criticalShields; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func BedloadMPM[T Float](shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g T) (T, error) {
	s := grains[T]{sedimentDensity, waterDensity, grainDiameter, g}
	t, moves, e := s.moving(shearStress, criticalShields)
	if e != nil || !moves {
		return 0, e
	}
	excess := t - criticalShields
	return s.rate(8 * excess * sqrt(excess))
}

// BedloadEB returns the Einstein-Brown bed load, volume of solids per unit width and time, for strong transport; viscosity is kinematic and > 0; 0 at or below criticalShields; InvalidInputError rejects bad inputs; NoValueError rejects nonfinite output.
func BedloadEB[T Float](shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity T) (T, error) {
	if e := checkPositive("viscosity", viscosity); e != nil {
		return 0, e
	}
	s := grains[T]{sedimentDensity, waterDensity, grainDiameter, g}
	t, moves, e := s.moving(shearStress, criticalShields)
	if e != nil || !moves {
		return 0, e
	}
	nuD := viscosity / grainDiameter
	a := 36 * nuD * nuD / (g * grainDiameter * ((sedimentDensity - waterDensity) / waterDensity))
	twoThirds := T(2) / T(3)
	// Rubey's factor, written without the difference of two near-equal roots.
	fall := twoThirds / (sqrt(twoThirds+a) + sqrt(a))
	return s.rate(40 * fall * t * t * t)
}
