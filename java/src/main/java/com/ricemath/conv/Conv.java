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
     * @return scalar result or written count
     * @throws ConvException when the native input is invalid
     */
    public static long convolveExact(long[] x, long[] k, long[] scratch, long[] outLo, long[] outHi) {
        try (Arena arena = Arena.ofConfined()) {
        MemorySegment detail = arena.allocate(208, 8);
        MemorySegment result = arena.allocate(8, 8);
        MemorySegment xMemory = Native.array(arena, x);
        MemorySegment kMemory = Native.array(arena, k);
        MemorySegment scratchMemory = Native.array(arena, scratch);
        MemorySegment outLoMemory = Native.array(arena, outLo);
        MemorySegment outHiMemory = Native.array(arena, outHi);
        Native.check((int) Native.invoke("rm_conv_convolve_exact", "plplplpplpp", 'i', xMemory, (long) x.length, kMemory, (long) k.length, scratchMemory, (long) scratch.length, outLoMemory, outHiMemory, (long)Math.min(outLo.length, outHi.length), result, detail), detail);
        Native.copy(scratchMemory, scratch);
        Native.copy(outLoMemory, outLo);
        Native.copy(outHiMemory, outHi);
        return result.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Output array of the shared call helper: copied back after a successful call. */
    private record Out(Object array) {}

    /** Pointer-only array of the shared call helper: no length argument follows it. */
    private record Ptr(Object array) {}

    /** Calls one export; returns the written count or helper result. */
    private static long call(String symbol, Object... args) {
        long[] slots = run(symbol, true, args);
        return slots[slots.length - 1];
    }

    /** Result slot of the shared run helper: one 8-byte word that the export fills. */
    private record Res() {}

    /** Peak array of the shared run helper; ten doubles per peak, in the order of the C struct. */
    private record Peaks(double[] fields, boolean f32, boolean out) {}

    private static long peakStride(boolean f32) {
        return f32 ? 56 : 80;
    }

    private static void putPeak(MemorySegment m, long at, double[] f, int i, boolean f32) {
        int o = i * 10;
        m.set(ValueLayout.JAVA_LONG, at, (long) f[o]);
        m.set(ValueLayout.JAVA_LONG, at + (f32 ? 24 : 40), (long) f[o + 5]);
        m.set(ValueLayout.JAVA_LONG, at + (f32 ? 32 : 48), (long) f[o + 6]);
        int[] reals = {1, 2, 3, 4, 7, 8, 9};
        long[] offsets = f32 ? new long[]{8, 12, 16, 20, 40, 44, 48} : new long[]{8, 16, 24, 32, 56, 64, 72};
        for (int k = 0; k < reals.length; k++) {
            if (f32) m.set(ValueLayout.JAVA_FLOAT, at + offsets[k], (float) f[o + reals[k]]);
            else m.set(ValueLayout.JAVA_DOUBLE, at + offsets[k], f[o + reals[k]]);
        }
    }

    private static void getPeak(MemorySegment m, long at, double[] f, int i, boolean f32) {
        int o = i * 10;
        f[o] = m.get(ValueLayout.JAVA_LONG, at);
        f[o + 5] = m.get(ValueLayout.JAVA_LONG, at + (f32 ? 24 : 40));
        f[o + 6] = m.get(ValueLayout.JAVA_LONG, at + (f32 ? 32 : 48));
        int[] reals = {1, 2, 3, 4, 7, 8, 9};
        long[] offsets = f32 ? new long[]{8, 12, 16, 20, 40, 44, 48} : new long[]{8, 16, 24, 32, 56, 64, 72};
        for (int k = 0; k < reals.length; k++)
            f[o + reals[k]] = f32 ? m.get(ValueLayout.JAVA_FLOAT, at + offsets[k])
                : m.get(ValueLayout.JAVA_DOUBLE, at + offsets[k]);
    }

    /** Runs one export and returns the raw words of its result slots; a written count slot comes last when asked. */
    private static long[] run(String symbol, boolean written, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            StringBuilder signature = new StringBuilder();
            java.util.List<Object> values = new java.util.ArrayList<>();
            java.util.List<MemorySegment> segments = new java.util.ArrayList<>();
            java.util.List<Object> targets = new java.util.ArrayList<>();
            java.util.List<MemorySegment> slots = new java.util.ArrayList<>();
            for (Object arg : args) {
                if (arg instanceof Res) {
                    MemorySegment slot = arena.allocate(8, 8);
                    slots.add(slot);
                    values.add(slot);
                    signature.append('p');
                    continue;
                }
                if (arg instanceof Peaks pk) {
                    int n = pk.fields().length / 10;
                    long stride = peakStride(pk.f32());
                    MemorySegment memory = arena.allocate(Math.max(8, n * stride), 8);
                    for (int i = 0; i < n; i++) putPeak(memory, i * stride, pk.fields(), i, pk.f32());
                    values.add(memory);
                    signature.append('p');
                    if (pk.out()) {
                        values.add((long) n);
                        signature.append('l');
                        segments.add(memory);
                        targets.add(pk);
                    }
                    continue;
                }
                Object array = arg instanceof Out o ? o.array() : arg instanceof Ptr p ? p.array() : arg;
                if (array instanceof double[] || array instanceof float[] || array instanceof long[]) {
                    MemorySegment memory = Native.array(arena, array);
                    values.add(memory);
                    signature.append('p');
                    if (!(arg instanceof Ptr)) {
                        values.add((long) java.lang.reflect.Array.getLength(array));
                        signature.append('l');
                    }
                    if (arg instanceof Out) {
                        segments.add(memory);
                        targets.add(array);
                    }
                } else {
                    values.add(arg);
                    signature.append(arg instanceof Long ? 'l' : arg instanceof Integer ? 'i'
                        : arg instanceof Float ? 'f' : 'd');
                }
            }
            if (written) {
                MemorySegment slot = arena.allocate(8, 8);
                slots.add(slot);
                values.add(slot);
                signature.append('p');
            }
            values.add(detail);
            signature.append('p');
            Native.check((int) Native.invoke(symbol, signature.toString(), 'i', values.toArray()), detail);
            for (int i = 0; i < targets.size(); i++) {
                if (targets.get(i) instanceof Peaks pk) {
                    long stride = peakStride(pk.f32());
                    for (int k = 0; k < pk.fields().length / 10; k++)
                        getPeak(segments.get(i), k * stride, pk.fields(), k, pk.f32());
                } else Native.copy(segments.get(i), targets.get(i));
            }
            long[] words = new long[slots.size()];
            for (int i = 0; i < words.length; i++) words[i] = slots.get(i).get(ValueLayout.JAVA_LONG, 0);
            return words;
        }
    }

    /** Calls {@code rm_conv_upfirdn_len}.
     * @param nx signal length in samples
     * @param nh filter length in samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @return output length in samples
     */
    public static long upfirdnLen(long nx, long nh, long up, long down) {
        return call("rm_conv_upfirdn_len", nx, nh, up, down);
    }

    /** Calls {@code rm_conv_upfirdn_len_f32}.
     * @param nx signal length in samples
     * @param nh filter length in samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @return output length in samples
     */
    public static long upfirdnLenF32(long nx, long nh, long up, long down) {
        return call("rm_conv_upfirdn_len_f32", nx, nh, up, down);
    }

    /** Calls {@code rm_conv_resample_poly_len}.
     * @param nx signal length in samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @return output length in samples
     */
    public static long resamplePolyLen(long nx, long up, long down) {
        return call("rm_conv_resample_poly_len", nx, up, down);
    }

    /** Calls {@code rm_conv_resample_poly_len_f32}.
     * @param nx signal length in samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @return output length in samples
     */
    public static long resamplePolyLenF32(long nx, long up, long down) {
        return call("rm_conv_resample_poly_len_f32", nx, up, down);
    }

    /** Calls {@code rm_conv_kaiser_filter_len}.
     * @param up upsampling factor
     * @param down downsampling factor
     * @param halfWidth half width of the filter in input samples
     * @return filter length in samples
     */
    public static long kaiserFilterLen(long up, long down, long halfWidth) {
        return call("rm_conv_kaiser_filter_len", up, down, halfWidth);
    }

    /** Calls {@code rm_conv_kaiser_filter_len_f32}.
     * @param up upsampling factor
     * @param down downsampling factor
     * @param halfWidth half width of the filter in input samples
     * @return filter length in samples
     */
    public static long kaiserFilterLenF32(long up, long down, long halfWidth) {
        return call("rm_conv_kaiser_filter_len_f32", up, down, halfWidth);
    }

    /** Calls {@code rm_conv_savgol_coeffs_work_len}.
     * @param window window length in samples
     * @param degree polynomial degree
     * @return work length in double values
     */
    public static long savgolCoeffsWorkLen(long window, long degree) {
        return call("rm_conv_savgol_coeffs_work_len", window, degree);
    }

    /** Calls {@code rm_conv_savgol_coeffs_work_len_f32}.
     * @param window window length in samples
     * @param degree polynomial degree
     * @return work length in double values
     */
    public static long savgolCoeffsWorkLenF32(long window, long degree) {
        return call("rm_conv_savgol_coeffs_work_len_f32", window, degree);
    }

    /** Calls {@code rm_conv_savgol_filter_work_len}.
     * @param window window length in samples
     * @param degree polynomial degree
     * @return work length in double values
     */
    public static long savgolFilterWorkLen(long window, long degree) {
        return call("rm_conv_savgol_filter_work_len", window, degree);
    }

    /** Calls {@code rm_conv_savgol_filter_work_len_f32}.
     * @param window window length in samples
     * @param degree polynomial degree
     * @return work length in double values
     */
    public static long savgolFilterWorkLenF32(long window, long degree) {
        return call("rm_conv_savgol_filter_work_len_f32", window, degree);
    }

    /** Calls {@code rm_conv_gaussian_kernel_len}.
     * @param sigma standard deviation in samples
     * @param truncate kernel radius in standard deviations
     * @return kernel length in samples
     */
    public static long gaussianKernelLen(double sigma, double truncate) {
        return call("rm_conv_gaussian_kernel_len", sigma, truncate);
    }

    /** Calls {@code rm_conv_gaussian_kernel_len_f32}.
     * @param sigma standard deviation in samples
     * @param truncate kernel radius in standard deviations
     * @return kernel length in samples
     */
    public static long gaussianKernelLen(float sigma, float truncate) {
        return call("rm_conv_gaussian_kernel_len_f32", sigma, truncate);
    }

    /** Calls {@code rm_conv_upfirdn}: upsample, filter, downsample.
     * @param x input samples
     * @param h filter taps
     * @param up upsampling factor
     * @param down downsampling factor
     * @param out caller output buffer
     * @return written sample count
     */
    public static long upfirdn(double[] x, double[] h, long up, long down, double[] out) {
        return call("rm_conv_upfirdn", x, h, up, down, new Out(out));
    }

    /** Calls {@code rm_conv_upfirdn_f32}: upsample, filter, downsample.
     * @param x input samples
     * @param h filter taps
     * @param up upsampling factor
     * @param down downsampling factor
     * @param out caller output buffer
     * @return written sample count
     */
    public static long upfirdn(float[] x, float[] h, long up, long down, float[] out) {
        return call("rm_conv_upfirdn_f32", x, h, up, down, new Out(out));
    }

    /** Calls {@code rm_conv_upfirdn_u}: as upfirdn with standard uncertainties.
     * @param x input samples
     * @param h filter taps
     * @param up upsampling factor
     * @param down downsampling factor
     * @param stdDev standard uncertainty of the input, one value or one per sample
     * @param out caller output buffer
     * @param outStd caller buffer for the output standard uncertainties
     * @return written sample count
     */
    public static long upfirdnU(double[] x, double[] h, long up, long down, double[] stdDev, double[] out, double[] outStd) {
        return call("rm_conv_upfirdn_u", x, h, up, down, stdDev, new Out(out), new Out(outStd));
    }

    /** Calls {@code rm_conv_upfirdn_u_f32}: as upfirdn with standard uncertainties.
     * @param x input samples
     * @param h filter taps
     * @param up upsampling factor
     * @param down downsampling factor
     * @param stdDev standard uncertainty of the input, one value or one per sample
     * @param out caller output buffer
     * @param outStd caller buffer for the output standard uncertainties
     * @return written sample count
     */
    public static long upfirdnU(float[] x, float[] h, long up, long down, float[] stdDev, float[] out, float[] outStd) {
        return call("rm_conv_upfirdn_u_f32", x, h, up, down, stdDev, new Out(out), new Out(outStd));
    }

    /** Calls {@code rm_conv_kaiser_lowpass}: designs the Kaiser low-pass filter.
     * @param up upsampling factor
     * @param down downsampling factor
     * @param halfWidth half width of the filter in input samples
     * @param beta Kaiser window shape, 0 to 100
     * @param h caller buffer for the filter taps
     * @return written filter length
     */
    public static long kaiserLowpass(long up, long down, long halfWidth, double beta, double[] h) {
        return call("rm_conv_kaiser_lowpass", up, down, halfWidth, beta, new Out(h));
    }

    /** Calls {@code rm_conv_kaiser_lowpass_f32}: designs the Kaiser low-pass filter.
     * @param up upsampling factor
     * @param down downsampling factor
     * @param halfWidth half width of the filter in input samples
     * @param beta Kaiser window shape, 0 to 100
     * @param h caller buffer for the filter taps
     * @return written filter length
     */
    public static long kaiserLowpass(long up, long down, long halfWidth, float beta, float[] h) {
        return call("rm_conv_kaiser_lowpass_f32", up, down, halfWidth, beta, new Out(h));
    }

    /** Calls {@code rm_conv_resample_poly}: polyphase resampling by up/down.
     * @param x input samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @param h filter taps of odd length
     * @param out caller output buffer
     * @return written sample count
     */
    public static long resamplePoly(double[] x, long up, long down, double[] h, double[] out) {
        return call("rm_conv_resample_poly", x, up, down, h, new Out(out));
    }

    /** Calls {@code rm_conv_resample_poly_f32}: polyphase resampling by up/down.
     * @param x input samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @param h filter taps of odd length
     * @param out caller output buffer
     * @return written sample count
     */
    public static long resamplePoly(float[] x, long up, long down, float[] h, float[] out) {
        return call("rm_conv_resample_poly_f32", x, up, down, h, new Out(out));
    }

    /** Calls {@code rm_conv_resample_poly_u}: as resamplePoly with standard uncertainties.
     * @param x input samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @param h filter taps of odd length
     * @param stdDev standard uncertainty of the input, one value or one per sample
     * @param out caller output buffer
     * @param outStd caller buffer for the output standard uncertainties
     * @return written sample count
     */
    public static long resamplePolyU(double[] x, long up, long down, double[] h, double[] stdDev, double[] out, double[] outStd) {
        return call("rm_conv_resample_poly_u", x, up, down, h, stdDev, new Out(out), new Out(outStd));
    }

    /** Calls {@code rm_conv_resample_poly_u_f32}: as resamplePoly with standard uncertainties.
     * @param x input samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @param h filter taps of odd length
     * @param stdDev standard uncertainty of the input, one value or one per sample
     * @param out caller output buffer
     * @param outStd caller buffer for the output standard uncertainties
     * @return written sample count
     */
    public static long resamplePolyU(float[] x, long up, long down, float[] h, float[] stdDev, float[] out, float[] outStd) {
        return call("rm_conv_resample_poly_u_f32", x, up, down, h, stdDev, new Out(out), new Out(outStd));
    }

    /** Calls {@code rm_conv_resample_poly_kaiser}: polyphase resampling with a Kaiser filter.
     * @param x input samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @param halfWidth half width of the filter in input samples
     * @param beta Kaiser window shape, 0 to 100
     * @param out caller output buffer
     * @param filter caller buffer for the designed filter
     * @return written sample count
     */
    public static long resamplePolyKaiser(double[] x, long up, long down, long halfWidth, double beta, double[] out, double[] filter) {
        return call("rm_conv_resample_poly_kaiser", x, up, down, halfWidth, beta, new Out(out), new Out(filter));
    }

    /** Calls {@code rm_conv_resample_poly_kaiser_f32}: polyphase resampling with a Kaiser filter.
     * @param x input samples
     * @param up upsampling factor
     * @param down downsampling factor
     * @param halfWidth half width of the filter in input samples
     * @param beta Kaiser window shape, 0 to 100
     * @param out caller output buffer
     * @param filter caller buffer for the designed filter
     * @return written sample count
     */
    public static long resamplePolyKaiser(float[] x, long up, long down, long halfWidth, float beta, float[] out, float[] filter) {
        return call("rm_conv_resample_poly_kaiser_f32", x, up, down, halfWidth, beta, new Out(out), new Out(filter));
    }

    /** Calls {@code rm_conv_resample_fourier}: Fourier resampling to the length of out.
     * @param x input samples
     * @param out caller output buffer; its length is the new sample count
     * @return written sample count
     */
    public static long resampleFourier(double[] x, double[] out) {
        return call("rm_conv_resample_fourier", x, new Out(out));
    }

    /** Calls {@code rm_conv_resample_fourier_f32}: Fourier resampling to the length of out.
     * @param x input samples
     * @param out caller output buffer; its length is the new sample count
     * @return written sample count
     */
    public static long resampleFourier(float[] x, float[] out) {
        return call("rm_conv_resample_fourier_f32", x, new Out(out));
    }

    /** Calls {@code rm_conv_resample_fourier_u}: as resampleFourier with standard uncertainties.
     * @param x input samples
     * @param stdDev standard uncertainty of the input, one value or one per sample
     * @param out caller output buffer
     * @param outStd caller buffer for the output standard uncertainties
     * @return written sample count
     */
    public static long resampleFourierU(double[] x, double[] stdDev, double[] out, double[] outStd) {
        return call("rm_conv_resample_fourier_u", x, stdDev, new Out(out), new Out(outStd));
    }

    /** Calls {@code rm_conv_resample_fourier_u_f32}: as resampleFourier with standard uncertainties.
     * @param x input samples
     * @param stdDev standard uncertainty of the input, one value or one per sample
     * @param out caller output buffer
     * @param outStd caller buffer for the output standard uncertainties
     * @return written sample count
     */
    public static long resampleFourierU(float[] x, float[] stdDev, float[] out, float[] outStd) {
        return call("rm_conv_resample_fourier_u_f32", x, stdDev, new Out(out), new Out(outStd));
    }

    /** Calls {@code rm_conv_savgol_coeffs}: Savitzky-Golay weights.
     * @param window window length in samples, odd
     * @param degree polynomial degree, less than window
     * @param deriv derivative order, at most degree
     * @param delta sample spacing, positive
     * @param coeffs caller buffer for the weights
     * @param work double work buffer, see savgolCoeffsWorkLen
     * @return written weight count
     */
    public static long savgolCoeffs(long window, long degree, long deriv, double delta, double[] coeffs, double[] work) {
        return call("rm_conv_savgol_coeffs", window, degree, deriv, delta, new Out(coeffs), new Out(work));
    }

    /** Calls {@code rm_conv_savgol_coeffs_f32}: Savitzky-Golay weights.
     * @param window window length in samples, odd
     * @param degree polynomial degree, less than window
     * @param deriv derivative order, at most degree
     * @param delta sample spacing, positive
     * @param coeffs caller buffer for the weights
     * @param work double work buffer, see savgolCoeffsWorkLen
     * @return written weight count
     */
    public static long savgolCoeffs(long window, long degree, long deriv, float delta, float[] coeffs, double[] work) {
        return call("rm_conv_savgol_coeffs_f32", window, degree, deriv, delta, new Out(coeffs), new Out(work));
    }

    /** Calls {@code rm_conv_savgol_filter}: Savitzky-Golay smoothing or derivative.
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
    public static long savgolFilter(double[] x, long window, long degree, long deriv, double delta, int edge, double cval, double[] out, double[] work) {
        return call("rm_conv_savgol_filter", x, window, degree, deriv, delta, edge, cval, new Out(out), new Out(work));
    }

    /** Calls {@code rm_conv_savgol_filter_f32}: Savitzky-Golay smoothing or derivative.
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
    public static long savgolFilter(float[] x, long window, long degree, long deriv, float delta, int edge, float cval, float[] out, double[] work) {
        return call("rm_conv_savgol_filter_f32", x, window, degree, deriv, delta, edge, cval, new Out(out), new Out(work));
    }

    /** Calls {@code rm_conv_savgol_filter_u}: as savgolFilter with standard uncertainties.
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
    public static long savgolFilterU(double[] x, long window, long degree, long deriv, double delta, int edge, double cval, double[] stdDev, double[] out, double[] outStd, double[] work) {
        return call("rm_conv_savgol_filter_u", x, window, degree, deriv, delta, edge, cval, stdDev, new Out(out), new Out(outStd), new Out(work));
    }

    /** Calls {@code rm_conv_savgol_filter_u_f32}: as savgolFilter with standard uncertainties.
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
    public static long savgolFilterU(float[] x, long window, long degree, long deriv, float delta, int edge, float cval, float[] stdDev, float[] out, float[] outStd, double[] work) {
        return call("rm_conv_savgol_filter_u_f32", x, window, degree, deriv, delta, edge, cval, stdDev, new Out(out), new Out(outStd), new Out(work));
    }

    /** Calls {@code rm_conv_gaussian_kernel}: Gaussian kernel taps.
     * @param sigma standard deviation in samples
     * @param order derivative order, 0, 1 or 2
     * @param truncate kernel radius in standard deviations
     * @param kernel caller buffer for the taps
     * @return written kernel length
     */
    public static long gaussianKernel(double sigma, long order, double truncate, double[] kernel) {
        return call("rm_conv_gaussian_kernel", sigma, order, truncate, new Out(kernel));
    }

    /** Calls {@code rm_conv_gaussian_kernel_f32}: Gaussian kernel taps.
     * @param sigma standard deviation in samples
     * @param order derivative order, 0, 1 or 2
     * @param truncate kernel radius in standard deviations
     * @param kernel caller buffer for the taps
     * @return written kernel length
     */
    public static long gaussianKernel(float sigma, long order, float truncate, float[] kernel) {
        return call("rm_conv_gaussian_kernel_f32", sigma, order, truncate, new Out(kernel));
    }

    /** Calls {@code rm_conv_gaussian_filter_1d}: Gaussian filter of a signal.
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
    public static long gaussianFilter1d(double[] x, double sigma, long order, double truncate, int edge, double cval, double[] kernel, double[] out) {
        return call("rm_conv_gaussian_filter_1d", x, sigma, order, truncate, edge, cval, new Out(kernel), new Out(out));
    }

    /** Calls {@code rm_conv_gaussian_filter_1d_f32}: Gaussian filter of a signal.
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
    public static long gaussianFilter1d(float[] x, float sigma, long order, float truncate, int edge, float cval, float[] kernel, float[] out) {
        return call("rm_conv_gaussian_filter_1d_f32", x, sigma, order, truncate, edge, cval, new Out(kernel), new Out(out));
    }

    /** Calls {@code rm_conv_gaussian_filter_1d_u}: as gaussianFilter1d with standard uncertainties.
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
    public static long gaussianFilter1dU(double[] x, double sigma, long order, double truncate, int edge, double cval, double[] stdDev, double[] kernel, double[] out, double[] outStd) {
        return call("rm_conv_gaussian_filter_1d_u", x, sigma, order, truncate, edge, cval, stdDev, new Out(kernel), new Out(out), new Out(outStd));
    }

    /** Calls {@code rm_conv_gaussian_filter_1d_u_f32}: as gaussianFilter1d with standard uncertainties.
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
    public static long gaussianFilter1dU(float[] x, float sigma, long order, float truncate, int edge, float cval, float[] stdDev, float[] kernel, float[] out, float[] outStd) {
        return call("rm_conv_gaussian_filter_1d_u_f32", x, sigma, order, truncate, edge, cval, stdDev, new Out(kernel), new Out(out), new Out(outStd));
    }

    /** Calls {@code rm_conv_gaussian_filter_2d}: Gaussian filter of a row-major image.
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
    public static long gaussianFilter2d(double[] x, long[] shape, double[] sigma, long[] order, double truncate, int edge, double cval, double[] kernel, double[] work, double[] out) {
        if (shape.length != 2 || sigma.length != 2 || order.length != 2) throw new IllegalArgumentException("shape, sigma and order need two values");
        return call("rm_conv_gaussian_filter_2d", x, new Ptr(shape), new Ptr(sigma), new Ptr(order), truncate, edge, cval, new Out(kernel), new Out(work), new Out(out));
    }

    /** Calls {@code rm_conv_gaussian_filter_2d_f32}: Gaussian filter of a row-major image.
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
    public static long gaussianFilter2d(float[] x, long[] shape, float[] sigma, long[] order, float truncate, int edge, float cval, float[] kernel, float[] work, float[] out) {
        if (shape.length != 2 || sigma.length != 2 || order.length != 2) throw new IllegalArgumentException("shape, sigma and order need two values");
        return call("rm_conv_gaussian_filter_2d_f32", x, new Ptr(shape), new Ptr(sigma), new Ptr(order), truncate, edge, cval, new Out(kernel), new Out(work), new Out(out));
    }

    /** Calls {@code rm_conv_gaussian_filter_3d}: Gaussian filter of a row-major volume.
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
    public static long gaussianFilter3d(double[] x, long[] shape, double[] sigma, long[] order, double truncate, int edge, double cval, double[] kernel, double[] work, double[] out) {
        if (shape.length != 3 || sigma.length != 3 || order.length != 3) throw new IllegalArgumentException("shape, sigma and order need three values");
        return call("rm_conv_gaussian_filter_3d", x, new Ptr(shape), new Ptr(sigma), new Ptr(order), truncate, edge, cval, new Out(kernel), new Out(work), new Out(out));
    }

    /** Calls {@code rm_conv_gaussian_filter_3d_f32}: Gaussian filter of a row-major volume.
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
    public static long gaussianFilter3d(float[] x, long[] shape, float[] sigma, long[] order, float truncate, int edge, float cval, float[] kernel, float[] work, float[] out) {
        if (shape.length != 3 || sigma.length != 3 || order.length != 3) throw new IllegalArgumentException("shape, sigma and order need three values");
        return call("rm_conv_gaussian_filter_3d_f32", x, new Ptr(shape), new Ptr(sigma), new Ptr(order), truncate, edge, cval, new Out(kernel), new Out(work), new Out(out));
    }

    // BEGIN baseline and peaks (made by tools/gen_java_baseline_peaks.py)
    /** Calls {@code rm_conv_baseline_asls_work_len}: work length.
     * @param n curve length in samples
     * @return work length in double values
     */
    public static long baselineAslsWorkLen(long n) {
        return call("rm_conv_baseline_asls_work_len", n);
    }

    /** Calls {@code rm_conv_find_peaks_work_len}: work length.
     * @param n curve length in samples
     * @return work length in size_t words
     */
    public static long findPeaksWorkLen(long n) {
        return call("rm_conv_find_peaks_work_len", n);
    }

    /** Calls {@code rm_conv_baseline_two_ranges}: baseline from two x ranges.
     * @param x x values
     * @param y y values
     * @param left low and high of the left range
     * @param right low and high of the right range
     * @param baseline caller buffer for the baseline
     * @param corrected caller buffer for y minus baseline
     * @return sample count
     */
    public static long baselineTwoRanges(double[] x, double[] y, double[] left, double[] right, double[] baseline, double[] corrected) {
        return call("rm_conv_baseline_two_ranges", x, y, new Ptr(left), new Ptr(right), new Out(baseline), new Out(corrected));
    }

    /** Calls {@code rm_conv_baseline_polynomial}: polynomial baseline with clipping.
     * @param x x values
     * @param y y values
     * @param degree polynomial degree, 0 to 8
     * @param clips rounds of clipping
     * @param baseline caller buffer for the baseline
     * @param corrected caller buffer for y minus baseline
     * @return sample count
     */
    public static long baselinePolynomial(double[] x, double[] y, long degree, long clips, double[] baseline, double[] corrected) {
        return call("rm_conv_baseline_polynomial", x, y, degree, clips, new Out(baseline), new Out(corrected));
    }

    /** Calls {@code rm_conv_baseline_asls}: asymmetric least squares baseline.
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
    public static long baselineAsls(double[] y, double lambda, double p, long maxIter, double tol, double[] baseline, double[] corrected, double[] work) {
        return call("rm_conv_baseline_asls", y, lambda, p, maxIter, tol, new Out(baseline), new Out(corrected), new Out(work));
    }

    /** Calls {@code rm_conv_baseline_blank}: baseline = scale * blank.
     * @param y y values
     * @param blank blank curve
     * @param scale blank scale
     * @param baseline caller buffer for the baseline
     * @param corrected caller buffer for y minus baseline
     * @return sample count
     */
    public static long baselineBlank(double[] y, double[] blank, double scale, double[] baseline, double[] corrected) {
        return call("rm_conv_baseline_blank", y, blank, scale, new Out(baseline), new Out(corrected));
    }

    /** Calls {@code rm_conv_baseline_blank_u}: blank baseline with standard uncertainties.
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
    public static long baselineBlankU(double[] y, double[] blank, double scale, double[] stdY, double[] stdBlank, double[] baseline, double[] corrected, double[] outStd) {
        return call("rm_conv_baseline_blank_u", y, blank, scale, stdY, stdBlank, new Out(baseline), new Out(corrected), new Out(outStd));
    }

    /** Calls {@code rm_conv_find_peaks}: find peaks and measure them.
     * @param x x values
     * @param y y values
     * @param limits min height, min prominence, min distance, min width and width fraction; NaN means no limit
     * @param peaks caller buffer for the peaks
     * @param work work buffer
     * @return peak count
     */
    public static long findPeaks(double[] x, double[] y, double[] limits, Peak[] peaks, long[] work) {
        double[] fields = new double[peaks.length * 10];
        for (int i = 0; i < peaks.length; i++)
            if (peaks[i] != null) System.arraycopy(peaks[i].fields(), 0, fields, i * 10, 10);
        long n = call("rm_conv_find_peaks", x, y, new Ptr(limits), new Peaks(fields, false, true), new Out(work));
        for (int i = 0; i < n; i++) peaks[i] = Peak.of(fields, i);
        return n;
    }

    /** Calls {@code rm_conv_peak_area}: area of the curve between lo and hi.
     * @param x x values
     * @param y y values
     * @param lo low end of the range in x units
     * @param hi high end of the range in x units
     * @return area
     */
    public static double peakArea(double[] x, double[] y, double lo, double hi) {
        long[] r = run("rm_conv_peak_area", false, x, y, lo, hi, new Res());
        return Double.longBitsToDouble(r[0]);
    }

    /** Calls {@code rm_conv_peak_area_baseline}: area above the chord between the curve values at lo and hi.
     * @param x x values
     * @param y y values
     * @param lo low end of the range in x units
     * @param hi high end of the range in x units
     * @return area
     */
    public static double peakAreaBaseline(double[] x, double[] y, double lo, double hi) {
        long[] r = run("rm_conv_peak_area_baseline", false, x, y, lo, hi, new Res());
        return Double.longBitsToDouble(r[0]);
    }

    /** Calls {@code rm_conv_peak_area_u}: area with standard uncertainty.
     * @param x x values
     * @param y y values
     * @param stdY standard uncertainties of y
     * @param lo low end of the range in x units
     * @param hi high end of the range in x units
     * @return value and standard uncertainty
     */
    public static double[] peakAreaU(double[] x, double[] y, double[] stdY, double lo, double hi) {
        long[] r = run("rm_conv_peak_area_u", false, x, y, stdY, lo, hi, new Res(), new Res());
        return new double[]{Double.longBitsToDouble(r[0]), Double.longBitsToDouble(r[1])};
    }

    /** Calls {@code rm_conv_peak_area_baseline_u}: baseline area with standard uncertainty.
     * @param x x values
     * @param y y values
     * @param stdY standard uncertainties of y
     * @param lo low end of the range in x units
     * @param hi high end of the range in x units
     * @return value and standard uncertainty
     */
    public static double[] peakAreaBaselineU(double[] x, double[] y, double[] stdY, double lo, double hi) {
        long[] r = run("rm_conv_peak_area_baseline_u", false, x, y, stdY, lo, hi, new Res(), new Res());
        return new double[]{Double.longBitsToDouble(r[0]), Double.longBitsToDouble(r[1])};
    }

    /** Calls {@code rm_conv_peak_resolution}: resolution of two peaks.
     * @param a first peak
     * @param b second peak
     * @return resolution
     */
    public static double peakResolution(Peak a, Peak b) {
        long[] r = run("rm_conv_peak_resolution", false, new Peaks(a.fields(), false, false), new Peaks(b.fields(), false, false), new Res());
        return Double.longBitsToDouble(r[0]);
    }

    /** Calls {@code rm_conv_peak_resolution_u}: resolution with standard uncertainty.
     * @param a first peak
     * @param b second peak
     * @param stdPosition two position uncertainties
     * @param stdWidth two width uncertainties
     * @return value and standard uncertainty
     */
    public static double[] peakResolutionU(Peak a, Peak b, double[] stdPosition, double[] stdWidth) {
        long[] r = run("rm_conv_peak_resolution_u", false, new Peaks(a.fields(), false, false), new Peaks(b.fields(), false, false), new Ptr(stdPosition), new Ptr(stdWidth), new Res(), new Res());
        return new double[]{Double.longBitsToDouble(r[0]), Double.longBitsToDouble(r[1])};
    }

    /** Calls {@code rm_conv_noise_std}: noise of a curve without a peak.
     * @param y y values
     * @return noise standard deviation
     */
    public static double noiseStd(double[] y) {
        long[] r = run("rm_conv_noise_std", false, y, new Res());
        return Double.longBitsToDouble(r[0]);
    }

    /** Calls {@code rm_conv_peak_snr}: signal to noise ratio of a peak.
     * @param peak the peak
     * @param noise noise standard deviation
     * @return ratio
     */
    public static double peakSnr(Peak peak, double noise) {
        long[] r = run("rm_conv_peak_snr", false, new Peaks(peak.fields(), false, false), noise, new Res());
        return Double.longBitsToDouble(r[0]);
    }

    /** Calls {@code rm_conv_peak_snr_u}: ratio with standard uncertainty.
     * @param peak the peak
     * @param noise noise standard deviation
     * @param stdProminence standard uncertainty of the prominence
     * @param stdNoise standard uncertainty of the noise
     * @return value and standard uncertainty
     */
    public static double[] peakSnrU(Peak peak, double noise, double stdProminence, double stdNoise) {
        long[] r = run("rm_conv_peak_snr_u", false, new Peaks(peak.fields(), false, false), noise, stdProminence, stdNoise, new Res(), new Res());
        return new double[]{Double.longBitsToDouble(r[0]), Double.longBitsToDouble(r[1])};
    }

    /** Calls {@code rm_conv_baseline_asls_work_len_f32}: work length.
     * @param n curve length in samples
     * @return work length in double values
     */
    public static long baselineAslsWorkLenF32(long n) {
        return call("rm_conv_baseline_asls_work_len_f32", n);
    }

    /** Calls {@code rm_conv_find_peaks_work_len_f32}: work length.
     * @param n curve length in samples
     * @return work length in size_t words
     */
    public static long findPeaksWorkLenF32(long n) {
        return call("rm_conv_find_peaks_work_len_f32", n);
    }

    /** Calls {@code rm_conv_baseline_two_ranges_f32}: baseline from two x ranges.
     * @param x x values
     * @param y y values
     * @param left low and high of the left range
     * @param right low and high of the right range
     * @param baseline caller buffer for the baseline
     * @param corrected caller buffer for y minus baseline
     * @return sample count
     */
    public static long baselineTwoRanges(float[] x, float[] y, float[] left, float[] right, float[] baseline, float[] corrected) {
        return call("rm_conv_baseline_two_ranges_f32", x, y, new Ptr(left), new Ptr(right), new Out(baseline), new Out(corrected));
    }

    /** Calls {@code rm_conv_baseline_polynomial_f32}: polynomial baseline with clipping.
     * @param x x values
     * @param y y values
     * @param degree polynomial degree, 0 to 8
     * @param clips rounds of clipping
     * @param baseline caller buffer for the baseline
     * @param corrected caller buffer for y minus baseline
     * @return sample count
     */
    public static long baselinePolynomial(float[] x, float[] y, long degree, long clips, float[] baseline, float[] corrected) {
        return call("rm_conv_baseline_polynomial_f32", x, y, degree, clips, new Out(baseline), new Out(corrected));
    }

    /** Calls {@code rm_conv_baseline_asls_f32}: asymmetric least squares baseline.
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
    public static long baselineAsls(float[] y, float lambda, float p, long maxIter, float tol, float[] baseline, float[] corrected, double[] work) {
        return call("rm_conv_baseline_asls_f32", y, lambda, p, maxIter, tol, new Out(baseline), new Out(corrected), new Out(work));
    }

    /** Calls {@code rm_conv_baseline_blank_f32}: baseline = scale * blank.
     * @param y y values
     * @param blank blank curve
     * @param scale blank scale
     * @param baseline caller buffer for the baseline
     * @param corrected caller buffer for y minus baseline
     * @return sample count
     */
    public static long baselineBlank(float[] y, float[] blank, float scale, float[] baseline, float[] corrected) {
        return call("rm_conv_baseline_blank_f32", y, blank, scale, new Out(baseline), new Out(corrected));
    }

    /** Calls {@code rm_conv_baseline_blank_u_f32}: blank baseline with standard uncertainties.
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
    public static long baselineBlankU(float[] y, float[] blank, float scale, float[] stdY, float[] stdBlank, float[] baseline, float[] corrected, float[] outStd) {
        return call("rm_conv_baseline_blank_u_f32", y, blank, scale, stdY, stdBlank, new Out(baseline), new Out(corrected), new Out(outStd));
    }

    /** Calls {@code rm_conv_find_peaks_f32}: find peaks and measure them.
     * @param x x values
     * @param y y values
     * @param limits min height, min prominence, min distance, min width and width fraction; NaN means no limit
     * @param peaks caller buffer for the peaks
     * @param work work buffer
     * @return peak count
     */
    public static long findPeaks(float[] x, float[] y, float[] limits, PeakF32[] peaks, long[] work) {
        double[] fields = new double[peaks.length * 10];
        for (int i = 0; i < peaks.length; i++)
            if (peaks[i] != null) System.arraycopy(peaks[i].fields(), 0, fields, i * 10, 10);
        long n = call("rm_conv_find_peaks_f32", x, y, new Ptr(limits), new Peaks(fields, true, true), new Out(work));
        for (int i = 0; i < n; i++) peaks[i] = PeakF32.of(fields, i);
        return n;
    }

    /** Calls {@code rm_conv_peak_area_f32}: area of the curve between lo and hi.
     * @param x x values
     * @param y y values
     * @param lo low end of the range in x units
     * @param hi high end of the range in x units
     * @return area
     */
    public static float peakArea(float[] x, float[] y, float lo, float hi) {
        long[] r = run("rm_conv_peak_area_f32", false, x, y, lo, hi, new Res());
        return Float.intBitsToFloat((int) r[0]);
    }

    /** Calls {@code rm_conv_peak_area_baseline_f32}: area above the chord between the curve values at lo and hi.
     * @param x x values
     * @param y y values
     * @param lo low end of the range in x units
     * @param hi high end of the range in x units
     * @return area
     */
    public static float peakAreaBaseline(float[] x, float[] y, float lo, float hi) {
        long[] r = run("rm_conv_peak_area_baseline_f32", false, x, y, lo, hi, new Res());
        return Float.intBitsToFloat((int) r[0]);
    }

    /** Calls {@code rm_conv_peak_area_u_f32}: area with standard uncertainty.
     * @param x x values
     * @param y y values
     * @param stdY standard uncertainties of y
     * @param lo low end of the range in x units
     * @param hi high end of the range in x units
     * @return value and standard uncertainty
     */
    public static float[] peakAreaU(float[] x, float[] y, float[] stdY, float lo, float hi) {
        long[] r = run("rm_conv_peak_area_u_f32", false, x, y, stdY, lo, hi, new Res(), new Res());
        return new float[]{Float.intBitsToFloat((int) r[0]), Float.intBitsToFloat((int) r[1])};
    }

    /** Calls {@code rm_conv_peak_area_baseline_u_f32}: baseline area with standard uncertainty.
     * @param x x values
     * @param y y values
     * @param stdY standard uncertainties of y
     * @param lo low end of the range in x units
     * @param hi high end of the range in x units
     * @return value and standard uncertainty
     */
    public static float[] peakAreaBaselineU(float[] x, float[] y, float[] stdY, float lo, float hi) {
        long[] r = run("rm_conv_peak_area_baseline_u_f32", false, x, y, stdY, lo, hi, new Res(), new Res());
        return new float[]{Float.intBitsToFloat((int) r[0]), Float.intBitsToFloat((int) r[1])};
    }

    /** Calls {@code rm_conv_peak_resolution_f32}: resolution of two peaks.
     * @param a first peak
     * @param b second peak
     * @return resolution
     */
    public static float peakResolution(PeakF32 a, PeakF32 b) {
        long[] r = run("rm_conv_peak_resolution_f32", false, new Peaks(a.fields(), true, false), new Peaks(b.fields(), true, false), new Res());
        return Float.intBitsToFloat((int) r[0]);
    }

    /** Calls {@code rm_conv_peak_resolution_u_f32}: resolution with standard uncertainty.
     * @param a first peak
     * @param b second peak
     * @param stdPosition two position uncertainties
     * @param stdWidth two width uncertainties
     * @return value and standard uncertainty
     */
    public static float[] peakResolutionU(PeakF32 a, PeakF32 b, float[] stdPosition, float[] stdWidth) {
        long[] r = run("rm_conv_peak_resolution_u_f32", false, new Peaks(a.fields(), true, false), new Peaks(b.fields(), true, false), new Ptr(stdPosition), new Ptr(stdWidth), new Res(), new Res());
        return new float[]{Float.intBitsToFloat((int) r[0]), Float.intBitsToFloat((int) r[1])};
    }

    /** Calls {@code rm_conv_noise_std_f32}: noise of a curve without a peak.
     * @param y y values
     * @return noise standard deviation
     */
    public static float noiseStd(float[] y) {
        long[] r = run("rm_conv_noise_std_f32", false, y, new Res());
        return Float.intBitsToFloat((int) r[0]);
    }

    /** Calls {@code rm_conv_peak_snr_f32}: signal to noise ratio of a peak.
     * @param peak the peak
     * @param noise noise standard deviation
     * @return ratio
     */
    public static float peakSnr(PeakF32 peak, float noise) {
        long[] r = run("rm_conv_peak_snr_f32", false, new Peaks(peak.fields(), true, false), noise, new Res());
        return Float.intBitsToFloat((int) r[0]);
    }

    /** Calls {@code rm_conv_peak_snr_u_f32}: ratio with standard uncertainty.
     * @param peak the peak
     * @param noise noise standard deviation
     * @param stdProminence standard uncertainty of the prominence
     * @param stdNoise standard uncertainty of the noise
     * @return value and standard uncertainty
     */
    public static float[] peakSnrU(PeakF32 peak, float noise, float stdProminence, float stdNoise) {
        long[] r = run("rm_conv_peak_snr_u_f32", false, new Peaks(peak.fields(), true, false), noise, stdProminence, stdNoise, new Res(), new Res());
        return new float[]{Float.intBitsToFloat((int) r[0]), Float.intBitsToFloat((int) r[1])};
    }

    // END baseline and peaks
}
