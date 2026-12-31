# Guide index: convolution, correlation and deconvolution in Rust

This index lists every how-to page of `ricemath-conv` and maps common questions to the page that answers them.

## What you can compute

- [Convolve and correlate signals](convolve-and-correlate-signals.md): linear convolution and correlation with direct sums, FFT, overlap-add or automatic choice, in `full`, `same` and `valid` modes.
- [Convolve and correlate periodic signals](convolve-and-correlate-periodic-signals.md): circular (cyclic) convolution and correlation with a zero-padded kernel.
- [Stream convolution with overlap-save](stream-convolution-with-overlap-save.md): filter a signal block by block with caller-owned history and scratch.
- [Recover a signal with Wiener deconvolution](recover-signal-with-wiener-deconvolution.md): undo a circular blur with a constant signal-to-noise ratio.
- [Choose a convolution method and size buffers](choose-convolution-method-and-size-buffers.md): the cost model and the checked length helpers.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): the `_u` calls with one standard deviation for each input; `std_dev` 0 is an exact number.

## Which function do I need?

| Question or synonym | Page |
|---|---|
| Smooth, filter or blur a signal; FIR filter; moving average | [Convolve and correlate signals](convolve-and-correlate-signals.md) |
| Cross-correlation; matched filter; find a pattern in a signal | [Convolve and correlate signals](convolve-and-correlate-signals.md) |
| `full`, `same`, `valid` output length (as in SciPy `signal.convolve`) | [Convolve and correlate signals](convolve-and-correlate-signals.md) |
| FFT convolution; `fftconvolve`; `oaconvolve`; overlap-add | [Convolve and correlate signals](convolve-and-correlate-signals.md) |
| Circular, cyclic or periodic convolution | [Convolve and correlate periodic signals](convolve-and-correlate-periodic-signals.md) |
| Filter a long or endless signal in blocks; overlap-save | [Stream convolution with overlap-save](stream-convolution-with-overlap-save.md) |
| Deblur; inverse filter; Wiener filter; deconvolution | [Recover a signal with Wiener deconvolution](recover-signal-with-wiener-deconvolution.md) |
| Which method is fastest (modelled cost); direct or FFT | [Choose a convolution method and size buffers](choose-convolution-method-and-size-buffers.md) |
| How big must my scratch or output buffer be | [Choose a convolution method and size buffers](choose-convolution-method-and-size-buffers.md) |
| Error bars; standard deviation; propagation of uncertainty; `_u` functions | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |

## Pages still to write

None. Every task group of the [README](../../README.md) has a page.
