package fluidchannel

import (
	"math"
	"testing"
)

func testPipe[T Float](b Barrel[T], length T) Culvert[T] {
	return Culvert[T]{b, length, fromF64[T](0.013), fromF64[T](0.5)}
}
func TestCulvertReplayF64(t *testing.T) { culvertReplay[float64](t) }
func TestCulvertReplayF32(t *testing.T) { culvertReplay[float32](t) }
func culvertReplay[T Float](t *testing.T) {
	for i, name := range []string{"culvert_full_flow_loss", "culvert_outlet_control_headwater", "culvert_full_flow_discharge", "culvert_outlet_control_discharge"} {
		file := fixtureFile[T]()
		if i >= 2 {
			file = "../tests/data/culvert_inverse.tsv"
			if is32[T]() {
				file = "../tests/data/culvert_inverse_f32.tsv"
			}
		}
		r := replay(t, file, name, culvertCall[T](i))

		counts := [4][2]int{{48, 24}, {78, 30}, {12, 4}, {12, 4}}
		require(t, r.Rows == counts[i][0] && r.ErrorRows == counts[i][1], "replay counts", r)

		if i >= 2 {
			inverseProperties[T](t, file, name, i)
		}
	}
}

func culvertCall[T Float](i int) func(string, []T) (T, error) {
	return func(v string, a []T) (T, error) {
		c := Culvert[T]{barrel[T](v), a[1], a[2], a[3]}
		switch i {
		case 0:
			return CulvertFullFlowLoss(c, a[0], a[4], a[5])
		case 1:
			return CulvertOutletControlHeadwater(c, a[0], a[4], a[5], a[6], a[7])
		case 2:
			return CulvertFullFlowDischarge(c, a[0], a[4], a[5])
		default:
			return CulvertOutletControlDischarge(c, a[0], a[4], a[5], a[6], a[7])
		}
	}
}

func inverseProperties[T Float](t *testing.T, file, name string, i int) {
	table := readTable(t, file)
	for _, row := range table.Rows {
		if row[table.Col("function")] != name || row[table.Col("error")] != "-" {
			continue
		}
		a := args[T](table, row)
		v := row[table.Col("variant")]
		c := Culvert[T]{barrel[T](v), a[1], a[2], a[3]}
		q, err := culvertCall[T](i)(v, a)
		require(t, err == nil, "unexpected error", err)
		loss, err := CulvertFullFlowLoss(c, q, a[4], a[5])
		require(t, err == nil, "unexpected error", err)
		head := loss
		if i == 3 {
			head, err = CulvertOutletControlHeadwater(c, q, a[4], a[5], a[6], a[7])
			require(t, err == nil, "unexpected error", err)
		}
		bound := 8 * num(row[table.Col("k")]) * eps[T]() * (math.Abs(float64(loss)) + math.Abs(float64(head)))
		require(t, within(math.Abs(float64(head)-float64(a[0])), bound), "round trip", row)
		require(t, !(i == 2 && a[0] == 0 && q != 0), "zero loss")
		if i == 3 {
			a[0]++
			more, e := culvertCall[T](i)(v, a)
			require(t, !(e != nil || more <= q), "headwater monotonicity", e)
		}
	}
}

func TestCulvertProperties(t *testing.T) {
	for _, b := range []Barrel[float64]{NewBarrelCircular(1.2), NewBarrelBox(2.0, 1.5)} {
		lossAt := func(l, q float64) float64 {
			y, e := CulvertFullFlowLoss(testPipe(b, l), q, 1, 9.80665)
			require(t, e == nil, "unexpected error", e)
			return y
		}
		for _, l := range []float64{0, 30, 100} {
			require(t, !(!(lossAt(l, 0.5) < lossAt(l, 1) && lossAt(l, 1) < lossAt(l, 5))), "discharge monotonicity")
		}
		for _, q := range []float64{0.5, 1, 5} {
			require(t, !(!(lossAt(0, q) < lossAt(30, q) && lossAt(30, q) < lossAt(100, q))), "length monotonicity")
		}
		area, _ := barrelGeometry(b)
		want := 1.5 * (1 / area) * (1 / area) / (2 * 9.80665)
		require(t, !(math.Abs(lossAt(0, 1)-want) > 1e-14*want), "entrance and exit")
		c := testPipe(b, 30)
		flat, e := CulvertOutletControlHeadwater(c, 1, 1, 9.80665, 1, 0)
		require(t, e == nil, "unexpected error", e)
		sloped, e := CulvertOutletControlHeadwater(c, 1, 1, 9.80665, 1, 0.01)
		require(t, !(e != nil || math.Abs(flat-sloped-0.3) > 1e-12), "slope", e)
		require(t, !(math.Float64bits(lossAt(30, 0)) != 0), "zero discharge")
	}
	for _, c := range []Culvert[float64]{testPipe(NewBarrelBox(2.0, 0.0), 30), testPipe(NewBarrelBox(2.0, 1.5), -1)} {
		_, e := CulvertFullFlowLoss(c, 1, 1, 9.80665)
		require(t, !(!isError("InvalidInput:rise", e) && !isError("InvalidInput:length", e)), e)
	}
}

func TestCulvertF32AgreesWithF64(t *testing.T) {
	for _, b := range []Barrel[float32]{NewBarrelCircular(float32(1.2)), NewBarrelBox(float32(2), float32(1.5))} {
		c := testPipe(b, 30)
		wide := Culvert[float64]{Barrel[float64]{b.Kind, float64(b.Diameter), float64(b.Span), float64(b.Rise)}, float64(c.Length), float64(c.N), float64(c.EntranceLoss)}
		for i := 0; i < 2; i++ {
			q, g, slope := float32(1), float32(9.80665), float32(0.01)
			y, e := CulvertFullFlowLoss(c, q, 1, g)
			z, f := CulvertFullFlowLoss(wide, float64(q), 1, float64(g))
			if i == 1 {
				y, e = CulvertOutletControlHeadwater(c, q, 1, g, 1, slope)
				z, f = CulvertOutletControlHeadwater(wide, float64(q), 1, float64(g), 1, float64(slope))
			}
			require(t, !(e != nil || f != nil || !within(math.Abs(float64(y)-z), 16*eps[float32]()*math.Abs(z))), y, z, e, f)
		}
	}
}

func require(t *testing.T, ok bool, message string, values ...any) {
	t.Helper()
	if !ok {
		t.Fatal(message, values)
	}
}
