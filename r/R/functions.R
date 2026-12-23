# The public functions. Each one calls the C library; single = TRUE calls the
# 32-bit (f32) function of the same name.

conv_convolve <- function(x, k, mode = "full", single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("convolve", single, x, k, mode_code(mode), std_dev, std_dev_k))
  run(0L, single, x, k, mode_code(mode))
}

conv_correlate <- function(x, k, mode = "full", single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("correlate", single, x, k, mode_code(mode), std_dev, std_dev_k))
  run(1L, single, x, k, mode_code(mode))
}

conv_circular_convolve <- function(x, k, single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("circular_convolve", single, x, k, 0, std_dev, std_dev_k))
  run(2L, single, x, k)
}

conv_circular_correlate <- function(x, k, single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("circular_correlate", single, x, k, 0, std_dev, std_dev_k))
  run(3L, single, x, k)
}

conv_fftconvolve <- function(x, k, mode = "full", single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("fftconvolve", single, x, k, mode_code(mode), std_dev, std_dev_k))
  run(4L, single, x, k, mode_code(mode))
}

conv_fftcorrelate <- function(x, k, mode = "full", single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("fftcorrelate", single, x, k, mode_code(mode), std_dev, std_dev_k))
  run(5L, single, x, k, mode_code(mode))
}

conv_oaconvolve <- function(x, k, mode = "full", single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("oaconvolve", single, x, k, mode_code(mode), std_dev, std_dev_k))
  run(6L, single, x, k, mode_code(mode))
}

conv_oacorrelate <- function(x, k, mode = "full", single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("oacorrelate", single, x, k, mode_code(mode), std_dev, std_dev_k))
  run(7L, single, x, k, mode_code(mode))
}

conv_convolve_auto <- function(x, k, mode = "full", single = FALSE) {
  run(8L, single, x, k, mode_code(mode))
}

conv_correlate_auto <- function(x, k, mode = "full", single = FALSE) {
  run(9L, single, x, k, mode_code(mode))
}

conv_circular_convolve_2d <- function(x, k, single = FALSE) {
  grid(10L, single, x, k)
}

conv_circular_correlate_2d <- function(x, k, single = FALSE) {
  grid(11L, single, x, k)
}

conv_convolve_batch <- function(x, k, mode = "full", single = FALSE) {
  batch(12L, single, x, k, mode)
}

conv_correlate_batch <- function(x, k, mode = "full", single = FALSE) {
  batch(13L, single, x, k, mode)
}

conv_convolve_axis <- function(x, k, axis, mode = "full", single = FALSE) {
  along(14L, single, x, k, axis, mode)
}

conv_correlate_axis <- function(x, k, axis, mode = "full", single = FALSE) {
  along(15L, single, x, k, axis, mode)
}

conv_overlap_save <- function(x, k, block, single = FALSE) {
  run(16L, single, x, k, count(block, "block"))
}

conv_direct_fir <- function(x, k, single = FALSE) run(17L, single, x, k)

conv_wiener_deconvolve <- function(y, k, snr, single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("wiener_deconvolve", single, y, k, 0, std_dev, std_dev_k, snr = snr))
  run(18L, single, y, k, number(snr, "snr"))
}

conv_wiener_deconvolve_nsr <- function(y, k, nsr, single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("wiener_deconvolve_nsr", single, y, k, 0, std_dev, std_dev_k, nsr = nsr))
  run(19L, single, y, k, aux = samples(nsr, "nsr"))
}

conv_tikhonov_gcv <- function(y, k, lambda, single = FALSE, std_dev = NULL, std_dev_k = 0) {
  if (!is.null(std_dev)) return(uncertain("tikhonov_gcv", single, y, k, 0, std_dev, std_dev_k, lambda = lambda))
  run(20L, single, y, k, number(lambda, "lambda"))
}

conv_richardson_lucy <- function(y, k, iterations, single = FALSE) {
  run(21L, single, y, k, count(iterations, "iterations"))
}

conv_output_len <- function(nx, nk, mode = "full", single = FALSE) {
  size(0L, single, count(nx, "nx"), count(nk, "nk"), mode_code(mode))
}

conv_fft_len <- function(nx, nk, single = FALSE) {
  size(1L, single, count(nx, "nx"), count(nk, "nk"))
}

conv_fft_scratch_len <- function(nx, nk, single = FALSE) {
  size(2L, single, count(nx, "nx"), count(nk, "nk"))
}

conv_oa_block_len <- function(nx, nk, single = FALSE) {
  size(3L, single, count(nx, "nx"), count(nk, "nk"))
}

conv_oa_scratch_len <- function(nx, nk, single = FALSE) {
  size(4L, single, count(nx, "nx"), count(nk, "nk"))
}

conv_stream_scratch_len <- function(nk, block, single = FALSE) {
  size(5L, single, count(nk, "nk"), count(block, "block"))
}

conv_wiener_scratch_len <- function(ny, single = FALSE) {
  size(6L, single, count(ny, "ny"))
}

conv_method_cost <- function(method, nx, nk, complex = FALSE, single = FALSE) {
  code <- match(method, methods, nomatch = 0L) - 1L
  size(7L, single, count(nx, "nx"), count(nk, "nk"), code,
       flag(complex, "complex"))
}

conv_choose_method <- function(nx, nk, complex = FALSE, finite = TRUE,
                               single = FALSE) {
  code <- size(8L, single, count(nx, "nx"), count(nk, "nk"),
               flag(complex, "complex"), flag(finite, "finite"))
  methods[[code + 1]]
}

conv_error_kind <- function(code) .Call(rmr_error_kind, as.integer(code))

conv_error_kind_name <- function(code) {
  .Call(rmr_error_kind_name, as.integer(code))
}

conv_version <- function() .Call(rmr_version)
