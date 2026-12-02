//go:build cgo

package fluidchannelcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm
#include "ricemath_fluidchannel.h"

// All packet fields are numeric. Each dispatch owns its converted input structs.
typedef struct { double dimensions[4], barrel_dimensions[6], a[8]; int32_t kind, barrel; uint32_t steps; } bridge_input;
#define NAME64(n) rm_fluidchannel_##n
#define NAME32(n) rm_fluidchannel_##n##_f32
#define CASES(F) \
 case 0: return F(manning_discharge)(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail); \
 case 1: return F(chezy_discharge)(&s, p->a[0], p->a[1], p->a[2], out, detail); \
 case 2: return F(critical_slope)(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail); \
 case 3: return F(normal_depth)(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail); \
 case 4: return F(chezy_normal_depth)(&s, p->a[0], p->a[1], p->a[2], out, detail); \
 case 5: return F(friction_slope)(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail); \
 case 6: return F(gvf_slope)(&s, p->a[0], p->a[1], p->a[2], p->a[3], p->a[4], p->a[5], out, detail); \
 case 7: return F(standard_step_depth)(&s, &r, p->a[5], p->a[6], out, detail); \
 case 8: return F(direct_step_length)(&s, &r, p->a[5], p->a[6], p->steps, out, detail); \
 case 9: return F(culvert_full_flow_loss)(&c, p->a[0], p->a[1], p->a[2], out, detail); \
 case 10: return F(culvert_outlet_control_headwater)(&c, p->a[0], p->a[1], p->a[2], p->a[3], p->a[4], out, detail); \
 case 11: return F(flow_area)(&s, p->a[0], out, detail); \
 case 12: return F(wetted_perimeter)(&s, p->a[0], out, detail); \
 case 13: return F(top_width)(&s, p->a[0], out, detail); \
 case 14: return F(hydraulic_radius)(&s, p->a[0], out, detail); \
 case 15: return F(centroid_depth)(&s, p->a[0], out, detail); \
 case 16: return F(froude_number)(&s, p->a[0], p->a[1], p->a[2], out, detail); \
 case 17: return F(critical_depth)(&s, p->a[0], p->a[1], out, detail); \
 case 18: return F(specific_energy)(&s, p->a[0], p->a[1], p->a[2], out, detail); \
 case 19: return F(alternate_depth)(&s, p->a[0], p->a[1], p->a[2], out, detail); \
 case 20: return F(specific_force)(&s, p->a[0], p->a[1], p->a[2], out, detail); \
 case 21: return F(sequent_depth)(&s, p->a[0], p->a[1], p->a[2], out, detail); \
 case 22: return F(jump_head_loss)(&s, p->a[0], p->a[1], p->a[2], out, detail); \
 case 23: return F(rectangular_weir_discharge)(p->a[0], p->a[1], p->a[2], p->a[3], out, detail); \
 case 24: return F(v_notch_weir_discharge)(p->a[0], p->a[1], p->a[2], p->a[3], out, detail); \
 case 25: return F(broad_crested_weir_discharge)(p->a[0], p->a[1], p->a[2], p->a[3], out, detail); \
 case 26: return F(rectangular_weir_head)(p->a[0], p->a[1], p->a[2], p->a[3], out, detail); \
 default: return RM_FLUIDCHANNEL_UNKNOWN_ERROR;
// Generate both precisions from one operation table and the same struct layout.
#define BRIDGE(T, SECTION, CULVERT, REACH, NAME, B) \
static inline int32_t B(int32_t op, const bridge_input *p, T *out, rm_fluidchannel_error_detail *detail) { \
 SECTION s = {p->dimensions[0], p->dimensions[1], p->dimensions[2], p->dimensions[3], p->kind}; \
 CULVERT c = {p->barrel_dimensions[0], p->barrel_dimensions[1], p->barrel_dimensions[2], p->barrel_dimensions[3], p->barrel_dimensions[4], p->barrel_dimensions[5], p->barrel}; \
 REACH r = {p->a[0], p->a[1], p->a[2], p->a[3], p->a[4]}; \
 switch (op) { CASES(NAME) } }
BRIDGE(double, rm_fluidchannel_section, rm_fluidchannel_culvert, rm_fluidchannel_reach, NAME64, bridge64)
BRIDGE(float, rm_fluidchannel_section_f32, rm_fluidchannel_culvert_f32, rm_fluidchannel_reach_f32, NAME32, bridge32)
*/
import "C"

import (
	"fmt"

	fc "github.com/ricemath/ricemath-fluid-channel-rust/go"
)

// statusError uses the core field from detail: a struct argument position alone
// cannot identify width, roughness, or another field within that argument.
func statusError(code C.int32_t, d *C.rm_fluidchannel_error_detail) error {
	if code == C.RM_FLUIDCHANNEL_OK {
		return nil
	}
	name, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	switch code % 256 {
	case C.RM_FLUIDCHANNEL_INVALID_INPUT:
		return &fc.InvalidInputError{Name: name, Reason: reason}
	case C.RM_FLUIDCHANNEL_OUT_OF_RANGE:
		return &fc.OutOfRangeError{Name: name, Reason: reason}
	case C.RM_FLUIDCHANNEL_NO_VALUE:
		return &fc.NoValueError{Reason: reason}
	case C.RM_FLUIDCHANNEL_NO_CONVERGENCE:
		return &fc.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("fluidchannel cgo: %s (status %d, argument %d)", C.GoString(C.rm_fluidchannel_error_kind_name(code)), int32(code), int32(code)/256-1)
	}
}

func invoke[T fc.Float](op int, p C.bridge_input, a []T) (T, error) {
	for i, v := range a {
		p.a[i] = C.double(v)
	}
	var d C.rm_fluidchannel_error_detail
	var zero T
	if _, ok := any(zero).(float32); ok {
		var out C.float
		code := C.bridge32(C.int32_t(op), &p, &out, &d)
		return T(out), statusError(code, &d)
	}
	var out C.double
	code := C.bridge64(C.int32_t(op), &p, &out, &d)
	return T(out), statusError(code, &d)
}

func sectionCall[T fc.Float](op int, s fc.Section[T], steps uint32, a ...T) (T, error) {
	p := C.bridge_input{kind: C.int32_t(s.Kind), steps: C.uint32_t(steps)}
	p.dimensions = [4]C.double{C.double(s.Width), C.double(s.BottomWidth), C.double(s.SideSlope), C.double(s.Diameter)}
	return invoke(op, p, a)
}

func culvertCall[T fc.Float](op int, c fc.Culvert[T], a ...T) (T, error) {
	p := C.bridge_input{barrel: C.int32_t(c.Barrel.Kind)}
	p.barrel_dimensions = [6]C.double{C.double(c.Barrel.Diameter), C.double(c.Barrel.Span), C.double(c.Barrel.Rise), C.double(c.Length), C.double(c.N), C.double(c.EntranceLoss)}
	return invoke(op, p, a)
}

func scalarCall[T fc.Float](op int, a ...T) (T, error) { return invoke(op, C.bridge_input{}, a) }

// ManningDischarge returns the Rust manning_discharge result (float64).
func ManningDischarge(section fc.Section[float64], depth, n, slope, k float64) (float64, error) {
	return sectionCall(0, section, 0, depth, n, slope, k)
}

// ManningDischargeF32 returns the Rust manning_discharge result (float32).
func ManningDischargeF32(section fc.Section[float32], depth, n, slope, k float32) (float32, error) {
	return sectionCall(0, section, 0, depth, n, slope, k)
}

// ChezyDischarge returns the Rust chezy_discharge result (float64).
func ChezyDischarge(section fc.Section[float64], depth, c, slope float64) (float64, error) {
	return sectionCall(1, section, 0, depth, c, slope)
}

// ChezyDischargeF32 returns the Rust chezy_discharge result (float32).
func ChezyDischargeF32(section fc.Section[float32], depth, c, slope float32) (float32, error) {
	return sectionCall(1, section, 0, depth, c, slope)
}

// CriticalSlope returns the Rust critical_slope result (float64).
func CriticalSlope(section fc.Section[float64], discharge, n, k, g float64) (float64, error) {
	return sectionCall(2, section, 0, discharge, n, k, g)
}

// CriticalSlopeF32 returns the Rust critical_slope result (float32).
func CriticalSlopeF32(section fc.Section[float32], discharge, n, k, g float32) (float32, error) {
	return sectionCall(2, section, 0, discharge, n, k, g)
}

// NormalDepth returns the Rust normal_depth result (float64).
func NormalDepth(section fc.Section[float64], discharge, n, slope, k float64) (float64, error) {
	return sectionCall(3, section, 0, discharge, n, slope, k)
}

// NormalDepthF32 returns the Rust normal_depth result (float32).
func NormalDepthF32(section fc.Section[float32], discharge, n, slope, k float32) (float32, error) {
	return sectionCall(3, section, 0, discharge, n, slope, k)
}

// ChezyNormalDepth returns the Rust chezy_normal_depth result (float64).
func ChezyNormalDepth(section fc.Section[float64], discharge, c, slope float64) (float64, error) {
	return sectionCall(4, section, 0, discharge, c, slope)
}

// ChezyNormalDepthF32 returns the Rust chezy_normal_depth result (float32).
func ChezyNormalDepthF32(section fc.Section[float32], discharge, c, slope float32) (float32, error) {
	return sectionCall(4, section, 0, discharge, c, slope)
}

// FrictionSlope returns the Rust friction_slope result (float64).
func FrictionSlope(section fc.Section[float64], depth, discharge, n, k float64) (float64, error) {
	return sectionCall(5, section, 0, depth, discharge, n, k)
}

// FrictionSlopeF32 returns the Rust friction_slope result (float32).
func FrictionSlopeF32(section fc.Section[float32], depth, discharge, n, k float32) (float32, error) {
	return sectionCall(5, section, 0, depth, discharge, n, k)
}

// GvfSlope returns the Rust gvf_slope result (float64).
func GvfSlope(section fc.Section[float64], depth, discharge, n, slope, k, g float64) (float64, error) {
	return sectionCall(6, section, 0, depth, discharge, n, slope, k, g)
}

// GvfSlopeF32 returns the Rust gvf_slope result (float32).
func GvfSlopeF32(section fc.Section[float32], depth, discharge, n, slope, k, g float32) (float32, error) {
	return sectionCall(6, section, 0, depth, discharge, n, slope, k, g)
}

// StandardStepDepth returns the Rust standard_step_depth result (float64).
func StandardStepDepth(section fc.Section[float64], discharge, n, slope, k, g, depth, dx float64) (float64, error) {
	return sectionCall(7, section, 0, discharge, n, slope, k, g, depth, dx)
}

// StandardStepDepthF32 returns the Rust standard_step_depth result (float32).
func StandardStepDepthF32(section fc.Section[float32], discharge, n, slope, k, g, depth, dx float32) (float32, error) {
	return sectionCall(7, section, 0, discharge, n, slope, k, g, depth, dx)
}

// DirectStepLength returns the Rust direct_step_length result (float64).
func DirectStepLength(section fc.Section[float64], discharge, n, slope, k, g float64, depths [2]float64, steps uint32) (float64, error) {
	return sectionCall(8, section, steps, discharge, n, slope, k, g, depths[0], depths[1])
}

// DirectStepLengthF32 returns the Rust direct_step_length result (float32).
func DirectStepLengthF32(section fc.Section[float32], discharge, n, slope, k, g float32, depths [2]float32, steps uint32) (float32, error) {
	return sectionCall(8, section, steps, discharge, n, slope, k, g, depths[0], depths[1])
}

// CulvertFullFlowLoss returns the Rust culvert_full_flow_loss result (float64).
func CulvertFullFlowLoss(c fc.Culvert[float64], q, k, g float64) (float64, error) {
	return culvertCall(9, c, q, k, g)
}

// CulvertFullFlowLossF32 returns the Rust culvert_full_flow_loss result (float32).
func CulvertFullFlowLossF32(c fc.Culvert[float32], q, k, g float32) (float32, error) {
	return culvertCall(9, c, q, k, g)
}

// CulvertOutletControlHeadwater returns the Rust culvert_outlet_control_headwater result (float64).
func CulvertOutletControlHeadwater(c fc.Culvert[float64], q, k, g, d, s float64) (float64, error) {
	return culvertCall(10, c, q, k, g, d, s)
}

// CulvertOutletControlHeadwaterF32 returns the Rust culvert_outlet_control_headwater result (float32).
func CulvertOutletControlHeadwaterF32(c fc.Culvert[float32], q, k, g, d, s float32) (float32, error) {
	return culvertCall(10, c, q, k, g, d, s)
}

// FlowArea returns the Rust flow_area result (float64).
func FlowArea(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(11, section, 0, depth)
}

// FlowAreaF32 returns the Rust flow_area result (float32).
func FlowAreaF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(11, section, 0, depth)
}

// WettedPerimeter returns the Rust wetted_perimeter result (float64).
func WettedPerimeter(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(12, section, 0, depth)
}

// WettedPerimeterF32 returns the Rust wetted_perimeter result (float32).
func WettedPerimeterF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(12, section, 0, depth)
}

// TopWidth returns the Rust top_width result (float64).
func TopWidth(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(13, section, 0, depth)
}

// TopWidthF32 returns the Rust top_width result (float32).
func TopWidthF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(13, section, 0, depth)
}

// HydraulicRadius returns the Rust hydraulic_radius result (float64).
func HydraulicRadius(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(14, section, 0, depth)
}

// HydraulicRadiusF32 returns the Rust hydraulic_radius result (float32).
func HydraulicRadiusF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(14, section, 0, depth)
}

// CentroidDepth returns the Rust centroid_depth result (float64).
func CentroidDepth(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(15, section, 0, depth)
}

// CentroidDepthF32 returns the Rust centroid_depth result (float32).
func CentroidDepthF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(15, section, 0, depth)
}

// FroudeNumber returns the Rust froude_number result (float64).
func FroudeNumber(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(16, section, 0, depth, discharge, g)
}

// FroudeNumberF32 returns the Rust froude_number result (float32).
func FroudeNumberF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(16, section, 0, depth, discharge, g)
}

// CriticalDepth returns the Rust critical_depth result (float64).
func CriticalDepth(section fc.Section[float64], discharge, g float64) (float64, error) {
	return sectionCall(17, section, 0, discharge, g)
}

// CriticalDepthF32 returns the Rust critical_depth result (float32).
func CriticalDepthF32(section fc.Section[float32], discharge, g float32) (float32, error) {
	return sectionCall(17, section, 0, discharge, g)
}

// SpecificEnergy returns the Rust specific_energy result (float64).
func SpecificEnergy(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(18, section, 0, depth, discharge, g)
}

// SpecificEnergyF32 returns the Rust specific_energy result (float32).
func SpecificEnergyF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(18, section, 0, depth, discharge, g)
}

// AlternateDepth returns the Rust alternate_depth result (float64).
func AlternateDepth(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(19, section, 0, depth, discharge, g)
}

// AlternateDepthF32 returns the Rust alternate_depth result (float32).
func AlternateDepthF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(19, section, 0, depth, discharge, g)
}

// SpecificForce returns the Rust specific_force result (float64).
func SpecificForce(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(20, section, 0, depth, discharge, g)
}

// SpecificForceF32 returns the Rust specific_force result (float32).
func SpecificForceF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(20, section, 0, depth, discharge, g)
}

// SequentDepth returns the Rust sequent_depth result (float64).
func SequentDepth(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(21, section, 0, depth, discharge, g)
}

// SequentDepthF32 returns the Rust sequent_depth result (float32).
func SequentDepthF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(21, section, 0, depth, discharge, g)
}

// JumpHeadLoss returns the Rust jump_head_loss result (float64).
func JumpHeadLoss(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(22, section, 0, depth, discharge, g)
}

// JumpHeadLossF32 returns the Rust jump_head_loss result (float32).
func JumpHeadLossF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(22, section, 0, depth, discharge, g)
}

// RectangularWeirDischarge returns the Rust rectangular_weir_discharge result (float64).
func RectangularWeirDischarge(width, head, cd, g float64) (float64, error) {
	return scalarCall(23, width, head, cd, g)
}

// RectangularWeirDischargeF32 returns the Rust rectangular_weir_discharge result (float32).
func RectangularWeirDischargeF32(width, head, cd, g float32) (float32, error) {
	return scalarCall(23, width, head, cd, g)
}

// VNotchWeirDischarge returns the Rust v_notch_weir_discharge result (float64).
func VNotchWeirDischarge(angle, head, cd, g float64) (float64, error) {
	return scalarCall(24, angle, head, cd, g)
}

// VNotchWeirDischargeF32 returns the Rust v_notch_weir_discharge result (float32).
func VNotchWeirDischargeF32(angle, head, cd, g float32) (float32, error) {
	return scalarCall(24, angle, head, cd, g)
}

// BroadCrestedWeirDischarge returns the Rust broad_crested_weir_discharge result (float64).
func BroadCrestedWeirDischarge(width, head, cd, g float64) (float64, error) {
	return scalarCall(25, width, head, cd, g)
}

// BroadCrestedWeirDischargeF32 returns the Rust broad_crested_weir_discharge result (float32).
func BroadCrestedWeirDischargeF32(width, head, cd, g float32) (float32, error) {
	return scalarCall(25, width, head, cd, g)
}

// RectangularWeirHead returns the Rust rectangular_weir_head result (float64).
func RectangularWeirHead(width, discharge, cd, g float64) (float64, error) {
	return scalarCall(26, width, discharge, cd, g)
}

// RectangularWeirHeadF32 returns the Rust rectangular_weir_head result (float32).
func RectangularWeirHeadF32(width, discharge, cd, g float32) (float32, error) {
	return scalarCall(26, width, discharge, cd, g)
}
