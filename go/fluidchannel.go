package fluidchannel

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.1"

// Float admits both floating-point widths and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
