package fluidchannel

import (
	"math"
	"testing"
)

func TestUncertainCulvertGradientsMatchDifferences(t *testing.T) {
	for _, barrel := range []Barrel[float64]{NewBarrelCircular(1.2), NewBarrelBox(1.5, 1.0)} {
		mk := func(v []float64) Culvert[float64] {
			b := barrel
			if b.Kind == BarrelBox {
				b.Span, b.Rise = v[0], v[1]
			} else {
				b.Diameter = v[0]
			}
			return Culvert[float64]{b, v[2], v[3], v[4]}
		}
		base := []float64{1.2, 1.0, 30, 0.013, 0.5}
		if barrel.Kind == BarrelBox {
			base[0] = 1.5
		}
		fns := culvertTestFns()
		for k, f := range fns {
			all := append(append([]float64{}, base...), f.extra...)
			res := f.prop(mk(base), f.extra, make([]float64, len(all)))
			if res.Err != nil {
				t.Fatalf("fn %d: %v", k, res.Err)
			}
			for i := range all {
				h := 1e-6 * math.Abs(all[i])
				ev := func(d float64) float64 {
					x := append([]float64{}, all...)
					x[i] += d
					v, perr := f.plain(mk(x[:5]), x[5:])
					if perr != nil {
						t.Fatal(perr)
					}
					return v
				}
				want := (ev(h) - ev(-h)) / (2 * h)
				name := culNames(barrel, make([]string, len(f.extra)))[i]
				if name == "" {
					continue
				}
				if math.Abs(res.Gradient[i]-want) > 1e-5*math.Abs(want)+1e-9 {
					t.Errorf("kind %d fn %d slot %d: %g want %g", barrel.Kind, k, i, res.Gradient[i], want)
				}
			}
		}
	}
}

type culvertTestFn struct {
	extra []float64
	plain func(c Culvert[float64], x []float64) (float64, error)
	prop  func(c Culvert[float64], x, sd []float64) Result[float64]
}

func culvertTestFns() []culvertTestFn {
	fns := []culvertTestFn{
		{
			[]float64{2.0, 1, 9.81},
			func(c Culvert[float64], x []float64) (float64, error) {
				return CulvertFullFlowLoss(c, x[0], x[1], x[2])
			},
			func(c Culvert[float64], x, sd []float64) Result[float64] {
				return CulvertFullFlowLossPropagate(c, x[0], x[1], x[2], sd, nil)
			},
		},
		{
			[]float64{0.8, 1, 9.81},
			func(c Culvert[float64], x []float64) (float64, error) {
				return CulvertFullFlowDischarge(c, x[0], x[1], x[2])
			},
			func(c Culvert[float64], x, sd []float64) Result[float64] {
				return CulvertFullFlowDischargePropagate(c, x[0], x[1], x[2], sd, nil)
			},
		},
		{
			[]float64{2.0, 1, 9.81, 0.4, 0.01},
			func(c Culvert[float64], x []float64) (float64, error) {
				return CulvertOutletControlHeadwater(c, x[0], x[1], x[2], x[3], x[4])
			},
			func(c Culvert[float64], x, sd []float64) Result[float64] {
				return CulvertOutletControlHeadwaterPropagate(c, x[0], x[1], x[2], x[3], x[4], sd, nil)
			},
		},
		{
			[]float64{3.0, 1, 9.81, 0.4, 0.01},
			func(c Culvert[float64], x []float64) (float64, error) {
				return CulvertOutletControlDischarge(c, x[0], x[1], x[2], x[3], x[4])
			},
			func(c Culvert[float64], x, sd []float64) Result[float64] {
				return CulvertOutletControlDischargePropagate(c, x[0], x[1], x[2], x[3], x[4], sd, nil)
			},
		},
	}
	return fns
}
