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

func num(s string) float64 {
	v, e := strconv.ParseFloat(s, 64)
	if e != nil {
		panic(e)
	}
	return v
}

func opt(s string) (float64, bool) {
	if s == "-" {
		return 0, false
	}
	return num(s), true
}
func within(e, bound float64) bool { return e <= bound }
func eps[T Float]() float64        { return float64(epsilon[T]()) }
func closeTo[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

func finish(t interface{ Errorf(string, ...any) }, file string, failures []string) {
	if len(failures) != 0 {
		t.Errorf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

func fixtureFile[T Float]() string {
	if is32[T]() {
		return "../tests/fixtures/values_f32.tsv"
	}
	return "../tests/fixtures/values.tsv"
}

func readTable(t *testing.T, file string) *fixture.Table {
	t.Helper()
	table, e := fixture.Read(file)
	require(t, !(e != nil), e)
	return table
}

func args[T Float](table *fixture.Table, row []string) []T {
	a := make([]T, 0, 8)
	for _, key := range []string{"a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"} {
		if x, ok := opt(row[table.Col(key)]); ok {
			a = append(a, fromF64[T](x))
		}
	}
	return a
}

// section parses the shape and dimensions without requiring the later geometry API.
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
	_, s, ok := strings.Cut(v, "@")
	if !ok {
		panic("no @: " + v)
	}
	n, e := strconv.ParseUint(s, 10, 32)
	if e != nil {
		panic(e)
	}
	return uint32(n)
}

func barrel[T Float](v string) Barrel[T] {
	kind, d := section[T](v)
	if kind == "circ" && len(d) == 1 {
		return NewBarrelCircular(d[0])
	}
	if kind == "box" && len(d) == 2 {
		return NewBarrelBox(d[0], d[1])
	}
	panic("not a barrel: " + v)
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
type replayState struct {
	report   replayReport
	failures []string
	last     map[string][2]float64
}

// valueRow uses O: k eps scale; X adds |x-o|; P permits 2 max(current, previous)
// bounds against the named direction, grouped by variant and the original a2..a8 text.
func valueRow[T Float](s *replayState, table *fixture.Table, row []string, at string, y float64) {
	field := func(key string) string { return row[table.Col(key)] }
	o, unit := num(field("o")), eps[T]()*num(field("scale"))
	bound := num(field("k")) * unit
	if unit > 0 {
		s.report.Worst = math.Max(s.report.Worst, math.Abs(y-o)/unit)
	}
	check := func(ok bool, route string) {
		if !ok {
			s.failures = append(s.failures, fmt.Sprintf("%s route %s: got %g oracle %g bound %g", at, route, y, o, bound))
		}
	}
	check(within(math.Abs(y-o), bound), "O")
	if x, ok := opt(field("x")); ok {
		s.report.XRows++
		check(within(math.Abs(y-x), bound+math.Abs(x-o)), "X")
	}
	mono := field("mono")
	if mono != "up" && mono != "down" {
		return
	}
	key := field("variant") + "|" + strings.Join(row[3:10], " ")
	if prev, ok := s.last[key]; ok {
		s.report.MonoSteps++
		delta := prev[0] - y
		if mono == "down" {
			delta = y - prev[0]
		}
		check(within(delta, 2*math.Max(bound, prev[1])), "P")
	}
	s.last[key] = [2]float64{y, bound}
}

// replay collects every failure, including wrong error kinds and argument names,
// and rejects missing functions. The callback receives variant and present arguments.
func replay[T Float](t *testing.T, file, function string, f func(string, []T) (T, error)) replayReport {
	t.Helper()
	s := collectReplay(t, file, function, f)
	finish(t, file, s.failures)
	t.Logf("%s %s: %+v", file, function, s.report)
	return s.report
}

func collectReplay[T Float](t *testing.T, file, function string, f func(string, []T) (T, error)) replayState {
	table := readTable(t, file)
	s := replayState{last: make(map[string][2]float64)}
	for _, row := range table.Rows {
		if row[table.Col("function")] != function {
			continue
		}
		s.report.Rows++
		v, a := row[table.Col("variant")], args[T](table, row)
		at := fmt.Sprintf("%s %s variant=%s args=%v", file, function, v, a)
		y, e := f(v, a)
		want := row[table.Col("error")]
		switch {
		case want != "-":
			s.report.ErrorRows++
			if !isError(want, e) {
				s.failures = append(s.failures, fmt.Sprintf("%s expected %s got %v", at, want, e))
			}
		case e != nil:
			s.failures = append(s.failures, fmt.Sprintf("%s expected value got %v", at, e))
		default:
			valueRow[T](&s, table, row, at, float64(y))
		}
	}
	if s.report.Rows == 0 {
		s.failures = append(s.failures, "no rows of "+function)
	}
	return s
}

type failureRecorder struct{ message string }

func (r *failureRecorder) Errorf(format string, a ...any) { r.message = fmt.Sprintf(format, a...) }
func TestReplayRejectsWrongValues(t *testing.T) {
	bad := func(v string, a []float64) (float64, error) {
		y, e := culvertCall[float64](0)(v, a)
		return y * (1 + 1e-6), e
	}
	s := collectReplay(t, fixtureFile[float64](), "culvert_full_flow_loss", bad)
	r := &failureRecorder{}
	finish(r, "guard", s.failures)
	require(t, !(!strings.HasPrefix(r.message, "failed rows")), "replay accepted wrong values")
	absent := collectReplay(t, fixtureFile[float64](), "absent", bad)
	require(t, !(len(absent.failures) == 0), "accepted missing function")
}

func TestReplayFloatHelpers(t *testing.T) {
	nan := math.NaN()
	require(t, !(!math.IsNaN(fmin(1.0, nan)) || fmax(nan, 2.0) != 2 || within(nan, 1)), "NaN rules")
	_, ok := opt("-")
	kind, dims := section[float32]("trap/2/1.5@8")
	require(t, !(ok || kind != "trap" || len(dims) != 2 || steps("circ/1.2@64") != 64 || !closeTo(1.0, 1+eps[float64](), 1)), "small helpers")
}

func TestReplayMathWrappers(t *testing.T) {
	require(t, abs(-2.0) == 2 && sqrt(float32(9)) == 3 && cbrt(8.0) == 2 && powf(2.0, 3) == 8 && asin(0.0) == 0 && tan(0.0) == 0 && hypot(3.0, 4) == 5, "math wrappers")
	require(t, fmax(3.0, 2) == 3 && fmin(1.0, 2) == 1 && !isFinite(math.Inf(1)) && !isFinite(math.NaN()), "comparison wrappers")
}
