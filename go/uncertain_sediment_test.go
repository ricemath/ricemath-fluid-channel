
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
		a, _ := plains[k](c+h, y)
		b, _ := plains[k](c-h, y)
		d, _ := plains[k](c, y+h)
		e, _ := plains[k](c, y-h)
		if math.Abs(res.Gradient[0]-(a-b)/(2*h)) > 1e-6 || math.Abs(res.Gradient[1]-(d-e)/(2*h)) > 1e-6 {
			t.Errorf("parabola %d: %v", k, res.Gradient)
		}
	}
	if r := ParabolaAreaU(Measured[float64]{1.5, 0.01}, Measured[float64]{0, 0.1}); r.Err == nil {
		t.Error("depth 0 with a deviation must be unavailable")
	}
}
