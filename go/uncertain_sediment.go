package fluidchannel

import "math"

const sedimentJump = "the bed load steps at the critical Shields parameter; its standard deviation has no meaning here"

// sedKernel gives the gradient and the warning from the nominal inputs, in float64.
type sedKernel func(v, sd []float64, r [][]float64) ([]float64, string, error)

// uncertainValidate checks the standard deviations and the matrix before any use.
func uncertainValidate[T Float](names []string, sd []float64, corr [][]T) ([][]float64, error) {
	for i, u := range sd {
		if math.IsNaN(u) || math.IsInf(u, 0) || u < 0 {
			return nil, &BadStdDevError{names[i]}
		}
	}
	r := toF64Matrix(corr)
	if corr != nil {
		if len(r) != len(names) {
			return nil, &BadCorrelationError{"is not square"}
		}
		if err := CheckCorrelation(r); err != nil {
			return nil, err
		}
	}
	return r, nil
}

func sedRun[T Float](names []string, v []T, stdDev []T, corr [][]T, onlyUsed bool,
	plain func() (T, error), kernel sedKernel,
) Result[T] {
	if len(stdDev) != len(names) {
		return failed[T](&InvalidInputError{"std_dev", "must have the length of the inputs"})
	}
	sd := stdDevs(stdDev)
	r, err := uncertainValidate(names, sd, corr)
	if err != nil {
		return failed[T](err)
	}
	value, err := plain()
	if err != nil {
		return failed[T](err)
	}
	vf := make([]float64, len(v))
	for i, x := range v {
		vf[i] = float64(x)
	}
	grad, warn, err := kernel(vf, sd, r)
	if err != nil {
		return failed[T](err)
	}
	return finishResult(value, grad, names, sd, corr, onlyUsed, warn)
}

func sedU[T Float](names []string, in []Measured[T], plain func() (T, error), kernel sedKernel) Result[T] {
	v := make([]T, len(in))
	sd := make([]T, len(in))
	for i, m := range in {
		v[i], sd[i] = m.Value, m.StdDev
	}
	res := sedRun(names, v, sd, nil, true, plain, kernel)
	res.Gradient = nil
	return res
}

func densityWarn(rs, r, uRs, uR float64) string {
	if rs-r-2*math.Hypot(uRs, uR) <= 0 {
		return "sediment_density"
	}
	return ""
}

// thetaParts gives theta = tau/(rs-r)/g/d and its gradient over (tau, rs, r, d, g).
func thetaParts(tau, rs, r, d, g float64) (value float64, grad [5]float64) {
	dd := rs - r
	th := tau / dd / g / d
	return th, [5]float64{1 / (dd * g * d), -th / dd, th / dd, -th / d, -th / g}
}

var (
	shieldsNames   = []string{"shear_stress", "sediment_density", "water_density", "grain_diameter", "g"}
	criticalNames  = []string{"critical_shields", "sediment_density", "water_density", "grain_diameter", "g"}
	mpmNames       = []string{"shear_stress", "critical_shields", "sediment_density", "water_density", "grain_diameter", "g"}
	ebNames        = []string{"shear_stress", "critical_shields", "sediment_density", "water_density", "grain_diameter", "g", "viscosity"}
	sedKinds5      = []uint8{2, 0, 1, 1, 1}
	sedKinds6      = []uint8{2, 2, 0, 1, 1, 1}
	sedKinds7      = []uint8{2, 2, 0, 1, 1, 1, 1}
	sedLowerNames5 = func(first string) []string { return []string{first, "", "water_density", "grain_diameter", "g"} }
)

func sedLower(v, sd []float64, names []string, kinds []uint8, dens int) string {
	w := lowerWarn(v, sd, names, kinds)
	if w == "" {
		w = densityWarn(v[dens], v[dens+1], sd[dens], sd[dens+1])
	}
	return w
}

func shieldsKernel(v, sd []float64, _ [][]float64) (grad []float64, warning string, err error) {
	_, g := thetaParts(v[0], v[1], v[2], v[3], v[4])
	return g[:], sedLower(v, sd, sedLowerNames5("shear_stress"), sedKinds5, 1), nil
}

func criticalKernel(v, sd []float64, _ [][]float64) (grad []float64, warning string, err error) {
	tc, rs, r, d, g := v[0], v[1], v[2], v[3], v[4]
	dd := rs - r
	grad = []float64{dd * g * d, tc * g * d, -tc * g * d, tc * dd * g, tc * dd * d}
	return grad, sedLower(v, sd, sedLowerNames5("critical_shields"), sedKinds5, 1), nil
}

// rateParts gives R = d sqrt((rs-r) g d / r) and its gradient over (tau, theta_c, rs, r, d, g).
func rateParts(rs, r, d, g float64) (value float64, grad [6]float64) {
	dd := rs - r
	big := d * math.Sqrt(dd/r*g*d)
	return big, [6]float64{0, 0, big / (2 * dd), big * (-1/(2*dd) - 1/(2*r)), 1.5 * big / d, big / (2 * g)}
}

func excessGrad(tau, rs, r, d, g float64) (value float64, grad [6]float64) {
	th, p := thetaParts(tau, rs, r, d, g)
	return th, [6]float64{p[0], -1, p[1], p[2], p[3], p[4]}
}

func mpmKernel(v, sd []float64, r [][]float64) (grad []float64, warning string, err error) {
	tau, tc, rs, rho, d, g := v[0], v[1], v[2], v[3], v[4], v[5]
	th, dx := excessGrad(tau, rs, rho, d, g)
	x := th - tc
	sigx := StdDevOf(dx[:], sd, r)
	zone := sigx > 0 && math.Abs(x) < 2*sigx
	xe := math.Max(x, 0)
	if zone {
		xe = math.Max(x+2*sigx, 0)
	}
	big, dr := rateParts(rs, rho, d, g)
	grad = make([]float64, 6)
	for i := range grad {
		grad[i] = 12*math.Sqrt(xe)*big*dx[i] + 8*xe*math.Sqrt(xe)*dr[i]
	}
	if zone {
		return grad, "shear_stress", nil
	}
	names := []string{"shear_stress", "critical_shields", "", "water_density", "grain_diameter", "g"}
	return grad, sedLower(v, sd, names, sedKinds6, 2), nil
}

func applyStep(grad, sd []float64, r [][]float64, step float64) (scaled []float64, err error) {
	u := StdDevOf(grad, sd, r)
	if step > 0.01*u {
		return nil, &UnavailableError{sedimentJump}
	}
	if step > 0 {
		k := (u + step) / u
		for i := range grad {
			grad[i] *= k
		}
	}
	return grad, nil
}

func ebKernel(v, sd []float64, r [][]float64) (grad []float64, warning string, err error) {
	tau, tc, rs, rho, d, g, nu := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
	th, dx6 := excessGrad(tau, rs, rho, d, g)
	big, dr6 := rateParts(rs, rho, d, g)
	dd := rs - rho
	a := 36 * nu * nu * rho / (g * d * d * d * dd)
	b := 2.0/3.0 + a
	fall := (2.0 / 3.0) / (math.Sqrt(b) + math.Sqrt(a))
	dfda := -fall / (2 * math.Sqrt(a*b))
	dlna := [7]float64{0, 0, -1 / dd, 1/rho + 1/dd, -3 / d, -1 / g, 2 / nu}
	dx := make([]float64, 7)
	grad = make([]float64, 7)
	var dx7, dr7 [7]float64
	copy(dx7[:], dx6[:])
	copy(dr7[:], dr6[:])
	for i := 0; i < 7; i++ {
		dxi, dri := dx7[i], dr7[i]
		dth := dxi
		if i == 1 {
			dth = 0
		}
		df := dfda * a * dlna[i]
		dx[i] = dxi
		grad[i] = 40 * (big*(df*th*th*th+3*fall*th*th*dth) + fall*th*th*th*dri)
	}
	x := th - tc
	sigx := StdDevOf(dx, sd, r)
	zone := sigx > 0 && math.Abs(x) < 2*sigx
	if x <= 0 && !zone {
		grad = make([]float64, 7)
	}
	w := ""
	if zone {
		var err error
		grad, err = applyStep(grad, sd, r, 40*fall*tc*tc*tc*big)
		if err != nil {
			return nil, "", err
		}
		w = "shear_stress"
	}
	if w == "" {
		names := []string{"shear_stress", "critical_shields", "", "water_density", "grain_diameter", "g", "viscosity"}
		w = sedLower(v, sd, names, sedKinds7, 2)
	}
	return grad, w, nil
}

// ShieldsParameterU is ShieldsParameter with one Measured for each input.
func ShieldsParameterU[T Float](shearStress, sedimentDensity, waterDensity, grainDiameter, g Measured[T]) Result[T] {
	in := []Measured[T]{shearStress, sedimentDensity, waterDensity, grainDiameter, g}
	return sedU(shieldsNames, in, func() (T, error) {
		return ShieldsParameter(shearStress.Value, sedimentDensity.Value, waterDensity.Value, grainDiameter.Value, g.Value)
	}, shieldsKernel)
}

// ShieldsParameterPropagate is ShieldsParameter with slices of deviations and a correlation matrix.
func ShieldsParameterPropagate[T Float](shearStress, sedimentDensity, waterDensity, grainDiameter, g T, stdDev []T, corr [][]T) Result[T] {
	return sedRun(shieldsNames, []T{shearStress, sedimentDensity, waterDensity, grainDiameter, g}, stdDev, corr, false,
		func() (T, error) {
			return ShieldsParameter(shearStress, sedimentDensity, waterDensity, grainDiameter, g)
		}, shieldsKernel)
}

// CriticalShearStressU is CriticalShearStress with one Measured for each input.
func CriticalShearStressU[T Float](criticalShields, sedimentDensity, waterDensity, grainDiameter, g Measured[T]) Result[T] {
	in := []Measured[T]{criticalShields, sedimentDensity, waterDensity, grainDiameter, g}
	return sedU(criticalNames, in, func() (T, error) {
		return CriticalShearStress(criticalShields.Value, sedimentDensity.Value, waterDensity.Value, grainDiameter.Value, g.Value)
	}, criticalKernel)
}

// CriticalShearStressPropagate is CriticalShearStress with slices of deviations and a correlation matrix.
func CriticalShearStressPropagate[T Float](criticalShields, sedimentDensity, waterDensity, grainDiameter, g T, stdDev []T, corr [][]T) Result[T] {
	return sedRun(criticalNames, []T{criticalShields, sedimentDensity, waterDensity, grainDiameter, g}, stdDev, corr, false,
		func() (T, error) {
			return CriticalShearStress(criticalShields, sedimentDensity, waterDensity, grainDiameter, g)
		}, criticalKernel)
}

// BedloadMPMU is BedloadMPM with one Measured for each input.
func BedloadMPMU[T Float](shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g Measured[T]) Result[T] {
	in := []Measured[T]{shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g}
	return sedU(mpmNames, in, func() (T, error) {
		return BedloadMPM(shearStress.Value, criticalShields.Value, sedimentDensity.Value, waterDensity.Value, grainDiameter.Value, g.Value)
	}, mpmKernel)
}

// BedloadMPMPropagate is BedloadMPM with slices of deviations and a correlation matrix.
func BedloadMPMPropagate[T Float](shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g T, stdDev []T, corr [][]T) Result[T] {
	return sedRun(mpmNames, []T{shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g}, stdDev, corr, false,
		func() (T, error) {
			return BedloadMPM(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g)
		}, mpmKernel)
}

// BedloadEBU is BedloadEB with one Measured for each input.
func BedloadEBU[T Float](shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity Measured[T]) Result[T] {
	in := []Measured[T]{shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity}
	return sedU(ebNames, in, func() (T, error) {
		return BedloadEB(shearStress.Value, criticalShields.Value, sedimentDensity.Value, waterDensity.Value, grainDiameter.Value, g.Value, viscosity.Value)
	}, ebKernel)
}

// BedloadEBPropagate is BedloadEB with slices of deviations and a correlation matrix.
func BedloadEBPropagate[T Float](shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity T, stdDev []T, corr [][]T) Result[T] {
	return sedRun(ebNames, []T{shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity}, stdDev, corr, false,
		func() (T, error) {
			return BedloadEB(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity)
		}, ebKernel)
}
