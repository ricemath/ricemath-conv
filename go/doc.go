// Package conv calculates one-dimensional convolution and correlation of
// sampled signals. It is a port of the Rust crate ricemath-conv.
//
// The package is pure Go. It uses the standard library only: it needs no cgo
// and no other module.
//
// # Operations
//
// Convolution and correlation run by direct sums, by FFT, by overlap-add and by
// overlap-save. [ConvolveAuto] and [CorrelateAuto] choose the method. The
// package also has circular convolution and correlation (including 2-D),
// batch and axis forms, and Wiener, Tikhonov and Richardson–Lucy
// deconvolution. Full, same and valid modes follow the Rust API.
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. [Real] and [Complex] are the
// sample types, and [Sample] is the set of operations on them. A function infers
// its sample types from its slices. The caller owns all output, scratch and
// history buffers. Use the length helpers, such as [OutputLen], to size them.
// All lengths count samples.
//
// # Errors
//
// A function that can fail returns an error as its last result. The error is
// an [*InvalidInputError] or a [*NoValueError]. Test the kind with
// errors.Is and [ErrInvalidInput] or [ErrNoValue]. Read the fields with
// errors.As. A successful call returns a nil error.
//
// # Examples
//
// The Example functions of this package show how to call it. The README of the
// module and docs/go.md in the repository have more.
package conv
