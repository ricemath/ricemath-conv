# Explicit C buffer interface. Copyright (c) 2026 Kevin J. Rice.
conv_c_fft_len <- function(nx, nk, out) {
  result <- .Call(rmr_native, 0L, list(nx, nk, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fft_len_f32 <- function(nx, nk, out) {
  result <- .Call(rmr_native, 1L, list(nx, nk, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fft_scratch_len <- function(nx, nk, out) {
  result <- .Call(rmr_native, 2L, list(nx, nk, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fft_scratch_len_f32 <- function(nx, nk, out) {
  result <- .Call(rmr_native, 3L, list(nx, nk, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oa_block_len <- function(nx, nk, out) {
  result <- .Call(rmr_native, 4L, list(nx, nk, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oa_block_len_f32 <- function(nx, nk, out) {
  result <- .Call(rmr_native, 5L, list(nx, nk, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oa_scratch_len <- function(nx, nk, out) {
  result <- .Call(rmr_native, 6L, list(nx, nk, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oa_scratch_len_f32 <- function(nx, nk, out) {
  result <- .Call(rmr_native, 7L, list(nx, nk, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_stream_scratch_len <- function(nk, block, out) {
  result <- .Call(rmr_native, 8L, list(nk, block, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_stream_scratch_len_f32 <- function(nk, block, out) {
  result <- .Call(rmr_native, 9L, list(nk, block, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_scratch_len <- function(ny, out) {
  result <- .Call(rmr_native, 10L, list(ny, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_scratch_len_f32 <- function(ny, out) {
  result <- .Call(rmr_native, 11L, list(ny, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_convolve <- function(x, nx, k, nk, out, nout, written) {
  result <- .Call(rmr_native, 12L, list(x, nx, k, nk, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_convolve_f32 <- function(x, nx, k, nk, out, nout, written) {
  result <- .Call(rmr_native, 13L, list(x, nx, k, nk, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_correlate <- function(x, nx, k, nk, out, nout, written) {
  result <- .Call(rmr_native, 14L, list(x, nx, k, nk, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_correlate_f32 <- function(x, nx, k, nk, out, nout, written) {
  result <- .Call(rmr_native, 15L, list(x, nx, k, nk, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_convolve_2d <- function(x, nx, rows, k, nk, k_rows, out, nout, written) {
  result <- .Call(rmr_native, 16L, list(x, nx, rows, k, nk, k_rows, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_convolve_2d_f32 <- function(x, nx, rows, k, nk, k_rows, out, nout, written) {
  result <- .Call(rmr_native, 17L, list(x, nx, rows, k, nk, k_rows, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_correlate_2d <- function(x, nx, rows, k, nk, k_rows, out, nout, written) {
  result <- .Call(rmr_native, 18L, list(x, nx, rows, k, nk, k_rows, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_correlate_2d_f32 <- function(x, nx, rows, k, nk, k_rows, out, nout, written) {
  result <- .Call(rmr_native, 19L, list(x, nx, rows, k, nk, k_rows, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve <- function(x, nx, k, nk, mode, out, nout, written) {
  result <- .Call(rmr_native, 20L, list(x, nx, k, nk, mode, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_f32 <- function(x, nx, k, nk, mode, out, nout, written) {
  result <- .Call(rmr_native, 21L, list(x, nx, k, nk, mode, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate <- function(x, nx, k, nk, mode, out, nout, written) {
  result <- .Call(rmr_native, 22L, list(x, nx, k, nk, mode, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate_f32 <- function(x, nx, k, nk, mode, out, nout, written) {
  result <- .Call(rmr_native, 23L, list(x, nx, k, nk, mode, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fftconvolve <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 24L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fftconvolve_f32 <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 25L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fftcorrelate <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 26L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fftcorrelate_f32 <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 27L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_output_len <- function(nx, nk, mode, out) {
  result <- .Call(rmr_native, 28L, list(nx, nk, mode, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_output_len_f32 <- function(nx, nk, mode, out) {
  result <- .Call(rmr_native, 29L, list(nx, nk, mode, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_method_cost <- function(method, nx, nk, complex, written) {
  result <- .Call(rmr_native, 30L, list(method, nx, nk, complex, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_method_cost_f32 <- function(method, nx, nk, complex, written) {
  result <- .Call(rmr_native, 31L, list(method, nx, nk, complex, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_choose_method <- function(nx, nk, complex, finite, written) {
  result <- .Call(rmr_native, 32L, list(nx, nk, complex, finite, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_choose_method_f32 <- function(nx, nk, complex, finite, written) {
  result <- .Call(rmr_native, 33L, list(nx, nk, complex, finite, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oaconvolve <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 34L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oaconvolve_f32 <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 35L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oacorrelate <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 36L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oacorrelate_f32 <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 37L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_auto <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 38L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_auto_f32 <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 39L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate_auto <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 40L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate_auto_f32 <- function(x, nx, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 41L, list(x, nx, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_batch <- function(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 42L, list(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_batch_f32 <- function(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 43L, list(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate_batch <- function(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 44L, list(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate_batch_f32 <- function(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 45L, list(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_axis <- function(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written) {
  result <- .Call(rmr_native, 46L, list(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_axis_f32 <- function(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written) {
  result <- .Call(rmr_native, 47L, list(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate_axis <- function(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written) {
  result <- .Call(rmr_native, 48L, list(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate_axis_f32 <- function(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written) {
  result <- .Call(rmr_native, 49L, list(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_overlap_save <- function(x, nx, k, nk, block, scratch, nscratch, history, nhistory, out, nout, written) {
  result <- .Call(rmr_native, 50L, list(x, nx, k, nk, block, scratch, nscratch, history, nhistory, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_overlap_save_f32 <- function(x, nx, k, nk, block, scratch, nscratch, history, nhistory, out, nout, written) {
  result <- .Call(rmr_native, 51L, list(x, nx, k, nk, block, scratch, nscratch, history, nhistory, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_direct_fir <- function(x, nx, k, nk, history, nhistory, out, nout, written) {
  result <- .Call(rmr_native, 52L, list(x, nx, k, nk, history, nhistory, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_direct_fir_f32 <- function(x, nx, k, nk, history, nhistory, out, nout, written) {
  result <- .Call(rmr_native, 53L, list(x, nx, k, nk, history, nhistory, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_deconvolve <- function(y, ny, k, nk, snr, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 54L, list(y, ny, k, nk, snr, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_deconvolve_f32 <- function(y, ny, k, nk, snr, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 55L, list(y, ny, k, nk, snr, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_deconvolve_nsr <- function(y, ny, k, nk, nsr, nnsr, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 56L, list(y, ny, k, nk, nsr, nnsr, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_deconvolve_nsr_f32 <- function(y, ny, k, nk, nsr, nnsr, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 57L, list(y, ny, k, nk, nsr, nnsr, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_tikhonov_gcv <- function(y, ny, k, nk, lambda, scratch, nscratch, written) {
  result <- .Call(rmr_native, 58L, list(y, ny, k, nk, lambda, scratch, nscratch, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_tikhonov_gcv_f32 <- function(y, ny, k, nk, lambda, scratch, nscratch, written) {
  result <- .Call(rmr_native, 59L, list(y, ny, k, nk, lambda, scratch, nscratch, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_richardson_lucy <- function(y, ny, k, nk, iterations, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 60L, list(y, ny, k, nk, iterations, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_richardson_lucy_f32 <- function(y, ny, k, nk, iterations, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 61L, list(y, ny, k, nk, iterations, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_u_work_len <- function(nx, nk, mode, written) {
  result <- .Call(rmr_native, 62L, list(nx, nk, mode, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_u_work_len_f32 <- function(nx, nk, mode, written) {
  result <- .Call(rmr_native, 63L, list(nx, nk, mode, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_u <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 64L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_u_f32 <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 65L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate_u <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 66L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_correlate_u_f32 <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 67L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fftconvolve_u <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 68L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fftconvolve_u_f32 <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 69L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fftcorrelate_u <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 70L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_fftcorrelate_u_f32 <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 71L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oaconvolve_u <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 72L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oaconvolve_u_f32 <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 73L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oacorrelate_u <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 74L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_oacorrelate_u_f32 <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 75L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_convolve_u <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 76L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_convolve_u_f32 <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 77L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_correlate_u <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 78L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_correlate_u_f32 <- function(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 79L, list(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_deconvolve_u <- function(y, ny, k, nk, snr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 80L, list(y, ny, k, nk, snr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_deconvolve_u_f32 <- function(y, ny, k, nk, snr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 81L, list(y, ny, k, nk, snr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_deconvolve_nsr_u <- function(y, ny, k, nk, nsr, nnsr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 82L, list(y, ny, k, nk, nsr, nnsr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_wiener_deconvolve_nsr_u_f32 <- function(y, ny, k, nk, nsr, nnsr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written) {
  result <- .Call(rmr_native, 83L, list(y, ny, k, nk, nsr, nnsr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_tikhonov_lcurve_u <- function(y, ny, k, nk, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, lambda) {
  result <- .Call(rmr_native, 84L, list(y, ny, k, nk, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, lambda))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_tikhonov_lcurve_u_f32 <- function(y, ny, k, nk, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, lambda) {
  result <- .Call(rmr_native, 85L, list(y, ny, k, nk, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, lambda))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_tikhonov_lcurve <- function(y, ny, k, nk, scratch, nscratch, out, nout, lambda) {
  result <- .Call(rmr_native, 86L, list(y, ny, k, nk, scratch, nscratch, out, nout, lambda))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_tikhonov_lcurve_f32 <- function(y, ny, k, nk, scratch, nscratch, out, nout, lambda) {
  result <- .Call(rmr_native, 87L, list(y, ny, k, nk, scratch, nscratch, out, nout, lambda))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_tikhonov_gcv_u <- function(y, ny, k, nk, lambda, std_dev, nstd_dev, work, nwork, scratch, nscratch, score, score_std) {
  result <- .Call(rmr_native, 88L, list(y, ny, k, nk, lambda, std_dev, nstd_dev, work, nwork, scratch, nscratch, score, score_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_tikhonov_gcv_u_f32 <- function(y, ny, k, nk, lambda, std_dev, nstd_dev, work, nwork, scratch, nscratch, score, score_std) {
  result <- .Call(rmr_native, 89L, list(y, ny, k, nk, lambda, std_dev, nstd_dev, work, nwork, scratch, nscratch, score, score_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_output_len_3d <- function(shape, k_shape, mode, out) {
  result <- .Call(rmr_native, 90L, list(shape, k_shape, mode, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_output_len_3d_f32 <- function(shape, k_shape, mode, out) {
  result <- .Call(rmr_native, 91L, list(shape, k_shape, mode, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_u3_work_len <- function(shape, k_shape, mode, out) {
  result <- .Call(rmr_native, 92L, list(shape, k_shape, mode, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_u3_work_len_f32 <- function(shape, k_shape, mode, out) {
  result <- .Call(rmr_native, 93L, list(shape, k_shape, mode, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_convolve_3d <- function(x, nx, shape, k, nk, k_shape, out, nout, written) {
  result <- .Call(rmr_native, 94L, list(x, nx, shape, k, nk, k_shape, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_circular_convolve_3d_f32 <- function(x, nx, shape, k, nk, k_shape, out, nout, written) {
  result <- .Call(rmr_native, 95L, list(x, nx, shape, k, nk, k_shape, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_3d <- function(x, nx, shape, k, nk, k_shape, mode, out, nout, written) {
  result <- .Call(rmr_native, 96L, list(x, nx, shape, k, nk, k_shape, mode, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_3d_f32 <- function(x, nx, shape, k, nk, k_shape, mode, out, nout, written) {
  result <- .Call(rmr_native, 97L, list(x, nx, shape, k, nk, k_shape, mode, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_3d_u <- function(x, nx, shape, k, nk, k_shape, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 98L, list(x, nx, shape, k, nk, k_shape, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_3d_u_f32 <- function(x, nx, shape, k, nk, k_shape, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written) {
  result <- .Call(rmr_native, 99L, list(x, nx, shape, k, nk, k_shape, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_exact_scratch_len <- function(nx, nk, out) {
  result <- .Call(rmr_native, 100L, list(nx, nk, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_convolve_exact <- function(x, nx, k, nk, scratch, nscratch, out_lo, out_hi, nout, written) {
  result <- .Call(rmr_native, 101L, list(x, nx, k, nk, scratch, nscratch, out_lo, out_hi, nout, written))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_error_kind <- function(code) .Call(rmr_native, 102L, list(code))
conv_c_error_kind_name <- function(code) .Call(rmr_native, 103L, list(code))
conv_c_version <- function() .Call(rmr_native, 104L, list())

# High-level uncertainty calls allocate work buffers and preserve ordinary values.
uncertain <- function(name, single, x, k, mode, std_dev, std_dev_k = 0, ...) {
  flag(single, "single")
  validate_sd <- function(v, n) {
    if (!is.numeric(v) || !(length(v) %in% c(1L, n)) ||
        any(!is.finite(v)) || any(v < 0)) fail("std_dev", "invalid standard uncertainties")
    as.double(v)
  }
  sx <- validate_sd(std_dev, length(x))
  sk <- validate_sd(std_dev_k, length(k))
  suffix <- if (single) "_f32" else ""
  get_c <- function(n) get(paste0("conv_c_", n, suffix), mode = "function")
  inverse <- startsWith(name, "wiener") || startsWith(name, "tikhonov")
  n <- if (inverse || startsWith(name, "circular")) length(x) else {
    size(0L, single, length(x), length(k), mode)
  }
  args <- list()
  args[[if (inverse) "y" else "x"]] <- samples(x, "x")
  args[[if (inverse) "ny" else "nx"]] <- length(x)
  args$k <- samples(k, "k"); args$nk <- length(k)
  args$std_dev <- sx; args$nstd_dev <- length(sx)
  if (!inverse) {
    args$std_dev_k <- sk; args$nstd_dev_k <- length(sk)
    if (!startsWith(name, "circular")) args$mode <- mode
  }
  args$out_std <- double(n); args$nout_std <- n
  args$work <- double(8 * (length(x) + length(k) + n) + 16)
  args$nwork <- length(args$work)
  if (inverse || startsWith(name, "fft") || startsWith(name, "oa")) {
    ns <- if (inverse) conv_wiener_scratch_len(length(x)) else {
      max(conv_fft_scratch_len(length(x), length(k)), conv_oa_scratch_len(length(x), length(k)))
    }
    args$scratch <- double(ns); args$nscratch <- ns
  }
  args$out <- double(n); args$nout <- n; args$written <- 0
  extra <- list(...)
  if (name == "wiener_deconvolve") args$snr <- extra$snr
  if (name == "wiener_deconvolve_nsr") {
    args$nsr <- as.double(extra$nsr); args$nnsr <- length(extra$nsr)
  }
  if (name == "tikhonov_gcv") {
    args$lambda <- extra$lambda; args$score <- 0; args$score_std <- 0
  }
  if (name == "tikhonov_lcurve") args$lambda <- 0
  fun <- get_c(paste0(name, "_u"))
  result <- do.call(fun, args[names(formals(fun))])
  if (name == "tikhonov_gcv") return(list(value = result$score, std_dev = result$score_std))
  list(value = result$out, std_dev = result$out_std, lambda = result$lambda)
}

conv_tikhonov_lcurve <- function(y, k, single = FALSE, std_dev = NULL) {
  if (!is.null(std_dev)) return(uncertain("tikhonov_lcurve", single, y, k, 0, std_dev))
  fun <- if (single) conv_c_tikhonov_lcurve_f32 else conv_c_tikhonov_lcurve
  n <- length(y); ns <- conv_wiener_scratch_len(n)
  result <- fun(as.double(y), n, as.double(k), length(k), double(ns), ns, double(n), n, 0)
  list(value = result$out, lambda = result$lambda)
}

conv_convolve_3d <- function(x, shape, k, k_shape, mode = "full", single = FALSE,
                             std_dev = NULL, std_dev_k = 0) {
  volume_call(FALSE, x, shape, k, k_shape, mode, single, std_dev, std_dev_k)
}
conv_circular_convolve_3d <- function(x, shape, k, k_shape, single = FALSE) {
  volume_call(TRUE, x, shape, k, k_shape, "same", single, NULL, 0)
}
volume_call <- function(circular, x, shape, k, k_shape, mode, single, std_dev, std_dev_k) {
  shape <- vapply(shape, count, double(1), name = "shape")
  k_shape <- vapply(k_shape, count, double(1), name = "k_shape")
  if (length(shape) != 3L || length(k_shape) != 3L) fail("shape", "requires three dimensions")
  suffix <- if (single) "_f32" else ""
  code <- mode_code(mode)
  n <- if (circular) length(x) else {
    f <- get(paste0("conv_c_output_len_3d", suffix))
    f(shape, k_shape, code, 0)$out
  }
  args <- list(x = as.double(x), nx = length(x), shape = shape,
               k = as.double(k), nk = length(k), k_shape = k_shape,
               mode = code, out = double(n), nout = n, written = 0)
  name <- if (circular) "circular_convolve_3d" else "convolve_3d"
  if (!is.null(std_dev)) {
    name <- paste0(name, "_u")
    check_sd <- function(s, len) {
      if (!is.numeric(s) || !(length(s) %in% c(1L, len)) || any(!is.finite(s)) || any(s < 0)) {
        fail("std_dev", "invalid standard uncertainties")
      }
      as.double(s)
    }
    args$std_dev <- check_sd(std_dev, length(x)); args$nstd_dev <- length(std_dev)
    args$std_dev_k <- check_sd(std_dev_k, length(k)); args$nstd_dev_k <- length(std_dev_k)
    args$out_std <- double(n); args$nout_std <- n
    f <- get(paste0("conv_c_u3_work_len", suffix))
    nw <- f(shape, k_shape, code, 0)$out
    args$work <- double(nw); args$nwork <- nw
  }
  f <- get(paste0("conv_c_", name, suffix))
  res <- do.call(f, args[names(formals(f))])
  if (is.null(std_dev)) res$out else list(value = res$out, std_dev = res$out_std)
}
conv_convolve_exact <- function(x, k) {
  if (!is.character(x) || !is.character(k)) fail("x", "use decimal integer strings")
  ns <- conv_c_exact_scratch_len(length(x), length(k), 0)$out
  n <- length(x) + length(k) - 1
  res <- conv_c_convolve_exact(x, length(x), k, length(k), rep("0", ns), ns,
                               rep("0", n), rep("0", n), n, 0)
  list(lo = res$out_lo, hi = res$out_hi)
}

conv_u_work_len <- function(nx, nk, mode = "full", single = FALSE) {
  f <- if (single) conv_c_u_work_len_f32 else conv_c_u_work_len
  f(count(nx, "nx"), count(nk, "nk"), mode_code(mode), 0)$written
}
conv_output_len_3d <- function(shape, k_shape, mode = "full", single = FALSE) {
  f <- if (single) conv_c_output_len_3d_f32 else conv_c_output_len_3d
  f(as.double(shape), as.double(k_shape), mode_code(mode), 0)$out
}
conv_u3_work_len <- function(shape, k_shape, mode = "full", single = FALSE) {
  f <- if (single) conv_c_u3_work_len_f32 else conv_c_u3_work_len
  f(as.double(shape), as.double(k_shape), mode_code(mode), 0)$out
}
conv_exact_scratch_len <- function(nx, nk) {
  conv_c_exact_scratch_len(count(nx, "nx"), count(nk, "nk"), 0)$out
}
# Resampling and smoothing (generated by tools/gen_resample_bindings.py; do not edit by hand).
conv_c_upfirdn_len <- function(nx, nh, up, down) {
  result <- .Call(rmr_resample, 0L, list(nx, nh, up, down))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_upfirdn_len_f32 <- function(nx, nh, up, down) {
  result <- .Call(rmr_resample, 1L, list(nx, nh, up, down))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_poly_len <- function(nx, up, down) {
  result <- .Call(rmr_resample, 2L, list(nx, up, down))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_poly_len_f32 <- function(nx, up, down) {
  result <- .Call(rmr_resample, 3L, list(nx, up, down))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_kaiser_filter_len <- function(up, down, half_width) {
  result <- .Call(rmr_resample, 4L, list(up, down, half_width))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_kaiser_filter_len_f32 <- function(up, down, half_width) {
  result <- .Call(rmr_resample, 5L, list(up, down, half_width))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_upfirdn <- function(x, h, up, down, out) {
  result <- .Call(rmr_resample, 6L, list(x, h, up, down, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_upfirdn_f32 <- function(x, h, up, down, out) {
  result <- .Call(rmr_resample, 7L, list(x, h, up, down, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_upfirdn_u <- function(x, h, up, down, std_dev, out, out_std) {
  result <- .Call(rmr_resample, 8L, list(x, h, up, down, std_dev, out, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_upfirdn_u_f32 <- function(x, h, up, down, std_dev, out, out_std) {
  result <- .Call(rmr_resample, 9L, list(x, h, up, down, std_dev, out, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_kaiser_lowpass <- function(up, down, half_width, beta, h) {
  result <- .Call(rmr_resample, 10L, list(up, down, half_width, beta, h))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_kaiser_lowpass_f32 <- function(up, down, half_width, beta, h) {
  result <- .Call(rmr_resample, 11L, list(up, down, half_width, beta, h))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_poly <- function(x, up, down, h, out) {
  result <- .Call(rmr_resample, 12L, list(x, up, down, h, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_poly_f32 <- function(x, up, down, h, out) {
  result <- .Call(rmr_resample, 13L, list(x, up, down, h, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_poly_u <- function(x, up, down, h, std_dev, out, out_std) {
  result <- .Call(rmr_resample, 14L, list(x, up, down, h, std_dev, out, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_poly_u_f32 <- function(x, up, down, h, std_dev, out, out_std) {
  result <- .Call(rmr_resample, 15L, list(x, up, down, h, std_dev, out, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_poly_kaiser <- function(x, up, down, half_width, beta, out, filter) {
  result <- .Call(rmr_resample, 16L, list(x, up, down, half_width, beta, out, filter))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_poly_kaiser_f32 <- function(x, up, down, half_width, beta, out, filter) {
  result <- .Call(rmr_resample, 17L, list(x, up, down, half_width, beta, out, filter))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_fourier <- function(x, out) {
  result <- .Call(rmr_resample, 18L, list(x, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_fourier_f32 <- function(x, out) {
  result <- .Call(rmr_resample, 19L, list(x, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_fourier_u <- function(x, std_dev, out, out_std) {
  result <- .Call(rmr_resample, 20L, list(x, std_dev, out, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_resample_fourier_u_f32 <- function(x, std_dev, out, out_std) {
  result <- .Call(rmr_resample, 21L, list(x, std_dev, out, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_coeffs_work_len <- function(window, degree) {
  result <- .Call(rmr_resample, 22L, list(window, degree))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_coeffs_work_len_f32 <- function(window, degree) {
  result <- .Call(rmr_resample, 23L, list(window, degree))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_filter_work_len <- function(window, degree) {
  result <- .Call(rmr_resample, 24L, list(window, degree))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_filter_work_len_f32 <- function(window, degree) {
  result <- .Call(rmr_resample, 25L, list(window, degree))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_kernel_len <- function(sigma, truncate) {
  result <- .Call(rmr_resample, 26L, list(sigma, truncate))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_kernel_len_f32 <- function(sigma, truncate) {
  result <- .Call(rmr_resample, 27L, list(sigma, truncate))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_coeffs <- function(window, degree, deriv, delta, coeffs, work) {
  result <- .Call(rmr_resample, 28L, list(window, degree, deriv, delta, coeffs, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_coeffs_f32 <- function(window, degree, deriv, delta, coeffs, work) {
  result <- .Call(rmr_resample, 29L, list(window, degree, deriv, delta, coeffs, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_filter <- function(x, window, degree, deriv, delta, edge, cval, out, work) {
  result <- .Call(rmr_resample, 30L, list(x, window, degree, deriv, delta, edge, cval, out, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_filter_f32 <- function(x, window, degree, deriv, delta, edge, cval, out, work) {
  result <- .Call(rmr_resample, 31L, list(x, window, degree, deriv, delta, edge, cval, out, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_filter_u <- function(x, window, degree, deriv, delta, edge, cval, std_dev, out, out_std, work) {
  result <- .Call(rmr_resample, 32L, list(x, window, degree, deriv, delta, edge, cval, std_dev, out, out_std, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_savgol_filter_u_f32 <- function(x, window, degree, deriv, delta, edge, cval, std_dev, out, out_std, work) {
  result <- .Call(rmr_resample, 33L, list(x, window, degree, deriv, delta, edge, cval, std_dev, out, out_std, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_kernel <- function(sigma, order, truncate, kernel) {
  result <- .Call(rmr_resample, 34L, list(sigma, order, truncate, kernel))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_kernel_f32 <- function(sigma, order, truncate, kernel) {
  result <- .Call(rmr_resample, 35L, list(sigma, order, truncate, kernel))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_filter_1d <- function(x, sigma, order, truncate, edge, cval, kernel, out) {
  result <- .Call(rmr_resample, 36L, list(x, sigma, order, truncate, edge, cval, kernel, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_filter_1d_f32 <- function(x, sigma, order, truncate, edge, cval, kernel, out) {
  result <- .Call(rmr_resample, 37L, list(x, sigma, order, truncate, edge, cval, kernel, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_filter_1d_u <- function(x, sigma, order, truncate, edge, cval, std_dev, kernel, out, out_std) {
  result <- .Call(rmr_resample, 38L, list(x, sigma, order, truncate, edge, cval, std_dev, kernel, out, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_filter_1d_u_f32 <- function(x, sigma, order, truncate, edge, cval, std_dev, kernel, out, out_std) {
  result <- .Call(rmr_resample, 39L, list(x, sigma, order, truncate, edge, cval, std_dev, kernel, out, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_filter_2d <- function(x, shape, sigma, order, truncate, edge, cval, kernel, work, out) {
  result <- .Call(rmr_resample, 40L, list(x, shape, sigma, order, truncate, edge, cval, kernel, work, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_filter_2d_f32 <- function(x, shape, sigma, order, truncate, edge, cval, kernel, work, out) {
  result <- .Call(rmr_resample, 41L, list(x, shape, sigma, order, truncate, edge, cval, kernel, work, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_filter_3d <- function(x, shape, sigma, order, truncate, edge, cval, kernel, work, out) {
  result <- .Call(rmr_resample, 42L, list(x, shape, sigma, order, truncate, edge, cval, kernel, work, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_gaussian_filter_3d_f32 <- function(x, shape, sigma, order, truncate, edge, cval, kernel, work, out) {
  result <- .Call(rmr_resample, 43L, list(x, shape, sigma, order, truncate, edge, cval, kernel, work, out))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_asls_work_len <- function(n) {
  result <- .Call(rmr_resample, 44L, list(n))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_asls_work_len_f32 <- function(n) {
  result <- .Call(rmr_resample, 45L, list(n))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_two_ranges <- function(x, y, left, right, baseline, corrected) {
  result <- .Call(rmr_resample, 46L, list(x, y, left, right, baseline, corrected))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_two_ranges_f32 <- function(x, y, left, right, baseline, corrected) {
  result <- .Call(rmr_resample, 47L, list(x, y, left, right, baseline, corrected))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_polynomial <- function(x, y, degree, clips, baseline, corrected) {
  result <- .Call(rmr_resample, 48L, list(x, y, degree, clips, baseline, corrected))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_polynomial_f32 <- function(x, y, degree, clips, baseline, corrected) {
  result <- .Call(rmr_resample, 49L, list(x, y, degree, clips, baseline, corrected))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_asls <- function(y, lambda, p, max_iter, tol, baseline, corrected, work) {
  result <- .Call(rmr_resample, 50L, list(y, lambda, p, max_iter, tol, baseline, corrected, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_asls_f32 <- function(y, lambda, p, max_iter, tol, baseline, corrected, work) {
  result <- .Call(rmr_resample, 51L, list(y, lambda, p, max_iter, tol, baseline, corrected, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_blank <- function(y, blank, scale, baseline, corrected) {
  result <- .Call(rmr_resample, 52L, list(y, blank, scale, baseline, corrected))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_blank_f32 <- function(y, blank, scale, baseline, corrected) {
  result <- .Call(rmr_resample, 53L, list(y, blank, scale, baseline, corrected))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_blank_u <- function(y, blank, scale, std_y, std_blank, baseline, corrected, out_std) {
  result <- .Call(rmr_resample, 54L, list(y, blank, scale, std_y, std_blank, baseline, corrected, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_baseline_blank_u_f32 <- function(y, blank, scale, std_y, std_blank, baseline, corrected, out_std) {
  result <- .Call(rmr_resample, 55L, list(y, blank, scale, std_y, std_blank, baseline, corrected, out_std))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_find_peaks_work_len <- function(n) {
  result <- .Call(rmr_resample, 56L, list(n))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_find_peaks_work_len_f32 <- function(n) {
  result <- .Call(rmr_resample, 57L, list(n))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_find_peaks <- function(x, y, limits, peaks, work) {
  result <- .Call(rmr_resample, 58L, list(x, y, limits, peaks, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_find_peaks_f32 <- function(x, y, limits, peaks, work) {
  result <- .Call(rmr_resample, 59L, list(x, y, limits, peaks, work))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_area <- function(x, y, lo, hi) {
  result <- .Call(rmr_resample, 60L, list(x, y, lo, hi))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_area_f32 <- function(x, y, lo, hi) {
  result <- .Call(rmr_resample, 61L, list(x, y, lo, hi))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_area_baseline <- function(x, y, lo, hi) {
  result <- .Call(rmr_resample, 62L, list(x, y, lo, hi))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_area_baseline_f32 <- function(x, y, lo, hi) {
  result <- .Call(rmr_resample, 63L, list(x, y, lo, hi))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_area_u <- function(x, y, std_y, lo, hi) {
  result <- .Call(rmr_resample, 64L, list(x, y, std_y, lo, hi))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_area_u_f32 <- function(x, y, std_y, lo, hi) {
  result <- .Call(rmr_resample, 65L, list(x, y, std_y, lo, hi))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_area_baseline_u <- function(x, y, std_y, lo, hi) {
  result <- .Call(rmr_resample, 66L, list(x, y, std_y, lo, hi))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_area_baseline_u_f32 <- function(x, y, std_y, lo, hi) {
  result <- .Call(rmr_resample, 67L, list(x, y, std_y, lo, hi))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_resolution <- function(a, b) {
  result <- .Call(rmr_resample, 68L, list(a, b))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_resolution_f32 <- function(a, b) {
  result <- .Call(rmr_resample, 69L, list(a, b))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_resolution_u <- function(a, b, std_position, std_width) {
  result <- .Call(rmr_resample, 70L, list(a, b, std_position, std_width))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_resolution_u_f32 <- function(a, b, std_position, std_width) {
  result <- .Call(rmr_resample, 71L, list(a, b, std_position, std_width))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_noise_std <- function(y) {
  result <- .Call(rmr_resample, 72L, list(y))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_noise_std_f32 <- function(y) {
  result <- .Call(rmr_resample, 73L, list(y))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_snr <- function(peak, noise) {
  result <- .Call(rmr_resample, 74L, list(peak, noise))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_snr_f32 <- function(peak, noise) {
  result <- .Call(rmr_resample, 75L, list(peak, noise))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_snr_u <- function(peak, noise, std_prominence, std_noise) {
  result <- .Call(rmr_resample, 76L, list(peak, noise, std_prominence, std_noise))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
conv_c_peak_snr_u_f32 <- function(peak, noise, std_prominence, std_noise) {
  result <- .Call(rmr_resample, 77L, list(peak, noise, std_prominence, std_noise))
  if (is.list(result) && !is.null(result$code)) checked(result) else result
}
