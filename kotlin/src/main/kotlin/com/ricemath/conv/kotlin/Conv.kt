// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Each function calls the Java class of the same name and does nothing else.

package com.ricemath.conv.kotlin

import com.ricemath.conv.Conv as JavaConv

/**
 * Allocation-scoped Java calls to the C convolution library.
 * Array lengths are inferred. Complex scratch is interleaved real/imaginary.
 * Methods copy mutable arrays back only after a successful call.
 * Separate calls may run concurrently with distinct mutable arrays.
 * /
 * public final class Conv {
 * private Conv() {}
 *
 * /** Calls `rm_conv_fft_len`.
 * @param nx count in samples
 * @param nk count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun fftLen(nx: Long, nk: Long): Long =
    JavaConv.fftLen(nx, nk)

/**
 * Calls `rm_conv_fft_len_f32`.
 * @param nx count in samples
 * @param nk count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun fftLenF32(nx: Long, nk: Long): Long =
    JavaConv.fftLenF32(nx, nk)

/**
 * Calls `rm_conv_fft_scratch_len`.
 * @param nx count in samples
 * @param nk count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun fftScratchLen(nx: Long, nk: Long): Long =
    JavaConv.fftScratchLen(nx, nk)

/**
 * Calls `rm_conv_fft_scratch_len_f32`.
 * @param nx count in samples
 * @param nk count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun fftScratchLenF32(nx: Long, nk: Long): Long =
    JavaConv.fftScratchLenF32(nx, nk)

/**
 * Calls `rm_conv_oa_block_len`.
 * @param nx count in samples
 * @param nk count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun oaBlockLen(nx: Long, nk: Long): Long =
    JavaConv.oaBlockLen(nx, nk)

/**
 * Calls `rm_conv_oa_block_len_f32`.
 * @param nx count in samples
 * @param nk count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun oaBlockLenF32(nx: Long, nk: Long): Long =
    JavaConv.oaBlockLenF32(nx, nk)

/**
 * Calls `rm_conv_oa_scratch_len`.
 * @param nx count in samples
 * @param nk count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun oaScratchLen(nx: Long, nk: Long): Long =
    JavaConv.oaScratchLen(nx, nk)

/**
 * Calls `rm_conv_oa_scratch_len_f32`.
 * @param nx count in samples
 * @param nk count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun oaScratchLenF32(nx: Long, nk: Long): Long =
    JavaConv.oaScratchLenF32(nx, nk)

/**
 * Calls `rm_conv_stream_scratch_len`.
 * @param nk count in samples
 * @param block count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun streamScratchLen(nk: Long, block: Long): Long =
    JavaConv.streamScratchLen(nk, block)

/**
 * Calls `rm_conv_stream_scratch_len_f32`.
 * @param nk count in samples
 * @param block count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun streamScratchLenF32(nk: Long, block: Long): Long =
    JavaConv.streamScratchLenF32(nk, block)

/**
 * Calls `rm_conv_wiener_scratch_len`.
 * @param ny count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun wienerScratchLen(ny: Long): Long =
    JavaConv.wienerScratchLen(ny)

/**
 * Calls `rm_conv_wiener_scratch_len_f32`.
 * @param ny count in samples
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun wienerScratchLenF32(ny: Long): Long =
    JavaConv.wienerScratchLenF32(ny)

/**
 * Calls `rm_conv_circular_convolve`.
 * @param x input signal samples
 * @param k kernel weights
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun circularConvolve(x: DoubleArray, k: DoubleArray, out: DoubleArray): Long =
    JavaConv.circularConvolve(x, k, out)

/**
 * Calls `rm_conv_circular_convolve_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun circularConvolve(x: FloatArray, k: FloatArray, out: FloatArray): Long =
    JavaConv.circularConvolve(x, k, out)

/**
 * Calls `rm_conv_circular_correlate`.
 * @param x input signal samples
 * @param k kernel weights
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun circularCorrelate(x: DoubleArray, k: DoubleArray, out: DoubleArray): Long =
    JavaConv.circularCorrelate(x, k, out)

/**
 * Calls `rm_conv_circular_correlate_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun circularCorrelate(x: FloatArray, k: FloatArray, out: FloatArray): Long =
    JavaConv.circularCorrelate(x, k, out)

/**
 * Calls `rm_conv_circular_convolve_2d`.
 * @param x input signal samples
 * @param rows count in samples
 * @param k kernel weights
 * @param k_rows count in samples
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun circularConvolve2d(x: DoubleArray, rows: Long, k: DoubleArray, k_rows: Long, out: DoubleArray): Long =
    JavaConv.circularConvolve2d(x, rows, k, k_rows, out)

/**
 * Calls `rm_conv_circular_convolve_2d_f32`.
 * @param x input signal samples
 * @param rows count in samples
 * @param k kernel weights
 * @param k_rows count in samples
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun circularConvolve2d(x: FloatArray, rows: Long, k: FloatArray, k_rows: Long, out: FloatArray): Long =
    JavaConv.circularConvolve2d(x, rows, k, k_rows, out)

/**
 * Calls `rm_conv_circular_correlate_2d`.
 * @param x input signal samples
 * @param rows count in samples
 * @param k kernel weights
 * @param k_rows count in samples
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun circularCorrelate2d(x: DoubleArray, rows: Long, k: DoubleArray, k_rows: Long, out: DoubleArray): Long =
    JavaConv.circularCorrelate2d(x, rows, k, k_rows, out)

/**
 * Calls `rm_conv_circular_correlate_2d_f32`.
 * @param x input signal samples
 * @param rows count in samples
 * @param k kernel weights
 * @param k_rows count in samples
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun circularCorrelate2d(x: FloatArray, rows: Long, k: FloatArray, k_rows: Long, out: FloatArray): Long =
    JavaConv.circularCorrelate2d(x, rows, k, k_rows, out)

/**
 * Calls `rm_conv_convolve`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun convolve(x: DoubleArray, k: DoubleArray, mode: Int = 0, out: DoubleArray): Long =
    JavaConv.convolve(x, k, mode, out)

/**
 * Calls `rm_conv_convolve_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun convolve(x: FloatArray, k: FloatArray, mode: Int = 0, out: FloatArray): Long =
    JavaConv.convolve(x, k, mode, out)

/**
 * Calls `rm_conv_correlate`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun correlate(x: DoubleArray, k: DoubleArray, mode: Int = 0, out: DoubleArray): Long =
    JavaConv.correlate(x, k, mode, out)

/**
 * Calls `rm_conv_correlate_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun correlate(x: FloatArray, k: FloatArray, mode: Int = 0, out: FloatArray): Long =
    JavaConv.correlate(x, k, mode, out)

/**
 * Calls `rm_conv_fftconvolve`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun fftconvolve(x: DoubleArray, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.fftconvolve(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_fftconvolve_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun fftconvolve(x: FloatArray, k: FloatArray, mode: Int = 0, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.fftconvolve(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_fftcorrelate`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun fftcorrelate(x: DoubleArray, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.fftcorrelate(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_fftcorrelate_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun fftcorrelate(x: FloatArray, k: FloatArray, mode: Int = 0, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.fftcorrelate(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_output_len`.
 * @param nx count in samples
 * @param nk count in samples
 * @param mode 0 full, 1 same, 2 valid
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun outputLen(nx: Long, nk: Long, mode: Int = 0): Long =
    JavaConv.outputLen(nx, nk, mode)

/**
 * Calls `rm_conv_output_len_f32`.
 * @param nx count in samples
 * @param nk count in samples
 * @param mode 0 full, 1 same, 2 valid
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun outputLenF32(nx: Long, nk: Long, mode: Int = 0): Long =
    JavaConv.outputLenF32(nx, nk, mode)

/**
 * Calls `rm_conv_method_cost`.
 * @param method 0 direct, 1 FFT, 2 overlap-add
 * @param nx count in samples
 * @param nk count in samples
 * @param complex 0 real or 1 complex
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun methodCost(method: Int, nx: Long, nk: Long, complex: Int): Long =
    JavaConv.methodCost(method, nx, nk, complex)

/**
 * Calls `rm_conv_method_cost_f32`.
 * @param method 0 direct, 1 FFT, 2 overlap-add
 * @param nx count in samples
 * @param nk count in samples
 * @param complex 0 real or 1 complex
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun methodCostF32(method: Int, nx: Long, nk: Long, complex: Int): Long =
    JavaConv.methodCostF32(method, nx, nk, complex)

/**
 * Calls `rm_conv_choose_method`.
 * @param nx count in samples
 * @param nk count in samples
 * @param complex 0 real or 1 complex
 * @param finite 0 nonfinite or 1 finite
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun chooseMethod(nx: Long, nk: Long, complex: Int, finite: Int): Int =
    JavaConv.chooseMethod(nx, nk, complex, finite)

/**
 * Calls `rm_conv_choose_method_f32`.
 * @param nx count in samples
 * @param nk count in samples
 * @param complex 0 real or 1 complex
 * @param finite 0 nonfinite or 1 finite
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun chooseMethodF32(nx: Long, nk: Long, complex: Int, finite: Int): Int =
    JavaConv.chooseMethodF32(nx, nk, complex, finite)

/**
 * Calls `rm_conv_oaconvolve`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun oaconvolve(x: DoubleArray, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.oaconvolve(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_oaconvolve_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun oaconvolve(x: FloatArray, k: FloatArray, mode: Int = 0, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.oaconvolve(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_oacorrelate`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun oacorrelate(x: DoubleArray, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.oacorrelate(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_oacorrelate_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun oacorrelate(x: FloatArray, k: FloatArray, mode: Int = 0, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.oacorrelate(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_convolve_auto`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun convolveAuto(x: DoubleArray, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.convolveAuto(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_convolve_auto_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun convolveAuto(x: FloatArray, k: FloatArray, mode: Int = 0, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.convolveAuto(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_correlate_auto`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun correlateAuto(x: DoubleArray, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.correlateAuto(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_correlate_auto_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun correlateAuto(x: FloatArray, k: FloatArray, mode: Int = 0, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.correlateAuto(x, k, mode, scratch, out)

/**
 * Calls `rm_conv_convolve_batch`.
 * @param x input signal samples
 * @param lens signal lengths in samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun convolveBatch(x: DoubleArray, lens: LongArray, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.convolveBatch(x, lens, k, mode, scratch, out)

/**
 * Calls `rm_conv_convolve_batch_f32`.
 * @param x input signal samples
 * @param lens signal lengths in samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun convolveBatch(x: FloatArray, lens: LongArray, k: FloatArray, mode: Int = 0, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.convolveBatch(x, lens, k, mode, scratch, out)

/**
 * Calls `rm_conv_correlate_batch`.
 * @param x input signal samples
 * @param lens signal lengths in samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun correlateBatch(x: DoubleArray, lens: LongArray, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.correlateBatch(x, lens, k, mode, scratch, out)

/**
 * Calls `rm_conv_correlate_batch_f32`.
 * @param x input signal samples
 * @param lens signal lengths in samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun correlateBatch(x: FloatArray, lens: LongArray, k: FloatArray, mode: Int = 0, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.correlateBatch(x, lens, k, mode, scratch, out)

/**
 * Calls `rm_conv_convolve_axis`.
 * @param x input signal samples
 * @param shape rows and columns
 * @param axis count in samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param lane axis work buffer
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun convolveAxis(x: DoubleArray, shape: LongArray, axis: Long, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, lane: DoubleArray, out: DoubleArray): Long =
    JavaConv.convolveAxis(x, shape, axis, k, mode, scratch, lane, out)

/**
 * Calls `rm_conv_convolve_axis_f32`.
 * @param x input signal samples
 * @param shape rows and columns
 * @param axis count in samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param lane axis work buffer
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun convolveAxis(x: FloatArray, shape: LongArray, axis: Long, k: FloatArray, mode: Int = 0, scratch: FloatArray, lane: FloatArray, out: FloatArray): Long =
    JavaConv.convolveAxis(x, shape, axis, k, mode, scratch, lane, out)

/**
 * Calls `rm_conv_correlate_axis`.
 * @param x input signal samples
 * @param shape rows and columns
 * @param axis count in samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param lane axis work buffer
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun correlateAxis(x: DoubleArray, shape: LongArray, axis: Long, k: DoubleArray, mode: Int = 0, scratch: DoubleArray, lane: DoubleArray, out: DoubleArray): Long =
    JavaConv.correlateAxis(x, shape, axis, k, mode, scratch, lane, out)

/**
 * Calls `rm_conv_correlate_axis_f32`.
 * @param x input signal samples
 * @param shape rows and columns
 * @param axis count in samples
 * @param k kernel weights
 * @param mode 0 full, 1 same, 2 valid
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param lane axis work buffer
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun correlateAxis(x: FloatArray, shape: LongArray, axis: Long, k: FloatArray, mode: Int = 0, scratch: FloatArray, lane: FloatArray, out: FloatArray): Long =
    JavaConv.correlateAxis(x, shape, axis, k, mode, scratch, lane, out)

/**
 * Calls `rm_conv_overlap_save`.
 * @param x input signal samples
 * @param k kernel weights
 * @param block count in samples
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param history mutable stream history
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun overlapSave(x: DoubleArray, k: DoubleArray, block: Long, scratch: DoubleArray, history: DoubleArray, out: DoubleArray): Long =
    JavaConv.overlapSave(x, k, block, scratch, history, out)

/**
 * Calls `rm_conv_overlap_save_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param block count in samples
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param history mutable stream history
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun overlapSave(x: FloatArray, k: FloatArray, block: Long, scratch: FloatArray, history: FloatArray, out: FloatArray): Long =
    JavaConv.overlapSave(x, k, block, scratch, history, out)

/**
 * Calls `rm_conv_direct_fir`.
 * @param x input signal samples
 * @param k kernel weights
 * @param history mutable stream history
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun directFir(x: DoubleArray, k: DoubleArray, history: DoubleArray, out: DoubleArray): Long =
    JavaConv.directFir(x, k, history, out)

/**
 * Calls `rm_conv_direct_fir_f32`.
 * @param x input signal samples
 * @param k kernel weights
 * @param history mutable stream history
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun directFir(x: FloatArray, k: FloatArray, history: FloatArray, out: FloatArray): Long =
    JavaConv.directFir(x, k, history, out)

/**
 * Calls `rm_conv_wiener_deconvolve`.
 * @param y measured signal samples
 * @param k kernel weights
 * @param snr signal-to-noise power ratio
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun wienerDeconvolve(y: DoubleArray, k: DoubleArray, snr: Double, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.wienerDeconvolve(y, k, snr, scratch, out)

/**
 * Calls `rm_conv_wiener_deconvolve_f32`.
 * @param y measured signal samples
 * @param k kernel weights
 * @param snr signal-to-noise power ratio
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun wienerDeconvolve(y: FloatArray, k: FloatArray, snr: Float, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.wienerDeconvolve(y, k, snr, scratch, out)

/**
 * Calls `rm_conv_wiener_deconvolve_nsr`.
 * @param y measured signal samples
 * @param k kernel weights
 * @param nsr noise-to-signal power ratios
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun wienerDeconvolveNsr(y: DoubleArray, k: DoubleArray, nsr: DoubleArray, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.wienerDeconvolveNsr(y, k, nsr, scratch, out)

/**
 * Calls `rm_conv_wiener_deconvolve_nsr_f32`.
 * @param y measured signal samples
 * @param k kernel weights
 * @param nsr noise-to-signal power ratios
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun wienerDeconvolveNsr(y: FloatArray, k: FloatArray, nsr: FloatArray, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.wienerDeconvolveNsr(y, k, nsr, scratch, out)

/**
 * Calls `rm_conv_tikhonov_gcv`.
 * @param y measured signal samples
 * @param k kernel weights
 * @param lambda regularization weight
 * @param scratch caller work buffer; complex pairs for FFT methods
 *
 * @return dimensionless generalized cross-validation value
 * @throws ConvException if the C library rejects an argument
 */
fun tikhonovGcv(y: DoubleArray, k: DoubleArray, lambda: Double, scratch: DoubleArray): Double =
    JavaConv.tikhonovGcv(y, k, lambda, scratch)

/**
 * Calls `rm_conv_tikhonov_gcv_f32`.
 * @param y measured signal samples
 * @param k kernel weights
 * @param lambda regularization weight
 * @param scratch caller work buffer; complex pairs for FFT methods
 *
 * @return dimensionless generalized cross-validation value
 * @throws ConvException if the C library rejects an argument
 */
fun tikhonovGcv(y: FloatArray, k: FloatArray, lambda: Float, scratch: FloatArray): Float =
    JavaConv.tikhonovGcv(y, k, lambda, scratch)

/**
 * Calls `rm_conv_richardson_lucy`.
 * @param y measured signal samples
 * @param k kernel weights
 * @param iterations dimensionless iteration count
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun richardsonLucy(y: DoubleArray, k: DoubleArray, iterations: Long, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.richardsonLucy(y, k, iterations, scratch, out)

/**
 * Calls `rm_conv_richardson_lucy_f32`.
 * @param y measured signal samples
 * @param k kernel weights
 * @param iterations dimensionless iteration count
 * @param scratch caller work buffer; complex pairs for FFT methods
 * @param out caller output buffer
 *
 * @return written sample count or scalar helper result
 * @throws ConvException if the C library rejects an argument
 */
fun richardsonLucy(y: FloatArray, k: FloatArray, iterations: Long, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.richardsonLucy(y, k, iterations, scratch, out)

/**
 * Decodes a native error category.
 * @param code encoded native code
 * @return kind
 */
fun errorKind(code: Int): com.ricemath.conv.ConvException.Kind =
    JavaConv.errorKind(code)

/**
 * Reads a native error category name.
 * @param code encoded native code
 * @return name */
 * // The reviewed FFM boundary loads this header ABI and reads its static NUL-terminated strings.
 * @SuppressWarnings("restricted")
 * public static String errorKindName(int code) {
 * return ((MemorySegment) Native.invoke("rm_conv_error_kind_name", "i", 'p', code))
 * .reinterpret(64).getString(0);
 * }
 * /** Reads the library version.
 * @return version string */
 * // The reviewed FFM boundary loads this header ABI and reads its static NUL-terminated strings.
 * @SuppressWarnings("restricted")
 * public static String version() {
 * return ((MemorySegment) Native.invoke("rm_conv_version", "", 'p'))
 * .reinterpret(64).getString(0);
 * }
 *
 * /** Calls `rm_conv_u_work_len`.
 * @param nx caller input or buffer in C units
 * @param nk caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun uWorkLen(nx: Long, nk: Long, mode: Int = 0): Long =
    JavaConv.uWorkLen(nx, nk, mode)

/**
 * Calls `rm_conv_u_work_len_f32`.
 * @param nx caller input or buffer in C units
 * @param nk caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun uWorkLenF32(nx: Long, nk: Long, mode: Int = 0): Long =
    JavaConv.uWorkLenF32(nx, nk, mode)

/**
 * Calls `rm_conv_convolve_u`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun convolveU(x: DoubleArray, k: DoubleArray, stdDev: DoubleArray, stdDevK: DoubleArray, mode: Int = 0, outStd: DoubleArray, work: DoubleArray, out: DoubleArray): Long =
    JavaConv.convolveU(x, k, stdDev, stdDevK, mode, outStd, work, out)

/**
 * Calls `rm_conv_convolve_u_f32`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun convolveU(x: FloatArray, k: FloatArray, stdDev: FloatArray, stdDevK: FloatArray, mode: Int = 0, outStd: FloatArray, work: FloatArray, out: FloatArray): Long =
    JavaConv.convolveU(x, k, stdDev, stdDevK, mode, outStd, work, out)

/**
 * Calls `rm_conv_correlate_u`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun correlateU(x: DoubleArray, k: DoubleArray, stdDev: DoubleArray, stdDevK: DoubleArray, mode: Int = 0, outStd: DoubleArray, work: DoubleArray, out: DoubleArray): Long =
    JavaConv.correlateU(x, k, stdDev, stdDevK, mode, outStd, work, out)

/**
 * Calls `rm_conv_correlate_u_f32`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun correlateU(x: FloatArray, k: FloatArray, stdDev: FloatArray, stdDevK: FloatArray, mode: Int = 0, outStd: FloatArray, work: FloatArray, out: FloatArray): Long =
    JavaConv.correlateU(x, k, stdDev, stdDevK, mode, outStd, work, out)

/**
 * Calls `rm_conv_fftconvolve_u`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun fftconvolveU(x: DoubleArray, k: DoubleArray, stdDev: DoubleArray, stdDevK: DoubleArray, mode: Int = 0, outStd: DoubleArray, work: DoubleArray, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.fftconvolveU(x, k, stdDev, stdDevK, mode, outStd, work, scratch, out)

/**
 * Calls `rm_conv_fftconvolve_u_f32`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun fftconvolveU(x: FloatArray, k: FloatArray, stdDev: FloatArray, stdDevK: FloatArray, mode: Int = 0, outStd: FloatArray, work: FloatArray, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.fftconvolveU(x, k, stdDev, stdDevK, mode, outStd, work, scratch, out)

/**
 * Calls `rm_conv_fftcorrelate_u`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun fftcorrelateU(x: DoubleArray, k: DoubleArray, stdDev: DoubleArray, stdDevK: DoubleArray, mode: Int = 0, outStd: DoubleArray, work: DoubleArray, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.fftcorrelateU(x, k, stdDev, stdDevK, mode, outStd, work, scratch, out)

/**
 * Calls `rm_conv_fftcorrelate_u_f32`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun fftcorrelateU(x: FloatArray, k: FloatArray, stdDev: FloatArray, stdDevK: FloatArray, mode: Int = 0, outStd: FloatArray, work: FloatArray, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.fftcorrelateU(x, k, stdDev, stdDevK, mode, outStd, work, scratch, out)

/**
 * Calls `rm_conv_oaconvolve_u`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun oaconvolveU(x: DoubleArray, k: DoubleArray, stdDev: DoubleArray, stdDevK: DoubleArray, mode: Int = 0, outStd: DoubleArray, work: DoubleArray, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.oaconvolveU(x, k, stdDev, stdDevK, mode, outStd, work, scratch, out)

/**
 * Calls `rm_conv_oaconvolve_u_f32`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun oaconvolveU(x: FloatArray, k: FloatArray, stdDev: FloatArray, stdDevK: FloatArray, mode: Int = 0, outStd: FloatArray, work: FloatArray, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.oaconvolveU(x, k, stdDev, stdDevK, mode, outStd, work, scratch, out)

/**
 * Calls `rm_conv_oacorrelate_u`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun oacorrelateU(x: DoubleArray, k: DoubleArray, stdDev: DoubleArray, stdDevK: DoubleArray, mode: Int = 0, outStd: DoubleArray, work: DoubleArray, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.oacorrelateU(x, k, stdDev, stdDevK, mode, outStd, work, scratch, out)

/**
 * Calls `rm_conv_oacorrelate_u_f32`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun oacorrelateU(x: FloatArray, k: FloatArray, stdDev: FloatArray, stdDevK: FloatArray, mode: Int = 0, outStd: FloatArray, work: FloatArray, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.oacorrelateU(x, k, stdDev, stdDevK, mode, outStd, work, scratch, out)

/**
 * Calls `rm_conv_circular_convolve_u`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun circularConvolveU(x: DoubleArray, k: DoubleArray, stdDev: DoubleArray, stdDevK: DoubleArray, outStd: DoubleArray, work: DoubleArray, out: DoubleArray): Long =
    JavaConv.circularConvolveU(x, k, stdDev, stdDevK, outStd, work, out)

/**
 * Calls `rm_conv_circular_convolve_u_f32`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun circularConvolveU(x: FloatArray, k: FloatArray, stdDev: FloatArray, stdDevK: FloatArray, outStd: FloatArray, work: FloatArray, out: FloatArray): Long =
    JavaConv.circularConvolveU(x, k, stdDev, stdDevK, outStd, work, out)

/**
 * Calls `rm_conv_circular_correlate_u`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun circularCorrelateU(x: DoubleArray, k: DoubleArray, stdDev: DoubleArray, stdDevK: DoubleArray, outStd: DoubleArray, work: DoubleArray, out: DoubleArray): Long =
    JavaConv.circularCorrelateU(x, k, stdDev, stdDevK, outStd, work, out)

/**
 * Calls `rm_conv_circular_correlate_u_f32`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun circularCorrelateU(x: FloatArray, k: FloatArray, stdDev: FloatArray, stdDevK: FloatArray, outStd: FloatArray, work: FloatArray, out: FloatArray): Long =
    JavaConv.circularCorrelateU(x, k, stdDev, stdDevK, outStd, work, out)

/**
 * Calls `rm_conv_wiener_deconvolve_u`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param snr caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun wienerDeconvolveU(y: DoubleArray, k: DoubleArray, snr: Double, stdDev: DoubleArray, outStd: DoubleArray, work: DoubleArray, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.wienerDeconvolveU(y, k, snr, stdDev, outStd, work, scratch, out)

/**
 * Calls `rm_conv_wiener_deconvolve_u_f32`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param snr caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun wienerDeconvolveU(y: FloatArray, k: FloatArray, snr: Float, stdDev: FloatArray, outStd: FloatArray, work: FloatArray, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.wienerDeconvolveU(y, k, snr, stdDev, outStd, work, scratch, out)

/**
 * Calls `rm_conv_wiener_deconvolve_nsr_u`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param nsr caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun wienerDeconvolveNsrU(y: DoubleArray, k: DoubleArray, nsr: DoubleArray, stdDev: DoubleArray, outStd: DoubleArray, work: DoubleArray, scratch: DoubleArray, out: DoubleArray): Long =
    JavaConv.wienerDeconvolveNsrU(y, k, nsr, stdDev, outStd, work, scratch, out)

/**
 * Calls `rm_conv_wiener_deconvolve_nsr_u_f32`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param nsr caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun wienerDeconvolveNsrU(y: FloatArray, k: FloatArray, nsr: FloatArray, stdDev: FloatArray, outStd: FloatArray, work: FloatArray, scratch: FloatArray, out: FloatArray): Long =
    JavaConv.wienerDeconvolveNsrU(y, k, nsr, stdDev, outStd, work, scratch, out)

/**
 * Calls `rm_conv_tikhonov_lcurve_u`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun tikhonovLcurveU(y: DoubleArray, k: DoubleArray, stdDev: DoubleArray, outStd: DoubleArray, work: DoubleArray, scratch: DoubleArray, out: DoubleArray): Double =
    JavaConv.tikhonovLcurveU(y, k, stdDev, outStd, work, scratch, out)

/**
 * Calls `rm_conv_tikhonov_lcurve_u_f32`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun tikhonovLcurveU(y: FloatArray, k: FloatArray, stdDev: FloatArray, outStd: FloatArray, work: FloatArray, scratch: FloatArray, out: FloatArray): Float =
    JavaConv.tikhonovLcurveU(y, k, stdDev, outStd, work, scratch, out)

/**
 * Calls `rm_conv_tikhonov_lcurve`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun tikhonovLcurve(y: DoubleArray, k: DoubleArray, scratch: DoubleArray, out: DoubleArray): Double =
    JavaConv.tikhonovLcurve(y, k, scratch, out)

/**
 * Calls `rm_conv_tikhonov_lcurve_f32`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun tikhonovLcurve(y: FloatArray, k: FloatArray, scratch: FloatArray, out: FloatArray): Float =
    JavaConv.tikhonovLcurve(y, k, scratch, out)

/**
 * Calls `rm_conv_tikhonov_gcv_u`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param lambda caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param scoreStd caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun tikhonovGcvU(y: DoubleArray, k: DoubleArray, lambda: Double, stdDev: DoubleArray, work: DoubleArray, scratch: DoubleArray, scoreStd: DoubleArray): Double =
    JavaConv.tikhonovGcvU(y, k, lambda, stdDev, work, scratch, scoreStd)

/**
 * Calls `rm_conv_tikhonov_gcv_u_f32`.
 * @param y caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param lambda caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param scoreStd caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun tikhonovGcvU(y: FloatArray, k: FloatArray, lambda: Float, stdDev: FloatArray, work: FloatArray, scratch: FloatArray, scoreStd: FloatArray): Float =
    JavaConv.tikhonovGcvU(y, k, lambda, stdDev, work, scratch, scoreStd)

/**
 * Calls `rm_conv_output_len_3d`.
 * @param shape caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun outputLen3d(shape: LongArray, kShape: LongArray, mode: Int = 0): Long =
    JavaConv.outputLen3d(shape, kShape, mode)

/**
 * Calls `rm_conv_output_len_3d_f32`.
 * @param shape caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun outputLen3dF32(shape: LongArray, kShape: LongArray, mode: Int = 0): Long =
    JavaConv.outputLen3dF32(shape, kShape, mode)

/**
 * Calls `rm_conv_u3_work_len`.
 * @param shape caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun u3WorkLen(shape: LongArray, kShape: LongArray, mode: Int = 0): Long =
    JavaConv.u3WorkLen(shape, kShape, mode)

/**
 * Calls `rm_conv_u3_work_len_f32`.
 * @param shape caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun u3WorkLenF32(shape: LongArray, kShape: LongArray, mode: Int = 0): Long =
    JavaConv.u3WorkLenF32(shape, kShape, mode)

/**
 * Calls `rm_conv_circular_convolve_3d`.
 * @param x caller input or buffer in C units
 * @param shape caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun circularConvolve3d(x: DoubleArray, shape: LongArray, k: DoubleArray, kShape: LongArray, out: DoubleArray): Long =
    JavaConv.circularConvolve3d(x, shape, k, kShape, out)

/**
 * Calls `rm_conv_circular_convolve_3d_f32`.
 * @param x caller input or buffer in C units
 * @param shape caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun circularConvolve3d(x: FloatArray, shape: LongArray, k: FloatArray, kShape: LongArray, out: FloatArray): Long =
    JavaConv.circularConvolve3d(x, shape, k, kShape, out)

/**
 * Calls `rm_conv_convolve_3d`.
 * @param x caller input or buffer in C units
 * @param shape caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun convolve3d(x: DoubleArray, shape: LongArray, k: DoubleArray, kShape: LongArray, mode: Int = 0, out: DoubleArray): Long =
    JavaConv.convolve3d(x, shape, k, kShape, mode, out)

/**
 * Calls `rm_conv_convolve_3d_f32`.
 * @param x caller input or buffer in C units
 * @param shape caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun convolve3d(x: FloatArray, shape: LongArray, k: FloatArray, kShape: LongArray, mode: Int = 0, out: FloatArray): Long =
    JavaConv.convolve3d(x, shape, k, kShape, mode, out)

/**
 * Calls `rm_conv_convolve_3d_u`.
 * @param x caller input or buffer in C units
 * @param shape caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun convolve3dU(x: DoubleArray, shape: LongArray, k: DoubleArray, kShape: LongArray, stdDev: DoubleArray, stdDevK: DoubleArray, mode: Int = 0, outStd: DoubleArray, work: DoubleArray, out: DoubleArray): Long =
    JavaConv.convolve3dU(x, shape, k, kShape, stdDev, stdDevK, mode, outStd, work, out)

/**
 * Calls `rm_conv_convolve_3d_u_f32`.
 * @param x caller input or buffer in C units
 * @param shape caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param kShape caller input or buffer in C units
 * @param stdDev caller input or buffer in C units
 * @param stdDevK caller input or buffer in C units
 * @param mode caller input or buffer in C units
 * @param outStd caller input or buffer in C units
 * @param work caller input or buffer in C units
 * @param out caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun convolve3dU(x: FloatArray, shape: LongArray, k: FloatArray, kShape: LongArray, stdDev: FloatArray, stdDevK: FloatArray, mode: Int = 0, outStd: FloatArray, work: FloatArray, out: FloatArray): Long =
    JavaConv.convolve3dU(x, shape, k, kShape, stdDev, stdDevK, mode, outStd, work, out)

/**
 * Calls `rm_conv_exact_scratch_len`.
 * @param nx caller input or buffer in C units
 * @param nk caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun exactScratchLen(nx: Long, nk: Long): Long =
    JavaConv.exactScratchLen(nx, nk)

/**
 * Calls `rm_conv_convolve_exact`.
 * @param x caller input or buffer in C units
 * @param k caller input or buffer in C units
 * @param scratch caller input or buffer in C units
 * @param outLo caller input or buffer in C units
 * @param outHi caller input or buffer in C units
 * @return scalar result or written count
 * @throws ConvException when the native input is invalid
 */
fun convolveExact(x: LongArray, k: LongArray, scratch: LongArray, outLo: LongArray, outHi: LongArray): Long =
    JavaConv.convolveExact(x, k, scratch, outLo, outHi)

/**
 * Output array of the shared call helper: copied back after a successful call. */
 * private record Out(Object array) {}
 *
 * /** Pointer-only array of the shared call helper: no length argument follows it. */
 * private record Ptr(Object array) {}
 *
 * /** Calls one export; returns the written count or helper result. */
 * private static long call(String symbol, Object... args) {
 * long[] slots = run(symbol, true, args);
 * return slots[slots.length - 1];
 * }
 *
 * /** Result slot of the shared run helper: one 8-byte word that the export fills. */
 * private record Res() {}
 *
 * /** Peak array of the shared run helper; ten doubles per peak, in the order of the C struct. */
 * private record Peaks(double[] fields, boolean f32, boolean out) {}
 *
 * private static long peakStride(boolean f32) {
 * return f32 ? 56 : 80;
 * }
 *
 * private static void putPeak(MemorySegment m, long at, double[] f, int i, boolean f32) {
 * int o = i * 10;
 * m.set(ValueLayout.JAVA_LONG, at, (long) f[o]);
 * m.set(ValueLayout.JAVA_LONG, at + (f32 ? 24 : 40), (long) f[o + 5]);
 * m.set(ValueLayout.JAVA_LONG, at + (f32 ? 32 : 48), (long) f[o + 6]);
 * int[] reals = {1, 2, 3, 4, 7, 8, 9};
 * long[] offsets = f32 ? new long[]{8, 12, 16, 20, 40, 44, 48} : new long[]{8, 16, 24, 32, 56, 64, 72};
 * for (int k = 0; k < reals.length; k++) {
 * if (f32) m.set(ValueLayout.JAVA_FLOAT, at + offsets[k], (float) f[o + reals[k]]);
 * else m.set(ValueLayout.JAVA_DOUBLE, at + offsets[k], f[o + reals[k]]);
 * }
 * }
 *
 * private static void getPeak(MemorySegment m, long at, double[] f, int i, boolean f32) {
 * int o = i * 10;
 * f[o] = m.get(ValueLayout.JAVA_LONG, at);
 * f[o + 5] = m.get(ValueLayout.JAVA_LONG, at + (f32 ? 24 : 40));
 * f[o + 6] = m.get(ValueLayout.JAVA_LONG, at + (f32 ? 32 : 48));
 * int[] reals = {1, 2, 3, 4, 7, 8, 9};
 * long[] offsets = f32 ? new long[]{8, 12, 16, 20, 40, 44, 48} : new long[]{8, 16, 24, 32, 56, 64, 72};
 * for (int k = 0; k < reals.length; k++)
 * f[o + reals[k]] = f32 ? m.get(ValueLayout.JAVA_FLOAT, at + offsets[k])
 * : m.get(ValueLayout.JAVA_DOUBLE, at + offsets[k]);
 * }
 *
 * /** Runs one export and returns the raw words of its result slots; a written count slot comes last when asked. */
 * private static long[] run(String symbol, boolean written, Object... args) {
 * try (Arena arena = Arena.ofConfined()) {
 * MemorySegment detail = arena.allocate(208, 8);
 * StringBuilder signature = new StringBuilder();
 * java.util.List<Object> values = new java.util.ArrayList<>();
 * java.util.List<MemorySegment> segments = new java.util.ArrayList<>();
 * java.util.List<Object> targets = new java.util.ArrayList<>();
 * java.util.List<MemorySegment> slots = new java.util.ArrayList<>();
 * for (Object arg : args) {
 * if (arg instanceof Res) {
 * MemorySegment slot = arena.allocate(8, 8);
 * slots.add(slot);
 * values.add(slot);
 * signature.append('p');
 * continue;
 * }
 * if (arg instanceof Peaks pk) {
 * int n = pk.fields().length / 10;
 * long stride = peakStride(pk.f32());
 * MemorySegment memory = arena.allocate(Math.max(8, n * stride), 8);
 * for (int i = 0; i < n; i++) putPeak(memory, i * stride, pk.fields(), i, pk.f32());
 * values.add(memory);
 * signature.append('p');
 * if (pk.out()) {
 * values.add((long) n);
 * signature.append('l');
 * segments.add(memory);
 * targets.add(pk);
 * }
 * continue;
 * }
 * Object array = arg instanceof Out o ? o.array() : arg instanceof Ptr p ? p.array() : arg;
 * if (array instanceof double[] || array instanceof float[] || array instanceof long[]) {
 * MemorySegment memory = Native.array(arena, array);
 * values.add(memory);
 * signature.append('p');
 * if (!(arg instanceof Ptr)) {
 * values.add((long) java.lang.reflect.Array.getLength(array));
 * signature.append('l');
 * }
 * if (arg instanceof Out) {
 * segments.add(memory);
 * targets.add(array);
 * }
 * } else {
 * values.add(arg);
 * signature.append(arg instanceof Long ? 'l' : arg instanceof Integer ? 'i'
 * : arg instanceof Float ? 'f' : 'd');
 * }
 * }
 * if (written) {
 * MemorySegment slot = arena.allocate(8, 8);
 * slots.add(slot);
 * values.add(slot);
 * signature.append('p');
 * }
 * values.add(detail);
 * signature.append('p');
 * Native.check((int) Native.invoke(symbol, signature.toString(), 'i', values.toArray()), detail);
 * for (int i = 0; i < targets.size(); i++) {
 * if (targets.get(i) instanceof Peaks pk) {
 * long stride = peakStride(pk.f32());
 * for (int k = 0; k < pk.fields().length / 10; k++)
 * getPeak(segments.get(i), k * stride, pk.fields(), k, pk.f32());
 * } else Native.copy(segments.get(i), targets.get(i));
 * }
 * long[] words = new long[slots.size()];
 * for (int i = 0; i < words.length; i++) words[i] = slots.get(i).get(ValueLayout.JAVA_LONG, 0);
 * return words;
 * }
 * }
 *
 * /** Calls `rm_conv_upfirdn_len`.
 * @param nx signal length in samples
 * @param nh filter length in samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @return output length in samples
 */
fun upfirdnLen(nx: Long, nh: Long, up: Long, down: Long): Long =
    JavaConv.upfirdnLen(nx, nh, up, down)

/**
 * Calls `rm_conv_upfirdn_len_f32`.
 * @param nx signal length in samples
 * @param nh filter length in samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @return output length in samples
 */
fun upfirdnLenF32(nx: Long, nh: Long, up: Long, down: Long): Long =
    JavaConv.upfirdnLenF32(nx, nh, up, down)

/**
 * Calls `rm_conv_resample_poly_len`.
 * @param nx signal length in samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @return output length in samples
 */
fun resamplePolyLen(nx: Long, up: Long, down: Long): Long =
    JavaConv.resamplePolyLen(nx, up, down)

/**
 * Calls `rm_conv_resample_poly_len_f32`.
 * @param nx signal length in samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @return output length in samples
 */
fun resamplePolyLenF32(nx: Long, up: Long, down: Long): Long =
    JavaConv.resamplePolyLenF32(nx, up, down)

/**
 * Calls `rm_conv_kaiser_filter_len`.
 * @param up upsampling factor
 * @param down downsampling factor
 * @param halfWidth half width of the filter in input samples
 * @return filter length in samples
 */
fun kaiserFilterLen(up: Long, down: Long, halfWidth: Long): Long =
    JavaConv.kaiserFilterLen(up, down, halfWidth)

/**
 * Calls `rm_conv_kaiser_filter_len_f32`.
 * @param up upsampling factor
 * @param down downsampling factor
 * @param halfWidth half width of the filter in input samples
 * @return filter length in samples
 */
fun kaiserFilterLenF32(up: Long, down: Long, halfWidth: Long): Long =
    JavaConv.kaiserFilterLenF32(up, down, halfWidth)

/**
 * Calls `rm_conv_savgol_coeffs_work_len`.
 * @param window window length in samples
 * @param degree polynomial degree
 * @return work length in double values
 */
fun savgolCoeffsWorkLen(window: Long, degree: Long): Long =
    JavaConv.savgolCoeffsWorkLen(window, degree)

/**
 * Calls `rm_conv_savgol_coeffs_work_len_f32`.
 * @param window window length in samples
 * @param degree polynomial degree
 * @return work length in double values
 */
fun savgolCoeffsWorkLenF32(window: Long, degree: Long): Long =
    JavaConv.savgolCoeffsWorkLenF32(window, degree)

/**
 * Calls `rm_conv_savgol_filter_work_len`.
 * @param window window length in samples
 * @param degree polynomial degree
 * @return work length in double values
 */
fun savgolFilterWorkLen(window: Long, degree: Long): Long =
    JavaConv.savgolFilterWorkLen(window, degree)

/**
 * Calls `rm_conv_savgol_filter_work_len_f32`.
 * @param window window length in samples
 * @param degree polynomial degree
 * @return work length in double values
 */
fun savgolFilterWorkLenF32(window: Long, degree: Long): Long =
    JavaConv.savgolFilterWorkLenF32(window, degree)

/**
 * Calls `rm_conv_gaussian_kernel_len`.
 * @param sigma standard deviation in samples
 * @param truncate kernel radius in standard deviations
 * @return kernel length in samples
 */
fun gaussianKernelLen(sigma: Double, truncate: Double): Long =
    JavaConv.gaussianKernelLen(sigma, truncate)

/**
 * Calls `rm_conv_gaussian_kernel_len_f32`.
 * @param sigma standard deviation in samples
 * @param truncate kernel radius in standard deviations
 * @return kernel length in samples
 */
fun gaussianKernelLen(sigma: Float, truncate: Float): Long =
    JavaConv.gaussianKernelLen(sigma, truncate)

/**
 * Calls `rm_conv_upfirdn`: upsample, filter, downsample.
 * @param x input samples
 * @param h filter taps
 * @param up upsampling factor
 * @param down downsampling factor
 * @param out caller output buffer
 * @return written sample count
 */
fun upfirdn(x: DoubleArray, h: DoubleArray, up: Long, down: Long, out: DoubleArray): Long =
    JavaConv.upfirdn(x, h, up, down, out)

/**
 * Calls `rm_conv_upfirdn_f32`: upsample, filter, downsample.
 * @param x input samples
 * @param h filter taps
 * @param up upsampling factor
 * @param down downsampling factor
 * @param out caller output buffer
 * @return written sample count
 */
fun upfirdn(x: FloatArray, h: FloatArray, up: Long, down: Long, out: FloatArray): Long =
    JavaConv.upfirdn(x, h, up, down, out)

/**
 * Calls `rm_conv_upfirdn_u`: as upfirdn with standard uncertainties.
 * @param x input samples
 * @param h filter taps
 * @param up upsampling factor
 * @param down downsampling factor
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @return written sample count
 */
fun upfirdnU(x: DoubleArray, h: DoubleArray, up: Long, down: Long, stdDev: DoubleArray, out: DoubleArray, outStd: DoubleArray): Long =
    JavaConv.upfirdnU(x, h, up, down, stdDev, out, outStd)

/**
 * Calls `rm_conv_upfirdn_u_f32`: as upfirdn with standard uncertainties.
 * @param x input samples
 * @param h filter taps
 * @param up upsampling factor
 * @param down downsampling factor
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @return written sample count
 */
fun upfirdnU(x: FloatArray, h: FloatArray, up: Long, down: Long, stdDev: FloatArray, out: FloatArray, outStd: FloatArray): Long =
    JavaConv.upfirdnU(x, h, up, down, stdDev, out, outStd)

/**
 * Calls `rm_conv_kaiser_lowpass`: designs the Kaiser low-pass filter.
 * @param up upsampling factor
 * @param down downsampling factor
 * @param halfWidth half width of the filter in input samples
 * @param beta Kaiser window shape, 0 to 100
 * @param h caller buffer for the filter taps
 * @return written filter length
 */
fun kaiserLowpass(up: Long, down: Long, halfWidth: Long, beta: Double, h: DoubleArray): Long =
    JavaConv.kaiserLowpass(up, down, halfWidth, beta, h)

/**
 * Calls `rm_conv_kaiser_lowpass_f32`: designs the Kaiser low-pass filter.
 * @param up upsampling factor
 * @param down downsampling factor
 * @param halfWidth half width of the filter in input samples
 * @param beta Kaiser window shape, 0 to 100
 * @param h caller buffer for the filter taps
 * @return written filter length
 */
fun kaiserLowpass(up: Long, down: Long, halfWidth: Long, beta: Float, h: FloatArray): Long =
    JavaConv.kaiserLowpass(up, down, halfWidth, beta, h)

/**
 * Calls `rm_conv_resample_poly`: polyphase resampling by up/down.
 * @param x input samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @param h filter taps of odd length
 * @param out caller output buffer
 * @return written sample count
 */
fun resamplePoly(x: DoubleArray, up: Long, down: Long, h: DoubleArray, out: DoubleArray): Long =
    JavaConv.resamplePoly(x, up, down, h, out)

/**
 * Calls `rm_conv_resample_poly_f32`: polyphase resampling by up/down.
 * @param x input samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @param h filter taps of odd length
 * @param out caller output buffer
 * @return written sample count
 */
fun resamplePoly(x: FloatArray, up: Long, down: Long, h: FloatArray, out: FloatArray): Long =
    JavaConv.resamplePoly(x, up, down, h, out)

/**
 * Calls `rm_conv_resample_poly_u`: as resamplePoly with standard uncertainties.
 * @param x input samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @param h filter taps of odd length
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @return written sample count
 */
fun resamplePolyU(x: DoubleArray, up: Long, down: Long, h: DoubleArray, stdDev: DoubleArray, out: DoubleArray, outStd: DoubleArray): Long =
    JavaConv.resamplePolyU(x, up, down, h, stdDev, out, outStd)

/**
 * Calls `rm_conv_resample_poly_u_f32`: as resamplePoly with standard uncertainties.
 * @param x input samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @param h filter taps of odd length
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @return written sample count
 */
fun resamplePolyU(x: FloatArray, up: Long, down: Long, h: FloatArray, stdDev: FloatArray, out: FloatArray, outStd: FloatArray): Long =
    JavaConv.resamplePolyU(x, up, down, h, stdDev, out, outStd)

/**
 * Calls `rm_conv_resample_poly_kaiser`: polyphase resampling with a Kaiser filter.
 * @param x input samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @param halfWidth half width of the filter in input samples
 * @param beta Kaiser window shape, 0 to 100
 * @param out caller output buffer
 * @param filter caller buffer for the designed filter
 * @return written sample count
 */
fun resamplePolyKaiser(x: DoubleArray, up: Long, down: Long, halfWidth: Long, beta: Double, out: DoubleArray, filter: DoubleArray): Long =
    JavaConv.resamplePolyKaiser(x, up, down, halfWidth, beta, out, filter)

/**
 * Calls `rm_conv_resample_poly_kaiser_f32`: polyphase resampling with a Kaiser filter.
 * @param x input samples
 * @param up upsampling factor
 * @param down downsampling factor
 * @param halfWidth half width of the filter in input samples
 * @param beta Kaiser window shape, 0 to 100
 * @param out caller output buffer
 * @param filter caller buffer for the designed filter
 * @return written sample count
 */
fun resamplePolyKaiser(x: FloatArray, up: Long, down: Long, halfWidth: Long, beta: Float, out: FloatArray, filter: FloatArray): Long =
    JavaConv.resamplePolyKaiser(x, up, down, halfWidth, beta, out, filter)

/**
 * Calls `rm_conv_resample_fourier`: Fourier resampling to the length of out.
 * @param x input samples
 * @param out caller output buffer; its length is the new sample count
 * @return written sample count
 */
fun resampleFourier(x: DoubleArray, out: DoubleArray): Long =
    JavaConv.resampleFourier(x, out)

/**
 * Calls `rm_conv_resample_fourier_f32`: Fourier resampling to the length of out.
 * @param x input samples
 * @param out caller output buffer; its length is the new sample count
 * @return written sample count
 */
fun resampleFourier(x: FloatArray, out: FloatArray): Long =
    JavaConv.resampleFourier(x, out)

/**
 * Calls `rm_conv_resample_fourier_u`: as resampleFourier with standard uncertainties.
 * @param x input samples
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @return written sample count
 */
fun resampleFourierU(x: DoubleArray, stdDev: DoubleArray, out: DoubleArray, outStd: DoubleArray): Long =
    JavaConv.resampleFourierU(x, stdDev, out, outStd)

/**
 * Calls `rm_conv_resample_fourier_u_f32`: as resampleFourier with standard uncertainties.
 * @param x input samples
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @return written sample count
 */
fun resampleFourierU(x: FloatArray, stdDev: FloatArray, out: FloatArray, outStd: FloatArray): Long =
    JavaConv.resampleFourierU(x, stdDev, out, outStd)

/**
 * Calls `rm_conv_savgol_coeffs`: Savitzky-Golay weights.
 * @param window window length in samples, odd
 * @param degree polynomial degree, less than window
 * @param deriv derivative order, at most degree
 * @param delta sample spacing, positive
 * @param coeffs caller buffer for the weights
 * @param work double work buffer, see savgolCoeffsWorkLen
 * @return written weight count
 */
fun savgolCoeffs(window: Long, degree: Long, deriv: Long, delta: Double, coeffs: DoubleArray, work: DoubleArray): Long =
    JavaConv.savgolCoeffs(window, degree, deriv, delta, coeffs, work)

/**
 * Calls `rm_conv_savgol_coeffs_f32`: Savitzky-Golay weights.
 * @param window window length in samples, odd
 * @param degree polynomial degree, less than window
 * @param deriv derivative order, at most degree
 * @param delta sample spacing, positive
 * @param coeffs caller buffer for the weights
 * @param work double work buffer, see savgolCoeffsWorkLen
 * @return written weight count
 */
fun savgolCoeffs(window: Long, degree: Long, deriv: Long, delta: Float, coeffs: FloatArray, work: DoubleArray): Long =
    JavaConv.savgolCoeffs(window, degree, deriv, delta, coeffs, work)

/**
 * Calls `rm_conv_savgol_filter`: Savitzky-Golay smoothing or derivative.
 * @param x input samples
 * @param window window length in samples, odd
 * @param degree polynomial degree, less than window
 * @param deriv derivative order, at most degree
 * @param delta sample spacing, positive
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial
 * @param cval value beyond the ends for edge 2
 * @param out caller output buffer
 * @param work double work buffer, see savgolFilterWorkLen
 * @return written sample count
 */
fun savgolFilter(x: DoubleArray, window: Long, degree: Long, deriv: Long, delta: Double, edge: Int, cval: Double, out: DoubleArray, work: DoubleArray): Long =
    JavaConv.savgolFilter(x, window, degree, deriv, delta, edge, cval, out, work)

/**
 * Calls `rm_conv_savgol_filter_f32`: Savitzky-Golay smoothing or derivative.
 * @param x input samples
 * @param window window length in samples, odd
 * @param degree polynomial degree, less than window
 * @param deriv derivative order, at most degree
 * @param delta sample spacing, positive
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial
 * @param cval value beyond the ends for edge 2
 * @param out caller output buffer
 * @param work double work buffer, see savgolFilterWorkLen
 * @return written sample count
 */
fun savgolFilter(x: FloatArray, window: Long, degree: Long, deriv: Long, delta: Float, edge: Int, cval: Float, out: FloatArray, work: DoubleArray): Long =
    JavaConv.savgolFilter(x, window, degree, deriv, delta, edge, cval, out, work)

/**
 * Calls `rm_conv_savgol_filter_u`: as savgolFilter with standard uncertainties.
 * @param x input samples
 * @param window window length in samples, odd
 * @param degree polynomial degree, less than window
 * @param deriv derivative order, at most degree
 * @param delta sample spacing, positive
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial
 * @param cval value beyond the ends for edge 2
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @param work double work buffer, see savgolFilterWorkLen
 * @return written sample count
 */
fun savgolFilterU(x: DoubleArray, window: Long, degree: Long, deriv: Long, delta: Double, edge: Int, cval: Double, stdDev: DoubleArray, out: DoubleArray, outStd: DoubleArray, work: DoubleArray): Long =
    JavaConv.savgolFilterU(x, window, degree, deriv, delta, edge, cval, stdDev, out, outStd, work)

/**
 * Calls `rm_conv_savgol_filter_u_f32`: as savgolFilter with standard uncertainties.
 * @param x input samples
 * @param window window length in samples, odd
 * @param degree polynomial degree, less than window
 * @param deriv derivative order, at most degree
 * @param delta sample spacing, positive
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial
 * @param cval value beyond the ends for edge 2
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @param work double work buffer, see savgolFilterWorkLen
 * @return written sample count
 */
fun savgolFilterU(x: FloatArray, window: Long, degree: Long, deriv: Long, delta: Float, edge: Int, cval: Float, stdDev: FloatArray, out: FloatArray, outStd: FloatArray, work: DoubleArray): Long =
    JavaConv.savgolFilterU(x, window, degree, deriv, delta, edge, cval, stdDev, out, outStd, work)

/**
 * Calls `rm_conv_gaussian_kernel`: Gaussian kernel taps.
 * @param sigma standard deviation in samples
 * @param order derivative order, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param kernel caller buffer for the taps
 * @return written kernel length
 */
fun gaussianKernel(sigma: Double, order: Long, truncate: Double, kernel: DoubleArray): Long =
    JavaConv.gaussianKernel(sigma, order, truncate, kernel)

/**
 * Calls `rm_conv_gaussian_kernel_f32`: Gaussian kernel taps.
 * @param sigma standard deviation in samples
 * @param order derivative order, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param kernel caller buffer for the taps
 * @return written kernel length
 */
fun gaussianKernel(sigma: Float, order: Long, truncate: Float, kernel: FloatArray): Long =
    JavaConv.gaussianKernel(sigma, order, truncate, kernel)

/**
 * Calls `rm_conv_gaussian_filter_1d`: Gaussian filter of a signal.
 * @param x input samples
 * @param sigma standard deviation in samples
 * @param order derivative order, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic
 * @param cval value beyond the ends for edge 2
 * @param kernel caller buffer for the kernel
 * @param out caller output buffer
 * @return written sample count
 */
fun gaussianFilter1d(x: DoubleArray, sigma: Double, order: Long, truncate: Double, edge: Int, cval: Double, kernel: DoubleArray, out: DoubleArray): Long =
    JavaConv.gaussianFilter1d(x, sigma, order, truncate, edge, cval, kernel, out)

/**
 * Calls `rm_conv_gaussian_filter_1d_f32`: Gaussian filter of a signal.
 * @param x input samples
 * @param sigma standard deviation in samples
 * @param order derivative order, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic
 * @param cval value beyond the ends for edge 2
 * @param kernel caller buffer for the kernel
 * @param out caller output buffer
 * @return written sample count
 */
fun gaussianFilter1d(x: FloatArray, sigma: Float, order: Long, truncate: Float, edge: Int, cval: Float, kernel: FloatArray, out: FloatArray): Long =
    JavaConv.gaussianFilter1d(x, sigma, order, truncate, edge, cval, kernel, out)

/**
 * Calls `rm_conv_gaussian_filter_1d_u`: as gaussianFilter1d with standard uncertainties.
 * @param x input samples
 * @param sigma standard deviation in samples
 * @param order derivative order, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic
 * @param cval value beyond the ends for edge 2
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param kernel caller buffer for the kernel
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @return written sample count
 */
fun gaussianFilter1dU(x: DoubleArray, sigma: Double, order: Long, truncate: Double, edge: Int, cval: Double, stdDev: DoubleArray, kernel: DoubleArray, out: DoubleArray, outStd: DoubleArray): Long =
    JavaConv.gaussianFilter1dU(x, sigma, order, truncate, edge, cval, stdDev, kernel, out, outStd)

/**
 * Calls `rm_conv_gaussian_filter_1d_u_f32`: as gaussianFilter1d with standard uncertainties.
 * @param x input samples
 * @param sigma standard deviation in samples
 * @param order derivative order, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic
 * @param cval value beyond the ends for edge 2
 * @param stdDev standard uncertainty of the input, one value or one per sample
 * @param kernel caller buffer for the kernel
 * @param out caller output buffer
 * @param outStd caller buffer for the output standard uncertainties
 * @return written sample count
 */
fun gaussianFilter1dU(x: FloatArray, sigma: Float, order: Long, truncate: Float, edge: Int, cval: Float, stdDev: FloatArray, kernel: FloatArray, out: FloatArray, outStd: FloatArray): Long =
    JavaConv.gaussianFilter1dU(x, sigma, order, truncate, edge, cval, stdDev, kernel, out, outStd)

/**
 * Calls `rm_conv_gaussian_filter_2d`: Gaussian filter of a row-major image.
 * @param x input samples, row-major
 * @param shape rows and columns
 * @param sigma standard deviation of each axis in samples
 * @param order derivative order of each axis, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic
 * @param cval value beyond the ends for edge 2
 * @param kernel caller buffer for the kernel
 * @param work caller work buffer of the size of x
 * @param out caller output buffer
 * @return written sample count
 */
fun gaussianFilter2d(x: DoubleArray, shape: LongArray, sigma: DoubleArray, order: LongArray, truncate: Double, edge: Int, cval: Double, kernel: DoubleArray, work: DoubleArray, out: DoubleArray): Long =
    JavaConv.gaussianFilter2d(x, shape, sigma, order, truncate, edge, cval, kernel, work, out)

/**
 * Calls `rm_conv_gaussian_filter_2d_f32`: Gaussian filter of a row-major image.
 * @param x input samples, row-major
 * @param shape rows and columns
 * @param sigma standard deviation of each axis in samples
 * @param order derivative order of each axis, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic
 * @param cval value beyond the ends for edge 2
 * @param kernel caller buffer for the kernel
 * @param work caller work buffer of the size of x
 * @param out caller output buffer
 * @return written sample count
 */
fun gaussianFilter2d(x: FloatArray, shape: LongArray, sigma: FloatArray, order: LongArray, truncate: Float, edge: Int, cval: Float, kernel: FloatArray, work: FloatArray, out: FloatArray): Long =
    JavaConv.gaussianFilter2d(x, shape, sigma, order, truncate, edge, cval, kernel, work, out)

/**
 * Calls `rm_conv_gaussian_filter_3d`: Gaussian filter of a row-major volume.
 * @param x input samples, row-major
 * @param shape the three dimensions
 * @param sigma standard deviation of each axis in samples
 * @param order derivative order of each axis, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic
 * @param cval value beyond the ends for edge 2
 * @param kernel caller buffer for the kernel
 * @param work caller work buffer of the size of x
 * @param out caller output buffer
 * @return written sample count
 */
fun gaussianFilter3d(x: DoubleArray, shape: LongArray, sigma: DoubleArray, order: LongArray, truncate: Double, edge: Int, cval: Double, kernel: DoubleArray, work: DoubleArray, out: DoubleArray): Long =
    JavaConv.gaussianFilter3d(x, shape, sigma, order, truncate, edge, cval, kernel, work, out)

/**
 * Calls `rm_conv_gaussian_filter_3d_f32`: Gaussian filter of a row-major volume.
 * @param x input samples, row-major
 * @param shape the three dimensions
 * @param sigma standard deviation of each axis in samples
 * @param order derivative order of each axis, 0, 1 or 2
 * @param truncate kernel radius in standard deviations
 * @param edge 0 reflect, 1 nearest, 2 constant, 3 periodic
 * @param cval value beyond the ends for edge 2
 * @param kernel caller buffer for the kernel
 * @param work caller work buffer of the size of x
 * @param out caller output buffer
 * @return written sample count
 */
fun gaussianFilter3d(x: FloatArray, shape: LongArray, sigma: FloatArray, order: LongArray, truncate: Float, edge: Int, cval: Float, kernel: FloatArray, work: FloatArray, out: FloatArray): Long =
    JavaConv.gaussianFilter3d(x, shape, sigma, order, truncate, edge, cval, kernel, work, out)

/**
 * Calls `rm_conv_baseline_asls_work_len`: work length.
 * @param n curve length in samples
 * @return work length in double values
 */
fun baselineAslsWorkLen(n: Long): Long =
    JavaConv.baselineAslsWorkLen(n)

/**
 * Calls `rm_conv_find_peaks_work_len`: work length.
 * @param n curve length in samples
 * @return work length in size_t words
 */
fun findPeaksWorkLen(n: Long): Long =
    JavaConv.findPeaksWorkLen(n)

/**
 * Calls `rm_conv_baseline_two_ranges`: baseline from two x ranges.
 * @param x x values
 * @param y y values
 * @param left low and high of the left range
 * @param right low and high of the right range
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @return sample count
 */
fun baselineTwoRanges(x: DoubleArray, y: DoubleArray, left: DoubleArray, right: DoubleArray, baseline: DoubleArray, corrected: DoubleArray): Long =
    JavaConv.baselineTwoRanges(x, y, left, right, baseline, corrected)

/**
 * Calls `rm_conv_baseline_polynomial`: polynomial baseline with clipping.
 * @param x x values
 * @param y y values
 * @param degree polynomial degree, 0 to 8
 * @param clips rounds of clipping
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @return sample count
 */
fun baselinePolynomial(x: DoubleArray, y: DoubleArray, degree: Long, clips: Long, baseline: DoubleArray, corrected: DoubleArray): Long =
    JavaConv.baselinePolynomial(x, y, degree, clips, baseline, corrected)

/**
 * Calls `rm_conv_baseline_asls`: asymmetric least squares baseline.
 * @param y y values
 * @param lambda smoothness weight
 * @param p asymmetry weight
 * @param maxIter largest number of solves
 * @param tol stop tolerance
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @param work work buffer
 * @return number of solves
 */
fun baselineAsls(y: DoubleArray, lambda: Double, p: Double, maxIter: Long, tol: Double, baseline: DoubleArray, corrected: DoubleArray, work: DoubleArray): Long =
    JavaConv.baselineAsls(y, lambda, p, maxIter, tol, baseline, corrected, work)

/**
 * Calls `rm_conv_baseline_blank`: baseline = scale * blank.
 * @param y y values
 * @param blank blank curve
 * @param scale blank scale
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @return sample count
 */
fun baselineBlank(y: DoubleArray, blank: DoubleArray, scale: Double, baseline: DoubleArray, corrected: DoubleArray): Long =
    JavaConv.baselineBlank(y, blank, scale, baseline, corrected)

/**
 * Calls `rm_conv_baseline_blank_u`: blank baseline with standard uncertainties.
 * @param y y values
 * @param blank blank curve
 * @param scale blank scale
 * @param stdY standard uncertainties of y
 * @param stdBlank standard uncertainties of the blank
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @param outStd caller buffer for the standard uncertainty of the corrected curve
 * @return sample count
 */
fun baselineBlankU(y: DoubleArray, blank: DoubleArray, scale: Double, stdY: DoubleArray, stdBlank: DoubleArray, baseline: DoubleArray, corrected: DoubleArray, outStd: DoubleArray): Long =
    JavaConv.baselineBlankU(y, blank, scale, stdY, stdBlank, baseline, corrected, outStd)

/**
 * Calls `rm_conv_find_peaks`: find peaks and measure them.
 * @param x x values
 * @param y y values
 * @param limits min height, min prominence, min distance, min width and width fraction; NaN means no limit
 * @param peaks caller buffer for the peaks
 * @param work work buffer
 * @return peak count
 */
fun findPeaks(x: DoubleArray, y: DoubleArray, limits: DoubleArray, peaks: Array<Peak?>, work: LongArray): Long =
    JavaConv.findPeaks(x, y, limits, peaks, work)

/**
 * Calls `rm_conv_peak_area`: area of the curve between lo and hi.
 * @param x x values
 * @param y y values
 * @param lo low end of the range in x units
 * @param hi high end of the range in x units
 * @return area
 */
fun peakArea(x: DoubleArray, y: DoubleArray, lo: Double, hi: Double): Double =
    JavaConv.peakArea(x, y, lo, hi)

/**
 * Calls `rm_conv_peak_area_baseline`: area above the chord between the curve values at lo and hi.
 * @param x x values
 * @param y y values
 * @param lo low end of the range in x units
 * @param hi high end of the range in x units
 * @return area
 */
fun peakAreaBaseline(x: DoubleArray, y: DoubleArray, lo: Double, hi: Double): Double =
    JavaConv.peakAreaBaseline(x, y, lo, hi)

/**
 * Calls `rm_conv_peak_area_u`: area with standard uncertainty.
 * @param x x values
 * @param y y values
 * @param stdY standard uncertainties of y
 * @param lo low end of the range in x units
 * @param hi high end of the range in x units
 * @return value and standard uncertainty
 */
fun peakAreaU(x: DoubleArray, y: DoubleArray, stdY: DoubleArray, lo: Double, hi: Double): DoubleArray =
    JavaConv.peakAreaU(x, y, stdY, lo, hi)

/**
 * Calls `rm_conv_peak_area_baseline_u`: baseline area with standard uncertainty.
 * @param x x values
 * @param y y values
 * @param stdY standard uncertainties of y
 * @param lo low end of the range in x units
 * @param hi high end of the range in x units
 * @return value and standard uncertainty
 */
fun peakAreaBaselineU(x: DoubleArray, y: DoubleArray, stdY: DoubleArray, lo: Double, hi: Double): DoubleArray =
    JavaConv.peakAreaBaselineU(x, y, stdY, lo, hi)

/**
 * Calls `rm_conv_peak_resolution`: resolution of two peaks.
 * @param a first peak
 * @param b second peak
 * @return resolution
 */
fun peakResolution(a: Peak, b: Peak): Double =
    JavaConv.peakResolution(a, b)

/**
 * Calls `rm_conv_peak_resolution_u`: resolution with standard uncertainty.
 * @param a first peak
 * @param b second peak
 * @param stdPosition two position uncertainties
 * @param stdWidth two width uncertainties
 * @return value and standard uncertainty
 */
fun peakResolutionU(a: Peak, b: Peak, stdPosition: DoubleArray, stdWidth: DoubleArray): DoubleArray =
    JavaConv.peakResolutionU(a, b, stdPosition, stdWidth)

/**
 * Calls `rm_conv_noise_std`: noise of a curve without a peak.
 * @param y y values
 * @return noise standard deviation
 */
fun noiseStd(y: DoubleArray): Double =
    JavaConv.noiseStd(y)

/**
 * Calls `rm_conv_peak_snr`: signal to noise ratio of a peak.
 * @param peak the peak
 * @param noise noise standard deviation
 * @return ratio
 */
fun peakSnr(peak: Peak, noise: Double): Double =
    JavaConv.peakSnr(peak, noise)

/**
 * Calls `rm_conv_peak_snr_u`: ratio with standard uncertainty.
 * @param peak the peak
 * @param noise noise standard deviation
 * @param stdProminence standard uncertainty of the prominence
 * @param stdNoise standard uncertainty of the noise
 * @return value and standard uncertainty
 */
fun peakSnrU(peak: Peak, noise: Double, stdProminence: Double, stdNoise: Double): DoubleArray =
    JavaConv.peakSnrU(peak, noise, stdProminence, stdNoise)

/**
 * Calls `rm_conv_baseline_asls_work_len_f32`: work length.
 * @param n curve length in samples
 * @return work length in double values
 */
fun baselineAslsWorkLenF32(n: Long): Long =
    JavaConv.baselineAslsWorkLenF32(n)

/**
 * Calls `rm_conv_find_peaks_work_len_f32`: work length.
 * @param n curve length in samples
 * @return work length in size_t words
 */
fun findPeaksWorkLenF32(n: Long): Long =
    JavaConv.findPeaksWorkLenF32(n)

/**
 * Calls `rm_conv_baseline_two_ranges_f32`: baseline from two x ranges.
 * @param x x values
 * @param y y values
 * @param left low and high of the left range
 * @param right low and high of the right range
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @return sample count
 */
fun baselineTwoRanges(x: FloatArray, y: FloatArray, left: FloatArray, right: FloatArray, baseline: FloatArray, corrected: FloatArray): Long =
    JavaConv.baselineTwoRanges(x, y, left, right, baseline, corrected)

/**
 * Calls `rm_conv_baseline_polynomial_f32`: polynomial baseline with clipping.
 * @param x x values
 * @param y y values
 * @param degree polynomial degree, 0 to 8
 * @param clips rounds of clipping
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @return sample count
 */
fun baselinePolynomial(x: FloatArray, y: FloatArray, degree: Long, clips: Long, baseline: FloatArray, corrected: FloatArray): Long =
    JavaConv.baselinePolynomial(x, y, degree, clips, baseline, corrected)

/**
 * Calls `rm_conv_baseline_asls_f32`: asymmetric least squares baseline.
 * @param y y values
 * @param lambda smoothness weight
 * @param p asymmetry weight
 * @param maxIter largest number of solves
 * @param tol stop tolerance
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @param work work buffer
 * @return number of solves
 */
fun baselineAsls(y: FloatArray, lambda: Float, p: Float, maxIter: Long, tol: Float, baseline: FloatArray, corrected: FloatArray, work: DoubleArray): Long =
    JavaConv.baselineAsls(y, lambda, p, maxIter, tol, baseline, corrected, work)

/**
 * Calls `rm_conv_baseline_blank_f32`: baseline = scale * blank.
 * @param y y values
 * @param blank blank curve
 * @param scale blank scale
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @return sample count
 */
fun baselineBlank(y: FloatArray, blank: FloatArray, scale: Float, baseline: FloatArray, corrected: FloatArray): Long =
    JavaConv.baselineBlank(y, blank, scale, baseline, corrected)

/**
 * Calls `rm_conv_baseline_blank_u_f32`: blank baseline with standard uncertainties.
 * @param y y values
 * @param blank blank curve
 * @param scale blank scale
 * @param stdY standard uncertainties of y
 * @param stdBlank standard uncertainties of the blank
 * @param baseline caller buffer for the baseline
 * @param corrected caller buffer for y minus baseline
 * @param outStd caller buffer for the standard uncertainty of the corrected curve
 * @return sample count
 */
fun baselineBlankU(y: FloatArray, blank: FloatArray, scale: Float, stdY: FloatArray, stdBlank: FloatArray, baseline: FloatArray, corrected: FloatArray, outStd: FloatArray): Long =
    JavaConv.baselineBlankU(y, blank, scale, stdY, stdBlank, baseline, corrected, outStd)

/**
 * Calls `rm_conv_find_peaks_f32`: find peaks and measure them.
 * @param x x values
 * @param y y values
 * @param limits min height, min prominence, min distance, min width and width fraction; NaN means no limit
 * @param peaks caller buffer for the peaks
 * @param work work buffer
 * @return peak count
 */
fun findPeaks(x: FloatArray, y: FloatArray, limits: FloatArray, peaks: Array<PeakF32?>, work: LongArray): Long =
    JavaConv.findPeaks(x, y, limits, peaks, work)

/**
 * Calls `rm_conv_peak_area_f32`: area of the curve between lo and hi.
 * @param x x values
 * @param y y values
 * @param lo low end of the range in x units
 * @param hi high end of the range in x units
 * @return area
 */
fun peakArea(x: FloatArray, y: FloatArray, lo: Float, hi: Float): Float =
    JavaConv.peakArea(x, y, lo, hi)

/**
 * Calls `rm_conv_peak_area_baseline_f32`: area above the chord between the curve values at lo and hi.
 * @param x x values
 * @param y y values
 * @param lo low end of the range in x units
 * @param hi high end of the range in x units
 * @return area
 */
fun peakAreaBaseline(x: FloatArray, y: FloatArray, lo: Float, hi: Float): Float =
    JavaConv.peakAreaBaseline(x, y, lo, hi)

/**
 * Calls `rm_conv_peak_area_u_f32`: area with standard uncertainty.
 * @param x x values
 * @param y y values
 * @param stdY standard uncertainties of y
 * @param lo low end of the range in x units
 * @param hi high end of the range in x units
 * @return value and standard uncertainty
 */
fun peakAreaU(x: FloatArray, y: FloatArray, stdY: FloatArray, lo: Float, hi: Float): FloatArray =
    JavaConv.peakAreaU(x, y, stdY, lo, hi)

/**
 * Calls `rm_conv_peak_area_baseline_u_f32`: baseline area with standard uncertainty.
 * @param x x values
 * @param y y values
 * @param stdY standard uncertainties of y
 * @param lo low end of the range in x units
 * @param hi high end of the range in x units
 * @return value and standard uncertainty
 */
fun peakAreaBaselineU(x: FloatArray, y: FloatArray, stdY: FloatArray, lo: Float, hi: Float): FloatArray =
    JavaConv.peakAreaBaselineU(x, y, stdY, lo, hi)

/**
 * Calls `rm_conv_peak_resolution_f32`: resolution of two peaks.
 * @param a first peak
 * @param b second peak
 * @return resolution
 */
fun peakResolution(a: PeakF32, b: PeakF32): Float =
    JavaConv.peakResolution(a, b)

/**
 * Calls `rm_conv_peak_resolution_u_f32`: resolution with standard uncertainty.
 * @param a first peak
 * @param b second peak
 * @param stdPosition two position uncertainties
 * @param stdWidth two width uncertainties
 * @return value and standard uncertainty
 */
fun peakResolutionU(a: PeakF32, b: PeakF32, stdPosition: FloatArray, stdWidth: FloatArray): FloatArray =
    JavaConv.peakResolutionU(a, b, stdPosition, stdWidth)

/**
 * Calls `rm_conv_noise_std_f32`: noise of a curve without a peak.
 * @param y y values
 * @return noise standard deviation
 */
fun noiseStd(y: FloatArray): Float =
    JavaConv.noiseStd(y)

/**
 * Calls `rm_conv_peak_snr_f32`: signal to noise ratio of a peak.
 * @param peak the peak
 * @param noise noise standard deviation
 * @return ratio
 */
fun peakSnr(peak: PeakF32, noise: Float): Float =
    JavaConv.peakSnr(peak, noise)

/**
 * Calls `rm_conv_peak_snr_u_f32`: ratio with standard uncertainty.
 * @param peak the peak
 * @param noise noise standard deviation
 * @param stdProminence standard uncertainty of the prominence
 * @param stdNoise standard uncertainty of the noise
 * @return value and standard uncertainty
 */
fun peakSnrU(peak: PeakF32, noise: Float, stdProminence: Float, stdNoise: Float): FloatArray =
    JavaConv.peakSnrU(peak, noise, stdProminence, stdNoise)
