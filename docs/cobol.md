# Cobol C bindings

The bindings call the C library and preserve its arithmetic and input checks.
Samples have the caller's sample unit; kernels have the caller's kernel unit.
Convolution outputs have their product unit. Standard uncertainties have the
same unit as the associated value. Lengths, dimensions and modes are dimensionless.
Sample errors are independent. For convolution with uncertainty in both inputs,
the exact variance includes the product of the two variances. Deconvolution
propagates noise through the selected linear inverse filter; selection of a
regularization parameter is held fixed. No uncertainty in that selection is included.
GCV score uncertainty uses the first derivative. Inverse calls propagate sample
uncertainty with the selected regularization held fixed. Their values have the
observed-sample unit divided by the kernel unit; GCV scores have squared
observed-sample units. SNR and NSR are dimensionless.
The current C header exposes real f64 and f32 samples. It does not expose complex
uncertainty or amplitude/phase helpers.

`std_dev` and `std_dev_k` accept a scalar or one value per sample. Values must be
finite and nonnegative. Errors name `std_dev` (or `std_dev_k` for kernel errors).
The `_u` calls produce the same value bits as their ordinary counterparts.
Zero input uncertainties give zero output uncertainty.

Copy `RMCONV-ARGS.cpy` into WORKING-STORAGE and `RMCONV-CALLS.cpy`
into PROCEDURE DIVISION after the main program return. Set pointer slots with
`SET ... TO ADDRESS OF ...`, set numeric slots by value, and PERFORM the
`rm-conv-*` paragraph. Inspect RM-STATUS and caller-owned RM-CONV-DETAIL.
Pointers are passed BY VALUE; they point to the typed C buffers. Exact convolution
uses signed 64-bit inputs and high words, unsigned 64-bit low words and scratch.

| Function | Inputs and outputs in C order |
|---|---|
| `rm_conv_fft_len` | `size_t nx`, `size_t nk`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fft_len_f32` | `size_t nx`, `size_t nk`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fft_scratch_len` | `size_t nx`, `size_t nk`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fft_scratch_len_f32` | `size_t nx`, `size_t nk`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oa_block_len` | `size_t nx`, `size_t nk`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oa_block_len_f32` | `size_t nx`, `size_t nk`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oa_scratch_len` | `size_t nx`, `size_t nk`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oa_scratch_len_f32` | `size_t nx`, `size_t nk`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_stream_scratch_len` | `size_t nk`, `size_t block`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_stream_scratch_len_f32` | `size_t nk`, `size_t block`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_scratch_len` | `size_t ny`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_scratch_len_f32` | `size_t ny`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_convolve` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_convolve_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_correlate` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_correlate_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_convolve_2d` | `const double * x`, `size_t nx`, `size_t rows`, `const double * k`, `size_t nk`, `size_t k_rows`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_convolve_2d_f32` | `const float * x`, `size_t nx`, `size_t rows`, `const float * k`, `size_t nk`, `size_t k_rows`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_correlate_2d` | `const double * x`, `size_t nx`, `size_t rows`, `const double * k`, `size_t nk`, `size_t k_rows`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_correlate_2d_f32` | `const float * x`, `size_t nx`, `size_t rows`, `const float * k`, `size_t nk`, `size_t k_rows`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `int32_t mode`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `int32_t mode`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `int32_t mode`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `int32_t mode`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fftconvolve` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fftconvolve_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fftcorrelate` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fftcorrelate_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_output_len` | `size_t nx`, `size_t nk`, `int32_t mode`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_output_len_f32` | `size_t nx`, `size_t nk`, `int32_t mode`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_method_cost` | `int32_t method`, `size_t nx`, `size_t nk`, `int32_t complex`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_method_cost_f32` | `int32_t method`, `size_t nx`, `size_t nk`, `int32_t complex`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_choose_method` | `size_t nx`, `size_t nk`, `int32_t complex`, `int32_t finite`, `int32_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_choose_method_f32` | `size_t nx`, `size_t nk`, `int32_t complex`, `int32_t finite`, `int32_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oaconvolve` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oaconvolve_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oacorrelate` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oacorrelate_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_auto` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_auto_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate_auto` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate_auto_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_batch` | `const double * x`, `size_t nx`, `const size_t * lens`, `size_t nlens`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_batch_f32` | `const float * x`, `size_t nx`, `const size_t * lens`, `size_t nlens`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate_batch` | `const double * x`, `size_t nx`, `const size_t * lens`, `size_t nlens`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate_batch_f32` | `const float * x`, `size_t nx`, `const size_t * lens`, `size_t nlens`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_axis` | `const double * x`, `size_t nx`, `const size_t * shape`, `size_t axis`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * lane`, `size_t nlane`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_axis_f32` | `const float * x`, `size_t nx`, `const size_t * shape`, `size_t axis`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * lane`, `size_t nlane`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate_axis` | `const double * x`, `size_t nx`, `const size_t * shape`, `size_t axis`, `const double * k`, `size_t nk`, `int32_t mode`, `RmConvComplex * scratch`, `size_t nscratch`, `double * lane`, `size_t nlane`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate_axis_f32` | `const float * x`, `size_t nx`, `const size_t * shape`, `size_t axis`, `const float * k`, `size_t nk`, `int32_t mode`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * lane`, `size_t nlane`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_overlap_save` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `size_t block`, `RmConvComplex * scratch`, `size_t nscratch`, `double * history`, `size_t nhistory`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_overlap_save_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `size_t block`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * history`, `size_t nhistory`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_direct_fir` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `double * history`, `size_t nhistory`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_direct_fir_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `float * history`, `size_t nhistory`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_deconvolve` | `const double * y`, `size_t ny`, `const double * k`, `size_t nk`, `double snr`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_deconvolve_f32` | `const float * y`, `size_t ny`, `const float * k`, `size_t nk`, `float snr`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_deconvolve_nsr` | `const double * y`, `size_t ny`, `const double * k`, `size_t nk`, `const double * nsr`, `size_t nnsr`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_deconvolve_nsr_f32` | `const float * y`, `size_t ny`, `const float * k`, `size_t nk`, `const float * nsr`, `size_t nnsr`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_tikhonov_gcv` | `const double * y`, `size_t ny`, `const double * k`, `size_t nk`, `double lambda`, `RmConvComplex * scratch`, `size_t nscratch`, `double * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_tikhonov_gcv_f32` | `const float * y`, `size_t ny`, `const float * k`, `size_t nk`, `float lambda`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_richardson_lucy` | `const double * y`, `size_t ny`, `const double * k`, `size_t nk`, `size_t iterations`, `double * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_richardson_lucy_f32` | `const float * y`, `size_t ny`, `const float * k`, `size_t nk`, `size_t iterations`, `float * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_u_work_len` | `size_t nx`, `size_t nk`, `int32_t mode`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_u_work_len_f32` | `size_t nx`, `size_t nk`, `int32_t mode`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_u` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `const double * std_dev`, `size_t nstd_dev`, `const double * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_u_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `const float * std_dev`, `size_t nstd_dev`, `const float * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate_u` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `const double * std_dev`, `size_t nstd_dev`, `const double * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_correlate_u_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `const float * std_dev`, `size_t nstd_dev`, `const float * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fftconvolve_u` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `const double * std_dev`, `size_t nstd_dev`, `const double * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fftconvolve_u_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `const float * std_dev`, `size_t nstd_dev`, `const float * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fftcorrelate_u` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `const double * std_dev`, `size_t nstd_dev`, `const double * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_fftcorrelate_u_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `const float * std_dev`, `size_t nstd_dev`, `const float * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oaconvolve_u` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `const double * std_dev`, `size_t nstd_dev`, `const double * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oaconvolve_u_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `const float * std_dev`, `size_t nstd_dev`, `const float * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oacorrelate_u` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `const double * std_dev`, `size_t nstd_dev`, `const double * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_oacorrelate_u_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `const float * std_dev`, `size_t nstd_dev`, `const float * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_convolve_u` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `const double * std_dev`, `size_t nstd_dev`, `const double * std_dev_k`, `size_t nstd_dev_k`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_convolve_u_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `const float * std_dev`, `size_t nstd_dev`, `const float * std_dev_k`, `size_t nstd_dev_k`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_correlate_u` | `const double * x`, `size_t nx`, `const double * k`, `size_t nk`, `const double * std_dev`, `size_t nstd_dev`, `const double * std_dev_k`, `size_t nstd_dev_k`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_correlate_u_f32` | `const float * x`, `size_t nx`, `const float * k`, `size_t nk`, `const float * std_dev`, `size_t nstd_dev`, `const float * std_dev_k`, `size_t nstd_dev_k`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_deconvolve_u` | `const double * y`, `size_t ny`, `const double * k`, `size_t nk`, `double snr`, `const double * std_dev`, `size_t nstd_dev`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_deconvolve_u_f32` | `const float * y`, `size_t ny`, `const float * k`, `size_t nk`, `float snr`, `const float * std_dev`, `size_t nstd_dev`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_deconvolve_nsr_u` | `const double * y`, `size_t ny`, `const double * k`, `size_t nk`, `const double * nsr`, `size_t nnsr`, `const double * std_dev`, `size_t nstd_dev`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_wiener_deconvolve_nsr_u_f32` | `const float * y`, `size_t ny`, `const float * k`, `size_t nk`, `const float * nsr`, `size_t nnsr`, `const float * std_dev`, `size_t nstd_dev`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_tikhonov_lcurve_u` | `const double * y`, `size_t ny`, `const double * k`, `size_t nk`, `const double * std_dev`, `size_t nstd_dev`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `double * lambda`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_tikhonov_lcurve_u_f32` | `const float * y`, `size_t ny`, `const float * k`, `size_t nk`, `const float * std_dev`, `size_t nstd_dev`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `float * lambda`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_tikhonov_lcurve` | `const double * y`, `size_t ny`, `const double * k`, `size_t nk`, `RmConvComplex * scratch`, `size_t nscratch`, `double * out`, `size_t nout`, `double * lambda`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_tikhonov_lcurve_f32` | `const float * y`, `size_t ny`, `const float * k`, `size_t nk`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * out`, `size_t nout`, `float * lambda`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_tikhonov_gcv_u` | `const double * y`, `size_t ny`, `const double * k`, `size_t nk`, `double lambda`, `const double * std_dev`, `size_t nstd_dev`, `double * work`, `size_t nwork`, `RmConvComplex * scratch`, `size_t nscratch`, `double * score`, `double * score_std`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_tikhonov_gcv_u_f32` | `const float * y`, `size_t ny`, `const float * k`, `size_t nk`, `float lambda`, `const float * std_dev`, `size_t nstd_dev`, `float * work`, `size_t nwork`, `RmConvComplex_f32 * scratch`, `size_t nscratch`, `float * score`, `float * score_std`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_output_len_3d` | `const size_t * shape`, `const size_t * k_shape`, `int32_t mode`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_output_len_3d_f32` | `const size_t * shape`, `const size_t * k_shape`, `int32_t mode`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_u3_work_len` | `const size_t * shape`, `const size_t * k_shape`, `int32_t mode`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_u3_work_len_f32` | `const size_t * shape`, `const size_t * k_shape`, `int32_t mode`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_convolve_3d` | `const double * x`, `size_t nx`, `const size_t * shape`, `const double * k`, `size_t nk`, `const size_t * k_shape`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_circular_convolve_3d_f32` | `const float * x`, `size_t nx`, `const size_t * shape`, `const float * k`, `size_t nk`, `const size_t * k_shape`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_3d` | `const double * x`, `size_t nx`, `const size_t * shape`, `const double * k`, `size_t nk`, `const size_t * k_shape`, `int32_t mode`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_3d_f32` | `const float * x`, `size_t nx`, `const size_t * shape`, `const float * k`, `size_t nk`, `const size_t * k_shape`, `int32_t mode`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_3d_u` | `const double * x`, `size_t nx`, `const size_t * shape`, `const double * k`, `size_t nk`, `const size_t * k_shape`, `const double * std_dev`, `size_t nstd_dev`, `const double * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `double * out_std`, `size_t nout_std`, `double * work`, `size_t nwork`, `double * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_3d_u_f32` | `const float * x`, `size_t nx`, `const size_t * shape`, `const float * k`, `size_t nk`, `const size_t * k_shape`, `const float * std_dev`, `size_t nstd_dev`, `const float * std_dev_k`, `size_t nstd_dev_k`, `int32_t mode`, `float * out_std`, `size_t nout_std`, `float * work`, `size_t nwork`, `float * out`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_exact_scratch_len` | `size_t nx`, `size_t nk`, `size_t * out`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_convolve_exact` | `const int64_t * x`, `size_t nx`, `const int64_t * k`, `size_t nk`, `uint64_t * scratch`, `size_t nscratch`, `uint64_t * out_lo`, `int64_t * out_hi`, `size_t nout`, `size_t * written`, `RmConvErrorDetail * detail`; returns int32_t |
| `rm_conv_error_kind` | `int32_t code`; returns int32_t |
| `rm_conv_error_kind_name` | `int32_t code`; returns const char * |
| `rm_conv_version` | ; returns const char * |

## Example with standard uncertainty

`cobol/tests/uncertainty.cob` is a complete executable example. It sets
`x = [1, 2, 3]`, `k = [1, 2]`, `std_dev = 0.125` and `std_dev_k = 0`.
Set `RM-out` and `RM-out-std` to the addresses of four-element FLOAT-LONG
arrays, then use:

```cobol
    perform rm-conv-convolve-u
    if RM-STATUS not = 0 stop run returning 1 end-if
    display ov(1) " +/- " sv(1)
```

This snippet prints the value 1 with standard uncertainty 0.125. The complete
test program also runs correlations and prints 2 with standard uncertainty 0.25. Link
`cobol/src/float_args.c` with the C library: it adapts COBOL's promoted
by-value floating arguments to the C f32 scalar parameters. Sample arrays
remain f32 arrays. The copybook paragraphs select those adapters automatically.

## Not yet in COBOL

Not in this language: baseline_asls_work_len, baseline_two_ranges, baseline_polynomial, baseline_asls, baseline_blank, baseline_blank_u, find_peaks_work_len, find_peaks, peak_area, peak_area_baseline, peak_area_u, peak_area_baseline_u, peak_resolution, peak_resolution_u, noise_std, peak_snr, peak_snr_u

Reason: the COBOL binding does not wrap the baseline and peak functions yet, because a peak record is a C structure that the COBOL call layer does not map; use the C library or Python for them.
