package com.ricemath.conv;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** Allocation-scoped Java calls to the C convolution library.
 * Array lengths are inferred. Complex scratch is interleaved real/imaginary.
 * Methods copy mutable arrays back only after a successful call.
 * Separate calls may run concurrently with distinct mutable arrays.
 */
public final class Conv {
    private Conv() {}

    /** Calls {@code rm_conv_fft_len}.
     * @param nx count in samples
     * @param nk count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long fftLen(long nx, long nk) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_fft_len", "llpp", 'i', nx, nk, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fft_len_f32}.
     * @param nx count in samples
     * @param nk count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long fftLenF32(long nx, long nk) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_fft_len_f32", "llpp", 'i', nx, nk, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fft_scratch_len}.
     * @param nx count in samples
     * @param nk count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long fftScratchLen(long nx, long nk) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_fft_scratch_len", "llpp", 'i', nx, nk, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fft_scratch_len_f32}.
     * @param nx count in samples
     * @param nk count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long fftScratchLenF32(long nx, long nk) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_fft_scratch_len_f32", "llpp", 'i', nx, nk, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oa_block_len}.
     * @param nx count in samples
     * @param nk count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long oaBlockLen(long nx, long nk) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_oa_block_len", "llpp", 'i', nx, nk, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oa_block_len_f32}.
     * @param nx count in samples
     * @param nk count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long oaBlockLenF32(long nx, long nk) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_oa_block_len_f32", "llpp", 'i', nx, nk, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oa_scratch_len}.
     * @param nx count in samples
     * @param nk count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long oaScratchLen(long nx, long nk) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_oa_scratch_len", "llpp", 'i', nx, nk, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oa_scratch_len_f32}.
     * @param nx count in samples
     * @param nk count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long oaScratchLenF32(long nx, long nk) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_oa_scratch_len_f32", "llpp", 'i', nx, nk, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_stream_scratch_len}.
     * @param nk count in samples
     * @param block count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long streamScratchLen(long nk, long block) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_stream_scratch_len", "llpp", 'i', nk, block, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_stream_scratch_len_f32}.
     * @param nk count in samples
     * @param block count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long streamScratchLenF32(long nk, long block) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_stream_scratch_len_f32", "llpp", 'i', nk, block, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_scratch_len}.
     * @param ny count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long wienerScratchLen(long ny) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_wiener_scratch_len", "lpp", 'i', ny, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_scratch_len_f32}.
     * @param ny count in samples
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long wienerScratchLenF32(long ny) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_wiener_scratch_len_f32", "lpp", 'i', ny, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_convolve}.
     * @param x input signal samples
     * @param k kernel weights
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long circularConvolve(double[] x, double[] k, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_circular_convolve", "plplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_convolve_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long circularConvolve(float[] x, float[] k, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_circular_convolve_f32", "plplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_correlate}.
     * @param x input signal samples
     * @param k kernel weights
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long circularCorrelate(double[] x, double[] k, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_circular_correlate", "plplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_correlate_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long circularCorrelate(float[] x, float[] k, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_circular_correlate_f32", "plplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_convolve_2d}.
     * @param x input signal samples
     * @param rows count in samples
     * @param k kernel weights
     * @param k_rows count in samples
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long circularConvolve2d(double[] x, long rows, double[] k, long k_rows, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_circular_convolve_2d", "pllpllplpp", 'i', xMemory, (long) x.length, rows, kMemory, (long) k.length, k_rows, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_convolve_2d_f32}.
     * @param x input signal samples
     * @param rows count in samples
     * @param k kernel weights
     * @param k_rows count in samples
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long circularConvolve2d(float[] x, long rows, float[] k, long k_rows, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_circular_convolve_2d_f32", "pllpllplpp", 'i', xMemory, (long) x.length, rows, kMemory, (long) k.length, k_rows, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_correlate_2d}.
     * @param x input signal samples
     * @param rows count in samples
     * @param k kernel weights
     * @param k_rows count in samples
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long circularCorrelate2d(double[] x, long rows, double[] k, long k_rows, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_circular_correlate_2d", "pllpllplpp", 'i', xMemory, (long) x.length, rows, kMemory, (long) k.length, k_rows, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_correlate_2d_f32}.
     * @param x input signal samples
     * @param rows count in samples
     * @param k kernel weights
     * @param k_rows count in samples
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long circularCorrelate2d(float[] x, long rows, float[] k, long k_rows, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_circular_correlate_2d_f32", "pllpllplpp", 'i', xMemory, (long) x.length, rows, kMemory, (long) k.length, k_rows, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long convolve(double[] x, double[] k, int mode, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_convolve", "plpliplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long convolve(float[] x, float[] k, int mode, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_convolve_f32", "plpliplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long correlate(double[] x, double[] k, int mode, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_correlate", "plpliplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long correlate(float[] x, float[] k, int mode, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_correlate_f32", "plpliplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, outMemory, (long) out.length, result, detail), detail);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fftconvolve}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long fftconvolve(double[] x, double[] k, int mode, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_fftconvolve", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fftconvolve_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long fftconvolve(float[] x, float[] k, int mode, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_fftconvolve_f32", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fftcorrelate}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long fftcorrelate(double[] x, double[] k, int mode, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_fftcorrelate", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fftcorrelate_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long fftcorrelate(float[] x, float[] k, int mode, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_fftcorrelate_f32", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_output_len}.
     * @param nx count in samples
     * @param nk count in samples
     * @param mode 0 full, 1 same, 2 valid
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long outputLen(long nx, long nk, int mode) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_output_len", "llipp", 'i', nx, nk, mode, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_output_len_f32}.
     * @param nx count in samples
     * @param nk count in samples
     * @param mode 0 full, 1 same, 2 valid
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long outputLenF32(long nx, long nk, int mode) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_output_len_f32", "llipp", 'i', nx, nk, mode, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_method_cost}.
     * @param method 0 direct, 1 FFT, 2 overlap-add
     * @param nx count in samples
     * @param nk count in samples
     * @param complex 0 real or 1 complex
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long methodCost(int method, long nx, long nk, int complex) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_method_cost", "illipp", 'i', method, nx, nk, complex, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_method_cost_f32}.
     * @param method 0 direct, 1 FFT, 2 overlap-add
     * @param nx count in samples
     * @param nk count in samples
     * @param complex 0 real or 1 complex
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long methodCostF32(int method, long nx, long nk, int complex) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_method_cost_f32", "illipp", 'i', method, nx, nk, complex, result, detail), detail);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_choose_method}.
     * @param nx count in samples
     * @param nk count in samples
     * @param complex 0 real or 1 complex
     * @param finite 0 nonfinite or 1 finite
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static int chooseMethod(long nx, long nk, int complex, int finite) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_choose_method", "lliipp", 'i', nx, nk, complex, finite, result, detail), detail);
            return result.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /** Calls {@code rm_conv_choose_method_f32}.
     * @param nx count in samples
     * @param nk count in samples
     * @param complex 0 real or 1 complex
     * @param finite 0 nonfinite or 1 finite
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static int chooseMethodF32(long nx, long nk, int complex, int finite) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            Native.check((int) Native.invoke("rm_conv_choose_method_f32", "lliipp", 'i', nx, nk, complex, finite, result, detail), detail);
            return result.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /** Calls {@code rm_conv_oaconvolve}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long oaconvolve(double[] x, double[] k, int mode, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_oaconvolve", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oaconvolve_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long oaconvolve(float[] x, float[] k, int mode, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_oaconvolve_f32", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oacorrelate}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long oacorrelate(double[] x, double[] k, int mode, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_oacorrelate", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oacorrelate_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long oacorrelate(float[] x, float[] k, int mode, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_oacorrelate_f32", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_auto}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long convolveAuto(double[] x, double[] k, int mode, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_convolve_auto", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_auto_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long convolveAuto(float[] x, float[] k, int mode, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_convolve_auto_f32", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate_auto}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long correlateAuto(double[] x, double[] k, int mode, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_correlate_auto", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate_auto_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param mode 0 full, 1 same, 2 valid
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long correlateAuto(float[] x, float[] k, int mode, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_correlate_auto_f32", "plpliplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_batch}.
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
    public static long convolveBatch(double[] x, long[] lens, double[] k, int mode, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment lensMemory = Native.array(arena, lens);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_convolve_batch", "plplpliplplpp", 'i', xMemory, (long) x.length, lensMemory, (long) lens.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_batch_f32}.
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
    public static long convolveBatch(float[] x, long[] lens, float[] k, int mode, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment lensMemory = Native.array(arena, lens);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_convolve_batch_f32", "plplpliplplpp", 'i', xMemory, (long) x.length, lensMemory, (long) lens.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate_batch}.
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
    public static long correlateBatch(double[] x, long[] lens, double[] k, int mode, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment lensMemory = Native.array(arena, lens);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_correlate_batch", "plplpliplplpp", 'i', xMemory, (long) x.length, lensMemory, (long) lens.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate_batch_f32}.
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
    public static long correlateBatch(float[] x, long[] lens, float[] k, int mode, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment lensMemory = Native.array(arena, lens);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_correlate_batch_f32", "plplpliplplpp", 'i', xMemory, (long) x.length, lensMemory, (long) lens.length, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_axis}.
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
    public static long convolveAxis(double[] x, long[] shape, long axis, double[] k, int mode, double[] scratch, double[] lane, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment shapeMemory = Native.array(arena, shape);
            if (shape.length != 2) throw new IllegalArgumentException("shape must have two lengths");
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment laneMemory = Native.array(arena, lane);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_convolve_axis", "plplpliplplplpp", 'i', xMemory, (long) x.length, shapeMemory, axis, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, laneMemory, (long) lane.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(laneMemory, lane);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_axis_f32}.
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
    public static long convolveAxis(float[] x, long[] shape, long axis, float[] k, int mode, float[] scratch, float[] lane, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment shapeMemory = Native.array(arena, shape);
            if (shape.length != 2) throw new IllegalArgumentException("shape must have two lengths");
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment laneMemory = Native.array(arena, lane);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_convolve_axis_f32", "plplpliplplplpp", 'i', xMemory, (long) x.length, shapeMemory, axis, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, laneMemory, (long) lane.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(laneMemory, lane);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate_axis}.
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
    public static long correlateAxis(double[] x, long[] shape, long axis, double[] k, int mode, double[] scratch, double[] lane, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment shapeMemory = Native.array(arena, shape);
            if (shape.length != 2) throw new IllegalArgumentException("shape must have two lengths");
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment laneMemory = Native.array(arena, lane);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_correlate_axis", "plplpliplplplpp", 'i', xMemory, (long) x.length, shapeMemory, axis, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, laneMemory, (long) lane.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(laneMemory, lane);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate_axis_f32}.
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
    public static long correlateAxis(float[] x, long[] shape, long axis, float[] k, int mode, float[] scratch, float[] lane, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment shapeMemory = Native.array(arena, shape);
            if (shape.length != 2) throw new IllegalArgumentException("shape must have two lengths");
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment laneMemory = Native.array(arena, lane);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_correlate_axis_f32", "plplpliplplplpp", 'i', xMemory, (long) x.length, shapeMemory, axis, kMemory, (long) k.length, mode, scratchMemory, (long) scratch.length / 2, laneMemory, (long) lane.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(laneMemory, lane);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_overlap_save}.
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
    public static long overlapSave(double[] x, double[] k, long block, double[] scratch, double[] history, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment historyMemory = Native.array(arena, history);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_overlap_save", "plpllplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, block, scratchMemory, (long) scratch.length / 2, historyMemory, (long) history.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(historyMemory, history);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_overlap_save_f32}.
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
    public static long overlapSave(float[] x, float[] k, long block, float[] scratch, float[] history, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment historyMemory = Native.array(arena, history);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_overlap_save_f32", "plpllplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, block, scratchMemory, (long) scratch.length / 2, historyMemory, (long) history.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(historyMemory, history);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_direct_fir}.
     * @param x input signal samples
     * @param k kernel weights
     * @param history mutable stream history
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long directFir(double[] x, double[] k, double[] history, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment historyMemory = Native.array(arena, history);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_direct_fir", "plplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, historyMemory, (long) history.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(historyMemory, history);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_direct_fir_f32}.
     * @param x input signal samples
     * @param k kernel weights
     * @param history mutable stream history
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long directFir(float[] x, float[] k, float[] history, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment xMemory = Native.array(arena, x);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment historyMemory = Native.array(arena, history);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_direct_fir_f32", "plplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, historyMemory, (long) history.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(historyMemory, history);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_deconvolve}.
     * @param y measured signal samples
     * @param k kernel weights
     * @param snr signal-to-noise power ratio
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long wienerDeconvolve(double[] y, double[] k, double snr, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment yMemory = Native.array(arena, y);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_wiener_deconvolve", "plpldplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, snr, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_deconvolve_f32}.
     * @param y measured signal samples
     * @param k kernel weights
     * @param snr signal-to-noise power ratio
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long wienerDeconvolve(float[] y, float[] k, float snr, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment yMemory = Native.array(arena, y);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_wiener_deconvolve_f32", "plplfplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, snr, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_deconvolve_nsr}.
     * @param y measured signal samples
     * @param k kernel weights
     * @param nsr noise-to-signal power ratios
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long wienerDeconvolveNsr(double[] y, double[] k, double[] nsr, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment yMemory = Native.array(arena, y);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment nsrMemory = Native.array(arena, nsr);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_wiener_deconvolve_nsr", "plplplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, nsrMemory, (long) nsr.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_deconvolve_nsr_f32}.
     * @param y measured signal samples
     * @param k kernel weights
     * @param nsr noise-to-signal power ratios
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long wienerDeconvolveNsr(float[] y, float[] k, float[] nsr, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment yMemory = Native.array(arena, y);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment nsrMemory = Native.array(arena, nsr);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_wiener_deconvolve_nsr_f32", "plplplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, nsrMemory, (long) nsr.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_tikhonov_gcv}.
     * @param y measured signal samples
     * @param k kernel weights
     * @param lambda regularization weight
     * @param scratch caller work buffer; complex pairs for FFT methods
     *
     * @return dimensionless generalized cross-validation value
     * @throws ConvException if the C library rejects an argument
     */
    public static double tikhonovGcv(double[] y, double[] k, double lambda, double[] scratch) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment yMemory = Native.array(arena, y);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            Native.check((int) Native.invoke("rm_conv_tikhonov_gcv", "plpldplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, lambda, scratchMemory, (long) scratch.length / 2, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            return result.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Calls {@code rm_conv_tikhonov_gcv_f32}.
     * @param y measured signal samples
     * @param k kernel weights
     * @param lambda regularization weight
     * @param scratch caller work buffer; complex pairs for FFT methods
     *
     * @return dimensionless generalized cross-validation value
     * @throws ConvException if the C library rejects an argument
     */
    public static float tikhonovGcv(float[] y, float[] k, float lambda, float[] scratch) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment yMemory = Native.array(arena, y);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch must contain complex pairs");
            Native.check((int) Native.invoke("rm_conv_tikhonov_gcv_f32", "plplfplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, lambda, scratchMemory, (long) scratch.length / 2, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            return result.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Calls {@code rm_conv_richardson_lucy}.
     * @param y measured signal samples
     * @param k kernel weights
     * @param iterations dimensionless iteration count
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long richardsonLucy(double[] y, double[] k, long iterations, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment yMemory = Native.array(arena, y);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_richardson_lucy", "plpllplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, iterations, scratchMemory, (long) scratch.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_richardson_lucy_f32}.
     * @param y measured signal samples
     * @param k kernel weights
     * @param iterations dimensionless iteration count
     * @param scratch caller work buffer; complex pairs for FFT methods
     * @param out caller output buffer
     *
     * @return written sample count or scalar helper result
     * @throws ConvException if the C library rejects an argument
     */
    public static long richardsonLucy(float[] y, float[] k, long iterations, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment result = arena.allocate(8, 8);
            MemorySegment yMemory = Native.array(arena, y);
            MemorySegment kMemory = Native.array(arena, k);
            MemorySegment scratchMemory = Native.array(arena, scratch);
            MemorySegment outMemory = Native.array(arena, out);
            Native.check((int) Native.invoke("rm_conv_richardson_lucy_f32", "plpllplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, iterations, scratchMemory, (long) scratch.length, outMemory, (long) out.length, result, detail), detail);
            Native.copy(scratchMemory, scratch);
            Native.copy(outMemory, out);
            return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Decodes a native error category.
     * @param code encoded native code
     * @return kind */
    public static ConvException.Kind errorKind(int code) {
        return ConvException.kindOf((int) Native.invoke("rm_conv_error_kind", "i", 'i', code));
    }
    /** Reads a native error category name.
     * @param code encoded native code
     * @return name */
    // The reviewed FFM boundary loads this header ABI and reads its static NUL-terminated strings.
    @SuppressWarnings("restricted")
    public static String errorKindName(int code) {
        return ((MemorySegment) Native.invoke("rm_conv_error_kind_name", "i", 'p', code))
            .reinterpret(64).getString(0);
    }
    /** Reads the library version.
     * @return version string */
    // The reviewed FFM boundary loads this header ABI and reads its static NUL-terminated strings.
    @SuppressWarnings("restricted")
    public static String version() {
        return ((MemorySegment) Native.invoke("rm_conv_version", "", 'p'))
            .reinterpret(64).getString(0);
    }

    /** Calls {@code rm_conv_u_work_len}.
     * @param nx caller input or buffer in C units
     * @param nk caller input or buffer in C units
     * @param mode caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long uWorkLen(long nx, long nk, int mode) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        Native.check((int) Native.invoke("rm_conv_u_work_len", "llipp", 'i', nx, nk, mode, result, detail), detail);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_u_work_len_f32}.
     * @param nx caller input or buffer in C units
     * @param nk caller input or buffer in C units
     * @param mode caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long uWorkLenF32(long nx, long nk, int mode) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        Native.check((int) Native.invoke("rm_conv_u_work_len_f32", "llipp", 'i', nx, nk, mode, result, detail), detail);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_u}.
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
    public static long convolveU(double[] x, double[] k, double[] stdDev, double[] stdDevK, int mode, double[] outStd, double[] work, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_convolve_u", "plplplpliplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_u_f32}.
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
    public static long convolveU(float[] x, float[] k, float[] stdDev, float[] stdDevK, int mode, float[] outStd, float[] work, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_convolve_u_f32", "plplplpliplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate_u}.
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
    public static long correlateU(double[] x, double[] k, double[] stdDev, double[] stdDevK, int mode, double[] outStd, double[] work, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_correlate_u", "plplplpliplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_correlate_u_f32}.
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
    public static long correlateU(float[] x, float[] k, float[] stdDev, float[] stdDevK, int mode, float[] outStd, float[] work, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_correlate_u_f32", "plplplpliplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fftconvolve_u}.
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
    public static long fftconvolveU(double[] x, double[] k, double[] stdDev, double[] stdDevK, int mode, double[] outStd, double[] work, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_fftconvolve_u", "plplplpliplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fftconvolve_u_f32}.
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
    public static long fftconvolveU(float[] x, float[] k, float[] stdDev, float[] stdDevK, int mode, float[] outStd, float[] work, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_fftconvolve_u_f32", "plplplpliplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fftcorrelate_u}.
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
    public static long fftcorrelateU(double[] x, double[] k, double[] stdDev, double[] stdDevK, int mode, double[] outStd, double[] work, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_fftcorrelate_u", "plplplpliplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_fftcorrelate_u_f32}.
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
    public static long fftcorrelateU(float[] x, float[] k, float[] stdDev, float[] stdDevK, int mode, float[] outStd, float[] work, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_fftcorrelate_u_f32", "plplplpliplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oaconvolve_u}.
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
    public static long oaconvolveU(double[] x, double[] k, double[] stdDev, double[] stdDevK, int mode, double[] outStd, double[] work, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_oaconvolve_u", "plplplpliplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oaconvolve_u_f32}.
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
    public static long oaconvolveU(float[] x, float[] k, float[] stdDev, float[] stdDevK, int mode, float[] outStd, float[] work, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_oaconvolve_u_f32", "plplplpliplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oacorrelate_u}.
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
    public static long oacorrelateU(double[] x, double[] k, double[] stdDev, double[] stdDevK, int mode, double[] outStd, double[] work, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_oacorrelate_u", "plplplpliplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_oacorrelate_u_f32}.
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
    public static long oacorrelateU(float[] x, float[] k, float[] stdDev, float[] stdDevK, int mode, float[] outStd, float[] work, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_oacorrelate_u_f32", "plplplpliplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_convolve_u}.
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
    public static long circularConvolveU(double[] x, double[] k, double[] stdDev, double[] stdDevK, double[] outStd, double[] work, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_circular_convolve_u", "plplplplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_convolve_u_f32}.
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
    public static long circularConvolveU(float[] x, float[] k, float[] stdDev, float[] stdDevK, float[] outStd, float[] work, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_circular_convolve_u_f32", "plplplplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_correlate_u}.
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
    public static long circularCorrelateU(double[] x, double[] k, double[] stdDev, double[] stdDevK, double[] outStd, double[] work, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_circular_correlate_u", "plplplplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_correlate_u_f32}.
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
    public static long circularCorrelateU(float[] x, float[] k, float[] stdDev, float[] stdDevK, float[] outStd, float[] work, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_circular_correlate_u_f32", "plplplplplplplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_deconvolve_u}.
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
    public static long wienerDeconvolveU(double[] y, double[] k, double snr, double[] stdDev, double[] outStd, double[] work, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_wiener_deconvolve_u", "plpldplplplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, snr, stdDevMemory, (long) stdDev.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_deconvolve_u_f32}.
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
    public static long wienerDeconvolveU(float[] y, float[] k, float snr, float[] stdDev, float[] outStd, float[] work, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_wiener_deconvolve_u_f32", "plplfplplplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, snr, stdDevMemory, (long) stdDev.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_deconvolve_nsr_u}.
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
    public static long wienerDeconvolveNsrU(double[] y, double[] k, double[] nsr, double[] stdDev, double[] outStd, double[] work, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment nsrMemory = Native.array(arena, nsr);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_wiener_deconvolve_nsr_u", "plplplplplplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, nsrMemory, (long) nsr.length, stdDevMemory, (long) stdDev.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_wiener_deconvolve_nsr_u_f32}.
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
    public static long wienerDeconvolveNsrU(float[] y, float[] k, float[] nsr, float[] stdDev, float[] outStd, float[] work, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment nsrMemory = Native.array(arena, nsr);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_wiener_deconvolve_nsr_u_f32", "plplplplplplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, nsrMemory, (long) nsr.length, stdDevMemory, (long) stdDev.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_tikhonov_lcurve_u}.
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
    public static double tikhonovLcurveU(double[] y, double[] k, double[] stdDev, double[] outStd, double[] work, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_tikhonov_lcurve_u", "plplplplplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Calls {@code rm_conv_tikhonov_lcurve_u_f32}.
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
    public static float tikhonovLcurveU(float[] y, float[] k, float[] stdDev, float[] outStd, float[] work, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_tikhonov_lcurve_u_f32", "plplplplplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, stdDevMemory, (long) stdDev.length, outStdMemory, (long) outStd.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Calls {@code rm_conv_tikhonov_lcurve}.
     * @param y caller input or buffer in C units
     * @param k caller input or buffer in C units
     * @param scratch caller input or buffer in C units
     * @param out caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static double tikhonovLcurve(double[] y, double[] k, double[] scratch, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_tikhonov_lcurve", "plplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Calls {@code rm_conv_tikhonov_lcurve_f32}.
     * @param y caller input or buffer in C units
     * @param k caller input or buffer in C units
     * @param scratch caller input or buffer in C units
     * @param out caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static float tikhonovLcurve(float[] y, float[] k, float[] scratch, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_tikhonov_lcurve_f32", "plplplplpp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, scratchMemory, (long) scratch.length / 2, outMemory, (long) out.length, result, detail), detail);
        Native.copy(scratchMemory, scratch);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Calls {@code rm_conv_tikhonov_gcv_u}.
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
    public static double tikhonovGcvU(double[] y, double[] k, double lambda, double[] stdDev, double[] work, double[] scratch, double[] scoreStd) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment scoreStdMemory = Native.array(arena, scoreStd);
        Native.check((int) Native.invoke("rm_conv_tikhonov_gcv_u", "plpldplplplppp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, lambda, stdDevMemory, (long) stdDev.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, result, scoreStdMemory, detail), detail);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(scoreStdMemory, scoreStd);
        return result.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Calls {@code rm_conv_tikhonov_gcv_u_f32}.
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
    public static float tikhonovGcvU(float[] y, float[] k, float lambda, float[] stdDev, float[] work, float[] scratch, float[] scoreStd) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment yMemory = Native.array(arena, y);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        if ((scratch.length & 1) != 0) throw new IllegalArgumentException("scratch needs complex pairs");
        MemorySegment scoreStdMemory = Native.array(arena, scoreStd);
        Native.check((int) Native.invoke("rm_conv_tikhonov_gcv_u_f32", "plplfplplplppp", 'i', yMemory, (long) y.length, kMemory, (long) k.length, lambda, stdDevMemory, (long) stdDev.length, workMemory, (long) work.length, scratchMemory, (long) scratch.length / 2, result, scoreStdMemory, detail), detail);
        Native.copy(workMemory, work);
        Native.copy(scratchMemory, scratch);
        Native.copy(scoreStdMemory, scoreStd);
        return result.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Calls {@code rm_conv_output_len_3d}.
     * @param shape caller input or buffer in C units
     * @param kShape caller input or buffer in C units
     * @param mode caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long outputLen3d(long[] shape, long[] kShape, int mode) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        Native.check((int) Native.invoke("rm_conv_output_len_3d", "ppipp", 'i', shapeMemory, kShapeMemory, mode, result, detail), detail);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_output_len_3d_f32}.
     * @param shape caller input or buffer in C units
     * @param kShape caller input or buffer in C units
     * @param mode caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long outputLen3dF32(long[] shape, long[] kShape, int mode) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        Native.check((int) Native.invoke("rm_conv_output_len_3d_f32", "ppipp", 'i', shapeMemory, kShapeMemory, mode, result, detail), detail);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_u3_work_len}.
     * @param shape caller input or buffer in C units
     * @param kShape caller input or buffer in C units
     * @param mode caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long u3WorkLen(long[] shape, long[] kShape, int mode) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        Native.check((int) Native.invoke("rm_conv_u3_work_len", "ppipp", 'i', shapeMemory, kShapeMemory, mode, result, detail), detail);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_u3_work_len_f32}.
     * @param shape caller input or buffer in C units
     * @param kShape caller input or buffer in C units
     * @param mode caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long u3WorkLenF32(long[] shape, long[] kShape, int mode) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        Native.check((int) Native.invoke("rm_conv_u3_work_len_f32", "ppipp", 'i', shapeMemory, kShapeMemory, mode, result, detail), detail);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_convolve_3d}.
     * @param x caller input or buffer in C units
     * @param shape caller input or buffer in C units
     * @param k caller input or buffer in C units
     * @param kShape caller input or buffer in C units
     * @param out caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long circularConvolve3d(double[] x, long[] shape, double[] k, long[] kShape, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_circular_convolve_3d", "plpplpplpp", 'i', xMemory, (long) x.length, shapeMemory, kMemory, (long) k.length, kShapeMemory, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_circular_convolve_3d_f32}.
     * @param x caller input or buffer in C units
     * @param shape caller input or buffer in C units
     * @param k caller input or buffer in C units
     * @param kShape caller input or buffer in C units
     * @param out caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long circularConvolve3d(float[] x, long[] shape, float[] k, long[] kShape, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_circular_convolve_3d_f32", "plpplpplpp", 'i', xMemory, (long) x.length, shapeMemory, kMemory, (long) k.length, kShapeMemory, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_3d}.
     * @param x caller input or buffer in C units
     * @param shape caller input or buffer in C units
     * @param k caller input or buffer in C units
     * @param kShape caller input or buffer in C units
     * @param mode caller input or buffer in C units
     * @param out caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long convolve3d(double[] x, long[] shape, double[] k, long[] kShape, int mode, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_convolve_3d", "plpplpiplpp", 'i', xMemory, (long) x.length, shapeMemory, kMemory, (long) k.length, kShapeMemory, mode, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_3d_f32}.
     * @param x caller input or buffer in C units
     * @param shape caller input or buffer in C units
     * @param k caller input or buffer in C units
     * @param kShape caller input or buffer in C units
     * @param mode caller input or buffer in C units
     * @param out caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long convolve3d(float[] x, long[] shape, float[] k, long[] kShape, int mode, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_convolve_3d_f32", "plpplpiplpp", 'i', xMemory, (long) x.length, shapeMemory, kMemory, (long) k.length, kShapeMemory, mode, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_3d_u}.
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
    public static long convolve3dU(double[] x, long[] shape, double[] k, long[] kShape, double[] stdDev, double[] stdDevK, int mode, double[] outStd, double[] work, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_convolve_3d_u", "plpplpplpliplplplpp", 'i', xMemory, (long) x.length, shapeMemory, kMemory, (long) k.length, kShapeMemory, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_3d_u_f32}.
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
    public static long convolve3dU(float[] x, long[] shape, float[] k, long[] kShape, float[] stdDev, float[] stdDevK, int mode, float[] outStd, float[] work, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment shapeMemory = Native.array(arena, shape);
        if (shape.length != 3) throw new IllegalArgumentException("shape needs three dimensions");
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment kShapeMemory = Native.array(arena, kShape);
        if (kShape.length != 3) throw new IllegalArgumentException("k_shape needs three dimensions");
        MemorySegment stdDevMemory = Native.array(arena, stdDev);
        MemorySegment stdDevKMemory = Native.array(arena, stdDevK);
        MemorySegment outStdMemory = Native.array(arena, outStd);
        MemorySegment workMemory = Native.array(arena, work);
        MemorySegment outMemory = Native.array(arena, out);
        Native.check((int) Native.invoke("rm_conv_convolve_3d_u_f32", "plpplpplpliplplplpp", 'i', xMemory, (long) x.length, shapeMemory, kMemory, (long) k.length, kShapeMemory, stdDevMemory, (long) stdDev.length, stdDevKMemory, (long) stdDevK.length, mode, outStdMemory, (long) outStd.length, workMemory, (long) work.length, outMemory, (long) out.length, result, detail), detail);
        Native.copy(outStdMemory, outStd);
        Native.copy(workMemory, work);
        Native.copy(outMemory, out);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_exact_scratch_len}.
     * @param nx caller input or buffer in C units
     * @param nk caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long exactScratchLen(long nx, long nk) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        Native.check((int) Native.invoke("rm_conv_exact_scratch_len", "llpp", 'i', nx, nk, result, detail), detail);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_conv_convolve_exact}.
     * @param x caller input or buffer in C units
     * @param k caller input or buffer in C units
     * @param scratch caller input or buffer in C units
     * @param outLo caller input or buffer in C units
     * @param outHi caller input or buffer in C units
     * @param nout caller input or buffer in C units
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long convolveExact(long[] x, long[] k, long[] scratch, long[] outLo, long[] outHi, long nout) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        MemorySegment outLoMemory = Native.array(arena, outLo);
        MemorySegment outHiMemory = Native.array(arena, outHi);
        Native.check((int) Native.invoke("rm_conv_convolve_exact", "plplplpplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, scratchMemory, (long) scratch.length, outLoMemory, outHiMemory, nout, result, detail), detail);
        Native.copy(scratchMemory, scratch);
        Native.copy(outLoMemory, outLo);
        Native.copy(outHiMemory, outHi);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }
}
