//go:build cgo

package fluidchannelcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm
#include "ricemath_fluidchannel.h"

// All packet fields are numeric. Each dispatch owns its converted input structs.
typedef struct { double dimensions[4], barrel_dimensions[6], a[8]; int32_t kind, barrel; uint32_t steps; } bridge_input;
static inline int32_t bridge64(int32_t op, const bridge_input *p, double *out, rm_fluidchannel_error_detail *detail) {
 rm_fluidchannel_section s = {p->dimensions[0], p->dimensions[1], p->dimensions[2], p->dimensions[3], p->kind};
 rm_fluidchannel_culvert c = {p->barrel_dimensions[0], p->barrel_dimensions[1], p->barrel_dimensions[2], p->barrel_dimensions[3], p->barrel_dimensions[4], p->barrel_dimensions[5], p->barrel};
 rm_fluidchannel_reach r = {p->a[0], p->a[1], p->a[2], p->a[3], p->a[4]};
 switch (op) {
 case 0: return rm_fluidchannel_manning_discharge(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 1: return rm_fluidchannel_chezy_discharge(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 2: return rm_fluidchannel_critical_slope(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 3: return rm_fluidchannel_normal_depth(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 4: return rm_fluidchannel_chezy_normal_depth(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 5: return rm_fluidchannel_friction_slope(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 6: return rm_fluidchannel_gvf_slope(&s, p->a[0], p->a[1], p->a[2], p->a[3], p->a[4], p->a[5], out, detail);
 case 7: return rm_fluidchannel_standard_step_depth(&s, &r, p->a[5], p->a[6], out, detail);
 case 8: return rm_fluidchannel_direct_step_length(&s, &r, p->a[5], p->a[6], p->steps, out, detail);
 case 9: return rm_fluidchannel_culvert_full_flow_loss(&c, p->a[0], p->a[1], p->a[2], out, detail);
 case 10: return rm_fluidchannel_culvert_outlet_control_headwater(&c, p->a[0], p->a[1], p->a[2], p->a[3], p->a[4], out, detail);
 case 11: return rm_fluidchannel_flow_area(&s, p->a[0], out, detail);
 case 12: return rm_fluidchannel_wetted_perimeter(&s, p->a[0], out, detail);
 case 13: return rm_fluidchannel_top_width(&s, p->a[0], out, detail);
 case 14: return rm_fluidchannel_hydraulic_radius(&s, p->a[0], out, detail);
 case 15: return rm_fluidchannel_centroid_depth(&s, p->a[0], out, detail);
 case 16: return rm_fluidchannel_froude_number(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 17: return rm_fluidchannel_critical_depth(&s, p->a[0], p->a[1], out, detail);
 case 18: return rm_fluidchannel_specific_energy(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 19: return rm_fluidchannel_alternate_depth(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 20: return rm_fluidchannel_specific_force(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 21: return rm_fluidchannel_sequent_depth(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 22: return rm_fluidchannel_jump_head_loss(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 23: return rm_fluidchannel_rectangular_weir_discharge(p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 24: return rm_fluidchannel_v_notch_weir_discharge(p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 25: return rm_fluidchannel_broad_crested_weir_discharge(p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 26: return rm_fluidchannel_rectangular_weir_head(p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 default: return RM_FLUIDCHANNEL_UNKNOWN_ERROR;
 }
}
static inline int32_t bridge32(int32_t op, const bridge_input *p, float *out, rm_fluidchannel_error_detail *detail) {
 rm_fluidchannel_section_f32 s = {p->dimensions[0], p->dimensions[1], p->dimensions[2], p->dimensions[3], p->kind};
 rm_fluidchannel_culvert_f32 c = {p->barrel_dimensions[0], p->barrel_dimensions[1], p->barrel_dimensions[2], p->barrel_dimensions[3], p->barrel_dimensions[4], p->barrel_dimensions[5], p->barrel};
 rm_fluidchannel_reach_f32 r = {p->a[0], p->a[1], p->a[2], p->a[3], p->a[4]};
 switch (op) {
 case 0: return rm_fluidchannel_manning_discharge_f32(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 1: return rm_fluidchannel_chezy_discharge_f32(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 2: return rm_fluidchannel_critical_slope_f32(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 3: return rm_fluidchannel_normal_depth_f32(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 4: return rm_fluidchannel_chezy_normal_depth_f32(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 5: return rm_fluidchannel_friction_slope_f32(&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 6: return rm_fluidchannel_gvf_slope_f32(&s, p->a[0], p->a[1], p->a[2], p->a[3], p->a[4], p->a[5], out, detail);
 case 7: return rm_fluidchannel_standard_step_depth_f32(&s, &r, p->a[5], p->a[6], out, detail);
 case 8: return rm_fluidchannel_direct_step_length_f32(&s, &r, p->a[5], p->a[6], p->steps, out, detail);
 case 9: return rm_fluidchannel_culvert_full_flow_loss_f32(&c, p->a[0], p->a[1], p->a[2], out, detail);
 case 10: return rm_fluidchannel_culvert_outlet_control_headwater_f32(&c, p->a[0], p->a[1], p->a[2], p->a[3], p->a[4], out, detail);
 case 11: return rm_fluidchannel_flow_area_f32(&s, p->a[0], out, detail);
 case 12: return rm_fluidchannel_wetted_perimeter_f32(&s, p->a[0], out, detail);
 case 13: return rm_fluidchannel_top_width_f32(&s, p->a[0], out, detail);
 case 14: return rm_fluidchannel_hydraulic_radius_f32(&s, p->a[0], out, detail);
 case 15: return rm_fluidchannel_centroid_depth_f32(&s, p->a[0], out, detail);
 case 16: return rm_fluidchannel_froude_number_f32(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 17: return rm_fluidchannel_critical_depth_f32(&s, p->a[0], p->a[1], out, detail);
 case 18: return rm_fluidchannel_specific_energy_f32(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 19: return rm_fluidchannel_alternate_depth_f32(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 20: return rm_fluidchannel_specific_force_f32(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 21: return rm_fluidchannel_sequent_depth_f32(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 22: return rm_fluidchannel_jump_head_loss_f32(&s, p->a[0], p->a[1], p->a[2], out, detail);
 case 23: return rm_fluidchannel_rectangular_weir_discharge_f32(p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 24: return rm_fluidchannel_v_notch_weir_discharge_f32(p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 25: return rm_fluidchannel_broad_crested_weir_discharge_f32(p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 case 26: return rm_fluidchannel_rectangular_weir_head_f32(p->a[0], p->a[1], p->a[2], p->a[3], out, detail);
 default: return RM_FLUIDCHANNEL_UNKNOWN_ERROR;
 }
}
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

// ManningDischarge calls the Rust manning_discharge function with float64 inputs and result.
func ManningDischarge(section fc.Section[float64], depth, n, slope, k float64) (float64, error) {
	return sectionCall(0, section, 0, depth, n, slope, k)
}

// ManningDischargeF32 calls the Rust manning_discharge function with float32 inputs and result.
func ManningDischargeF32(section fc.Section[float32], depth, n, slope, k float32) (float32, error) {
	return sectionCall(0, section, 0, depth, n, slope, k)
}

// ChezyDischarge calls the Rust chezy_discharge function with float64 inputs and result.
func ChezyDischarge(section fc.Section[float64], depth, c, slope float64) (float64, error) {
	return sectionCall(1, section, 0, depth, c, slope)
}

// ChezyDischargeF32 calls the Rust chezy_discharge function with float32 inputs and result.
func ChezyDischargeF32(section fc.Section[float32], depth, c, slope float32) (float32, error) {
	return sectionCall(1, section, 0, depth, c, slope)
}

// CriticalSlope calls the Rust critical_slope function with float64 inputs and result.
func CriticalSlope(section fc.Section[float64], discharge, n, k, g float64) (float64, error) {
	return sectionCall(2, section, 0, discharge, n, k, g)
}

// CriticalSlopeF32 calls the Rust critical_slope function with float32 inputs and result.
func CriticalSlopeF32(section fc.Section[float32], discharge, n, k, g float32) (float32, error) {
	return sectionCall(2, section, 0, discharge, n, k, g)
}

// NormalDepth calls the Rust normal_depth function with float64 inputs and result.
func NormalDepth(section fc.Section[float64], discharge, n, slope, k float64) (float64, error) {
	return sectionCall(3, section, 0, discharge, n, slope, k)
}

// NormalDepthF32 calls the Rust normal_depth function with float32 inputs and result.
func NormalDepthF32(section fc.Section[float32], discharge, n, slope, k float32) (float32, error) {
	return sectionCall(3, section, 0, discharge, n, slope, k)
}

// ChezyNormalDepth calls the Rust chezy_normal_depth function with float64 inputs and result.
func ChezyNormalDepth(section fc.Section[float64], discharge, c, slope float64) (float64, error) {
	return sectionCall(4, section, 0, discharge, c, slope)
}

// ChezyNormalDepthF32 calls the Rust chezy_normal_depth function with float32 inputs and result.
func ChezyNormalDepthF32(section fc.Section[float32], discharge, c, slope float32) (float32, error) {
	return sectionCall(4, section, 0, discharge, c, slope)
}

// FrictionSlope calls the Rust friction_slope function with float64 inputs and result.
func FrictionSlope(section fc.Section[float64], depth, discharge, n, k float64) (float64, error) {
	return sectionCall(5, section, 0, depth, discharge, n, k)
}

// FrictionSlopeF32 calls the Rust friction_slope function with float32 inputs and result.
func FrictionSlopeF32(section fc.Section[float32], depth, discharge, n, k float32) (float32, error) {
	return sectionCall(5, section, 0, depth, discharge, n, k)
}

// GvfSlope calls the Rust gvf_slope function with float64 inputs and result.
func GvfSlope(section fc.Section[float64], depth, discharge, n, slope, k, g float64) (float64, error) {
	return sectionCall(6, section, 0, depth, discharge, n, slope, k, g)
}

// GvfSlopeF32 calls the Rust gvf_slope function with float32 inputs and result.
func GvfSlopeF32(section fc.Section[float32], depth, discharge, n, slope, k, g float32) (float32, error) {
	return sectionCall(6, section, 0, depth, discharge, n, slope, k, g)
}

// StandardStepDepth calls the Rust standard_step_depth function with float64 inputs and result.
func StandardStepDepth(section fc.Section[float64], discharge, n, slope, k, g, depth, dx float64) (float64, error) {
	return sectionCall(7, section, 0, discharge, n, slope, k, g, depth, dx)
}

// StandardStepDepthF32 calls the Rust standard_step_depth function with float32 inputs and result.
func StandardStepDepthF32(section fc.Section[float32], discharge, n, slope, k, g, depth, dx float32) (float32, error) {
	return sectionCall(7, section, 0, discharge, n, slope, k, g, depth, dx)
}

// DirectStepLength calls the Rust direct_step_length function with float64 inputs and result.
func DirectStepLength(section fc.Section[float64], discharge, n, slope, k, g float64, depths [2]float64, steps uint32) (float64, error) {
	return sectionCall(8, section, steps, discharge, n, slope, k, g, depths[0], depths[1])
}

// DirectStepLengthF32 calls the Rust direct_step_length function with float32 inputs and result.
func DirectStepLengthF32(section fc.Section[float32], discharge, n, slope, k, g float32, depths [2]float32, steps uint32) (float32, error) {
	return sectionCall(8, section, steps, discharge, n, slope, k, g, depths[0], depths[1])
}

// CulvertFullFlowLoss calls the Rust culvert_full_flow_loss function with float64 inputs and result.
func CulvertFullFlowLoss(c fc.Culvert[float64], q, k, g float64) (float64, error) {
	return culvertCall(9, c, q, k, g)
}

// CulvertFullFlowLossF32 calls the Rust culvert_full_flow_loss function with float32 inputs and result.
func CulvertFullFlowLossF32(c fc.Culvert[float32], q, k, g float32) (float32, error) {
	return culvertCall(9, c, q, k, g)
}

// CulvertOutletControlHeadwater calls the Rust culvert_outlet_control_headwater function with float64 inputs and result.
func CulvertOutletControlHeadwater(c fc.Culvert[float64], q, k, g, d, s float64) (float64, error) {
	return culvertCall(10, c, q, k, g, d, s)
}

// CulvertOutletControlHeadwaterF32 calls the Rust culvert_outlet_control_headwater function with float32 inputs and result.
func CulvertOutletControlHeadwaterF32(c fc.Culvert[float32], q, k, g, d, s float32) (float32, error) {
	return culvertCall(10, c, q, k, g, d, s)
}

// FlowArea calls the Rust flow_area function with float64 inputs and result.
func FlowArea(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(11, section, 0, depth)
}

// FlowAreaF32 calls the Rust flow_area function with float32 inputs and result.
func FlowAreaF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(11, section, 0, depth)
}

// WettedPerimeter calls the Rust wetted_perimeter function with float64 inputs and result.
func WettedPerimeter(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(12, section, 0, depth)
}

// WettedPerimeterF32 calls the Rust wetted_perimeter function with float32 inputs and result.
func WettedPerimeterF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(12, section, 0, depth)
}

// TopWidth calls the Rust top_width function with float64 inputs and result.
func TopWidth(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(13, section, 0, depth)
}

// TopWidthF32 calls the Rust top_width function with float32 inputs and result.
func TopWidthF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(13, section, 0, depth)
}

// HydraulicRadius calls the Rust hydraulic_radius function with float64 inputs and result.
func HydraulicRadius(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(14, section, 0, depth)
}

// HydraulicRadiusF32 calls the Rust hydraulic_radius function with float32 inputs and result.
func HydraulicRadiusF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(14, section, 0, depth)
}

// CentroidDepth calls the Rust centroid_depth function with float64 inputs and result.
func CentroidDepth(section fc.Section[float64], depth float64) (float64, error) {
	return sectionCall(15, section, 0, depth)
}

// CentroidDepthF32 calls the Rust centroid_depth function with float32 inputs and result.
func CentroidDepthF32(section fc.Section[float32], depth float32) (float32, error) {
	return sectionCall(15, section, 0, depth)
}

// FroudeNumber calls the Rust froude_number function with float64 inputs and result.
func FroudeNumber(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(16, section, 0, depth, discharge, g)
}

// FroudeNumberF32 calls the Rust froude_number function with float32 inputs and result.
func FroudeNumberF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(16, section, 0, depth, discharge, g)
}

// CriticalDepth calls the Rust critical_depth function with float64 inputs and result.
func CriticalDepth(section fc.Section[float64], discharge, g float64) (float64, error) {
	return sectionCall(17, section, 0, discharge, g)
}

// CriticalDepthF32 calls the Rust critical_depth function with float32 inputs and result.
func CriticalDepthF32(section fc.Section[float32], discharge, g float32) (float32, error) {
	return sectionCall(17, section, 0, discharge, g)
}

// SpecificEnergy calls the Rust specific_energy function with float64 inputs and result.
func SpecificEnergy(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(18, section, 0, depth, discharge, g)
}

// SpecificEnergyF32 calls the Rust specific_energy function with float32 inputs and result.
func SpecificEnergyF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(18, section, 0, depth, discharge, g)
}

// AlternateDepth calls the Rust alternate_depth function with float64 inputs and result.
func AlternateDepth(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(19, section, 0, depth, discharge, g)
}

// AlternateDepthF32 calls the Rust alternate_depth function with float32 inputs and result.
func AlternateDepthF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(19, section, 0, depth, discharge, g)
}

// SpecificForce calls the Rust specific_force function with float64 inputs and result.
func SpecificForce(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(20, section, 0, depth, discharge, g)
}

// SpecificForceF32 calls the Rust specific_force function with float32 inputs and result.
func SpecificForceF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(20, section, 0, depth, discharge, g)
}

// SequentDepth calls the Rust sequent_depth function with float64 inputs and result.
func SequentDepth(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(21, section, 0, depth, discharge, g)
}

// SequentDepthF32 calls the Rust sequent_depth function with float32 inputs and result.
func SequentDepthF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(21, section, 0, depth, discharge, g)
}

// JumpHeadLoss calls the Rust jump_head_loss function with float64 inputs and result.
func JumpHeadLoss(section fc.Section[float64], depth, discharge, g float64) (float64, error) {
	return sectionCall(22, section, 0, depth, discharge, g)
}

// JumpHeadLossF32 calls the Rust jump_head_loss function with float32 inputs and result.
func JumpHeadLossF32(section fc.Section[float32], depth, discharge, g float32) (float32, error) {
	return sectionCall(22, section, 0, depth, discharge, g)
}

// RectangularWeirDischarge calls the Rust rectangular_weir_discharge function with float64 inputs and result.
func RectangularWeirDischarge(width, head, cd, g float64) (float64, error) {
	return scalarCall(23, width, head, cd, g)
}

// RectangularWeirDischargeF32 calls the Rust rectangular_weir_discharge function with float32 inputs and result.
func RectangularWeirDischargeF32(width, head, cd, g float32) (float32, error) {
	return scalarCall(23, width, head, cd, g)
}

// VNotchWeirDischarge calls the Rust v_notch_weir_discharge function with float64 inputs and result.
func VNotchWeirDischarge(angle, head, cd, g float64) (float64, error) {
	return scalarCall(24, angle, head, cd, g)
}

// VNotchWeirDischargeF32 calls the Rust v_notch_weir_discharge function with float32 inputs and result.
func VNotchWeirDischargeF32(angle, head, cd, g float32) (float32, error) {
	return scalarCall(24, angle, head, cd, g)
}

// BroadCrestedWeirDischarge calls the Rust broad_crested_weir_discharge function with float64 inputs and result.
func BroadCrestedWeirDischarge(width, head, cd, g float64) (float64, error) {
	return scalarCall(25, width, head, cd, g)
}

// BroadCrestedWeirDischargeF32 calls the Rust broad_crested_weir_discharge function with float32 inputs and result.
func BroadCrestedWeirDischargeF32(width, head, cd, g float32) (float32, error) {
	return scalarCall(25, width, head, cd, g)
}

// RectangularWeirHead calls the Rust rectangular_weir_head function with float64 inputs and result.
func RectangularWeirHead(width, discharge, cd, g float64) (float64, error) {
	return scalarCall(26, width, discharge, cd, g)
}

// RectangularWeirHeadF32 calls the Rust rectangular_weir_head function with float32 inputs and result.
func RectangularWeirHeadF32(width, discharge, cd, g float32) (float32, error) {
	return scalarCall(26, width, discharge, cd, g)
}
