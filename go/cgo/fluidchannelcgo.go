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

// Aliases keep the paired wrapper signatures readable; inputs remain pure Go types.
type (
	f64 = float64
	f32 = float32
	s64 = fc.Section[float64]
	s32 = fc.Section[float32]
	c64 = fc.Culvert[float64]
	c32 = fc.Culvert[float32]
)

func ManningDischarge(s s64, y, n, s0, k f64) (f64, error) { return sectionCall(0, s, 0, y, n, s0, k) }

func ManningDischargeF32(s s32, y, n, s0, k f32) (f32, error) {
	return sectionCall(0, s, 0, y, n, s0, k)
}

func ChezyDischarge(s s64, y, c, s0 f64) (f64, error) { return sectionCall(1, s, 0, y, c, s0) }

func ChezyDischargeF32(s s32, y, c, s0 f32) (f32, error) { return sectionCall(1, s, 0, y, c, s0) }

func CriticalSlope(s s64, q, n, k, g f64) (f64, error) { return sectionCall(2, s, 0, q, n, k, g) }

func CriticalSlopeF32(s s32, q, n, k, g f32) (f32, error) { return sectionCall(2, s, 0, q, n, k, g) }

func NormalDepth(s s64, q, n, s0, k f64) (f64, error) { return sectionCall(3, s, 0, q, n, s0, k) }

func NormalDepthF32(s s32, q, n, s0, k f32) (f32, error) { return sectionCall(3, s, 0, q, n, s0, k) }

func ChezyNormalDepth(s s64, q, c, s0 f64) (f64, error) { return sectionCall(4, s, 0, q, c, s0) }

func ChezyNormalDepthF32(s s32, q, c, s0 f32) (f32, error) { return sectionCall(4, s, 0, q, c, s0) }

func FrictionSlope(s s64, y, q, n, k f64) (f64, error) { return sectionCall(5, s, 0, y, q, n, k) }

func FrictionSlopeF32(s s32, y, q, n, k f32) (f32, error) { return sectionCall(5, s, 0, y, q, n, k) }

func GvfSlope(s s64, y, q, n, s0, k, g f64) (f64, error) {
	return sectionCall(6, s, 0, y, q, n, s0, k, g)
}

func GvfSlopeF32(s s32, y, q, n, s0, k, g f32) (f32, error) {
	return sectionCall(6, s, 0, y, q, n, s0, k, g)
}

func StandardStepDepth(s s64, q, n, s0, k, g, y, dx f64) (f64, error) {
	return sectionCall(7, s, 0, q, n, s0, k, g, y, dx)
}

func StandardStepDepthF32(s s32, q, n, s0, k, g, y, dx f32) (f32, error) {
	return sectionCall(7, s, 0, q, n, s0, k, g, y, dx)
}

func DirectStepLength(s s64, q, n, s0, k, g f64, ys [2]f64, count uint32) (f64, error) {
	return sectionCall(8, s, count, q, n, s0, k, g, ys[0], ys[1])
}

func DirectStepLengthF32(s s32, q, n, s0, k, g f32, ys [2]f32, count uint32) (f32, error) {
	return sectionCall(8, s, count, q, n, s0, k, g, ys[0], ys[1])
}

func CulvertFullFlowLoss(c c64, q, k, g f64) (f64, error) { return culvertCall(9, c, q, k, g) }

func CulvertFullFlowLossF32(c c32, q, k, g f32) (f32, error) { return culvertCall(9, c, q, k, g) }

func CulvertOutletControlHeadwater(c c64, q, k, g, d, s f64) (f64, error) {
	return culvertCall(10, c, q, k, g, d, s)
}

func CulvertOutletControlHeadwaterF32(c c32, q, k, g, d, s f32) (f32, error) {
	return culvertCall(10, c, q, k, g, d, s)
}

func FlowArea(s s64, y f64) (f64, error) { return sectionCall(11, s, 0, y) }

func FlowAreaF32(s s32, y f32) (f32, error) { return sectionCall(11, s, 0, y) }

func WettedPerimeter(s s64, y f64) (f64, error) { return sectionCall(12, s, 0, y) }

func WettedPerimeterF32(s s32, y f32) (f32, error) { return sectionCall(12, s, 0, y) }

func TopWidth(s s64, y f64) (f64, error) { return sectionCall(13, s, 0, y) }

func TopWidthF32(s s32, y f32) (f32, error) { return sectionCall(13, s, 0, y) }

func HydraulicRadius(s s64, y f64) (f64, error) { return sectionCall(14, s, 0, y) }

func HydraulicRadiusF32(s s32, y f32) (f32, error) { return sectionCall(14, s, 0, y) }

func CentroidDepth(s s64, y f64) (f64, error) { return sectionCall(15, s, 0, y) }

func CentroidDepthF32(s s32, y f32) (f32, error) { return sectionCall(15, s, 0, y) }

func FroudeNumber(s s64, y, q, g f64) (f64, error) { return sectionCall(16, s, 0, y, q, g) }

func FroudeNumberF32(s s32, y, q, g f32) (f32, error) { return sectionCall(16, s, 0, y, q, g) }

func CriticalDepth(s s64, q, g f64) (f64, error) { return sectionCall(17, s, 0, q, g) }

func CriticalDepthF32(s s32, q, g f32) (f32, error) { return sectionCall(17, s, 0, q, g) }

func SpecificEnergy(s s64, y, q, g f64) (f64, error) { return sectionCall(18, s, 0, y, q, g) }

func SpecificEnergyF32(s s32, y, q, g f32) (f32, error) { return sectionCall(18, s, 0, y, q, g) }

func AlternateDepth(s s64, y, q, g f64) (f64, error) { return sectionCall(19, s, 0, y, q, g) }

func AlternateDepthF32(s s32, y, q, g f32) (f32, error) { return sectionCall(19, s, 0, y, q, g) }

func SpecificForce(s s64, y, q, g f64) (f64, error) { return sectionCall(20, s, 0, y, q, g) }

func SpecificForceF32(s s32, y, q, g f32) (f32, error) { return sectionCall(20, s, 0, y, q, g) }

func SequentDepth(s s64, y, q, g f64) (f64, error) { return sectionCall(21, s, 0, y, q, g) }

func SequentDepthF32(s s32, y, q, g f32) (f32, error) { return sectionCall(21, s, 0, y, q, g) }

func JumpHeadLoss(s s64, y, q, g f64) (f64, error) { return sectionCall(22, s, 0, y, q, g) }

func JumpHeadLossF32(s s32, y, q, g f32) (f32, error) { return sectionCall(22, s, 0, y, q, g) }

func RectangularWeirDischarge(width, head, cd, g f64) (f64, error) {
	return scalarCall(23, width, head, cd, g)
}

func RectangularWeirDischargeF32(width, head, cd, g f32) (f32, error) {
	return scalarCall(23, width, head, cd, g)
}

func VNotchWeirDischarge(angle, head, cd, g f64) (f64, error) {
	return scalarCall(24, angle, head, cd, g)
}

func VNotchWeirDischargeF32(angle, head, cd, g f32) (f32, error) {
	return scalarCall(24, angle, head, cd, g)
}

func BroadCrestedWeirDischarge(width, head, cd, g f64) (f64, error) {
	return scalarCall(25, width, head, cd, g)
}

func BroadCrestedWeirDischargeF32(width, head, cd, g f32) (f32, error) {
	return scalarCall(25, width, head, cd, g)
}

func RectangularWeirHead(width, q, cd, g f64) (f64, error) { return scalarCall(26, width, q, cd, g) }

func RectangularWeirHeadF32(width, q, cd, g f32) (f32, error) { return scalarCall(26, width, q, cd, g) }
