package fluidchannel

import (
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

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

// pendingGo lists the new Rust uncertain-number functions that Go does not have yet. The Go row
// for uncertain numbers empties this list.
var pendingGo = []string{
	"standard_step_depth_u",
	"standard_step_depth_propagate",
	"rectangular_weir_discharge_u",
	"rectangular_weir_discharge_propagate",
	"v_notch_weir_discharge_u",
	"v_notch_weir_discharge_propagate",
	"broad_crested_weir_discharge_u",
	"broad_crested_weir_discharge_propagate",
	"rectangular_weir_head_u",
	"rectangular_weir_head_propagate",
	"trapezoidal_weir_discharge_u",
	"trapezoidal_weir_discharge_propagate",
	"trapezoidal_weir_head_u",
	"trapezoidal_weir_head_propagate",
	"v_notch_weir_head_u",
	"v_notch_weir_head_propagate",
}

// Given the public Rust modules, when their function names change, then the Go map must match exactly.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := rustGoFunctions[float64]()
	seen := make(map[string]bool)
	pending := make(map[string]bool)
	pendingSeen := make(map[string]bool)
	for _, name := range pendingGo {
		pending[name] = true
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"critical", "culvert", "energy", "gvf", "jump", "normal", "section", "step", "uniform", "weir"} {
		source := must(fs.ReadFile(repoDir(t, "src"), module+".rs"))
		sourceText, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(sourceText, -1) {
			name := match[1]
			require(t, !seen[name], "duplicate Rust function", name)
			seen[name] = true
			if pending[name] {
				require(t, ports[name] == nil, "pendingGo name has a Go function", name)
				pendingSeen[name] = true
				continue
			}
			require(t, ports[name] != nil, "missing Go port", name)
		}
	}
	require(t, len(ports) == 40 && len(seen)-len(pendingSeen) == len(ports), "public function counts", len(seen), len(ports))
	for name := range pending {
		require(t, pendingSeen[name], "pendingGo name is no longer in Rust", name)
	}
	for name := range ports {
		require(t, seen[name], "Go map has no Rust function", name)
	}
}

func rustGoFunctions[T Float]() map[string]any {
	return map[string]any{
		"froude_number":                    FroudeNumber[T],
		"critical_depth":                   CriticalDepth[T],
		"culvert_full_flow_loss":           CulvertFullFlowLoss[T],
		"culvert_outlet_control_headwater": CulvertOutletControlHeadwater[T],
		"culvert_full_flow_discharge":      CulvertFullFlowDischarge[T],
		"culvert_outlet_control_discharge": CulvertOutletControlDischarge[T],
		"specific_energy":                  SpecificEnergy[T],
		"alternate_depth":                  AlternateDepth[T],
		"minimum_specific_energy":          MinimumSpecificEnergy[T],
		"energy_discharge":                 EnergyDischarge[T],
		"max_discharge_at_energy":          MaxDischargeAtEnergy[T],
		"friction_slope":                   FrictionSlope[T],
		"gvf_slope":                        GvfSlope[T],
		"direct_step_length":               DirectStepLength[T],
		"profile_class":                    ProfileClass[T],
		"specific_force":                   SpecificForce[T],
		"sequent_depth":                    SequentDepth[T],
		"jump_head_loss":                   JumpHeadLoss[T],
		"normal_depth":                     NormalDepth[T],
		"chezy_normal_depth":               ChezyNormalDepth[T],
		"flow_area":                        FlowArea[T],
		"wetted_perimeter":                 WettedPerimeter[T],
		"top_width":                        TopWidth[T],
		"hydraulic_radius":                 HydraulicRadius[T],
		"centroid_depth":                   CentroidDepth[T],
		"standard_step_depth":              StandardStepDepth[T],
		"standard_step_profile":            StandardStepProfile[T],
		"manning_discharge":                ManningDischarge[T],
		"chezy_discharge":                  ChezyDischarge[T],
		"critical_slope":                   CriticalSlope[T],
		"manning_roughness":                ManningRoughness[T],
		"chezy_coefficient":                ChezyCoefficient[T],
		"mean_boundary_shear_stress":       MeanBoundaryShearStress[T],
		"rectangular_weir_discharge":       RectangularWeirDischarge[T],
		"v_notch_weir_discharge":           VNotchWeirDischarge[T],
		"broad_crested_weir_discharge":     BroadCrestedWeirDischarge[T],
		"rectangular_weir_head":            RectangularWeirHead[T],
		"trapezoidal_weir_discharge":       TrapezoidalWeirDischarge[T],
		"trapezoidal_weir_head":            TrapezoidalWeirHead[T],
		"v_notch_weir_head":                VNotchWeirHead[T],
	}
}
