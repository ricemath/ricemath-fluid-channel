package fluidchannel

import (
	"math"
	"testing"
)

func TestUncertainSedimentGradientsMatchDifferences(t *testing.T) {
	cases := []struct {
		name  string
		v     []float64
		plain func(v []float64) (float64, error)
		prop  func(v, sd []float64) Result[float64]
	}{
		{
			"shields",
			[]float64{12, 2650, 1000, 0.002, 9.81},
			func(v []float64) (float64, error) { return ShieldsParameter(v[0], v[1], v[2], v[3], v[4]) },
			func(v, sd []float64) Result[float64] {
				return ShieldsParameterPropagate(v[0], v[1], v[2], v[3], v[4], sd, nil)
			},
		},
		{
			"critical",
			[]float64{0.047, 2650, 1000, 0.002, 9.81},
			func(v []float64) (float64, error) { return CriticalShearStress(v[0], v[1], v[2], v[3], v[4]) },
			func(v, sd []float64) Result[float64] {
				return CriticalShearStressPropagate(v[0], v[1], v[2], v[3], v[4], sd, nil)
			},
		},
		{
			"mpm",
			[]float64{25, 0.047, 2650, 1000, 0.002, 9.81},
			func(v []float64) (float64, error) { return BedloadMPM(v[0], v[1], v[2], v[3], v[4], v[5]) },
			func(v, sd []float64) Result[float64] {
				return BedloadMPMPropagate(v[0], v[1], v[2], v[3], v[4], v[5], sd, nil)
			},
		},
		{
			"eb",
			[]float64{25, 0.047, 2650, 1000, 0.002, 9.81, 1e-6},
			func(v []float64) (float64, error) { return BedloadEB(v[0], v[1], v[2], v[3], v[4], v[5], v[6]) },
			func(v, sd []float64) Result[float64] {
				return BedloadEBPropagate(v[0], v[1], v[2], v[3], v[4], v[5], v[6], sd, nil)
			},
		},
	}
	for _, c := range cases {
		sd := make([]float64, len(c.v))
		res := c.prop(c.v, sd)
		if res.Err != nil {
			t.Fatalf("%s: %v", c.name, res.Err)
		}
		for i := range c.v {
			h := 1e-6 * math.Abs(c.v[i])
			up, dn := append([]float64{}, c.v...), append([]float64{}, c.v...)
			up[i] += h
			dn[i] -= h
			a, perr := c.plain(up)
			if perr != nil {
				t.Fatal(perr)
			}
			b, perr := c.plain(dn)
			if perr != nil {
				t.Fatal(perr)
			}
			want := (a - b) / (2 * h)
			if math.Abs(res.Gradient[i]-want) > 1e-5*math.Abs(want)+1e-12 {
				t.Errorf("%s slot %d: %g want %g", c.name, i, res.Gradient[i], want)
			}
		}
	}
}

func TestUncertainParabolaGradientsMatchDifferences(t *testing.T) {
	plains := []func(c, y float64) (float64, error){
		ParabolaArea[float64], ParabolaTopWidth[float64], ParabolaWettedPerimeter[float64], ParabolaHydraulicRadius[float64],
	}
	props := []func(c, y float64, sd []float64, r [][]float64) Result[float64]{
		ParabolaAreaPropagate[float64], ParabolaTopWidthPropagate[float64],
		ParabolaWettedPerimeterPropagate[float64], ParabolaHydraulicRadiusPropagate[float64],
	}
	c, y := 1.5, 4.0
	for k := range plains {
		res := props[k](c, y, []float64{0, 0}, nil)
		h := 1e-6
		a, perr := plains[k](c+h, y)
		if perr != nil {
			t.Fatal(perr)
		}
		b, perr := plains[k](c-h, y)
		if perr != nil {
			t.Fatal(perr)
		}
		d, perr := plains[k](c, y+h)
		if perr != nil {
			t.Fatal(perr)
		}
		e, perr := plains[k](c, y-h)
		if perr != nil {
			t.Fatal(perr)
		}
		if math.Abs(res.Gradient[0]-(a-b)/(2*h)) > 1e-6 || math.Abs(res.Gradient[1]-(d-e)/(2*h)) > 1e-6 {
			t.Errorf("parabola %d: %v", k, res.Gradient)
		}
	}
	if r := ParabolaTopWidthU(Measured[float64]{1.5, 0.01}, Measured[float64]{0, 0.1}); r.Err == nil {
		t.Error("depth 0 with a deviation must be unavailable")
	}
}
