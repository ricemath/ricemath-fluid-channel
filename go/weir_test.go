package fluidchannel

import (
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

type weirCase[T Float] struct {
	name         string
	rows, errors int
	call         func(...T) (T, error)
}

func weirCases[T Float]() []weirCase[T] {
	return []weirCase[T]{
		{"rectangular_weir_discharge", 25, 15, func(a ...T) (T, error) { return RectangularWeirDischarge(a[0], a[1], a[2], a[3]) }},
		{"v_notch_weir_discharge", 32, 16, func(a ...T) (T, error) { return VNotchWeirDischarge(a[0], a[1], a[2], a[3]) }},
		{"broad_crested_weir_discharge", 25, 15, func(a ...T) (T, error) { return BroadCrestedWeirDischarge(a[0], a[1], a[2], a[3]) }},
		{"rectangular_weir_head", 23, 15, func(a ...T) (T, error) { return RectangularWeirHead(a[0], a[1], a[2], a[3]) }},
		{"trapezoidal_weir_discharge", 11, 3, func(a ...T) (T, error) { return TrapezoidalWeirDischarge(a[0], a[1], a[2], a[3], a[4]) }},
		{"trapezoidal_weir_head", 11, 3, func(a ...T) (T, error) { return TrapezoidalWeirHead(a[0], a[1], a[2], a[3], a[4]) }},
		{"v_notch_weir_head", 11, 3, func(a ...T) (T, error) { return VNotchWeirHead(a[0], a[1], a[2], a[3]) }},
	}
}

// Given both oracle types, when seven weir functions run, then O, X, P and errors match.
func TestRectangularWeirDischargeBroadCrestedWeirDischargeAndHeadsReplay(t *testing.T) {
	weirReplay[float64](t)
	weirReplay[float32](t)
}

func weirReplay[T Float](t *testing.T) {
	for i, c := range weirCases[T]() {
		file := fixtureFile[T]()
		if i >= 4 {
			file = "../tests/data/weir_heads" + choose(is32[T](), "_f32", "") + ".tsv"
		}
		r := replay(t, file, c.name, func(_ string, a []T) (T, error) { return c.call(a...) })
		t.Logf("%s %s: %+v", file, c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.errors, "weir counts", c.name, r)
		if i >= 4 {
			require(t, r.XRows == 8, "weir heads X coverage", r)
		}
	}
}

func TestRectangularWeirDischargeRisesAndScales(t *testing.T) {
	for i, c := range weirCases[float64]()[:3] {
		width := choose(i == 1, math.Pi/3, 2.0)
		previous := 0.0
		for _, h := range []float64{1e-6, 0.001, 0.01, 0.1, 0.5, 1, 3} {
			q := must(c.call(width, h, 0.62, 9.80665))
			require(t, q > previous, "head monotonicity", c.name, h)
			previous = q
		}
		width = choose(i == 1, 1.2, 1.5)
		q := must(c.call(width, 0.25, 0.625, 8))
		require(t, closeTo(must(c.call(width, 0.25, 1.25, 8)), 2*q, 4), "coefficient scaling", c.name)
		if i != 1 {
			require(t, closeTo(must(c.call(2*width, 0.25, 0.625, 8)), 2*q, 4), "width scaling", c.name)
		}
	}
}

func TestRectangularWeirDischargeHeadRoundTripAndRightAngle(t *testing.T) {
	for _, h := range []float64{0.01, 0.3, 2} {
		q := must(RectangularWeirDischarge(1.25, h, 0.62, 9.80665))
		require(t, closeTo(must(RectangularWeirHead(1.25, q, 0.62, 9.80665)), h, 32), "rectangular round trip", h)
	}
	h, cd, g := 0.8, 0.58, 9.80665
	expected := cd * (8.0 / 15) * math.Sqrt(2*g) * (h * h * math.Sqrt(h))
	require(t, closeTo(must(VNotchWeirDischarge(math.Pi/2, h, cd, g)), expected, 32), "right angle")
}

func TestRectangularWeirDischargeZeroHeadCoefficientAndInputOrder(t *testing.T) {
	for _, c := range weirCases[float64]()[:4] {
		require(t, must(c.call(1, 0, 0.62, 9.80665)) == 0, "zero head or discharge", c.name)
		_, err := c.call(1, 0.3, 0, 9.80665)
		require(t, isError("InvalidInput:cd", err), "zero coefficient", c.name)
		_, err = c.call(0, -1, 0, 0)
		require(t, isError("InvalidInput:"+choose(c.name == "v_notch_weir_discharge", "angle", "width"), err), "first input", c.name)
	}
	for _, a := range []float64{0, math.Pi, -1, math.NaN(), math.Inf(1)} {
		_, err := VNotchWeirDischarge(a, -1, 0, 0)
		require(t, isError("InvalidInput:angle", err), "invalid angle", a)
		_, err = VNotchWeirHead(a, -1, 0, 0)
		require(t, isError("InvalidInput:angle", err), "invalid inverse angle", a)
	}
	_, err := RectangularWeirHead(2.0, -1, 0, 0)
	require(t, isError("InvalidInput:discharge", err), "negative discharge")
}

func TestRectangularWeirDischargeF32AgreesWithF64(t *testing.T) {
	for _, h := range []float32{0.01, 0.25, 1, 2.5} {
		for i, c := range weirCases[float32]()[:4] {
			width := choose(i == 1, float32(math.Pi/2), float32(1.5))
			cd, g := float32(0.625), float32(9.80665)
			narrow := must(c.call(width, h, cd, g))
			full := must(weirCases[float64]()[i].call(float64(width), float64(h), float64(cd), float64(g)))
			require(t, closeTo(float64(narrow), full, 16*eps[float32]()/eps[float64]()), "weir f32/f64", c.name, h)
		}
	}
}

func TestRectangularWeirDischargeTrapezoidalAndNotchRouteP(t *testing.T) {
	weirHeadProperties[float64](t)
	weirHeadProperties[float32](t)
}

func weirHeadProperties[T Float](t *testing.T) {
	b, cd, g := T(2), fromF64[T](0.62), fromF64[T](9.80665)
	previous := T(0)
	for _, head := range []float64{0.001, 0.01, 0.1, 0.3, 1, 3} {
		h, last := fromF64[T](head), T(0)
		for _, slope := range []float64{0, 0.25, 1, 100} {
			z := fromF64[T](slope)
			q := must(TrapezoidalWeirDischarge(b, z, h, cd, g))
			require(t, q > last, "side slope monotonicity", h, z)
			last = q
			if z == 0 {
				require(t, closeTo(q, must(RectangularWeirDischarge(b, h, cd, g)), 16), "rectangle reduction")
			}
			require(t, closeTo(must(TrapezoidalWeirHead(b, z, q, cd, g)), h, 64), "trapezoidal round trip", h, z)
		}
		require(t, last > previous, "trapezoidal head monotonicity", h)
		previous = last
		for _, angle := range []T{fromF64[T](math.Pi) / 3, fromF64[T](math.Pi) * T(0.5)} {
			q := must(VNotchWeirDischarge(angle, h, cd, g))
			require(t, closeTo(must(VNotchWeirHead(angle, q, cd, g)), h, 32), "notch round trip", h, angle)
		}
	}
	require(t, must(TrapezoidalWeirHead(b, T(1), T(0), cd, g)) == 0, "zero trapezoidal head")
}

// Given the public Rust modules, when their function names change, then the Go map must match exactly.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := rustGoFunctions()
	seen := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	sources := [][]byte{
		must(os.ReadFile("../src/critical.rs")),
		must(os.ReadFile("../src/culvert.rs")),
		must(os.ReadFile("../src/energy.rs")),
		must(os.ReadFile("../src/gvf.rs")),
		must(os.ReadFile("../src/jump.rs")),
		must(os.ReadFile("../src/normal.rs")),
		must(os.ReadFile("../src/section.rs")),
		must(os.ReadFile("../src/step.rs")),
		must(os.ReadFile("../src/uniform.rs")),
		must(os.ReadFile("../src/weir.rs")),
	}
	for _, source := range sources {
		sourceText, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(sourceText, -1) {
			name := match[1]
			require(t, !seen[name], "duplicate Rust function", name)
			seen[name] = true
			require(t, ports[name] != nil, "missing Go port", name)
		}
	}
	require(t, len(ports) == 40 && len(seen) == len(ports), "public function counts", len(seen), len(ports))
	for name := range ports {
		require(t, seen[name], "Go map has no Rust function", name)
	}
}

func rustGoFunctions() map[string]any {
	return map[string]any{
		"froude_number":                    FroudeNumber[float64],
		"critical_depth":                   CriticalDepth[float64],
		"culvert_full_flow_loss":           CulvertFullFlowLoss[float64],
		"culvert_outlet_control_headwater": CulvertOutletControlHeadwater[float64],
		"culvert_full_flow_discharge":      CulvertFullFlowDischarge[float64],
		"culvert_outlet_control_discharge": CulvertOutletControlDischarge[float64],
		"specific_energy":                  SpecificEnergy[float64],
		"alternate_depth":                  AlternateDepth[float64],
		"minimum_specific_energy":          MinimumSpecificEnergy[float64],
		"energy_discharge":                 EnergyDischarge[float64],
		"max_discharge_at_energy":          MaxDischargeAtEnergy[float64],
		"friction_slope":                   FrictionSlope[float64],
		"gvf_slope":                        GvfSlope[float64],
		"direct_step_length":               DirectStepLength[float64],
		"profile_class":                    ProfileClass[float64],
		"specific_force":                   SpecificForce[float64],
		"sequent_depth":                    SequentDepth[float64],
		"jump_head_loss":                   JumpHeadLoss[float64],
		"normal_depth":                     NormalDepth[float64],
		"chezy_normal_depth":               ChezyNormalDepth[float64],
		"flow_area":                        FlowArea[float64],
		"wetted_perimeter":                 WettedPerimeter[float64],
		"top_width":                        TopWidth[float64],
		"hydraulic_radius":                 HydraulicRadius[float64],
		"centroid_depth":                   CentroidDepth[float64],
		"standard_step_depth":              StandardStepDepth[float64],
		"standard_step_profile":            StandardStepProfile[float64],
		"manning_discharge":                ManningDischarge[float64],
		"chezy_discharge":                  ChezyDischarge[float64],
		"critical_slope":                   CriticalSlope[float64],
		"manning_roughness":                ManningRoughness[float64],
		"chezy_coefficient":                ChezyCoefficient[float64],
		"mean_boundary_shear_stress":       MeanBoundaryShearStress[float64],
		"rectangular_weir_discharge":       RectangularWeirDischarge[float64],
		"v_notch_weir_discharge":           VNotchWeirDischarge[float64],
		"broad_crested_weir_discharge":     BroadCrestedWeirDischarge[float64],
		"rectangular_weir_head":            RectangularWeirHead[float64],
		"trapezoidal_weir_discharge":       TrapezoidalWeirDischarge[float64],
		"trapezoidal_weir_head":            TrapezoidalWeirHead[float64],
		"v_notch_weir_head":                VNotchWeirHead[float64],
	}
}
