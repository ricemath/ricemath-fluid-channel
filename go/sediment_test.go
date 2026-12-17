package fluidchannel

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func TestSedimentReplayF64(t *testing.T) { sedimentReplay[float64](t, 1e-13) }
func TestSedimentReplayF32(t *testing.T) { sedimentReplay[float32](t, 2e-5) }

// sedimentCall takes the table columns tau, theta_c, rho_s, rho, d, g, nu.
func sedimentCall[T Float](t *testing.T, name string, a [7]T) (T, error) {
	tau, tc, rs, r, d, g, nu := a[0], a[1], a[2], a[3], a[4], a[5], a[6]
	switch name {
	case "shields_parameter":
		return ShieldsParameter(tau, rs, r, d, g)
	case "critical_shear_stress":
		return CriticalShearStress(tc, rs, r, d, g)
	case "bedload_mpm":
		return BedloadMPM(tau, tc, rs, r, d, g)
	case "bedload_eb":
		return BedloadEB(tau, tc, rs, r, d, g, nu)
	}
	t.Fatalf("unknown function %s", name)
	return 0, nil
}

// sedimentReplay applies the Rust rule: relative error at most rel against tests/data/sediment.tsv.
func sedimentReplay[T Float](t *testing.T, rel float64) {
	data, err := os.ReadFile(repoPath(t, "tests/data/sediment.tsv"))
	require(t, err == nil, err)
	count := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
			continue
		}
		f := strings.Split(line, "\t")
		var a [7]T
		for i := range a {
			a[i] = fromF64[T](must(strconv.ParseFloat(f[i+1], 64)))
		}
		got, e := sedimentCall(t, f[0], a)
		require(t, e == nil, line, e)
		o := must(strconv.ParseFloat(f[8], 64))
		require(t, math.Abs(float64(got)-o) <= rel*math.Abs(o), line, got)
		count++
	}
	require(t, count == 24, "row count", count)
}

var sedimentBase = [7]float64{1, 0.047, 2650, 1000, 0.002, 9.81, 1e-6}

func TestSedimentNoTransport(t *testing.T) {
	a := sedimentBase
	a[0] = 0.4
	for _, name := range []string{"bedload_mpm", "bedload_eb"} {
		require(t, must(sedimentCall(t, name, a)) == 0, name)
	}
	a[1] = must(sedimentCall(t, "shields_parameter", a))
	require(t, must(sedimentCall(t, "bedload_mpm", a)) == 0, "at the critical value")
}

func TestSedimentErrors(t *testing.T) {
	for _, tc := range []struct {
		name   string
		column int
		bad    float64
		want   string
	}{
		{"shields_parameter", 0, -1, "shear_stress"},
		{"critical_shear_stress", 1, -0.1, "critical_shields"},
		{"bedload_mpm", 1, math.NaN(), "critical_shields"},
		{"shields_parameter", 2, 1000, "sediment_density"},
		{"shields_parameter", 3, 0, "water_density"},
		{"bedload_mpm", 4, math.Inf(1), "grain_diameter"},
		{"shields_parameter", 5, 0, "g"},
		{"bedload_eb", 6, 0, "viscosity"},
	} {
		a := sedimentBase
		a[tc.column] = tc.bad
		_, e := sedimentCall(t, tc.name, a)
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && invalid.Name == tc.want, tc.name, tc.want, e)
	}
	a := sedimentBase
	a[0] = 1e300
	_, e := sedimentCall(t, "bedload_mpm", a)
	require(t, errors.Is(e, ErrNoValue), e)
}
