// Package fluidchannelcgo calls the Rust hydraulics library through its C API.
// It requires cgo, a C compiler, and target/release/libricemath_fluid_channel_capi.a
// built with cargo build --release -p ricemath-fluid-channel-capi before Go builds.
// Functions accept the pure Go package's Section and Culvert types; the step
// functions take scalar reach inputs. Unsuffixed functions use float64; F32
// functions use float32. Error types also come from the pure Go package.
// The pure Go fluidchannel package is the default and needs no C or Rust build.
// Functions without a C entry point remain available only in pure Go:
// CulvertFullFlowDischarge, CulvertOutletControlDischarge, ManningRoughness.
// ChezyCoefficient, MeanBoundaryShearStress, StandardStepProfile.
// MinimumSpecificEnergy, EnergyDischarge, MaxDischargeAtEnergy.
// ProfileClass, TrapezoidalWeirDischarge, TrapezoidalWeirHead.
// VNotchWeirHead.
// With cgo disabled, only this documentation file is built.
package fluidchannelcgo
