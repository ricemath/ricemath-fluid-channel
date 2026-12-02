//go:build cgo

package fluidchannelcgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	fc "github.com/ricemath/ricemath-fluid-channel-rust/go"
	"github.com/ricemath/ricemath-fluid-channel-rust/go/internal/fixture"
)

type port struct {
	name                     string
	go64, cgo64, go32, cgo32 any
}

func ports() []port {
	return []port{
		{"manning_discharge", fc.ManningDischarge[float64], ManningDischarge, fc.ManningDischarge[float32], ManningDischargeF32},
		{"chezy_discharge", fc.ChezyDischarge[float64], ChezyDischarge, fc.ChezyDischarge[float32], ChezyDischargeF32},
		{"critical_slope", fc.CriticalSlope[float64], CriticalSlope, fc.CriticalSlope[float32], CriticalSlopeF32},
		{"normal_depth", fc.NormalDepth[float64], NormalDepth, fc.NormalDepth[float32], NormalDepthF32},
		{"chezy_normal_depth", fc.ChezyNormalDepth[float64], ChezyNormalDepth, fc.ChezyNormalDepth[float32], ChezyNormalDepthF32},
		{"friction_slope", fc.FrictionSlope[float64], FrictionSlope, fc.FrictionSlope[float32], FrictionSlopeF32},
		{"gvf_slope", fc.GvfSlope[float64], GvfSlope, fc.GvfSlope[float32], GvfSlopeF32},
		{"standard_step_depth", fc.StandardStepDepth[float64], StandardStepDepth, fc.StandardStepDepth[float32], StandardStepDepthF32},
		{"direct_step_length", fc.DirectStepLength[float64], DirectStepLength, fc.DirectStepLength[float32], DirectStepLengthF32},
		{"culvert_full_flow_loss", fc.CulvertFullFlowLoss[float64], CulvertFullFlowLoss, fc.CulvertFullFlowLoss[float32], CulvertFullFlowLossF32},
		{"culvert_outlet_control_headwater", fc.CulvertOutletControlHeadwater[float64], CulvertOutletControlHeadwater, fc.CulvertOutletControlHeadwater[float32], CulvertOutletControlHeadwaterF32},
		{"flow_area", fc.FlowArea[float64], FlowArea, fc.FlowArea[float32], FlowAreaF32},
		{"wetted_perimeter", fc.WettedPerimeter[float64], WettedPerimeter, fc.WettedPerimeter[float32], WettedPerimeterF32},
		{"top_width", fc.TopWidth[float64], TopWidth, fc.TopWidth[float32], TopWidthF32},
		{"hydraulic_radius", fc.HydraulicRadius[float64], HydraulicRadius, fc.HydraulicRadius[float32], HydraulicRadiusF32},
		{"centroid_depth", fc.CentroidDepth[float64], CentroidDepth, fc.CentroidDepth[float32], CentroidDepthF32},
		{"froude_number", fc.FroudeNumber[float64], FroudeNumber, fc.FroudeNumber[float32], FroudeNumberF32},
		{"critical_depth", fc.CriticalDepth[float64], CriticalDepth, fc.CriticalDepth[float32], CriticalDepthF32},
		{"specific_energy", fc.SpecificEnergy[float64], SpecificEnergy, fc.SpecificEnergy[float32], SpecificEnergyF32},
		{"alternate_depth", fc.AlternateDepth[float64], AlternateDepth, fc.AlternateDepth[float32], AlternateDepthF32},
		{"specific_force", fc.SpecificForce[float64], SpecificForce, fc.SpecificForce[float32], SpecificForceF32},
		{"sequent_depth", fc.SequentDepth[float64], SequentDepth, fc.SequentDepth[float32], SequentDepthF32},
		{"jump_head_loss", fc.JumpHeadLoss[float64], JumpHeadLoss, fc.JumpHeadLoss[float32], JumpHeadLossF32},
		{"rectangular_weir_discharge", fc.RectangularWeirDischarge[float64], RectangularWeirDischarge, fc.RectangularWeirDischarge[float32], RectangularWeirDischargeF32},
		{"v_notch_weir_discharge", fc.VNotchWeirDischarge[float64], VNotchWeirDischarge, fc.VNotchWeirDischarge[float32], VNotchWeirDischargeF32},
		{"broad_crested_weir_discharge", fc.BroadCrestedWeirDischarge[float64], BroadCrestedWeirDischarge, fc.BroadCrestedWeirDischarge[float32], BroadCrestedWeirDischargeF32},
		{"rectangular_weir_head", fc.RectangularWeirHead[float64], RectangularWeirHead, fc.RectangularWeirHead[float32], RectangularWeirHeadF32},
	}
}

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
func number(s string) float64 { return must(strconv.ParseFloat(s, 64)) }
func table(file string) *fixture.Table {
	return must(fixture.Read("../../tests/fixtures/values" + file + ".tsv"))
}

func rowArgs[T fc.Float](tab *fixture.Table, row []string) []T {
	a := make([]T, 0, 8)
	for _, col := range []string{"a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"} {
		if v := row[tab.Col(col)]; v != "-" {
			a = append(a, T(number(v)))
		}
	}
	return a
}

// fixtureArgs converts fixture dimensions before adapting the public signatures.
func fixtureArgs[T fc.Float](f any, variant string, a []T) []reflect.Value {
	parts := strings.Split(strings.SplitN(variant, "@", 2)[0], "/")
	var d [2]T
	for i, p := range parts[1:] {
		d[i] = T(number(p))
	}
	sections := map[string]fc.Section[T]{"rect": fc.NewSectionRectangular(d[0]), "trap": fc.NewSectionTrapezoidal(d[0], d[1]), "tri": fc.NewSectionTriangular(d[0]), "circ": fc.NewSectionCircular(d[0])}
	signature := reflect.TypeOf(f)
	args := make([]reflect.Value, 0, signature.NumIn())
	switch signature.In(0) {
	case reflect.TypeOf(fc.Section[T]{}):
		args = append(args, reflect.ValueOf(sections[parts[0]]))
	case reflect.TypeOf(fc.Culvert[T]{}):
		b := fc.NewBarrelCircular(d[0])
		if parts[0] == "box" {
			b = fc.NewBarrelBox(d[0], d[1])
		}
		args = append(args, reflect.ValueOf(fc.Culvert[T]{Barrel: b, Length: a[1], N: a[2], EntranceLoss: a[3]}))
		a = append([]T{a[0]}, a[4:]...)
	}
	for i := 0; len(args) < signature.NumIn(); i++ {
		switch signature.In(len(args)) {
		case reflect.TypeOf([2]T{}):
			args = append(args, reflect.ValueOf([2]T{a[i], a[i+1]}))
			i++
		case reflect.TypeOf(uint32(0)):
			_, steps, _ := strings.Cut(variant, "@")
			args = append(args, reflect.ValueOf(uint32(must(strconv.ParseUint(steps, 10, 32))&math.MaxUint32)))
		default:
			args = append(args, reflect.ValueOf(a[i]))
		}
	}
	return args
}

func call[T fc.Float](f any, args []reflect.Value) (T, error) {
	out := reflect.ValueOf(f).Call(args)
	var err error
	if !out[1].IsNil() {
		err = out[1].Interface().(error)
	}
	return out[0].Interface().(T), err
}

func errorID(err error) string {
	var invalid *fc.InvalidInputError
	var bounds *fc.OutOfRangeError
	switch {
	case err == nil:
		return "-"
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(err, &bounds):
		return "OutOfRange:" + bounds.Name
	case errors.Is(err, fc.ErrNoValue):
		return "NoValue"
	case errors.Is(err, fc.ErrNoConvergence):
		return "NoConvergence"
	default:
		return err.Error()
	}
}

// Given all wrapped fixture rows, when both implementations run, then oracle bounds, agreement and error types and fields match.
func TestAgreement(t *testing.T) {
	agreement[float64](t, "", math.Nextafter(1, 2)-1)
	agreement[float32](t, "_f32", float64(math.Nextafter32(1, 2)-1))
}

func agreement[T fc.Float](t *testing.T, suffix string, eps float64) {
	tab := table(suffix)
	for _, p := range ports() {
		goFn, cFn := p.go64, p.cgo64
		if suffix != "" {
			goFn, cFn = p.go32, p.cgo32
		}
		rows, equal := 0, 0
		for _, row := range tab.Rows {
			field := func(key string) string { return row[tab.Col(key)] }
			if field("function") != p.name {
				continue
			}
			rows++
			args := fixtureArgs(goFn, field("variant"), rowArgs[T](tab, row))
			y, ge := call[T](goFn, args)
			z, ce := call[T](cFn, args)
			if errorID(ge) != field("error") || errorID(ce) != field("error") {
				t.Errorf("%s%s row %d: go=%v cgo=%v want=%s", p.name, suffix, rows, ge, ce, field("error"))
				continue
			}
			if ge != nil {
				if ge.Error() != ce.Error() {
					t.Errorf("%s: go=%v cgo=%v", p.name, ge, ce)
				}
				continue
			}
			yf, zf, o := float64(y), float64(z), number(field("o"))
			bound := number(field("k")) * eps * number(field("scale"))
			if !(math.Abs(yf-o) <= bound && math.Abs(zf-o) <= bound && math.Abs(yf-zf) <= 2*bound) {
				t.Errorf("%s%s row %d: go=%g cgo=%g oracle=%g bound=%g", p.name, suffix, rows, yf, zf, o, bound)
			}
			if math.Float64bits(yf) == math.Float64bits(zf) {
				equal++
			}
		}
		if rows == 0 {
			t.Fatal("no fixture rows", p.name)
		}
		t.Logf("%s%s equal bits: %d; rows: %d", p.name, suffix, equal, rows)
	}
}

// Given eight callers, when valid and invalid inputs interleave, then every call retains its own result and error field.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for id := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 100 {
				width, depth := float64(id+1), float64(id+2)
				if id%2 == 0 {
					width = -width
				} else if id%3 == 0 {
					depth = -depth
				}
				s := fc.NewSectionRectangular(width)
				want, we := fc.FlowArea(s, depth)
				got, ge := FlowArea(s, depth)
				if got != want || errorID(ge) != errorID(we) {
					t.Errorf("caller %d: %g %v want %g %v", id, got, ge, want, we)
				}
				got32, ge32 := FlowAreaF32(fc.NewSectionRectangular(float32(width)), float32(depth))
				if float64(got32) != want || errorID(ge32) != errorID(we) {
					t.Errorf("f32 caller %d: %g %v", id, got32, ge32)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, name string, f any) {
	tab := table("")
	for _, row := range tab.Rows {
		if row[tab.Col("function")] != name || row[tab.Col("error")] != "-" {
			continue
		}
		args := fixtureArgs(f, row[tab.Col("variant")], rowArgs[float64](tab, row))
		var run func() (float64, error)
		switch f := f.(type) {
		case func(fc.Culvert[float64], float64, float64, float64) (float64, error):
			c, q, k, g := args[0].Interface().(fc.Culvert[float64]), args[1].Float(), args[2].Float(), args[3].Float()
			run = func() (float64, error) { return f(c, q, k, g) }
		case func(fc.Section[float64], float64, float64, float64, float64) (float64, error):
			s, y, n, slope, k := args[0].Interface().(fc.Section[float64]), args[1].Float(), args[2].Float(), args[3].Float(), args[4].Float()
			run = func() (float64, error) { return f(s, y, n, slope, k) }
		default:
			b.Fatal("unsupported benchmark")
		}
		b.ResetTimer()
		for i := 0; i < b.N; i++ {
			if _, err := run(); err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no good fixture row")
}

func BenchmarkCulvertFullFlowLossGo(b *testing.B) {
	benchmark(b, "culvert_full_flow_loss", fc.CulvertFullFlowLoss[float64])
}

func BenchmarkCulvertFullFlowLossCgo(b *testing.B) {
	benchmark(b, "culvert_full_flow_loss", CulvertFullFlowLoss)
}

func BenchmarkManningDischargeGo(b *testing.B) {
	benchmark(b, "manning_discharge", fc.ManningDischarge[float64])
}
func BenchmarkManningDischargeCgo(b *testing.B) { benchmark(b, "manning_discharge", ManningDischarge) }
