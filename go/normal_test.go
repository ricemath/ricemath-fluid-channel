package fluidchannel

import "testing"

// Given oracle tables, when both float types run, then values and error fields agree.
func TestNormalDepthChezyNormalDepthReplayF64(t *testing.T) { normalReplay[float64](t) }
func TestNormalDepthChezyNormalDepthReplayF32(t *testing.T) { normalReplay[float32](t) }
func normalReplay[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name, file string
		call       func(Section[T], []T) (T, error)
	}{
		{"normal_depth", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return NormalDepth(s, a[0], a[1], a[2], a[3]) }},
		{"chezy_normal_depth", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return ChezyNormalDepth(s, a[0], a[1], a[2]) }},
	} {
		total += replaySection(t, tc.file, tc.name, tc.call)
	}
	require(t, total == 162, "replay row count", total)
}

// normalDischarge uses the independent power-law forms of the Rust property tests.
