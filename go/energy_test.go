package fluidchannel

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Given oracle tables, when both float types run, then values and error fields agree.
func TestAlternateDepthEnergyDischargeMinimumSpecificEnergyMaxDischargeAtEnergyReplay(t *testing.T) {
	energyReplay[float64](t)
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
		{"minimum_specific_energy", "tests/data/energy_curve" + choose(is32[T](), "_f32", "") + ".tsv", func(s Section[T], a []T) (T, error) { return MinimumSpecificEnergy(s, a[0], a[1]) }},
		{"energy_discharge", "tests/data/energy_curve" + choose(is32[T](), "_f32", "") + ".tsv", func(s Section[T], a []T) (T, error) { return EnergyDischarge(s, a[0], a[1], a[2]) }},
		{"max_discharge_at_energy", "tests/data/energy_curve" + choose(is32[T](), "_f32", "") + ".tsv", func(s Section[T], a []T) (T, error) { return MaxDischargeAtEnergy(s, a[0], a[1]) }},
	} {
		total += replaySection(t, tc.file, tc.name, tc.call)
	}
	require(t, total == 305, "replay row count", total)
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

func replaySection[T Float](t *testing.T, file, name string, call func(Section[T], []T) (T, error)) int {
	if strings.HasPrefix(file, "tests/") {
		file = repoPath(t, file)
	}
	r := replay(t, file, name, func(v string, a []T) (T, error) { return call(fixtureSection[T](v), a) })
	t.Logf("%s %s: %+v", file, name, r)
	return r.Rows
}

func TestMaxDischargeAtEnergyRectangleClosedForm(t *testing.T) {
	for _, e := range []float64{0.1, 1, 7.5} {
		q := must(MaxDischargeAtEnergy(NewSectionRectangular(3.0), e, 9.80665))
		require(t, closeTo(q, 3*math.Sqrt(9.80665)*math.Pow(2*e/3, 1.5), 64), "rectangular maximum", e)
	}
}
