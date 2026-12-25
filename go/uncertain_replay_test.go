package fluidchannel

import (
	"bufio"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// uncertainRow is one line of the reference table: the function, the section kind, the
// numeric columns (inputs, then derivatives, then the value) as written.
type uncertainRow struct {
	function, kind string
	num            []float64
}

const uncertainTable = "testdata/uncertain_reference.tsv"

func readUncertainTable(t *testing.T) []uncertainRow {
	f, err := os.Open(uncertainTable)
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if cerr := f.Close(); cerr != nil {
			t.Error(cerr)
		}
	}()
	var rows []uncertainRow
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		line := sc.Text()
		if strings.HasPrefix(line, "#") || strings.TrimSpace(line) == "" {
			continue
		}
		c := strings.Split(line, "\t")
		row := uncertainRow{function: c[0], kind: c[1]}
		for _, s := range c[2:] {
			x, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatalf("bad number %q in %q", s, line)
			}
			row.num = append(row.num, x)
		}
		rows = append(rows, row)
	}
	return rows
}

// replayCase gives the check of one function of the table: the plain value and the
// propagated result for a row. A function of a later group is absent from the map.
type replayCase struct {
	nInputs int
	run     func(row uncertainRow, rel float64) (plain float64, res Result[float64], u []float64)
}

func tableSection(row uncertainRow) Section[float64] {
	p1, p2 := row.num[0], row.num[1]
	switch row.kind {
	case "rect":
		return NewSectionRectangular(p1)
	case "trap":
		return NewSectionTrapezoidal(p1, p2)
	case "tri":
		return NewSectionTriangular(p1)
	}
	return NewSectionCircular(p1)
}

func sectionCase(plain func(Section[float64], float64) (float64, error),
	prop func(Section[float64], float64, []float64, [][]float64) Result[float64],
) replayCase {
	return replayCase{3, func(row uncertainRow, rel float64) (float64, Result[float64], []float64) {
		s, y := tableSection(row), row.num[2]
		v, err := plain(s, y)
		if err != nil {
			panic(err)
		}
		u := []float64{rel * row.num[0], rel * row.num[1], rel * y}
		if row.kind != "trap" {
			u[1] = 0
		}
		return v, prop(s, y, u, nil), u
	}}
}

var uncertainCases = map[string]replayCase{
	"flow_area":        sectionCase(FlowArea[float64], FlowAreaPropagate[float64]),
	"wetted_perimeter": sectionCase(WettedPerimeter[float64], WettedPerimeterPropagate[float64]),
	"top_width":        sectionCase(TopWidth[float64], TopWidthPropagate[float64]),
	"hydraulic_radius": sectionCase(HydraulicRadius[float64], HydraulicRadiusPropagate[float64]),
	"centroid_depth":   sectionCase(CentroidDepth[float64], CentroidDepthPropagate[float64]),
}

// Given the reference rows of the assigned functions, when Propagate runs, then the value,
// the gradient and the standard deviation agree with the table and the value has the
// bits of the plain result.
func TestUncertainReferenceReplay(t *testing.T) {
	rows, checked := readUncertainTable(t), 0
	for _, row := range rows {
		c, ok := uncertainCases[row.function]
		if !ok {
			continue // a function of a later group
		}
		const rel = 0.01
		plain, res, u := c.run(row, rel)
		if res.Err != nil {
			t.Fatalf("%s %s: %v", row.function, row.kind, res.Err)
		}
		checked++
		if math.Float64bits(res.Value) != math.Float64bits(plain) {
			t.Errorf("%s %s: value bits differ from the plain result", row.function, row.kind)
		}
		n := c.nInputs
		want := row.num[n : 2*n]
		for i := 0; i < n; i++ {
			if d := math.Abs(res.Gradient[i] - want[i]); d > 1e-12*(1+math.Abs(want[i])) {
				t.Errorf("%s %s: gradient %d = %v, table %v", row.function, row.kind, i, res.Gradient[i], want[i])
			}
		}
		if ref := row.num[2*n]; math.Abs(res.Value-ref) > 1e-12*(1+math.Abs(ref)) {
			t.Errorf("%s %s: value %v, table %v", row.function, row.kind, res.Value, ref)
		}
		v := 0.0
		for i := 0; i < n; i++ {
			v += want[i] * want[i] * u[i] * u[i]
		}
		if sd := math.Sqrt(v); math.Abs(res.StdDev-sd) > 1e-12*(1+sd) {
			t.Errorf("%s %s: std dev %v, expected %v", row.function, row.kind, res.StdDev, sd)
		}
	}
	if checked == 0 {
		t.Fatal("no assigned row was replayed")
	}
}

// Given the same inputs as U and as Propagate, then both forms give one result and U
// ignores the slope of an exact input.
func TestUncertainSectionUMatchesPropagate(t *testing.T) {
	su := SectionU[float64]{Kind: SectionTrapezoidal, BottomWidth: Measured[float64]{2, 0.02}, SideSlope: ExactMeasured(1.5)}
	d := Measured[float64]{1, 0.01}
	u := FlowAreaU(su, d)
	p := FlowAreaPropagate(NewSectionTrapezoidal(2.0, 1.5), 1, []float64{0.02, 0, 0.01}, nil)
	if u.Err != nil || p.Err != nil || u.Value != p.Value || u.StdDev != p.StdDev {
		t.Fatalf("U %v, Propagate %v", u, p)
	}
	if u.Gradient != nil || len(p.Gradient) != 3 {
		t.Fatal("only Propagate promises a gradient")
	}
}

// Given diagnostics of the Rust section functions, then Go gives the same errors, warnings and reasons.
func TestUncertainSectionDiagnostics(t *testing.T) {
	var bad *BadStdDevError
	r := FlowAreaPropagate(NewSectionRectangular(2.0), 1, []float64{-1, 0, 0}, nil)
	if !asErr(r.Err, &bad) || bad.Input != "width" || !strings.Contains(r.String(), "NaN") {
		t.Fatalf("bad std dev: %v", r)
	}
	var corr *BadCorrelationError
	r = FlowAreaPropagate(NewSectionRectangular(2.0), 1, []float64{0, 0, 0}, [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}})
	if !asErr(r.Err, &corr) {
		t.Fatalf("bad correlation: %v", r)
	}
	var invalid *InvalidInputError
	if r = FlowAreaPropagate(NewSectionRectangular(-2.0), 1, []float64{0, 0, 0}, nil); !asErr(r.Err, &invalid) {
		t.Fatalf("plain error: %v", r)
	}
	// Full circle: the slope with respect to depth of the top width is infinite.
	var un *UnavailableError
	r = TopWidthU(SectionU[float64]{Kind: SectionCircular, Diameter: ExactMeasured(2.0)}, Measured[float64]{2, 0.01})
	if !asErr(r.Err, &un) {
		t.Fatalf("infinite slope with a standard deviation: %v", r)
	}
	r = TopWidthU(SectionU[float64]{Kind: SectionCircular, Diameter: ExactMeasured(2.0)}, ExactMeasured(2.0))
	if r.Err != nil || r.StdDev != 0 {
		t.Fatalf("exact depth adds no variance: %v", r)
	}
	r = FlowAreaU(SectionU[float64]{Kind: SectionRectangular, Width: Measured[float64]{3, 0.1}}, Measured[float64]{0.15, 0.1})
	if r.Warning != NearLimitWarning("depth") || !strings.Contains(r.String(), "warning: near_limit: depth") {
		t.Fatalf("near limit warning: %v", r)
	}
}

func asErr[E error](err error, target *E) bool { return errors.As(err, target) }

// Given the jump_head_loss reference rows (columns: width g depth q, then the slopes for
// width, depth, q and g, then the value), when Propagate runs, then value and gradient agree
// at 1e-9 and the value has the bits of the plain result.
func TestUncertainJumpHeadLossReplay(t *testing.T) {
	n := 0
	for _, row := range readUncertainTable(t) {
		if row.function != "jump_head_loss" {
			continue
		}
		w, g, y, q := row.num[0], row.num[1], row.num[2], row.num[3]
		s := NewSectionRectangular(w)
		plain, err := JumpHeadLoss(s, y, q, g)
		res := JumpHeadLossPropagate(s, y, q, g, make([]float64, 5), nil)
		if err != nil || res.Err != nil {
			t.Fatalf("%v %v", err, res.Err)
		}
		if math.Float64bits(res.Value) != math.Float64bits(plain) {
			t.Errorf("value bits differ from the plain result")
		}
		for k, d := range map[int]float64{0: row.num[4], 2: row.num[5], 3: row.num[6], 4: row.num[7]} {
			if math.Abs(res.Gradient[k]-d) > 1e-9*math.Max(math.Abs(d), 1e-12) {
				t.Errorf("%v slot %d: %v vs %v", row.num, k, res.Gradient[k], d)
			}
		}
		if ref := row.num[8]; math.Abs(res.Value-ref) > 1e-9*math.Abs(ref) {
			t.Errorf("value %v vs %v", res.Value, ref)
		}
		n++
	}
	if n != 4 {
		t.Fatalf("replayed %d jump rows, want 4", n)
	}
}

// Given near-critical depth, then alternate depth is unavailable and a jump head loss warns about depth.
func TestUncertainCriticalSeam(t *testing.T) {
	s := NewSectionRectangular(2.0)
	yc := must(CriticalDepth(s, 1.5, 9.81))
	r := AlternateDepthPropagate(s, yc*1.5, 1.5, 9.81, []float64{0, 0, yc, 0, 0}, nil)
	var un *UnavailableError
	if !asErr(r.Err, &un) {
		t.Fatalf("alternate near the seam: %v", r)
	}
	r = JumpHeadLossPropagate(s, yc*0.5, 1.5, 9.81, []float64{0, 0, yc, 0, 0}, nil)
	if r.Err != nil || r.Warning != NearLimitWarning("depth") {
		t.Fatalf("jump near the seam: %v", r)
	}
	f := FroudeNumberU(SectionU[float64]{Kind: SectionRectangular, Width: ExactMeasured(2.0)}, Measured[float64]{0.5, 0.01}, ExactMeasured(1.5), ExactMeasured(9.81))
	p := FroudeNumberPropagate(s, 0.5, 1.5, 9.81, []float64{0, 0, 0.01, 0, 0}, nil)
	if f.Err != nil || f.StdDev != p.StdDev || f.Value != p.Value {
		t.Fatalf("U %v Propagate %v", f, p)
	}
}

// Given the implicit-root functions, then the propagated gradient equals a central
// difference of the plain call and the value has the plain bits.
func TestUncertainRootGradientsMatchDifferences(t *testing.T) {
	s := NewSectionTrapezoidal(2.0, 1.5)
	sd := []float64{0, 0, 0, 0}
	cases := []struct {
		name  string
		plain func(q, g float64) float64
		prop  Result[float64]
		q, g  float64
	}{
		{"critical", func(q, g float64) float64 { return must(CriticalDepth(s, q, g)) }, CriticalDepthPropagate(s, 1.7, 9.81, sd, nil), 1.7, 9.81},
		{"minenergy", func(q, g float64) float64 { return must(MinimumSpecificEnergy(s, q, g)) }, MinimumSpecificEnergyPropagate(s, 1.7, 9.81, sd, nil), 1.7, 9.81},
		{"maxq", func(e, g float64) float64 { return must(MaxDischargeAtEnergy(s, e, g)) }, MaxDischargeAtEnergyPropagate(s, 1.7, 9.81, sd, nil), 1.7, 9.81},
	}
	for _, c := range cases {
		if c.prop.Err != nil {
			t.Fatalf("%s: %v", c.name, c.prop.Err)
		}
		if math.Float64bits(c.prop.Value) != math.Float64bits(c.plain(c.q, c.g)) {
			t.Errorf("%s: value bits", c.name)
		}
		h := 1e-6
		dq := (c.plain(c.q+h, c.g) - c.plain(c.q-h, c.g)) / (2 * h)
		dg := (c.plain(c.q, c.g+h) - c.plain(c.q, c.g-h)) / (2 * h)
		if math.Abs(c.prop.Gradient[2]-dq) > 1e-6*(1+math.Abs(dq)) || math.Abs(c.prop.Gradient[3]-dg) > 1e-6*(1+math.Abs(dg)) {
			t.Errorf("%s: gradient %v vs %v %v", c.name, c.prop.Gradient, dq, dg)
		}
	}
	u := CriticalDepthU(SectionU[float64]{Kind: SectionRectangular, Width: Measured[float64]{2, 1.5}}, ExactMeasured(1.5), ExactMeasured(9.81))
	if u.Err != nil || u.Warning != NearLimitWarning("width") {
		t.Fatalf("near limit width: %v", u)
	}
}
