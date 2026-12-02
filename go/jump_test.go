package fluidchannel

import "testing"

// Given oracle tables, when both float types run, then values and error fields agree.
func TestSequentDepthJumpHeadLossReplayF64(t *testing.T) { jumpReplay[float64](t) }
func TestSequentDepthJumpHeadLossReplayF32(t *testing.T) { jumpReplay[float32](t) }
func jumpReplay[T Float](t *testing.T) {
	total := 0
	total += replaySection(t, fixtureFile[T](), "specific_force", func(s Section[T], a []T) (T, error) { return SpecificForce(s, a[0], a[1], a[2]) })
	total += replaySection(t, fixtureFile[T](), "sequent_depth", func(s Section[T], a []T) (T, error) { return SequentDepth(s, a[0], a[1], a[2]) })
	total += replaySection(t, fixtureFile[T](), "jump_head_loss", func(s Section[T], a []T) (T, error) { return JumpHeadLoss(s, a[0], a[1], a[2]) })
	require(t, total == 311, "replay row count", total)
}
