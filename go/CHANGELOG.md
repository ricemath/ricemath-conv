# Changelog

All notable changes to this module are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`, for example `go/v0.1.2`.

## [0.1.2]

- First Go release.
- It holds the functions of the Go package: length helpers (`OutputLen`, `FftLen`, `OaBlockLen` and others), convolution and correlation by direct sums, FFT and overlap-add, automatic method choice, circular convolution and correlation (including 2-D), batch and axis forms, overlap-save and direct FIR streams, and Wiener, Tikhonov GCV and Richardson–Lucy deconvolution.
- The package uses the Go standard library only.
- Go: ConvolveExact, ExactScratchLen, _u forms, StdDevs, ComplexVariance and AmplitudePhase.
