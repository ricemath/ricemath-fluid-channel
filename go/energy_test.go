package fluidchannel

import (
	"errors"
	"math"
	"testing"
)

// Given oracle tables, when both float types run, then values and error fields agree.
func TestAlternateDepthEnergyDischargeMinimumSpecificEnergyMaxDischargeAtEnergyReplayF64(t *testing.T) {
	energyReplay[float64](t)
}

func TestAlternateDepthEnergyDischargeMinimumSpecificEnergyMaxDischargeAtEnergyReplayF32(t *testing.T) {
	energyReplay[float32](t)
}

func energyReplay[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name, file string
		call       func(Section[T], []T) (T, error)
	}{
		{"specific_energy", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return SpecificEnergy(s, a[0], a[1], a[2]) }},
		{"alternate_depth", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return AlternateDepth(s, a[0], a[1], a[2]) }},
		{"minimum_specific_energy", "../tests/data/energy_curve" + choose(is32[T](), "_f32", "") + ".tsv", func(s Section[T], a []T) (T, error) { return MinimumSpecificEnergy(s, a[0], a[1]) }},
		{"energy_discharge", "../tests/data/energy_curve" + choose(is32[T](), "_f32", "") + ".tsv", func(s Section[T], a []T) (T, error) { return EnergyDischarge(s, a[0], a[1], a[2]) }},
		{"max_discharge_at_energy", "../tests/data/energy_curve" + choose(is32[T](), "_f32", "") + ".tsv", func(s Section[T], a []T) (T, error) { return MaxDischargeAtEnergy(s, a[0], a[1]) }},
	} {
		r := replay(t, tc.file, tc.name, func(v string, a []T) (T, error) { return tc.call(fixtureSection[T](v), a) })
		t.Logf("%s %s: %+v", tc.file, tc.name, r)
		total += r.Rows
	}
	require(t, total == 305, "replay row count", total)
}

func energyVariants() []string { return []string{"rect/3", "trap/2/1.5", "tri/0.75", "circ/1.2"} }

func TestAlternateDepthPreservesEnergyAndRoundTrips(t *testing.T) {
	for _, v := range energyVariants() {
		s := fixtureSection[float64](v)
		for _, q := range []float64{0.1, 2} {
			yc := must(CriticalDepth(s, q, 9.80665))
			ec := must(SpecificEnergy(s, yc, q, 9.80665))
			require(t, ec < must(SpecificEnergy(s, 0.99*yc, q, 9.80665)) && ec < must(SpecificEnergy(s, 1.01*yc, q, 9.80665)), "energy minimum", v, q)
			upper := 2 * yc
			if s.Kind == SectionCircular {
				upper = math.Min(upper, 0.95*s.Diameter)
			}
			for _, y := range []float64{0.5 * yc, upper} {
				y2, err := AlternateDepth(s, y, q, 9.80665)
				if errors.Is(err, ErrNoValue) {
					require(t, s.Kind == SectionCircular, "missing alternate", v)
					continue
				}
				require(t, err == nil && (y-yc)*(y2-yc) < 0, "alternate branch", v, err)
				require(t, closeTo(must(SpecificEnergy(s, y2, q, 9.80665)), must(SpecificEnergy(s, y, q, 9.80665)), 5000), "equal energy", v)
				require(t, closeTo(must(AlternateDepth(s, y2, q, 9.80665)), y, 5e5), "alternate round trip", v)
			}
		}
	}
}

func TestAlternateDepthZeroDischargeAndCircularLimit(t *testing.T) {
	for _, v := range energyVariants() {
		s := fixtureSection[float64](v)
		for _, y := range []float64{0.1, 0.5, 1} {
			require(t, must(SpecificEnergy(s, y, 0, 9.80665)) == y, "zero discharge energy", v)
			_, err := AlternateDepth(s, y, 0, 9.80665)
			require(t, isError("InvalidInput:discharge", err), "zero discharge alternate", err)
		}
	}
	s := NewSectionCircular(1.2)
	require(t, must(SpecificEnergy(s, 1.2, 0.1, 9.80665)) < must(SpecificEnergy(s, 0.01, 0.1, 9.80665)), "circle energy limit")
	_, err := AlternateDepth(s, 0.01, 0.1, 9.80665)
	require(t, errors.Is(err, ErrNoValue), "circle alternate", err)
	r := NewSectionRectangular(float32(3))
	require(t, isFinite(must(SpecificEnergy(r, 1, 5e19, 9.80665))), "velocity form overflow")
	_, err = SpecificEnergy(r, 1e-4, 5e19, 9.80665)
	require(t, errors.Is(err, ErrNoValue), "nonfinite energy", err)
}

func TestMaxDischargeAtEnergyClosedFormAndMinimumSpecificEnergyInverse(t *testing.T) {
	for _, e := range []float64{0.1, 1, 7.5} {
		q := must(MaxDischargeAtEnergy(NewSectionRectangular(3.0), e, 9.80665))
		require(t, closeTo(q, 3*math.Sqrt(9.80665)*math.Pow(2*e/3, 1.5), 64), "rectangular maximum", e)
	}
	for _, v := range energyVariants() {
		s := fixtureSection[float64](v)
		for _, e := range []float64{0.3, 1} {
			q := must(MaxDischargeAtEnergy(s, e, 9.80665))
			require(t, closeTo(must(MinimumSpecificEnergy(s, q, 9.80665)), e, 256), "energy inverse", v, e)
		}
		q := must(MaxDischargeAtEnergy(s, 0.8, 9.80665))
		yc := must(CriticalDepth(s, q, 9.80665))
		require(t, closeTo(must(EnergyDischarge(s, yc, 0.8, 9.80665)), q, 256), "maximum at root", v)
		for _, m := range []float64{0.99, 1.01} {
			require(t, must(EnergyDischarge(s, yc*m, 0.8, 9.80665)) < q, "less off root", v)
		}
	}
	_, err := EnergyDischarge(NewSectionRectangular(3.0), 1, 0.5, 9.80665)
	require(t, isError("InvalidInput:energy", err), "energy below depth", err)
	require(t, must(EnergyDischarge(NewSectionRectangular(3.0), 1, 1, 9.80665)) == 0, "zero energy head")
}

// Given conflicting invalid inputs, when SpecificEnergy runs, then errors.As identifies the first Rust check.
func TestSpecificEnergyChecksInOrder(t *testing.T) {
	specificEnergyChecks[float64](t)
	specificEnergyChecks[float32](t)
}

func specificEnergyChecks[T Float](t *testing.T) {
	for _, tc := range []struct {
		s       Section[T]
		y, q, g T
		name    string
	}{
		{NewSectionRectangular(T(0)), 0, -1, 0, "width"},
		{NewSectionCircular(T(1)), 2, -1, 0, "depth"},
		{NewSectionRectangular(T(1)), 0, -1, 0, "depth"},
		{NewSectionRectangular(T(1)), 1, -1, 0, "discharge"},
		{NewSectionRectangular(T(1)), 1, fromF64[T](math.NaN()), 0, "discharge"},
		{NewSectionRectangular(T(1)), 1, 1, 0, "g"},
	} {
		_, err := SpecificEnergy(tc.s, tc.y, tc.q, tc.g)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == tc.name, "check order", tc, err)
	}
}

func widenSection(s Section[float32]) Section[float64] {
	return Section[float64]{Kind: s.Kind, Width: float64(s.Width), BottomWidth: float64(s.BottomWidth), SideSlope: float64(s.SideSlope), Diameter: float64(s.Diameter)}
}

func TestAlternateDepthF32AgreesWithF64AtSameInputs(t *testing.T) {
	for _, v := range energyVariants() {
		s := fixtureSection[float32](v)
		for _, q := range []float32{0.1, 2} {
			yc := must(CriticalDepth(s, q, float32(9.80665)))
			for _, y := range []float32{0.8 * yc, 1.1 * yc} {
				for _, f := range []struct {
					small func(Section[float32], float32, float32, float32) (float32, error)
					wide  func(Section[float64], float64, float64, float64) (float64, error)
				}{
					{SpecificEnergy[float32], SpecificEnergy[float64]}, {AlternateDepth[float32], AlternateDepth[float64]},
				} {
					a := must(f.small(s, y, q, 9.80665))
					b := must(f.wide(widenSection(s), float64(y), float64(q), float64(float32(9.80665))))
					require(t, abs(float64(a)-b) <= 64*eps[float32]()*abs(b), "float agreement", v, y)
				}
			}
		}
	}
}
