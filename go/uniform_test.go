package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

// Given both oracle types, when the 13 ports run, then O, X, P and error fields match.
func TestManningDischargeChezyDischargeCriticalSlopeManningRoughnessChezyCoefficientMeanBoundaryShearStressRectangularWeirDischargeBroadCrestedWeirDischargeReplay(t *testing.T) {
	uniformWeirReplay[float64](t)
	uniformWeirReplay[float32](t)
}

func uniformWeirReplay[T Float](t *testing.T) {
	ports := rustGoFunctions[T]()
	for _, c := range []struct {
		name, data          string
		rows, errors, xrows int
	}{
		{"manning_discharge", "", 131, 26, 0},
		{"chezy_discharge", "", 127, 22, 0},
		{"critical_slope", "", 55, 27, 0},
		{"manning_roughness", "uniform_inverse", 37, 29, 8},
		{"chezy_coefficient", "uniform_inverse", 33, 25, 8},
		{"mean_boundary_shear_stress", "uniform_inverse", 37, 28, 9},
		{"rectangular_weir_discharge", "", 25, 15, 0},
		{"v_notch_weir_discharge", "", 32, 16, 0},
		{"broad_crested_weir_discharge", "", 25, 15, 0},
		{"rectangular_weir_head", "", 23, 15, 0},
		{"trapezoidal_weir_discharge", "weir_heads", 11, 3, 8},
		{"trapezoidal_weir_head", "weir_heads", 11, 3, 8},
		{"v_notch_weir_head", "weir_heads", 11, 3, 8},
	} {
		file := fixtureFile[T]()
		if c.data != "" {
			file = repoPath(t, "tests/data/"+c.data+choose(is32[T](), "_f32", "")+".tsv")
		}
		r := replay(t, file, c.name, func(v string, a []T) (T, error) {
			switch f := ports[c.name].(type) {
			case func(Section[T], T, T, T, T) (T, error):
				return f(fixtureSection[T](v), a[0], a[1], a[2], a[3])
			case func(Section[T], T, T, T) (T, error):
				return f(fixtureSection[T](v), a[0], a[1], a[2])
			case func(T, T, T, T) (T, error):
				return f(a[0], a[1], a[2], a[3])
			case func(T, T, T, T, T) (T, error):
				return f(a[0], a[1], a[2], a[3], a[4])
			default:
				t.Fatalf("missing replay adapter for %s", c.name)
				return 0, nil
			}
		}, func(v string, a []T, y T, k float64) {
			switch c.name {
			case "manning_roughness":
				require(t, closeTo(must(ManningDischarge(fixtureSection[T](v), a[0], y, a[2], a[3])), a[1], 64), "Manning inverse", v, a)
			case "chezy_coefficient":
				require(t, closeTo(must(ChezyDischarge(fixtureSection[T](v), a[0], y, a[2])), a[1], 64), "Chezy inverse", v, a)
			case "mean_boundary_shear_stress":
				for j := 1; j < 4; j++ {
					doubled := append([]T(nil), a...)
					doubled[j] *= 2
					twice := must(MeanBoundaryShearStress(fixtureSection[T](v), doubled[0], doubled[1], doubled[2], doubled[3]))
					require(t, closeTo(twice, 2*y, 2*k), "shear scaling", v, a, j)
				}
			}
		})
		t.Logf("%s %s: %+v", file, c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.errors && (c.data == "" || r.XRows == c.xrows), "replay counts", c.name, r)
	}
}

// Given several invalid inputs, when Manning runs, then errors.As exposes the first Rust field.
func TestManningDischargeValidationOrder(t *testing.T) {
	for _, c := range []struct {
		s              Section[float64]
		y, n, slope, k float64
		name           string
	}{
		{NewSectionRectangular(-1.0), math.NaN(), 0, -1, 0, "width"},
		{NewSectionCircular(1.2), 1.3, 0, -1, 0, "depth"},
		{NewSectionRectangular(3.0), 0, 0, -1, 0, "depth"},
		{NewSectionRectangular(3.0), 1, 0, -1, 0, "n"},
		{NewSectionRectangular(3.0), 1, 1, -1, 0, "slope"},
		{NewSectionRectangular(3.0), 1, 1, 0, 0, "k"},
		{NewSectionRectangular(3.0), 1, 1, 0, math.NaN(), "k"},
	} {
		_, err := ManningDischarge(c.s, c.y, c.n, c.slope, c.k)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, "validation order", c.name, err)
	}
	_, err := ChezyDischarge(NewSectionRectangular(3.0), 0.5, 50, -1e-3)
	require(t, isError("InvalidInput:slope", err), "Chezy slope")
}
