// Generated from capi/include/ricemath_conv.h. Do not edit by hand.
using System;

namespace RiceMath.Conv;

/// <summary>Static methods over the C library.</summary>
public static unsafe partial class Conv
{
    public static unsafe long FftLen(long nx, long nk)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NFftLen(ToSize(nx), ToSize(nk), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long FftLenF32(long nx, long nk)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NFftLenF32(ToSize(nx), ToSize(nk), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long FftScratchLen(long nx, long nk)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NFftScratchLen(ToSize(nx), ToSize(nk), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long FftScratchLenF32(long nx, long nk)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NFftScratchLenF32(ToSize(nx), ToSize(nk), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long OaBlockLen(long nx, long nk)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NOaBlockLen(ToSize(nx), ToSize(nk), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long OaBlockLenF32(long nx, long nk)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NOaBlockLenF32(ToSize(nx), ToSize(nk), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long OaScratchLen(long nx, long nk)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NOaScratchLen(ToSize(nx), ToSize(nk), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long OaScratchLenF32(long nx, long nk)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NOaScratchLenF32(ToSize(nx), ToSize(nk), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long StreamScratchLen(long nk, long block)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NStreamScratchLen(ToSize(nk), ToSize(block), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long StreamScratchLenF32(long nk, long block)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NStreamScratchLenF32(ToSize(nk), ToSize(block), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long WienerScratchLen(long ny)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NWienerScratchLen(ToSize(ny), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long WienerScratchLenF32(long ny)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NWienerScratchLenF32(ToSize(ny), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long CircularConvolve(ReadOnlySpan<double> x, ReadOnlySpan<double> k, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_output = output)
        {
            code = Native.NCircularConvolve(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularConvolve(ReadOnlySpan<float> x, ReadOnlySpan<float> k, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_output = output)
        {
            code = Native.NCircularConvolveF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularCorrelate(ReadOnlySpan<double> x, ReadOnlySpan<double> k, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_output = output)
        {
            code = Native.NCircularCorrelate(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularCorrelate(ReadOnlySpan<float> x, ReadOnlySpan<float> k, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_output = output)
        {
            code = Native.NCircularCorrelateF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularConvolve2d(ReadOnlySpan<double> x, long rows, ReadOnlySpan<double> k, long k_rows, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_output = output)
        {
            code = Native.NCircularConvolve2d(P(f_x, dummy), (nuint)x.Length, ToSize(rows), P(f_k, dummy), (nuint)k.Length, ToSize(k_rows), P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularConvolve2d(ReadOnlySpan<float> x, long rows, ReadOnlySpan<float> k, long k_rows, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_output = output)
        {
            code = Native.NCircularConvolve2dF32(P(f_x, dummy), (nuint)x.Length, ToSize(rows), P(f_k, dummy), (nuint)k.Length, ToSize(k_rows), P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularCorrelate2d(ReadOnlySpan<double> x, long rows, ReadOnlySpan<double> k, long k_rows, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_output = output)
        {
            code = Native.NCircularCorrelate2d(P(f_x, dummy), (nuint)x.Length, ToSize(rows), P(f_k, dummy), (nuint)k.Length, ToSize(k_rows), P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularCorrelate2d(ReadOnlySpan<float> x, long rows, ReadOnlySpan<float> k, long k_rows, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_output = output)
        {
            code = Native.NCircularCorrelate2dF32(P(f_x, dummy), (nuint)x.Length, ToSize(rows), P(f_k, dummy), (nuint)k.Length, ToSize(k_rows), P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Convolve(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_output = output)
        {
            code = Native.NConvolve(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Convolve(ReadOnlySpan<float> x, ReadOnlySpan<float> k, int mode, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_output = output)
        {
            code = Native.NConvolveF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Correlate(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_output = output)
        {
            code = Native.NCorrelate(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Correlate(ReadOnlySpan<float> x, ReadOnlySpan<float> k, int mode, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_output = output)
        {
            code = Native.NCorrelateF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Fftconvolve(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NFftconvolve(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Fftconvolve(ReadOnlySpan<float> x, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NFftconvolveF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Fftcorrelate(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NFftcorrelate(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Fftcorrelate(ReadOnlySpan<float> x, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NFftcorrelateF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long OutputLen(long nx, long nk, int mode)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NOutputLen(ToSize(nx), ToSize(nk), mode, &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long OutputLenF32(long nx, long nk, int mode)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NOutputLenF32(ToSize(nx), ToSize(nk), mode, &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long MethodCost(int method, long nx, long nk, bool complex)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NMethodCost(method, ToSize(nx), ToSize(nk), (complex ? 1 : 0), &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long MethodCostF32(int method, long nx, long nk, bool complex)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NMethodCostF32(method, ToSize(nx), ToSize(nk), (complex ? 1 : 0), &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe int ChooseMethod(long nx, long nk, bool complex, bool finite)
    {
        byte* dummy = stackalloc byte[16];
        int o_written = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NChooseMethod(ToSize(nx), ToSize(nk), (complex ? 1 : 0), (finite ? 1 : 0), &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return o_written;
    }

    public static unsafe int ChooseMethodF32(long nx, long nk, bool complex, bool finite)
    {
        byte* dummy = stackalloc byte[16];
        int o_written = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NChooseMethodF32(ToSize(nx), ToSize(nk), (complex ? 1 : 0), (finite ? 1 : 0), &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return o_written;
    }

    public static unsafe long Oaconvolve(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NOaconvolve(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Oaconvolve(ReadOnlySpan<float> x, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NOaconvolveF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Oacorrelate(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NOacorrelate(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Oacorrelate(ReadOnlySpan<float> x, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NOacorrelateF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long ConvolveAuto(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NConvolveAuto(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long ConvolveAuto(ReadOnlySpan<float> x, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NConvolveAutoF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CorrelateAuto(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NCorrelateAuto(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CorrelateAuto(ReadOnlySpan<float> x, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NCorrelateAutoF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long ConvolveBatch(ReadOnlySpan<double> x, ReadOnlySpan<long> lens, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_lens = ToSizes(lens);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (nuint* f_lens = a_lens)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NConvolveBatch(P(f_x, dummy), (nuint)x.Length, P(f_lens, dummy), (nuint)a_lens.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long ConvolveBatch(ReadOnlySpan<float> x, ReadOnlySpan<long> lens, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_lens = ToSizes(lens);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (nuint* f_lens = a_lens)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NConvolveBatchF32(P(f_x, dummy), (nuint)x.Length, P(f_lens, dummy), (nuint)a_lens.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CorrelateBatch(ReadOnlySpan<double> x, ReadOnlySpan<long> lens, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_lens = ToSizes(lens);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (nuint* f_lens = a_lens)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NCorrelateBatch(P(f_x, dummy), (nuint)x.Length, P(f_lens, dummy), (nuint)a_lens.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CorrelateBatch(ReadOnlySpan<float> x, ReadOnlySpan<long> lens, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_lens = ToSizes(lens);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (nuint* f_lens = a_lens)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NCorrelateBatchF32(P(f_x, dummy), (nuint)x.Length, P(f_lens, dummy), (nuint)a_lens.Length, P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long ConvolveAxis(ReadOnlySpan<double> x, ReadOnlySpan<long> shape, long axis, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> lane, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 2);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_lane = lane)
        fixed (double* f_output = output)
        {
            code = Native.NConvolveAxis(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), ToSize(axis), P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_lane, dummy), (nuint)lane.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long ConvolveAxis(ReadOnlySpan<float> x, ReadOnlySpan<long> shape, long axis, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> lane, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 2);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_lane = lane)
        fixed (float* f_output = output)
        {
            code = Native.NConvolveAxisF32(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), ToSize(axis), P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_lane, dummy), (nuint)lane.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CorrelateAxis(ReadOnlySpan<double> x, ReadOnlySpan<long> shape, long axis, ReadOnlySpan<double> k, int mode, Span<ComplexF64> scratch, Span<double> lane, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 2);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_lane = lane)
        fixed (double* f_output = output)
        {
            code = Native.NCorrelateAxis(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), ToSize(axis), P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_lane, dummy), (nuint)lane.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CorrelateAxis(ReadOnlySpan<float> x, ReadOnlySpan<long> shape, long axis, ReadOnlySpan<float> k, int mode, Span<ComplexF32> scratch, Span<float> lane, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 2);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_lane = lane)
        fixed (float* f_output = output)
        {
            code = Native.NCorrelateAxisF32(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), ToSize(axis), P(f_k, dummy), (nuint)k.Length, mode, P(f_scratch, dummy), (nuint)scratch.Length, P(f_lane, dummy), (nuint)lane.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long OverlapSave(ReadOnlySpan<double> x, ReadOnlySpan<double> k, long block, Span<ComplexF64> scratch, Span<double> history, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_history = history)
        fixed (double* f_output = output)
        {
            code = Native.NOverlapSave(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, ToSize(block), P(f_scratch, dummy), (nuint)scratch.Length, P(f_history, dummy), (nuint)history.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long OverlapSave(ReadOnlySpan<float> x, ReadOnlySpan<float> k, long block, Span<ComplexF32> scratch, Span<float> history, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_history = history)
        fixed (float* f_output = output)
        {
            code = Native.NOverlapSaveF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, ToSize(block), P(f_scratch, dummy), (nuint)scratch.Length, P(f_history, dummy), (nuint)history.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long DirectFir(ReadOnlySpan<double> x, ReadOnlySpan<double> k, Span<double> history, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_history = history)
        fixed (double* f_output = output)
        {
            code = Native.NDirectFir(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_history, dummy), (nuint)history.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long DirectFir(ReadOnlySpan<float> x, ReadOnlySpan<float> k, Span<float> history, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_history = history)
        fixed (float* f_output = output)
        {
            code = Native.NDirectFirF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_history, dummy), (nuint)history.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long WienerDeconvolve(ReadOnlySpan<double> y, ReadOnlySpan<double> k, double snr, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_y = y)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NWienerDeconvolve(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, snr, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long WienerDeconvolve(ReadOnlySpan<float> y, ReadOnlySpan<float> k, float snr, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_y = y)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NWienerDeconvolveF32(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, snr, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long WienerDeconvolveNsr(ReadOnlySpan<double> y, ReadOnlySpan<double> k, ReadOnlySpan<double> nsr, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_y = y)
        fixed (double* f_k = k)
        fixed (double* f_nsr = nsr)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NWienerDeconvolveNsr(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, P(f_nsr, dummy), (nuint)nsr.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long WienerDeconvolveNsr(ReadOnlySpan<float> y, ReadOnlySpan<float> k, ReadOnlySpan<float> nsr, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_y = y)
        fixed (float* f_k = k)
        fixed (float* f_nsr = nsr)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NWienerDeconvolveNsrF32(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, P(f_nsr, dummy), (nuint)nsr.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe double TikhonovGcv(ReadOnlySpan<double> y, ReadOnlySpan<double> k, double lambda, Span<ComplexF64> scratch)
    {
        byte* dummy = stackalloc byte[16];
        double o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_y = y)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        {
            code = Native.NTikhonovGcv(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, lambda, P(f_scratch, dummy), (nuint)scratch.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return o_written;
    }

    public static unsafe float TikhonovGcv(ReadOnlySpan<float> y, ReadOnlySpan<float> k, float lambda, Span<ComplexF32> scratch)
    {
        byte* dummy = stackalloc byte[16];
        float o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_y = y)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        {
            code = Native.NTikhonovGcvF32(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, lambda, P(f_scratch, dummy), (nuint)scratch.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return o_written;
    }

    public static unsafe long RichardsonLucy(ReadOnlySpan<double> y, ReadOnlySpan<double> k, long iterations, Span<double> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_y = y)
        fixed (double* f_k = k)
        fixed (double* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NRichardsonLucy(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, ToSize(iterations), P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long RichardsonLucy(ReadOnlySpan<float> y, ReadOnlySpan<float> k, long iterations, Span<float> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_y = y)
        fixed (float* f_k = k)
        fixed (float* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NRichardsonLucyF32(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, ToSize(iterations), P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long UWorkLen(long nx, long nk, int mode)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NUWorkLen(ToSize(nx), ToSize(nk), mode, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long UWorkLenF32(long nx, long nk, int mode)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NUWorkLenF32(ToSize(nx), ToSize(nk), mode, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long ConvolveU(ReadOnlySpan<double> x, ReadOnlySpan<double> k, ReadOnlySpan<double> std_dev, ReadOnlySpan<double> std_dev_k, int mode, Span<double> out_std, Span<double> work, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_std_dev_k = std_dev_k)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (double* f_output = output)
        {
            code = Native.NConvolveU(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long ConvolveU(ReadOnlySpan<float> x, ReadOnlySpan<float> k, ReadOnlySpan<float> std_dev, ReadOnlySpan<float> std_dev_k, int mode, Span<float> out_std, Span<float> work, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_std_dev_k = std_dev_k)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (float* f_output = output)
        {
            code = Native.NConvolveUF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CorrelateU(ReadOnlySpan<double> x, ReadOnlySpan<double> k, ReadOnlySpan<double> std_dev, ReadOnlySpan<double> std_dev_k, int mode, Span<double> out_std, Span<double> work, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_std_dev_k = std_dev_k)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (double* f_output = output)
        {
            code = Native.NCorrelateU(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CorrelateU(ReadOnlySpan<float> x, ReadOnlySpan<float> k, ReadOnlySpan<float> std_dev, ReadOnlySpan<float> std_dev_k, int mode, Span<float> out_std, Span<float> work, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_std_dev_k = std_dev_k)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (float* f_output = output)
        {
            code = Native.NCorrelateUF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long FftconvolveU(ReadOnlySpan<double> x, ReadOnlySpan<double> k, ReadOnlySpan<double> std_dev, ReadOnlySpan<double> std_dev_k, int mode, Span<double> out_std, Span<double> work, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_std_dev_k = std_dev_k)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NFftconvolveU(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long FftconvolveU(ReadOnlySpan<float> x, ReadOnlySpan<float> k, ReadOnlySpan<float> std_dev, ReadOnlySpan<float> std_dev_k, int mode, Span<float> out_std, Span<float> work, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_std_dev_k = std_dev_k)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NFftconvolveUF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long FftcorrelateU(ReadOnlySpan<double> x, ReadOnlySpan<double> k, ReadOnlySpan<double> std_dev, ReadOnlySpan<double> std_dev_k, int mode, Span<double> out_std, Span<double> work, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_std_dev_k = std_dev_k)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NFftcorrelateU(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long FftcorrelateU(ReadOnlySpan<float> x, ReadOnlySpan<float> k, ReadOnlySpan<float> std_dev, ReadOnlySpan<float> std_dev_k, int mode, Span<float> out_std, Span<float> work, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_std_dev_k = std_dev_k)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NFftcorrelateUF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long OaconvolveU(ReadOnlySpan<double> x, ReadOnlySpan<double> k, ReadOnlySpan<double> std_dev, ReadOnlySpan<double> std_dev_k, int mode, Span<double> out_std, Span<double> work, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_std_dev_k = std_dev_k)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NOaconvolveU(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long OaconvolveU(ReadOnlySpan<float> x, ReadOnlySpan<float> k, ReadOnlySpan<float> std_dev, ReadOnlySpan<float> std_dev_k, int mode, Span<float> out_std, Span<float> work, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_std_dev_k = std_dev_k)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NOaconvolveUF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long OacorrelateU(ReadOnlySpan<double> x, ReadOnlySpan<double> k, ReadOnlySpan<double> std_dev, ReadOnlySpan<double> std_dev_k, int mode, Span<double> out_std, Span<double> work, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_std_dev_k = std_dev_k)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NOacorrelateU(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long OacorrelateU(ReadOnlySpan<float> x, ReadOnlySpan<float> k, ReadOnlySpan<float> std_dev, ReadOnlySpan<float> std_dev_k, int mode, Span<float> out_std, Span<float> work, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_std_dev_k = std_dev_k)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NOacorrelateUF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularConvolveU(ReadOnlySpan<double> x, ReadOnlySpan<double> k, ReadOnlySpan<double> std_dev, ReadOnlySpan<double> std_dev_k, Span<double> out_std, Span<double> work, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_std_dev_k = std_dev_k)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (double* f_output = output)
        {
            code = Native.NCircularConvolveU(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularConvolveU(ReadOnlySpan<float> x, ReadOnlySpan<float> k, ReadOnlySpan<float> std_dev, ReadOnlySpan<float> std_dev_k, Span<float> out_std, Span<float> work, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_std_dev_k = std_dev_k)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (float* f_output = output)
        {
            code = Native.NCircularConvolveUF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularCorrelateU(ReadOnlySpan<double> x, ReadOnlySpan<double> k, ReadOnlySpan<double> std_dev, ReadOnlySpan<double> std_dev_k, Span<double> out_std, Span<double> work, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_std_dev_k = std_dev_k)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (double* f_output = output)
        {
            code = Native.NCircularCorrelateU(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularCorrelateU(ReadOnlySpan<float> x, ReadOnlySpan<float> k, ReadOnlySpan<float> std_dev, ReadOnlySpan<float> std_dev_k, Span<float> out_std, Span<float> work, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_std_dev_k = std_dev_k)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (float* f_output = output)
        {
            code = Native.NCircularCorrelateUF32(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long WienerDeconvolveU(ReadOnlySpan<double> y, ReadOnlySpan<double> k, double snr, ReadOnlySpan<double> std_dev, Span<double> out_std, Span<double> work, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_y = y)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NWienerDeconvolveU(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, snr, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long WienerDeconvolveU(ReadOnlySpan<float> y, ReadOnlySpan<float> k, float snr, ReadOnlySpan<float> std_dev, Span<float> out_std, Span<float> work, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_y = y)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NWienerDeconvolveUF32(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, snr, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long WienerDeconvolveNsrU(ReadOnlySpan<double> y, ReadOnlySpan<double> k, ReadOnlySpan<double> nsr, ReadOnlySpan<double> std_dev, Span<double> out_std, Span<double> work, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_y = y)
        fixed (double* f_k = k)
        fixed (double* f_nsr = nsr)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NWienerDeconvolveNsrU(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, P(f_nsr, dummy), (nuint)nsr.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long WienerDeconvolveNsrU(ReadOnlySpan<float> y, ReadOnlySpan<float> k, ReadOnlySpan<float> nsr, ReadOnlySpan<float> std_dev, Span<float> out_std, Span<float> work, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_y = y)
        fixed (float* f_k = k)
        fixed (float* f_nsr = nsr)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NWienerDeconvolveNsrUF32(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, P(f_nsr, dummy), (nuint)nsr.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe double TikhonovLcurveU(ReadOnlySpan<double> y, ReadOnlySpan<double> k, ReadOnlySpan<double> std_dev, Span<double> out_std, Span<double> work, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        double o_lambda = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_y = y)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NTikhonovLcurveU(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_lambda, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return o_lambda;
    }

    public static unsafe float TikhonovLcurveU(ReadOnlySpan<float> y, ReadOnlySpan<float> k, ReadOnlySpan<float> std_dev, Span<float> out_std, Span<float> work, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        float o_lambda = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_y = y)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NTikhonovLcurveUF32(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_lambda, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return o_lambda;
    }

    public static unsafe double TikhonovLcurve(ReadOnlySpan<double> y, ReadOnlySpan<double> k, Span<ComplexF64> scratch, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        double o_lambda = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_y = y)
        fixed (double* f_k = k)
        fixed (ComplexF64* f_scratch = scratch)
        fixed (double* f_output = output)
        {
            code = Native.NTikhonovLcurve(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_lambda, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return o_lambda;
    }

    public static unsafe float TikhonovLcurve(ReadOnlySpan<float> y, ReadOnlySpan<float> k, Span<ComplexF32> scratch, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        float o_lambda = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_y = y)
        fixed (float* f_k = k)
        fixed (ComplexF32* f_scratch = scratch)
        fixed (float* f_output = output)
        {
            code = Native.NTikhonovLcurveF32(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, P(f_scratch, dummy), (nuint)scratch.Length, P(f_output, dummy), (nuint)output.Length, &o_lambda, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return o_lambda;
    }

    /// <summary>Result of <see cref="TikhonovGcvU"/>.</summary>
    public readonly record struct TikhonovGcvUResult(double Score, double ScoreStd);

    public static unsafe TikhonovGcvUResult TikhonovGcvU(ReadOnlySpan<double> y, ReadOnlySpan<double> k, double lambda, ReadOnlySpan<double> std_dev, Span<double> work, Span<ComplexF64> scratch)
    {
        byte* dummy = stackalloc byte[16];
        double o_score = 0;
        double o_score_std = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_y = y)
        fixed (double* f_k = k)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_work = work)
        fixed (ComplexF64* f_scratch = scratch)
        {
            code = Native.NTikhonovGcvU(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, lambda, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, &o_score, &o_score_std, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return new TikhonovGcvUResult(o_score, o_score_std);
    }

    /// <summary>Result of <see cref="TikhonovGcvU"/>.</summary>
    public readonly record struct TikhonovGcvUResultF32(float Score, float ScoreStd);

    public static unsafe TikhonovGcvUResultF32 TikhonovGcvU(ReadOnlySpan<float> y, ReadOnlySpan<float> k, float lambda, ReadOnlySpan<float> std_dev, Span<float> work, Span<ComplexF32> scratch)
    {
        byte* dummy = stackalloc byte[16];
        float o_score = 0;
        float o_score_std = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_y = y)
        fixed (float* f_k = k)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_work = work)
        fixed (ComplexF32* f_scratch = scratch)
        {
            code = Native.NTikhonovGcvUF32(P(f_y, dummy), (nuint)y.Length, P(f_k, dummy), (nuint)k.Length, lambda, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_work, dummy), (nuint)work.Length, P(f_scratch, dummy), (nuint)scratch.Length, &o_score, &o_score_std, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return new TikhonovGcvUResultF32(o_score, o_score_std);
    }

    public static unsafe long OutputLen3d(ReadOnlySpan<long> shape, ReadOnlySpan<long> k_shape, int mode)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        fixed (nuint* f_shape = a_shape)
        fixed (nuint* f_k_shape = a_k_shape)
        {
            code = Native.NOutputLen3d(P(f_shape, dummy), P(f_k_shape, dummy), mode, &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long OutputLen3dF32(ReadOnlySpan<long> shape, ReadOnlySpan<long> k_shape, int mode)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        fixed (nuint* f_shape = a_shape)
        fixed (nuint* f_k_shape = a_k_shape)
        {
            code = Native.NOutputLen3dF32(P(f_shape, dummy), P(f_k_shape, dummy), mode, &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long U3WorkLen(ReadOnlySpan<long> shape, ReadOnlySpan<long> k_shape, int mode)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        fixed (nuint* f_shape = a_shape)
        fixed (nuint* f_k_shape = a_k_shape)
        {
            code = Native.NU3WorkLen(P(f_shape, dummy), P(f_k_shape, dummy), mode, &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long U3WorkLenF32(ReadOnlySpan<long> shape, ReadOnlySpan<long> k_shape, int mode)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        fixed (nuint* f_shape = a_shape)
        fixed (nuint* f_k_shape = a_k_shape)
        {
            code = Native.NU3WorkLenF32(P(f_shape, dummy), P(f_k_shape, dummy), mode, &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    public static unsafe long CircularConvolve3d(ReadOnlySpan<double> x, ReadOnlySpan<long> shape, ReadOnlySpan<double> k, ReadOnlySpan<long> k_shape, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (double* f_k = k)
        fixed (nuint* f_k_shape = a_k_shape)
        fixed (double* f_output = output)
        {
            code = Native.NCircularConvolve3d(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_k, dummy), (nuint)k.Length, P(f_k_shape, dummy), P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long CircularConvolve3d(ReadOnlySpan<float> x, ReadOnlySpan<long> shape, ReadOnlySpan<float> k, ReadOnlySpan<long> k_shape, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (float* f_k = k)
        fixed (nuint* f_k_shape = a_k_shape)
        fixed (float* f_output = output)
        {
            code = Native.NCircularConvolve3dF32(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_k, dummy), (nuint)k.Length, P(f_k_shape, dummy), P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Convolve3d(ReadOnlySpan<double> x, ReadOnlySpan<long> shape, ReadOnlySpan<double> k, ReadOnlySpan<long> k_shape, int mode, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (double* f_k = k)
        fixed (nuint* f_k_shape = a_k_shape)
        fixed (double* f_output = output)
        {
            code = Native.NConvolve3d(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_k, dummy), (nuint)k.Length, P(f_k_shape, dummy), mode, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Convolve3d(ReadOnlySpan<float> x, ReadOnlySpan<long> shape, ReadOnlySpan<float> k, ReadOnlySpan<long> k_shape, int mode, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (float* f_k = k)
        fixed (nuint* f_k_shape = a_k_shape)
        fixed (float* f_output = output)
        {
            code = Native.NConvolve3dF32(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_k, dummy), (nuint)k.Length, P(f_k_shape, dummy), mode, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Convolve3dU(ReadOnlySpan<double> x, ReadOnlySpan<long> shape, ReadOnlySpan<double> k, ReadOnlySpan<long> k_shape, ReadOnlySpan<double> std_dev, ReadOnlySpan<double> std_dev_k, int mode, Span<double> out_std, Span<double> work, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (double* f_k = k)
        fixed (nuint* f_k_shape = a_k_shape)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_std_dev_k = std_dev_k)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        fixed (double* f_output = output)
        {
            code = Native.NConvolve3dU(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_k, dummy), (nuint)k.Length, P(f_k_shape, dummy), P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long Convolve3dU(ReadOnlySpan<float> x, ReadOnlySpan<long> shape, ReadOnlySpan<float> k, ReadOnlySpan<long> k_shape, ReadOnlySpan<float> std_dev, ReadOnlySpan<float> std_dev_k, int mode, Span<float> out_std, Span<float> work, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_k_shape = ToSizes(k_shape, 3);
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (float* f_k = k)
        fixed (nuint* f_k_shape = a_k_shape)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_std_dev_k = std_dev_k)
        fixed (float* f_out_std = out_std)
        fixed (float* f_work = work)
        fixed (float* f_output = output)
        {
            code = Native.NConvolve3dUF32(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_k, dummy), (nuint)k.Length, P(f_k_shape, dummy), P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_std_dev_k, dummy), (nuint)std_dev_k.Length, mode, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_written);
    }

    public static unsafe long ExactScratchLen(long nx, long nk)
    {
        byte* dummy = stackalloc byte[16];
        nuint o_output = 0;
        NativeDetail detail = default;
        int code;
        {
            code = Native.NExactScratchLen(ToSize(nx), ToSize(nk), &o_output, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)o_output);
    }

    /// <summary>Result of <see cref="ConvolveExact"/>.</summary>
    public readonly record struct ConvolveExactResult(ulong OutLo, long OutHi, nuint Written);

    public static unsafe ConvolveExactResult ConvolveExact(ReadOnlySpan<long> x, ReadOnlySpan<long> k, Span<ulong> scratch, long nout)
    {
        byte* dummy = stackalloc byte[16];
        ulong o_out_lo = 0;
        long o_out_hi = 0;
        nuint o_written = 0;
        NativeDetail detail = default;
        int code;
        fixed (long* f_x = x)
        fixed (long* f_k = k)
        fixed (ulong* f_scratch = scratch)
        {
            code = Native.NConvolveExact(P(f_x, dummy), (nuint)x.Length, P(f_k, dummy), (nuint)k.Length, P(f_scratch, dummy), (nuint)scratch.Length, &o_out_lo, &o_out_hi, ToSize(nout), &o_written, &detail);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return new ConvolveExactResult(o_out_lo, o_out_hi, o_written);
    }

    /// <summary>Result of <see cref="ErrorKind"/>.</summary>
    public readonly record struct ErrorKindResult();

    public static unsafe ErrorKindResult ErrorKind(int code)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default;
        int code;
        {
            code = Native.NErrorKind(code);
        }

        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return new ErrorKindResult();
    }
}
