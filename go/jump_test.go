package fluidchannel

import "testing"

// Given oracle tables, when both float types run, then values and error fields agree.
func TestSequentDepthJumpHeadLossReplayF64(t *testing.T) { jumpReplay[float64](t) }
func TestSequentDepthJumpHeadLossReplayF32(t *testing.T) { jumpReplay[float32](t) }
func jumpReplay[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name, file string
		call       func(Section[T], []T) (T, error)
	}{
		{"specific_force", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return SpecificForce(s, a[0], a[1], a[2]) }},
		{"sequent_depth", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return SequentDepth(s, a[0], a[1], a[2]) }},
		{"jump_head_loss", fixtureFile[T](), func(s Section[T], a []T) (T, error) { return JumpHeadLoss(s, a[0], a[1], a[2]) }},
	} {
		total += replaySection(t, tc.file, tc.name, tc.call)
	}
	require(t, total == 311, "replay row count", total)
}
