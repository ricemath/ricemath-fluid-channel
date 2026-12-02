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
	ManningDischarge                 = bind0[float64](0)
	ManningDischargeF32              = bind0[float32](0)
	ChezyDischarge                   = bind1[float64](1)
	ChezyDischargeF32                = bind1[float32](1)
	CriticalSlope                    = bind0[float64](2)
	CriticalSlopeF32                 = bind0[float32](2)
	NormalDepth                      = bind0[float64](3)
	NormalDepthF32                   = bind0[float32](3)
	ChezyNormalDepth                 = bind1[float64](4)
	ChezyNormalDepthF32              = bind1[float32](4)
	FrictionSlope                    = bind0[float64](5)
	FrictionSlopeF32                 = bind0[float32](5)
	GvfSlope                         = bind2[float64](6)
	GvfSlopeF32                      = bind2[float32](6)
	StandardStepDepth                = bind3[float64](7)
	StandardStepDepthF32             = bind3[float32](7)
	DirectStepLength                 = bind4[float64](8)
	DirectStepLengthF32              = bind4[float32](8)
	CulvertFullFlowLoss              = bind5[float64](9)
	CulvertFullFlowLossF32           = bind5[float32](9)
	CulvertOutletControlHeadwater    = bind6[float64](10)
	CulvertOutletControlHeadwaterF32 = bind6[float32](10)
	FlowArea                         = bind7[float64](11)
	FlowAreaF32                      = bind7[float32](11)
	WettedPerimeter                  = bind7[float64](12)
	WettedPerimeterF32               = bind7[float32](12)
	TopWidth                         = bind7[float64](13)
	TopWidthF32                      = bind7[float32](13)
	HydraulicRadius                  = bind7[float64](14)
	HydraulicRadiusF32               = bind7[float32](14)
	CentroidDepth                    = bind7[float64](15)
	CentroidDepthF32                 = bind7[float32](15)
	FroudeNumber                     = bind1[float64](16)
	FroudeNumberF32                  = bind1[float32](16)
	CriticalDepth                    = bind8[float64](17)
	CriticalDepthF32                 = bind8[float32](17)
	SpecificEnergy                   = bind1[float64](18)
	SpecificEnergyF32                = bind1[float32](18)
	AlternateDepth                   = bind1[float64](19)
	AlternateDepthF32                = bind1[float32](19)
	SpecificForce                    = bind1[float64](20)
	SpecificForceF32                 = bind1[float32](20)
	SequentDepth                     = bind1[float64](21)
	SequentDepthF32                  = bind1[float32](21)
	JumpHeadLoss                     = bind1[float64](22)
	JumpHeadLossF32                  = bind1[float32](22)
	RectangularWeirDischarge         = bind9[float64](23)
	RectangularWeirDischargeF32      = bind9[float32](23)
	VNotchWeirDischarge              = bind9[float64](24)
	VNotchWeirDischargeF32           = bind9[float32](24)
	BroadCrestedWeirDischarge        = bind9[float64](25)
	BroadCrestedWeirDischargeF32     = bind9[float32](25)
	RectangularWeirHead              = bind9[float64](26)
	RectangularWeirHeadF32           = bind9[float32](26)
)

func bind0[T fc.Float](op int) func(v0 fc.Section[T], v1 T, v2 T, v3 T, v4 T) (T, error) {
	return func(v0 fc.Section[T], v1 T, v2 T, v3 T, v4 T) (T, error) {
		return sectionCall(op, v0, 0, v1, v2, v3, v4)
	}
}

func bind1[T fc.Float](op int) func(v0 fc.Section[T], v1 T, v2 T, v3 T) (T, error) {
	return func(v0 fc.Section[T], v1 T, v2 T, v3 T) (T, error) { return sectionCall(op, v0, 0, v1, v2, v3) }
}

func bind2[T fc.Float](op int) func(v0 fc.Section[T], v1 T, v2 T, v3 T, v4 T, v5 T, v6 T) (T, error) {
	return func(v0 fc.Section[T], v1 T, v2 T, v3 T, v4 T, v5 T, v6 T) (T, error) {
		return sectionCall(op, v0, 0, v1, v2, v3, v4, v5, v6)
	}
}

func bind3[T fc.Float](op int) func(v0 fc.Section[T], v1 T, v2 T, v3 T, v4 T, v5 T, v6 T, v7 T) (T, error) {
	return func(v0 fc.Section[T], v1 T, v2 T, v3 T, v4 T, v5 T, v6 T, v7 T) (T, error) {
		return sectionCall(op, v0, 0, v1, v2, v3, v4, v5, v6, v7)
	}
}

func bind4[T fc.Float](op int) func(v0 fc.Section[T], v1 T, v2 T, v3 T, v4 T, v5 T, v6 [2]T, v7 uint32) (T, error) {
	return func(v0 fc.Section[T], v1 T, v2 T, v3 T, v4 T, v5 T, v6 [2]T, v7 uint32) (T, error) {
		return sectionCall(op, v0, v7, v1, v2, v3, v4, v5, v6[0], v6[1])
	}
}

func bind5[T fc.Float](op int) func(v0 fc.Culvert[T], v1 T, v2 T, v3 T) (T, error) {
	return func(v0 fc.Culvert[T], v1 T, v2 T, v3 T) (T, error) { return culvertCall(op, v0, v1, v2, v3) }
}

func bind6[T fc.Float](op int) func(v0 fc.Culvert[T], v1 T, v2 T, v3 T, v4 T, v5 T) (T, error) {
	return func(v0 fc.Culvert[T], v1 T, v2 T, v3 T, v4 T, v5 T) (T, error) {
		return culvertCall(op, v0, v1, v2, v3, v4, v5)
	}
}

func bind7[T fc.Float](op int) func(v0 fc.Section[T], v1 T) (T, error) {
	return func(v0 fc.Section[T], v1 T) (T, error) { return sectionCall(op, v0, 0, v1) }
}

func bind8[T fc.Float](op int) func(v0 fc.Section[T], v1 T, v2 T) (T, error) {
	return func(v0 fc.Section[T], v1 T, v2 T) (T, error) { return sectionCall(op, v0, 0, v1, v2) }
}

func bind9[T fc.Float](op int) func(v0 T, v1 T, v2 T, v3 T) (T, error) {
	return func(v0 T, v1 T, v2 T, v3 T) (T, error) { return scalarCall(op, v0, v1, v2, v3) }
}
