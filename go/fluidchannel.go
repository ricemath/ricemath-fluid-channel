// Package fluidchannel provides open-channel hydraulics for float32 and float64.
// It ports this repository's Rust crate ricemath-fluid-channel.
// Inputs in each call use one consistent set of units; gravity and Manning's
// unit factor (1 in SI, 1.486 in US customary units) are caller inputs.
// Depth is measured from the invert, side slopes are horizontal over vertical,
// and angles are in radians. Roughness and weir coefficients are caller inputs.
package fluidchannel

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.0"

// Float admits both floating-point widths and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
