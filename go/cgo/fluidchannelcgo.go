//go:build cgo

package fluidchannelcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm
#include "ricemath_fluidchannel.h"
#include <stdbool.h>

// All packet fields are numeric. Each dispatch owns its converted input structs.
typedef struct { double dimensions[4], barrel_dimensions[6], a[8]; int32_t kind, barrel; uint32_t steps; } bridge_input;
#define NAME64(n) rm_fluidchannel_##n
#define NAME32(n) rm_fluidchannel_##n##_f32
#define CASES(F, T, SECTION, CULVERT, REACH) \
 case 0: case 1: case 2: case 3: { int32_t (*const calls[])(const SECTION *, T, T, T, T, T *, rm_fluidchannel_error_detail *) = {F(manning_discharge), F(critical_slope), F(normal_depth), F(friction_slope)}; return calls[op - 0](&s, p->a[0], p->a[1], p->a[2], p->a[3], out, detail); } \
 case 4: case 5: case 6: case 7: case 8: case 9: case 10: case 11: { int32_t (*const calls[])(const SECTION *, T, T, T, T *, rm_fluidchannel_error_detail *) = {F(chezy_discharge), F(chezy_normal_depth), F(froude_number), F(specific_energy), F(alternate_depth), F(specific_force), F(sequent_depth), F(jump_head_loss)}; return calls[op - 4](&s, p->a[0], p->a[1], p->a[2], out, detail); } \
 case 12: return F(gvf_slope)(&s, p->a[0], p->a[1], p->a[2], p->a[3], p->a[4], p->a[5], out, detail); \
 case 13: return F(standard_step_depth)(&s, &r, p->a[5], p->a[6], out, detail); \
 case 14: return F(direct_step_length)(&s, &r, p->a[5], p->a[6], p->steps, out, detail); \
 case 15: return F(culvert_full_flow_loss)(&c, p->a[0], p->a[1], p->a[2], out, detail); \
 case 16: return F(culvert_outlet_control_headwater)(&c, p->a[0], p->a[1], p->a[2], p->a[3], p->a[4], out, detail); \
 case 17: case 18: case 19: case 20: case 21: { int32_t (*const calls[])(const SECTION *, T, T *, rm_fluidchannel_error_detail *) = {F(flow_area), F(wetted_perimeter), F(top_width), F(hydraulic_radius), F(centroid_depth)}; return calls[op - 17](&s, p->a[0], out, detail); } \
 case 22: return F(critical_depth)(&s, p->a[0], p->a[1], out, detail); \
 case 23: case 24: case 25: case 26: { int32_t (*const calls[])(T, T, T, T, T *, rm_fluidchannel_error_detail *) = {F(rectangular_weir_discharge), F(v_notch_weir_discharge), F(broad_crested_weir_discharge), F(rectangular_weir_head)}; return calls[op - 23](p->a[0], p->a[1], p->a[2], p->a[3], out, detail); } \
 default: return RM_FLUIDCHANNEL_UNKNOWN_ERROR;
// Generate both precisions from one op table and the same struct layout.
#define BRIDGE(T, SECTION, CULVERT, REACH, NAME, B) \
static inline int32_t B(int32_t op, const bridge_input *p, T *out, rm_fluidchannel_error_detail *detail) { \
 SECTION s = {p->dimensions[0], p->dimensions[1], p->dimensions[2], p->dimensions[3], p->kind}; \
 CULVERT c = {p->barrel_dimensions[0], p->barrel_dimensions[1], p->barrel_dimensions[2], p->barrel_dimensions[3], p->barrel_dimensions[4], p->barrel_dimensions[5], p->barrel}; \
 REACH r = {p->a[0], p->a[1], p->a[2], p->a[3], p->a[4]}; \
 switch (op) { CASES(NAME, T, SECTION, CULVERT, REACH) } }
BRIDGE(double, rm_fluidchannel_section, rm_fluidchannel_culvert, rm_fluidchannel_reach, NAME64, bridge64)
BRIDGE(float, rm_fluidchannel_section_f32, rm_fluidchannel_culvert_f32, rm_fluidchannel_reach_f32, NAME32, bridge32)
typedef struct { double value; int32_t code; rm_fluidchannel_error_detail detail; } bridge_output;
static inline bridge_output dispatch(int32_t op, const bridge_input *p, bool f32) { bridge_output r = {0}; float f = 0; r.code = f32 ? bridge32(op, p, &f, &r.detail) : bridge64(op, p, &r.value, &r.detail); if (f32) r.value = f; return r; }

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
	kind := code % 256
	if kind >= 1 && kind <= 4 {
		return [...]error{&fc.InvalidInputError{Name: name, Reason: reason}, &fc.OutOfRangeError{Name: name, Reason: reason}, &fc.NoValueError{Reason: reason}, &fc.NoConvergenceError{Reason: reason}}[kind-1]
	}
	return fmt.Errorf("fluidchannel cgo: %s (status %d, argument %d)", C.GoString(C.rm_fluidchannel_error_kind_name(code)), int32(code), int32(code)/256-1)
}

func invoke[T fc.Float](op int, p C.bridge_input, a []T) (T, error) {
	for i, v := range a {
		p.a[i] = C.double(v)
	}
	_, f32 := any(T(0)).(float32)
	out := C.dispatch(C.int32_t(op), &p, C.bool(f32))
	return T(out.value), statusError(out.code, &out.detail)
}

func sc[T fc.Float](op int, s fc.Section[T], steps uint32, a ...T) (T, error) {
	p := C.bridge_input{kind: C.int32_t(s.Kind), steps: C.uint32_t(steps)}
	p.dimensions = [4]C.double{C.double(s.Width), C.double(s.BottomWidth), C.double(s.SideSlope), C.double(s.Diameter)}
	return invoke(op, p, a)
}

func cc[T fc.Float](op int, c fc.Culvert[T], a ...T) (T, error) {
	p := C.bridge_input{barrel: C.int32_t(c.Barrel.Kind)}
	p.barrel_dimensions = [6]C.double{C.double(c.Barrel.Diameter), C.double(c.Barrel.Span), C.double(c.Barrel.Rise), C.double(c.Length), C.double(c.N), C.double(c.EntranceLoss)}
	return invoke(op, p, a)
}

func wc[T fc.Float](op int, a ...T) (T, error) { return invoke(op, C.bridge_input{}, a) }

// These typed call adapters forward to Rust. Unsuffixed calls use float64; F32 calls use float32.
var (
	ManningDischarge                 = op[float64](0).s4
	ManningDischargeF32              = op[float32](0).s4
	ChezyDischarge                   = op[float64](4).s3
	ChezyDischargeF32                = op[float32](4).s3
	CriticalSlope                    = op[float64](1).s4
	CriticalSlopeF32                 = op[float32](1).s4
	NormalDepth                      = op[float64](2).s4
	NormalDepthF32                   = op[float32](2).s4
	ChezyNormalDepth                 = op[float64](5).s3
	ChezyNormalDepthF32              = op[float32](5).s3
	FrictionSlope                    = op[float64](3).s4
	FrictionSlopeF32                 = op[float32](3).s4
	GvfSlope                         = op[float64](12).s6
	GvfSlopeF32                      = op[float32](12).s6
	StandardStepDepth                = op[float64](13).s7
	StandardStepDepthF32             = op[float32](13).s7
	DirectStepLength                 = op[float64](14).step
	DirectStepLengthF32              = op[float32](14).step
	CulvertFullFlowLoss              = op[float64](15).c3
	CulvertFullFlowLossF32           = op[float32](15).c3
	CulvertOutletControlHeadwater    = op[float64](16).c5
	CulvertOutletControlHeadwaterF32 = op[float32](16).c5
	FlowArea                         = op[float64](17).s1
	FlowAreaF32                      = op[float32](17).s1
	WettedPerimeter                  = op[float64](18).s1
	WettedPerimeterF32               = op[float32](18).s1
	TopWidth                         = op[float64](19).s1
	TopWidthF32                      = op[float32](19).s1
	HydraulicRadius                  = op[float64](20).s1
	HydraulicRadiusF32               = op[float32](20).s1
	CentroidDepth                    = op[float64](21).s1
	CentroidDepthF32                 = op[float32](21).s1
	FroudeNumber                     = op[float64](6).s3
	FroudeNumberF32                  = op[float32](6).s3
	CriticalDepth                    = op[float64](22).s2
	CriticalDepthF32                 = op[float32](22).s2
	SpecificEnergy                   = op[float64](7).s3
	SpecificEnergyF32                = op[float32](7).s3
	AlternateDepth                   = op[float64](8).s3
	AlternateDepthF32                = op[float32](8).s3
	SpecificForce                    = op[float64](9).s3
	SpecificForceF32                 = op[float32](9).s3
	SequentDepth                     = op[float64](10).s3
	SequentDepthF32                  = op[float32](10).s3
	JumpHeadLoss                     = op[float64](11).s3
	JumpHeadLossF32                  = op[float32](11).s3
	RectangularWeirDischarge         = op[float64](23).w4
	RectangularWeirDischargeF32      = op[float32](23).w4
	VNotchWeirDischarge              = op[float64](24).w4
	VNotchWeirDischargeF32           = op[float32](24).w4
	BroadCrestedWeirDischarge        = op[float64](25).w4
	BroadCrestedWeirDischargeF32     = op[float32](25).w4
	RectangularWeirHead              = op[float64](26).w4
	RectangularWeirHeadF32           = op[float32](26).w4
)

type (
	op[T fc.Float]  int
	sec[T fc.Float] = fc.Section[T]
	cul[T fc.Float] = fc.Culvert[T]
)

func (o op[T]) s4(s sec[T], b, c, d, e T) (T, error) { return sc(int(o), s, 0, b, c, d, e) }

func (o op[T]) s3(s sec[T], b, c, d T) (T, error) { return sc(int(o), s, 0, b, c, d) }

func (o op[T]) s6(s sec[T], b, c, d, e, f, g T) (T, error) { return sc(int(o), s, 0, b, c, d, e, f, g) }

func (o op[T]) s7(s sec[T], b, c, d, e, f, g, h T) (T, error) {
	return sc(int(o), s, 0, b, c, d, e, f, g, h)
}

func (o op[T]) step(s sec[T], b, c, d, e, f T, g [2]T, h uint32) (T, error) {
	return sc(int(o), s, h, b, c, d, e, f, g[0], g[1])
}
func (o op[T]) c3(x cul[T], b, c, d T) (T, error)       { return cc(int(o), x, b, c, d) }
func (o op[T]) c5(x cul[T], b, c, d, e, f T) (T, error) { return cc(int(o), x, b, c, d, e, f) }
func (o op[T]) s1(s sec[T], b T) (T, error)             { return sc(int(o), s, 0, b) }
func (o op[T]) s2(s sec[T], b, c T) (T, error)          { return sc(int(o), s, 0, b, c) }
func (o op[T]) w4(a, b, c, d T) (T, error)              { return wc(int(o), a, b, c, d) }
