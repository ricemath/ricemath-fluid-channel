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

// These typed call adapters forward to Rust. Unsuffixed calls use float64; F32 calls use float32.
var (
	ManningDischarge                 = section4[float64](0)
	ManningDischargeF32              = section4[float32](0)
	ChezyDischarge                   = section3[float64](1)
	ChezyDischargeF32                = section3[float32](1)
	CriticalSlope                    = section4[float64](2)
	CriticalSlopeF32                 = section4[float32](2)
	NormalDepth                      = section4[float64](3)
	NormalDepthF32                   = section4[float32](3)
	ChezyNormalDepth                 = section3[float64](4)
	ChezyNormalDepthF32              = section3[float32](4)
	FrictionSlope                    = section4[float64](5)
	FrictionSlopeF32                 = section4[float32](5)
	GvfSlope                         = section6[float64](6)
	GvfSlopeF32                      = section6[float32](6)
	StandardStepDepth                = section7[float64](7)
	StandardStepDepthF32             = section7[float32](7)
	DirectStepLength                 = directStep[float64](8)
	DirectStepLengthF32              = directStep[float32](8)
	CulvertFullFlowLoss              = culvert3[float64](9)
	CulvertFullFlowLossF32           = culvert3[float32](9)
	CulvertOutletControlHeadwater    = culvert5[float64](10)
	CulvertOutletControlHeadwaterF32 = culvert5[float32](10)
	FlowArea                         = section1[float64](11)
	FlowAreaF32                      = section1[float32](11)
	WettedPerimeter                  = section1[float64](12)
	WettedPerimeterF32               = section1[float32](12)
	TopWidth                         = section1[float64](13)
	TopWidthF32                      = section1[float32](13)
	HydraulicRadius                  = section1[float64](14)
	HydraulicRadiusF32               = section1[float32](14)
	CentroidDepth                    = section1[float64](15)
	CentroidDepthF32                 = section1[float32](15)
	FroudeNumber                     = section3[float64](16)
	FroudeNumberF32                  = section3[float32](16)
	CriticalDepth                    = section2[float64](17)
	CriticalDepthF32                 = section2[float32](17)
	SpecificEnergy                   = section3[float64](18)
	SpecificEnergyF32                = section3[float32](18)
	AlternateDepth                   = section3[float64](19)
	AlternateDepthF32                = section3[float32](19)
	SpecificForce                    = section3[float64](20)
	SpecificForceF32                 = section3[float32](20)
	SequentDepth                     = section3[float64](21)
	SequentDepthF32                  = section3[float32](21)
	JumpHeadLoss                     = section3[float64](22)
	JumpHeadLossF32                  = section3[float32](22)
	RectangularWeirDischarge         = scalar4[float64](23)
	RectangularWeirDischargeF32      = scalar4[float32](23)
	VNotchWeirDischarge              = scalar4[float64](24)
	VNotchWeirDischargeF32           = scalar4[float32](24)
	BroadCrestedWeirDischarge        = scalar4[float64](25)
	BroadCrestedWeirDischargeF32     = scalar4[float32](25)
	RectangularWeirHead              = scalar4[float64](26)
	RectangularWeirHeadF32           = scalar4[float32](26)
)

func section4[T fc.Float](op int) func(a0 fc.Section[T], a1 T, a2 T, a3 T, a4 T) (T, error) {
	return func(a0 fc.Section[T], a1 T, a2 T, a3 T, a4 T) (T, error) {
		return sectionCall(op, a0, 0, a1, a2, a3, a4)
	}
}

func section3[T fc.Float](op int) func(a0 fc.Section[T], a1 T, a2 T, a3 T) (T, error) {
	return func(a0 fc.Section[T], a1 T, a2 T, a3 T) (T, error) { return sectionCall(op, a0, 0, a1, a2, a3) }
}

func section6[T fc.Float](op int) func(a0 fc.Section[T], a1 T, a2 T, a3 T, a4 T, a5 T, a6 T) (T, error) {
	return func(a0 fc.Section[T], a1 T, a2 T, a3 T, a4 T, a5 T, a6 T) (T, error) {
		return sectionCall(op, a0, 0, a1, a2, a3, a4, a5, a6)
	}
}

func section7[T fc.Float](op int) func(a0 fc.Section[T], a1 T, a2 T, a3 T, a4 T, a5 T, a6 T, a7 T) (T, error) {
	return func(a0 fc.Section[T], a1 T, a2 T, a3 T, a4 T, a5 T, a6 T, a7 T) (T, error) {
		return sectionCall(op, a0, 0, a1, a2, a3, a4, a5, a6, a7)
	}
}

func directStep[T fc.Float](op int) func(a0 fc.Section[T], a1 T, a2 T, a3 T, a4 T, a5 T, a6 [2]T, a7 uint32) (T, error) {
	return func(a0 fc.Section[T], a1 T, a2 T, a3 T, a4 T, a5 T, a6 [2]T, a7 uint32) (T, error) {
		return sectionCall(op, a0, a7, a1, a2, a3, a4, a5, a6[0], a6[1])
	}
}

func culvert3[T fc.Float](op int) func(a0 fc.Culvert[T], a1 T, a2 T, a3 T) (T, error) {
	return func(a0 fc.Culvert[T], a1 T, a2 T, a3 T) (T, error) { return culvertCall(op, a0, a1, a2, a3) }
}

func culvert5[T fc.Float](op int) func(a0 fc.Culvert[T], a1 T, a2 T, a3 T, a4 T, a5 T) (T, error) {
	return func(a0 fc.Culvert[T], a1 T, a2 T, a3 T, a4 T, a5 T) (T, error) {
		return culvertCall(op, a0, a1, a2, a3, a4, a5)
	}
}

func section1[T fc.Float](op int) func(a0 fc.Section[T], a1 T) (T, error) {
	return func(a0 fc.Section[T], a1 T) (T, error) { return sectionCall(op, a0, 0, a1) }
}

func section2[T fc.Float](op int) func(a0 fc.Section[T], a1 T, a2 T) (T, error) {
	return func(a0 fc.Section[T], a1 T, a2 T) (T, error) { return sectionCall(op, a0, 0, a1, a2) }
}

func scalar4[T fc.Float](op int) func(a0 T, a1 T, a2 T, a3 T) (T, error) {
	return func(a0 T, a1 T, a2 T, a3 T) (T, error) { return scalarCall(op, a0, a1, a2, a3) }
}
