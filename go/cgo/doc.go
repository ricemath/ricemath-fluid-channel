// Package fluidchannelcgo calls Rust through the C API using pure Go Section and Culvert inputs.
// It requires cgo, a C compiler and target/release/libricemath_fluid_channel_capi.a,
// built first with cargo build --release -p ricemath-fluid-channel-capi.
// Unsuffixed calls use float64; F32 calls use float32. Errors use the pure Go types.
// Pure Go fluidchannel is the default. Its additional functions are CulvertFullFlowDischarge,
// CulvertOutletControlDischarge, ManningRoughness, ChezyCoefficient, MeanBoundaryShearStress,
// StandardStepProfile, MinimumSpecificEnergy, EnergyDischarge, MaxDischargeAtEnergy,
// ProfileClass, TrapezoidalWeirDischarge, TrapezoidalWeirHead and VNotchWeirHead.
package fluidchannelcgo
