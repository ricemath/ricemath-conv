// Package conv ports this repository's Rust crate ricemath-conv: one-dimensional
// convolution and correlation by direct sums, FFT, overlap-add and overlap-save,
// automatic method choice, circular convolution, and Wiener deconvolution.
// Samples have float32 or float64 components; lengths count samples, and the
// Wiener signal-to-noise ratio is dimensionless. Full, same and valid modes
// follow the Rust API, with caller-provided output and scratch buffers.
package conv

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.1"

// Float is a floating-point component type supported by convolution operations.
type Float interface{ ~float32 | ~float64 }
