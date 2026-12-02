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
// Generate both precisions from one operation table and the same struct layout.
#define BRIDGE(T, SECTION, CULVERT, REACH, NAME, B) \
static inline int32_t B(int32_t op, const bridge_input *p, T *out, rm_fluidchannel_error_detail *detail) { \
 SECTION s = {p->dimensions[0], p->dimensions[1], p->dimensions[2], p->dimensions[3], p->kind}; \
 CULVERT c = {p->barrel_dimensions[0], p->barrel_dimensions[1], p->barrel_dimensions[2], p->barrel_dimensions[3], p->barrel_dimensions[4], p->barrel_dimensions[5], p->barrel}; \
 REACH r = {p->a[0], p->a[1], p->a[2], p->a[3], p->a[4]}; \
 switch (op) { CASES(NAME, T, SECTION, CULVERT, REACH) } }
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
	ManningDischarge                 = operation[float64](0).section4
	ManningDischargeF32              = operation[float32](0).section4
	ChezyDischarge                   = operation[float64](4).section3
	ChezyDischargeF32                = operation[float32](4).section3
	CriticalSlope                    = operation[float64](1).section4
	CriticalSlopeF32                 = operation[float32](1).section4
	NormalDepth                      = operation[float64](2).section4
	NormalDepthF32                   = operation[float32](2).section4
	ChezyNormalDepth                 = operation[float64](5).section3
	ChezyNormalDepthF32              = operation[float32](5).section3
	FrictionSlope                    = operation[float64](3).section4
	FrictionSlopeF32                 = operation[float32](3).section4
	GvfSlope                         = operation[float64](12).section6
	GvfSlopeF32                      = operation[float32](12).section6
	StandardStepDepth                = operation[float64](13).section7
	StandardStepDepthF32             = operation[float32](13).section7
	DirectStepLength                 = operation[float64](14).directStep
	DirectStepLengthF32              = operation[float32](14).directStep
	CulvertFullFlowLoss              = operation[float64](15).culvert3
	CulvertFullFlowLossF32           = operation[float32](15).culvert3
	CulvertOutletControlHeadwater    = operation[float64](16).culvert5
	CulvertOutletControlHeadwaterF32 = operation[float32](16).culvert5
	FlowArea                         = operation[float64](17).section1
	FlowAreaF32                      = operation[float32](17).section1
	WettedPerimeter                  = operation[float64](18).section1
	WettedPerimeterF32               = operation[float32](18).section1
	TopWidth                         = operation[float64](19).section1
	TopWidthF32                      = operation[float32](19).section1
	HydraulicRadius                  = operation[float64](20).section1
	HydraulicRadiusF32               = operation[float32](20).section1
	CentroidDepth                    = operation[float64](21).section1
	CentroidDepthF32                 = operation[float32](21).section1
	FroudeNumber                     = operation[float64](6).section3
	FroudeNumberF32                  = operation[float32](6).section3
	CriticalDepth                    = operation[float64](22).section2
	CriticalDepthF32                 = operation[float32](22).section2
	SpecificEnergy                   = operation[float64](7).section3
	SpecificEnergyF32                = operation[float32](7).section3
	AlternateDepth                   = operation[float64](8).section3
	AlternateDepthF32                = operation[float32](8).section3
	SpecificForce                    = operation[float64](9).section3
	SpecificForceF32                 = operation[float32](9).section3
	SequentDepth                     = operation[float64](10).section3
	SequentDepthF32                  = operation[float32](10).section3
	JumpHeadLoss                     = operation[float64](11).section3
	JumpHeadLossF32                  = operation[float32](11).section3
	RectangularWeirDischarge         = operation[float64](23).scalar4
	RectangularWeirDischargeF32      = operation[float32](23).scalar4
	VNotchWeirDischarge              = operation[float64](24).scalar4
	VNotchWeirDischargeF32           = operation[float32](24).scalar4
	BroadCrestedWeirDischarge        = operation[float64](25).scalar4
	BroadCrestedWeirDischargeF32     = operation[float32](25).scalar4
	RectangularWeirHead              = operation[float64](26).scalar4
	RectangularWeirHeadF32           = operation[float32](26).scalar4
)

type (
	operation[T fc.Float] int
	section[T fc.Float]   = fc.Section[T]
	culvert[T fc.Float]   = fc.Culvert[T]
)

func (o operation[T]) section4(s section[T], b, c, d, e T) (T, error) {
	return sc(int(o), s, 0, b, c, d, e)
}

func (o operation[T]) section3(s section[T], b, c, d T) (T, error) { return sc(int(o), s, 0, b, c, d) }

func (o operation[T]) section6(s section[T], b, c, d, e, f, g T) (T, error) {
	return sc(int(o), s, 0, b, c, d, e, f, g)
}

func (o operation[T]) section7(s section[T], b, c, d, e, f, g, h T) (T, error) {
	return sc(int(o), s, 0, b, c, d, e, f, g, h)
}

func (o operation[T]) directStep(s section[T], b, c, d, e, f T, g [2]T, h uint32) (T, error) {
	return sc(int(o), s, h, b, c, d, e, f, g[0], g[1])
}
func (o operation[T]) culvert3(c culvert[T], b, c, d T) (T, error) { return cc(int(o), c, b, c, d) }
func (o operation[T]) culvert5(c culvert[T], b, c, d, e, f T) (T, error) {
	return cc(int(o), c, b, c, d, e, f)
}
func (o operation[T]) section1(s section[T], b T) (T, error)    { return sc(int(o), s, 0, b) }
func (o operation[T]) section2(s section[T], b, c T) (T, error) { return sc(int(o), s, 0, b, c) }
func (o operation[T]) scalar4(a, b, c, d T) (T, error)          { return wc(int(o), a, b, c, d) }
