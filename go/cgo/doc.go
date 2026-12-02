// Package fluidchannelcgo calls Rust through its C API with pure Go Section, Culvert and error types.
// It needs cgo, a C compiler and target/release/libricemath_fluid_channel_capi.a, built first with cargo build --release -p ricemath-fluid-channel-capi.
// Unsuffixed calls use float64; F32 calls use float32. Pure Go fluidchannel is the default.
// Pure Go only: CulvertFullFlowDischarge, CulvertOutletControlDischarge, ManningRoughness, ChezyCoefficient, MeanBoundaryShearStress, StandardStepProfile,
// MinimumSpecificEnergy, EnergyDischarge, MaxDischargeAtEnergy, ProfileClass, TrapezoidalWeirDischarge, TrapezoidalWeirHead and VNotchWeirHead.
package fluidchannelcgo
