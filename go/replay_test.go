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
func num(s string) float64 { return must(strconv.ParseFloat(s, 64)) }
func opt(s string) (float64, bool) {
	v, ok, e := fixture.Float(s)
	return must(v, e), ok
}
func within(e, b float64) bool { return e <= b }
func eps[T Float]() float64    { return float64(epsilon[T]()) }
func closeTo[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

func fixtureFile[T Float]() string {
	if is32[T]() {
		return "../tests/fixtures/values_f32.tsv"
	}
	return "../tests/fixtures/values.tsv"
}
func readTable(file string) *fixture.Table { return must(fixture.Read(file)) }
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
	body, _, _ := strings.Cut(v, "@")
	p := strings.Split(body, "/")
	d := make([]T, 0, len(p)-1)
	for _, s := range p[1:] {
		d = append(d, fromF64[T](num(s)))
	}
	return p[0], d
}

func steps(v string) uint32 {
	_, s, _ := strings.Cut(v, "@")
	return uint32(must(strconv.ParseUint(s, 10, 32)))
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
	switch {
	case strings.HasPrefix(want, "InvalidInput:"):
		return errors.As(got, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	case strings.HasPrefix(want, "OutOfRange:"):
		return errors.As(got, &out) && out.Name == strings.TrimPrefix(want, "OutOfRange:")
	default:
		return want == "NoValue" && errors.Is(got, ErrNoValue)
	}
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

// replay checks every row: O <= k eps scale; X adds |x-o|; P allows
// 2 max(current bound, previous bound) against monotonicity. No bound is widened.
// Groups use variant and original a2..a8 text. Errors match kind and input name.
func replay[T Float](t replayTester, file, function string, f func(string, []T) (T, error), visit ...func(string, []T, T, float64)) replayReport {
	table, r := readTable(file), replayReport{}
	failures, last := []string{}, make(map[string][2]float64)
	for _, row := range table.Rows {
		field := func(key string) string { return row[table.Col(key)] }
		if field("function") != function {
			continue
		}
		r.Rows++
		v, a := field("variant"), args[T](table, row)
		got, e := f(v, a)
		at := fmt.Sprintf("%s %s variant=%s args=%v got=%v error=%v", file, function, v, a, got, e)
		if field("error") != "-" {
			r.ErrorRows++
			failures = append(failures, failed(isError(field("error"), e), at+" expected "+field("error"))...)
			continue
		}
		if e != nil {
			failures = append(failures, at+" expected value")
			continue
		}
		for _, observe := range visit {
			observe(v, a, got, num(field("k")))
		}
		y, o, unit := float64(got), num(field("o")), eps[T]()*num(field("scale"))
		bound := num(field("k")) * unit
		if unit > 0 {
			r.Worst = math.Max(r.Worst, math.Abs(y-o)/unit)
		}
		failures = append(failures, failed(within(math.Abs(y-o), bound), at+" route O")...)
		if x, ok := opt(field("x")); ok {
			r.XRows++
			failures = append(failures, failed(within(math.Abs(y-x), bound+math.Abs(x-o)), at+" route X")...)
		}
		failures = append(failures, monotonic(&r, last, field("mono"), v+"|"+strings.Join(row[3:10], " "), y, bound, at)...)
	}
	failures = append(failures, failed(r.Rows > 0, "no rows of "+function)...)
	finish(t, file, failures)
	return r
}

type failureRecorder struct{ message string }

func (r *failureRecorder) Errorf(format string, a ...any) { r.message = fmt.Sprintf(format, a...) }
func TestReplayRejectsWrongValues(t *testing.T) {
	r := &failureRecorder{}
	bad := func(v string, a []float64) (float64, error) {
		y, e := culvertCall[float64](0)(v, a)
		return y * (1 + 1e-6), e
	}
	replay(r, fixtureFile[float64](), "culvert_full_flow_loss", bad)
	require(t, strings.HasPrefix(r.message, "failed rows"), "wrong values accepted")
	r.message = ""
	replay(r, fixtureFile[float64](), "absent", bad)
	require(t, strings.Contains(r.message, "no rows"), "missing function accepted")
}

func TestReplayHelpers(t *testing.T) {
	nan := math.NaN()
	_, ok := opt("-")
	kind, d := section[float32]("trap/2/1.5@8")
	require(t, math.IsNaN(fmin(1.0, nan)) && fmax(nan, 2.0) == 2 && !within(nan, 1) && !ok && kind == "trap" && len(d) == 2 && steps("circ/1.2@64") == 64 && closeTo(1.0, 1+eps[float64](), 1), "helpers")
	require(t, abs(-2.0) == 2 && sqrt(float32(9)) == 3 && cbrt(8.0) == 2 && powf(2.0, 3) == 8 && asin(0.0) == 0 && tan(0.0) == 0 && hypot(3.0, 4) == 5 && fmax(3.0, 2) == 3 && fmin(1.0, 2) == 1 && !isFinite(math.Inf(1)), "math wrappers")
}

func failed(ok bool, at string) []string {
	if ok {
		return nil
	}
	return []string{at}
}

func monotonic(r *replayReport, last map[string][2]float64, mono, key string, y, bound float64, at string) []string {
	sign := map[string]float64{"up": 1, "down": -1}[mono]
	if sign == 0 {
		return nil
	}
	prev, ok := last[key]
	last[key] = [2]float64{y, bound}
	if !ok {
		return nil
	}
	r.MonoSteps++
	return failed(within(sign*(prev[0]-y), 2*math.Max(bound, prev[1])), at+" route P")
}
