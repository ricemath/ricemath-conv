package conv

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.2"

// Float is a floating-point component type supported by convolution operations.
type Float interface{ ~float32 | ~float64 }
