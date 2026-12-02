package fluidchannel

import "testing"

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
