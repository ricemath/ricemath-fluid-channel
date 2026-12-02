package fluidchannel

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-channel-rust/go/internal/fixture"
)

func must[V any](v V, e error) V {
	if e != nil {
		panic(e)
	}
	return v
}
func num(s string) float64         { return must(strconv.ParseFloat(s, 64)) }
func opt(s string) (float64, bool) { return num(choose(s == "-", "0", s)), s != "-" }
func within(e, b float64) bool     { return e <= b }
func eps[T Float]() float64        { return float64(epsilon[T]()) }
func closeTo[T Float](a, b T, k float64) bool {
	return within(abs(float64(a)-float64(b)), k*eps[T]()*abs(float64(b)))
}

func fixtureFile[T Float]() string {
	return "../tests/fixtures/values" + choose(is32[T](), "_f32", "") + ".tsv"
}

func args[T Float](table *fixture.Table, row []string) []T {
	a := make([]T, 0, 8)
	for _, c := range []string{"a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"} {
		if x, ok := opt(row[table.Col(c)]); ok {
			a = append(a, fromF64[T](x))
		}
	}
	return a
}

// section parses dimensions as f64, then converts to T; @steps is not a dimension.
func section[T Float](v string) (string, []T) {
	p := strings.Split(strings.SplitN(v, "@", 2)[0], "/")
	if n, ok := map[string]int{"rect": 1, "trap": 2, "tri": 1, "circ": 1, "box": 2}[p[0]]; !ok || len(p) != n+1 {
		panic("not a section or barrel: " + v)
	}
	d := make([]T, 0, len(p)-1)
	for _, s := range p[1:] {
		d = append(d, fromF64[T](num(s)))
	}
	return p[0], d
}

func steps(v string) uint32 {
	_, s, _ := strings.Cut(v, "@")
	n := must(strconv.ParseUint(s, 10, 32))
	return uint32(n & math.MaxUint32)
}

func barrel[T Float](v string) Barrel[T] {
	kind, d := section[T](v)
	switch {
	case kind == "circ" && len(d) == 1:
		return NewBarrelCircular(d[0])
	case kind == "box" && len(d) == 2:
		return NewBarrelBox(d[0], d[1])
	default:
		panic("not a barrel: " + v)
	}
}

func isError(want string, got error) bool {
	var invalid *InvalidInputError
	var out *OutOfRangeError
	if errors.As(got, &invalid) {
		return want == "InvalidInput:"+invalid.Name
	}
	if errors.As(got, &out) {
		return want == "OutOfRange:"+out.Name
	}
	return want == "NoValue" && errors.Is(got, ErrNoValue)
}

type replayReport struct {
	Rows, ErrorRows, XRows, MonoSteps int
	Worst                             float64
}
type replayTester interface{ Errorf(string, ...any) }

func finish(t replayTester, file string, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

// replay checks O <= k eps scale, X adding |x-o|, and P within 2 max(current, previous bound).
// P groups use variant and original a2..a8 text; errors match kind and input name.
func replay[T Float](t replayTester, file, function string, f func(string, []T) (T, error), visit ...func(string, []T, T, float64)) replayReport {
	table, r := must(fixture.Read(file)), replayReport{}
	failures, last := []string{}, make(map[string][2]float64)
	check := func(ok bool, at string) {
		failures = append(failures, choose(ok, nil, []string{at})...)
	}
	for _, row := range table.Rows {
		field := func(key string) string { return row[table.Col(key)] }
		if field("function") == function {
			r.Rows++
			v, a := field("variant"), args[T](table, row)
			got, e := f(v, a)
			at := fmt.Sprintf("%s %s variant=%s args=%v got=%v error=%v", file, function, v, a, got, e)
			switch {
			case field("error") != "-":
				r.ErrorRows++
				check(isError(field("error"), e), at+" expected "+field("error"))
			case e != nil:
				failures = append(failures, at+" expected value")
			default:
				for _, observe := range visit {
					observe(v, a, got, num(field("k")))
				}
				y, o, unit := float64(got), num(field("o")), eps[T]()*num(field("scale"))
				bound := num(field("k")) * unit
				r.Worst = choose(unit > 0, math.Max(r.Worst, math.Abs(y-o)/unit), r.Worst)
				check(within(math.Abs(y-o), bound), at+" route O")
				if x, ok := opt(field("x")); ok {
					r.XRows++
					check(within(math.Abs(y-x), bound+math.Abs(x-o)), at+" route X")
				}
				key := v + "|" + strings.Join(row[3:10], " ")
				if mono := field("mono"); mono == "up" || mono == "down" {
					if prev, ok := last[key]; ok {
						r.MonoSteps++
						delta := prev[0] - y
						if mono == "down" {
							delta = y - prev[0]
						}
						check(within(delta, 2*math.Max(bound, prev[1])), at+" route P")
					}
					last[key] = [2]float64{y, bound}
				}
			}
		}
	}
	check(r.Rows > 0, "no rows of "+function)
	finish(t, file, failures)
	return r
}

type failureRecorder struct{ message string }

func (r *failureRecorder) Errorf(format string, a ...any) { r.message = fmt.Sprintf(format, a...) }
func TestReplayRejectsWrongValues(t *testing.T) {
	for _, name := range []string{"culvert_full_flow_loss", "absent"} {
		r := &failureRecorder{}
		replay(r, fixtureFile[float64](), name, func(v string, a []float64) (float64, error) {
			y, e := culvertCall[float64](0)(v, a)
			return y * (1 + 1e-6), e
		})
		require(t, strings.HasPrefix(r.message, "failed rows") && (name != "absent" || strings.Contains(r.message, "no rows")), "replay guard", r.message)
	}

	nan := math.NaN()
	_, ok := opt("-")
	kind, d := section[float32]("trap/2/1.5@8")
	require(t, math.IsNaN(fmin(1.0, nan)) && fmax(nan, 2.0) == 2 && !within(nan, 1) && !ok && kind == "trap" && len(d) == 2 && steps("circ/1.2@64") == 64 && closeTo(1.0, 1+eps[float64](), 1), "helpers")
	require(t, abs(-2.0) == 2 && sqrt(float32(9)) == 3 && cbrt(8.0) == 2 && powf(2.0, 3) == 8 && asin(0.0) == 0 && tan(0.0) == 0 && hypot(3.0, 4) == 5 && fmax(3.0, 2) == 3 && fmin(1.0, 2) == 1 && !isFinite(math.Inf(1)), "math wrappers")
}

func TestReplayRejectsMalformedSection(t *testing.T) {
	for _, variant := range []string{"unknown/2", "rect/2/3", "trap/2", "tri/1/2", "circ"} {
		t.Run(variant, func(t *testing.T) {
			defer func() { require(t, recover() != nil, "accepted malformed section", variant) }()
			section[float64](variant)
		})
	}
}
