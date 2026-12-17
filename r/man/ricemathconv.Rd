\name{ricemathconv}
\docType{package}
\alias{ricemathconv}
\alias{conv_convolve}
\alias{conv_correlate}
\alias{conv_fftconvolve}
\alias{conv_fftcorrelate}
\alias{conv_oaconvolve}
\alias{conv_oacorrelate}
\alias{conv_convolve_auto}
\alias{conv_correlate_auto}
\alias{conv_circular_convolve}
\alias{conv_circular_correlate}
\alias{conv_circular_convolve_2d}
\alias{conv_circular_correlate_2d}
\alias{conv_convolve_batch}
\alias{conv_correlate_batch}
\alias{conv_convolve_axis}
\alias{conv_correlate_axis}
\alias{conv_overlap_save}
\alias{conv_direct_fir}
\alias{conv_wiener_deconvolve}
\alias{conv_wiener_deconvolve_nsr}
\alias{conv_tikhonov_gcv}
\alias{conv_richardson_lucy}
\alias{conv_method_cost}
\alias{conv_choose_method}
\alias{conv_output_len}
\alias{conv_fft_len}
\alias{conv_fft_scratch_len}
\alias{conv_oa_block_len}
\alias{conv_oa_scratch_len}
\alias{conv_stream_scratch_len}
\alias{conv_wiener_scratch_len}
\alias{conv_error_kind}
\alias{conv_error_kind_name}
\alias{conv_version}
\title{Convolution, correlation and deconvolution}
\description{
Calls the C library of ricemath-conv. A rejected input gives an error of class
ricemath_error with the fields field, reason, kind and code.
}
\usage{
conv_convolve(x, k, mode = "full", single = FALSE)
conv_correlate(x, k, mode = "full", single = FALSE)
conv_fftconvolve(x, k, mode = "full", single = FALSE)
conv_fftcorrelate(x, k, mode = "full", single = FALSE)
conv_oaconvolve(x, k, mode = "full", single = FALSE)
conv_oacorrelate(x, k, mode = "full", single = FALSE)
conv_convolve_auto(x, k, mode = "full", single = FALSE)
conv_correlate_auto(x, k, mode = "full", single = FALSE)
conv_circular_convolve(x, k, single = FALSE)
conv_circular_correlate(x, k, single = FALSE)
conv_circular_convolve_2d(x, k, single = FALSE)
conv_circular_correlate_2d(x, k, single = FALSE)
conv_convolve_batch(x, k, mode = "full", single = FALSE)
conv_correlate_batch(x, k, mode = "full", single = FALSE)
conv_convolve_axis(x, k, axis, mode = "full", single = FALSE)
conv_correlate_axis(x, k, axis, mode = "full", single = FALSE)
conv_overlap_save(x, k, block, single = FALSE)
conv_direct_fir(x, k, single = FALSE)
conv_wiener_deconvolve(y, k, snr, single = FALSE)
conv_wiener_deconvolve_nsr(y, k, nsr, single = FALSE)
conv_tikhonov_gcv(y, k, lambda, single = FALSE)
conv_richardson_lucy(y, k, iterations, single = FALSE)
conv_method_cost(method, nx, nk, complex = FALSE, single = FALSE)
conv_choose_method(nx, nk, complex = FALSE, finite = TRUE, single = FALSE)
conv_output_len(nx, nk, mode = "full", single = FALSE)
conv_fft_len(nx, nk, single = FALSE)
conv_fft_scratch_len(nx, nk, single = FALSE)
conv_oa_block_len(nx, nk, single = FALSE)
conv_oa_scratch_len(nx, nk, single = FALSE)
conv_stream_scratch_len(nk, block, single = FALSE)
conv_wiener_scratch_len(ny, single = FALSE)
conv_error_kind(code)
conv_error_kind_name(code)
conv_version()
}
\arguments{
\item{x}{Samples: a numeric vector, matrix or list, by function.}
\item{y}{Observed samples.}
\item{k}{Weights of the kernel.}
\item{mode}{"full", "same" or "valid".}
\item{single}{TRUE computes in 32-bit precision.}
\item{axis}{0 for columns, 1 for rows.}
\item{block}{Group length in samples.}
\item{snr}{Signal-to-noise power ratio.}
\item{nsr}{Noise-to-signal power ratios.}
\item{lambda}{Smoothing strength.}
\item{iterations}{Correction count.}
\item{method}{"direct", "fft" or "overlap_add".}
\item{nx}{Signal length.}
\item{nk}{Kernel length.}
\item{ny}{Observation length.}
\item{complex}{TRUE for complex samples.}
\item{finite}{TRUE when all samples are finite.}
\item{code}{A status code.}
}
\value{
Numeric results. See the README of the package for each function.
}
\examples{
conv_convolve(c(1, 2, 3), c(1, 1))
}
