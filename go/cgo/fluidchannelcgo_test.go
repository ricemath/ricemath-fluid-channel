//go:build cgo

package fluidchannelcgo

import (
	"errors"
	"fmt"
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

func number(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

// fixtureCall adapts the public signatures; fixture dimensions are rounded to T before use.
func fixtureCall[T fc.Float](f any, variant string, a []T) (T, error) {
	parts := strings.Split(strings.SplitN(variant, "@", 2)[0], "/")
	var dims [2]T
	for i, p := range parts[1:] {
		dims[i] = T(number(p))
	}
	s := fc.Section[T]{}
	switch parts[0] {
	case "rect":
		s = fc.NewSectionRectangular(dims[0])
	case "trap":
		s = fc.NewSectionTrapezoidal(dims[0], dims[1])
	case "tri":
		s = fc.NewSectionTriangular(dims[0])
	case "circ":
		s = fc.NewSectionCircular(dims[0])
	}
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, 0, fn.Type().NumIn())
	if fn.Type().In(0) == reflect.TypeOf(s) {
		args = append(args, reflect.ValueOf(s))
	}
	if fn.Type().In(0) == reflect.TypeOf(fc.Culvert[T]{}) {
		b := fc.NewBarrelCircular(dims[0])
		if parts[0] == "box" {
			b = fc.NewBarrelBox(dims[0], dims[1])
		}
		args = append(args, reflect.ValueOf(fc.Culvert[T]{Barrel: b, Length: a[1], N: a[2], EntranceLoss: a[3]}))
		a = append([]T{a[0]}, a[4:]...)
	}
	args = scalarArgs(fn.Type(), args, variant, a)
	out := fn.Call(args)
	var err error
	if !out[1].IsNil() {
		err = out[1].Interface().(error)
	}
	return out[0].Interface().(T), err
}

func scalarArgs[T fc.Float](signature reflect.Type, args []reflect.Value, variant string, a []T) []reflect.Value {
	for i := 0; len(args) < signature.NumIn(); i++ {
		kind := signature.In(len(args)).Kind()
		switch {
		case kind == reflect.Array:
			args = append(args, reflect.ValueOf([2]T{a[i], a[i+1]}))
			i++
		case kind == reflect.Uint32:
			_, steps, _ := strings.Cut(variant, "@")
			v, err := strconv.ParseUint(steps, 10, 32)
			if err != nil {
				panic(err)
			}
			args = append(args, reflect.ValueOf(uint32(v&math.MaxUint32)))
		default:
			args = append(args, reflect.ValueOf(a[i]))
		}
	}
	return args
}

func errorID(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *fc.InvalidInputError
	var bounds *fc.OutOfRangeError
	switch {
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

func table(t testing.TB, file string) *fixture.Table {
	t.Helper()
	v, err := fixture.Read("../../tests/" + file + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// Given every fixture row, when both implementations run, then values meet O and agreement bounds and errors expose the same type and field.
func TestAgreement(t *testing.T) {
	agreement[float64](t, "", math.Nextafter(1, 2)-1)
	agreement[float32](t, "_f32", float64(math.Nextafter32(1, 2)-1))
}

func agreement[T fc.Float](t *testing.T, suffix string, eps float64) {
	for _, p := range ports() {
		t.Run(p.name+suffix, func(t *testing.T) {
			file := "fixtures/values"
			tab := table(t, file+suffix)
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
				var a []T
				for i := 1; i <= 8; i++ {
					if v := field(fmt.Sprintf("a%d", i)); v != "-" {
						a = append(a, T(number(v)))
					}
				}
				y, ge := fixtureCall(goFn, field("variant"), a)
				z, ce := fixtureCall(cFn, field("variant"), a)
				if errorID(ge) != field("error") || errorID(ce) != field("error") {
					t.Errorf("row %d %s %v: go=%v cgo=%v want=%s", rows, field("variant"), a, ge, ce, field("error"))
					continue
				}
				if ge != nil {
					if ge.Error() != ce.Error() {
						t.Errorf("row %d: error details differ: go=%v cgo=%v", rows, ge, ce)
					}
					continue
				}
				yf, zf, oracle := float64(y), float64(z), number(field("o"))
				bound := number(field("k")) * eps * number(field("scale"))
				if !(math.Abs(yf-oracle) <= bound && math.Abs(zf-oracle) <= bound && math.Abs(yf-zf) <= 2*bound) {
					t.Errorf("row %d: go=%g cgo=%g oracle=%g bound=%g", rows, yf, zf, oracle, bound)
				}
				if math.Float64bits(yf) == math.Float64bits(zf) {
					equal++
				}
			}
			if rows == 0 {
				t.Fatal("no fixture rows")
			}
			t.Logf("equal bits: %d; rows: %d", equal, rows)
		})
	}
}

// Given eight concurrent callers, when valid and invalid calls interleave, then each retains its own output and error details.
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
					t.Errorf("caller %d: %g %v, want %g %v", id, got, ge, want, we)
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
	tab := table(b, "fixtures/values")
	for _, row := range tab.Rows {
		if row[tab.Col("function")] != name || row[tab.Col("error")] != "-" {
			continue
		}
		var a []float64
		for i := 1; i <= 8; i++ {
			if s := row[tab.Col(fmt.Sprintf("a%d", i))]; s != "-" {
				a = append(a, number(s))
			}
		}
		variant := row[tab.Col("variant")]
		// Prepare typed closures outside timing: reflection and fixture parsing are not measured.
		run := benchmarkCall(f, variant, a)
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

func benchmarkCall(f any, variant string, a []float64) func() (float64, error) {
	d := number(strings.Split(variant, "/")[1])
	switch f := f.(type) {
	case func(fc.Culvert[float64], float64, float64, float64) (float64, error):
		c := fc.Culvert[float64]{Barrel: fc.NewBarrelCircular(d), Length: a[1], N: a[2], EntranceLoss: a[3]}
		return func() (float64, error) { return f(c, a[0], a[4], a[5]) }
	case func(fc.Section[float64], float64, float64, float64, float64) (float64, error):
		s := fc.NewSectionRectangular(d)
		return func() (float64, error) { return f(s, a[0], a[1], a[2], a[3]) }
	default:
		panic("unsupported benchmark")
	}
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
