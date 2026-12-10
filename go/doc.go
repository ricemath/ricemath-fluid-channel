// Package fluidchannel calculates open-channel hydraulics for float32 and float64.
//
// It is a port of the Rust crate ricemath-fluid-channel of the same repository.
// The package is pure Go. It uses the standard library only and needs no cgo.
//
// # Calculations
//
// The package has 40 functions. They cover section geometry, Manning and Chezy
// discharge, normal and critical depth, specific energy, gradually varied flow,
// the hydraulic jump, culvert losses and weir discharge and head.
// Inputs in each call use one consistent set of units. Gravity and Manning's
// unit factor (1 in SI, 1.486 in US customary units) are caller inputs.
// Depth is measured from the invert, side slopes are horizontal over vertical,
// and angles are in radians. Roughness and weir coefficients are caller inputs.
//
// # Types
//
// Each function is generic over [Float], which admits float32, float64 and types
// with those underlying types. Make sections with [NewSectionRectangular],
// [NewSectionTrapezoidal], [NewSectionTriangular] and [NewSectionCircular].
// Culverts use [Culvert] and [Barrel]. Profiles use [Reach] and [Profile].
//
// # Errors
//
// Each function returns a value and an error. The error is nil or one of four
// types: [InvalidInputError], [OutOfRangeError], [NoValueError] and
// [NoConvergenceError]. Test the category with errors.Is and the sentinels
// [ErrInvalidInput], [ErrOutOfRange], [ErrNoValue] and [ErrNoConvergence].
// Read the argument name and the reason with errors.As.
//
// # Examples
//
// The examples of this package are in example_test.go.
// The file docs/go.md of the repository lists every function.
package fluidchannel
