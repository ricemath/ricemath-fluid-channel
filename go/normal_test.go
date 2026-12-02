package fluidchannel

import "testing"

// Given oracle tables, when both float types run, then values and error fields agree.
func TestNormalDepthChezyNormalDepthReplayF64(t *testing.T) { normalReplay[float64](t) }
func TestNormalDepthChezyNormalDepthReplayF32(t *testing.T) { normalReplay[float32](t) }
func normalReplay[T Float](t *testing.T) {
	total := 0
	total += replaySection(t, fixtureFile[T](), "normal_depth", func(s Section[T], a []T) (T, error) { return NormalDepth(s, a[0], a[1], a[2], a[3]) })
	total += replaySection(t, fixtureFile[T](), "chezy_normal_depth", func(s Section[T], a []T) (T, error) { return ChezyNormalDepth(s, a[0], a[1], a[2]) })
	require(t, total == 162, "replay row count", total)
}
