package fluidchannel

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func TestCulvertReplayF64(t *testing.T) { culvertReplay[float64](t) }
func TestCulvertReplayF32(t *testing.T) { culvertReplay[float32](t) }
func culvertReplay[T Float](t *testing.T) {
	for i, name := range []string{"culvert_full_flow_loss", "culvert_outlet_control_headwater", "culvert_full_flow_discharge", "culvert_outlet_control_discharge"} {
		file := fixtureFile[T]()
		if i >= 2 {
			file = strings.Replace(file, "fixtures/values", "data/culvert_inverse", 1)
		}
		r := replay(t, file, name, culvertCall[T](i), func(v string, a []T, q T, k float64) {
			if i < 2 {
				return
			}
			c := Culvert[T]{barrel[T](v), a[1], a[2], a[3]}
			loss := must(CulvertFullFlowLoss(c, q, a[4], a[5]))
			head := loss
			if i == 3 {
				head = must(CulvertOutletControlHeadwater(c, q, a[4], a[5], a[6], a[7]))
			}
			bound := 8 * k * eps[T]() * (math.Abs(float64(loss)) + math.Abs(float64(head)))
			require(t, within(math.Abs(float64(head)-float64(a[0])), bound), "round trip", a)
			require(t, i != 2 || a[0] != 0 || q == 0, "zero loss")
			if i == 3 {
				a[0]++
				require(t, must(culvertCall[T](i)(v, a)) > q, "headwater monotonicity")
			}
		})
		t.Logf("%s %s: %+v", file, name, r)
		counts := [4][2]int{{48, 24}, {78, 30}, {12, 4}, {12, 4}}
		require(t, r.Rows == counts[i][0] && r.ErrorRows == counts[i][1] && (i < 2 || r.XRows == 8), "replay counts", r)
	}
}

func culvertCall[T Float](i int) func(string, []T) (T, error) {
	return func(v string, a []T) (T, error) {
		c := Culvert[T]{barrel[T](v), a[1], a[2], a[3]}
		if i%2 == 0 {
			return []func(Culvert[T], T, T, T) (T, error){CulvertFullFlowLoss[T], CulvertFullFlowDischarge[T]}[i/2](c, a[0], a[4], a[5])
		}
		return []func(Culvert[T], T, T, T, T, T) (T, error){CulvertOutletControlHeadwater[T], CulvertOutletControlDischarge[T]}[i/2](c, a[0], a[4], a[5], a[6], a[7])
	}
}

func TestCulvertProperties(t *testing.T) {
	for _, v := range []string{fmt.Sprintf("circ/%g", float64(float32(1.2))), "box/2/1.5"} {
		b := barrel[float64](v)
		lossAt := func(l, q float64) float64 {
			return must(CulvertFullFlowLoss(Culvert[float64]{b, l, 0.013, 0.5}, q, 1, 9.80665))
		}
		for _, pair := range [][4]float64{{0, .5, 0, 1}, {0, 1, 0, 5}, {30, .5, 30, 1}, {30, 1, 30, 5}, {100, .5, 100, 1}, {100, 1, 100, 5}, {0, .5, 30, .5}, {30, .5, 100, .5}, {0, 1, 30, 1}, {30, 1, 100, 1}, {0, 5, 30, 5}, {30, 5, 100, 5}} {
			require(t, lossAt(pair[0], pair[1]) < lossAt(pair[2], pair[3]), "discharge/length monotonicity", pair)
		}
		area := 2.0 * 1.5
		if b.Kind == BarrelCircular {
			area = math.Pi * 0.25 * (b.Diameter * b.Diameter)
		}
		want := 1.5 * (1 / area) * (1 / area) / (2 * 9.80665)
		require(t, within(math.Abs(lossAt(0, 1)-want), 1e-14*want) && math.Float64bits(lossAt(30, 0)) == 0, "entrance, exit, zero discharge")
		c := Culvert[float64]{b, 30, 0.013, 0.5}
		flat := must(CulvertOutletControlHeadwater(c, 1, 1, 9.80665, 1, 0))
		sloped := must(CulvertOutletControlHeadwater(c, 1, 1, 9.80665, 1, 0.01))
		require(t, within(math.Abs(flat-sloped-0.3), 1e-12), "slope")
		a := []float32{1, 30, 0.013, 0.5, 1, 9.80665, 1, 0.01}
		wide := make([]float64, len(a))
		for j, x := range a {
			wide[j] = float64(x)
		}
		for i := range 2 {
			y, z := must(culvertCall[float32](i)(v, a)), must(culvertCall[float64](i)(v, wide))
			require(t, within(math.Abs(float64(y)-z), 16*eps[float32]()*math.Abs(z)), y, z)
		}
	}
	for _, c := range []Culvert[float64]{{NewBarrelBox(2.0, 0.0), 30, 0.013, 0.5}, {NewBarrelBox(2.0, 1.5), -1, 0.013, 0.5}} {
		_, e := CulvertFullFlowLoss(c, 1, 1, 9.80665)
		require(t, isError("InvalidInput:rise", e) || isError("InvalidInput:length", e), e)
	}
}

func require(t *testing.T, ok bool, values ...any) {
	t.Helper()
	if !ok {
		t.Fatal(values...)
	}
}
