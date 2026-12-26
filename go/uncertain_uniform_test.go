package fluidchannel

import (
	"math"
	"testing"
)

// fdCheck compares the gradient of a Propagate form with central differences of the plain call;
// slots with a skip entry are unused slots.
func fdCheck(t *testing.T, name string, all []float64, skip map[int]bool,
	plain func(x []float64) (float64, error), prop func(x, sd []float64) Result[float64],
) {
	t.Helper()
	res := prop(all, make([]float64, len(all)))
	if res.Err != nil {
		t.Fatalf("%s: %v", name, res.Err)
	}
	for i := range all {
		if skip[i] {
			continue
		}
		h := 1e-6 * math.Max(math.Abs(all[i]), 1e-3)
		ev := func(d float64) float64 {
			x := append([]float64{}, all...)
			x[i] += d
			v, perr := plain(x)
			if perr != nil {
				t.Fatal(perr)
			}
			return v
		}
		want := (ev(h) - ev(-h)) / (2 * h)
		if math.Abs(res.Gradient[i]-want) > 1e-5*math.Abs(want)+1e-9 {
			t.Errorf("%s slot %d: %g want %g", name, i, res.Gradient[i], want)
		}
	}
}

func TestUncertainUniformGradientsMatchDifferences(t *testing.T) {
	for _, sec := range []func(d []float64) Section[float64]{
		func(d []float64) Section[float64] { return NewSectionRectangular(d[0]) },
		func(d []float64) Section[float64] { return NewSectionTrapezoidal(d[0], d[1]) },
	} {
		skip := map[int]bool{}
		dim := func(x []float64) []float64 { return x[:2] }
		_ = dim
		base := []float64{3.0, 1.5}
		probe := sec(base)
		if probe.Kind == SectionRectangular {
			skip[1] = true
		}
		fdCheck(t, "manning", append(append([]float64{}, base...), 1.2, 0.013, 0.001, 1.0), skip,
			func(x []float64) (float64, error) { return ManningDischarge(sec(x), x[2], x[3], x[4], x[5]) },
			func(x, sd []float64) Result[float64] {
				return ManningDischargePropagate(sec(x), x[2], x[3], x[4], x[5], sd, nil)
			})
		fdCheck(t, "chezy", append(append([]float64{}, base...), 1.2, 50, 0.001), skip,
			func(x []float64) (float64, error) { return ChezyDischarge(sec(x), x[2], x[3], x[4]) },
			func(x, sd []float64) Result[float64] {
				return ChezyDischargePropagate(sec(x), x[2], x[3], x[4], sd, nil)
			})
		fdCheck(t, "critical slope", append(append([]float64{}, base...), 6, 0.013, 1.0, 9.81), skip,
			func(x []float64) (float64, error) { return CriticalSlope(sec(x), x[2], x[3], x[4], x[5]) },
			func(x, sd []float64) Result[float64] {
				return CriticalSlopePropagate(sec(x), x[2], x[3], x[4], x[5], sd, nil)
			})
		fdCheck(t, "roughness", append(append([]float64{}, base...), 1.2, 6, 0.001, 1.0), skip,
			func(x []float64) (float64, error) { return ManningRoughness(sec(x), x[2], x[3], x[4], x[5]) },
			func(x, sd []float64) Result[float64] {
				return ManningRoughnessPropagate(sec(x), x[2], x[3], x[4], x[5], sd, nil)
			})
		fdCheck(t, "chezy c", append(append([]float64{}, base...), 1.2, 6, 0.001), skip,
			func(x []float64) (float64, error) { return ChezyCoefficient(sec(x), x[2], x[3], x[4]) },
			func(x, sd []float64) Result[float64] {
				return ChezyCoefficientPropagate(sec(x), x[2], x[3], x[4], sd, nil)
			})
		fdCheck(t, "shear", append(append([]float64{}, base...), 1.2, 0.001, 1000, 9.81), skip,
			func(x []float64) (float64, error) { return MeanBoundaryShearStress(sec(x), x[2], x[3], x[4], x[5]) },
			func(x, sd []float64) Result[float64] {
				return MeanBoundaryShearStressPropagate(sec(x), x[2], x[3], x[4], x[5], sd, nil)
			})
	}
}

func TestUncertainGvfAndNormalGradientsMatchDifferences(t *testing.T) {
	sec := func(d []float64) Section[float64] { return NewSectionTrapezoidal(d[0], d[1]) }
	base := []float64{3.0, 1.5}
	with := func(x ...float64) []float64 { return append(append([]float64{}, base...), x...) }
	fdCheck(t, "friction", with(1.2, 6, 0.013, 1.0), nil,
		func(x []float64) (float64, error) { return FrictionSlope(sec(x), x[2], x[3], x[4], x[5]) },
		func(x, sd []float64) Result[float64] {
			return FrictionSlopePropagate(sec(x), x[2], x[3], x[4], x[5], sd, nil)
		})
	fdCheck(t, "gvf", with(1.2, 6, 0.013, 0.001, 1.0, 9.81), nil,
		func(x []float64) (float64, error) { return GvfSlope(sec(x), x[2], x[3], x[4], x[5], x[6], x[7]) },
		func(x, sd []float64) Result[float64] {
			return GvfSlopePropagate(sec(x), x[2], x[3], x[4], x[5], x[6], x[7], sd, nil)
		})
	fdCheck(t, "normal", with(6, 0.013, 0.001, 1.0), nil,
		func(x []float64) (float64, error) { return NormalDepth(sec(x), x[2], x[3], x[4], x[5]) },
		func(x, sd []float64) Result[float64] {
			return NormalDepthPropagate(sec(x), x[2], x[3], x[4], x[5], sd, nil)
		})
	fdCheck(t, "chezy normal", with(6, 50, 0.001), nil,
		func(x []float64) (float64, error) { return ChezyNormalDepth(sec(x), x[2], x[3], x[4]) },
		func(x, sd []float64) Result[float64] {
			return ChezyNormalDepthPropagate(sec(x), x[2], x[3], x[4], sd, nil)
		})
}

func TestUncertainStandardStepGradientsMatchDifferences(t *testing.T) {
	sec := func(d []float64) Section[float64] { return NewSectionTrapezoidal(d[0], d[1]) }
	// subcritical: depth above the critical depth, dx > 0
	all := []float64{3.0, 1.5, 6, 0.013, 0.001, 1.0, 9.81, 1.6, 20}
	fdCheck(t, "step", all, nil,
		func(x []float64) (float64, error) {
			return StandardStepDepth(sec(x), x[2], x[3], x[4], x[5], x[6], x[7], x[8])
		},
		func(x, sd []float64) Result[float64] {
			return StandardStepDepthPropagate(sec(x), x[2], x[3], x[4], x[5], x[6], x[7], x[8], sd, nil)
		})
	// a start depth within two deviations of the critical depth is unavailable
	yc, perr := CriticalDepth(sec(all), 6, 9.81)
	if perr != nil {
		t.Fatal(perr)
	}
	r := StandardStepDepthU(SectionU[float64]{Kind: SectionTrapezoidal, BottomWidth: Measured[float64]{3, 0}, SideSlope: Measured[float64]{1.5, 0}},
		Measured[float64]{6, 0}, Measured[float64]{0.013, 0}, Measured[float64]{0.001, 0}, Measured[float64]{1, 0},
		Measured[float64]{9.81, 0}, Measured[float64]{yc + 0.001, 0.01}, Measured[float64]{20, 0})
	if r.Err == nil {
		t.Error("start depth near the critical depth must be unavailable")
	}
}

func TestUncertainSequentDepthGradientsMatchDifferences(t *testing.T) {
	sec := func(d []float64) Section[float64] { return NewSectionTrapezoidal(d[0], d[1]) }
	fdCheck(t, "sequent", []float64{3.0, 1.5, 0.3, 6, 9.81}, nil,
		func(x []float64) (float64, error) { return SequentDepth(sec(x), x[2], x[3], x[4]) },
		func(x, sd []float64) Result[float64] { return SequentDepthPropagate(sec(x), x[2], x[3], x[4], sd, nil) })
	rect := func(d []float64) Section[float64] { return NewSectionRectangular(d[0]) }
	fdCheck(t, "sequent rect", []float64{3.0, 0, 0.3, 6, 9.81}, map[int]bool{1: true},
		func(x []float64) (float64, error) { return SequentDepth(rect(x), x[2], x[3], x[4]) },
		func(x, sd []float64) Result[float64] {
			return SequentDepthPropagate(rect(x), x[2], x[3], x[4], sd, nil)
		})
}

func TestUncertainCompoundGradientsMatchDifferences(t *testing.T) {
	mk := func(x []float64) Compound[float64] { return Compound[float64]{x[0], x[1], x[2], x[3], x[4]} }
	base := []float64{4, 1, 1, 6, 5, 1.8} // overbank, away from the bank seam
	fdCheck(t, "area", base, nil,
		func(x []float64) (float64, error) { return CompoundFlowArea(mk(x), x[5]) },
		func(x, sd []float64) Result[float64] { return CompoundFlowAreaPropagate(mk(x), x[5], sd, nil) })
	fdCheck(t, "perimeter", base, nil,
		func(x []float64) (float64, error) { return CompoundWettedPerimeter(mk(x), x[5]) },
		func(x, sd []float64) Result[float64] { return CompoundWettedPerimeterPropagate(mk(x), x[5], sd, nil) })
	fdCheck(t, "top", base, nil,
		func(x []float64) (float64, error) { return CompoundTopWidth(mk(x), x[5]) },
		func(x, sd []float64) Result[float64] { return CompoundTopWidthPropagate(mk(x), x[5], sd, nil) })
	fdCheck(t, "radius", base, nil,
		func(x []float64) (float64, error) { return CompoundHydraulicRadius(mk(x), x[5]) },
		func(x, sd []float64) Result[float64] { return CompoundHydraulicRadiusPropagate(mk(x), x[5], sd, nil) })
	cb := append(append([]float64{}, base...), 0.035, 0.05, 1.0)
	fdCheck(t, "dcm", cb, nil,
		func(x []float64) (float64, error) { return CompoundConveyanceDCM(mk(x), x[5], x[6], x[7], x[8]) },
		func(x, sd []float64) Result[float64] {
			return CompoundConveyanceDCMPropagate(mk(x), x[5], x[6], x[7], x[8], sd, nil)
		})
	fdCheck(t, "scm", cb, nil,
		func(x []float64) (float64, error) { return CompoundConveyanceSCM(mk(x), x[5], x[6], x[7], x[8]) },
		func(x, sd []float64) Result[float64] {
			return CompoundConveyanceSCMPropagate(mk(x), x[5], x[6], x[7], x[8], sd, nil)
		})
	// a depth within two deviations of the bank height is a jump of the perimeter
	r := CompoundHydraulicRadiusU(CompoundU[float64]{Measured[float64]{4, 0}, Measured[float64]{1, 0}, Measured[float64]{1, 0}, Measured[float64]{6, 0}, Measured[float64]{5, 0}},
		Measured[float64]{1.001, 0.05})
	if r.Err == nil {
		t.Error("a depth at the bank with a jump must be unavailable")
	}
}
