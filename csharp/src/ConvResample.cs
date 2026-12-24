// Resampling and smoothing methods over capi/include/ricemath_conv.h.
using System;

namespace RiceMath.Conv;

public static unsafe partial class Conv
{
    private static long Finish(int code, in NativeDetail detail, nuint count)
    {
        if (code != 0)
        {
            throw ConvException.From(code, in detail);
        }

        return checked((long)count);
    }

    private static void NeedAxes(ReadOnlySpan<double> sigma, int axes)
    {
        if (sigma.Length != axes)
        {
            throw new ArgumentException($"The sigma needs {axes} values.", nameof(sigma));
        }
    }

    private static void NeedAxes(ReadOnlySpan<float> sigma, int axes)
    {
        if (sigma.Length != axes)
        {
            throw new ArgumentException($"The sigma needs {axes} values.", nameof(sigma));
        }
    }

    /// <summary>Output length of upfirdn in samples.</summary>
    public static long UpfirdnLen(long nx, long nh, long up, long down)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NUpfirdnLen(ToSize(nx), ToSize(nh), ToSize(up), ToSize(down), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Output length of upfirdn in samples (f32 entry).</summary>
    public static long UpfirdnLenF32(long nx, long nh, long up, long down)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NUpfirdnLenF32(ToSize(nx), ToSize(nh), ToSize(up), ToSize(down), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Output length of resamplePoly in samples.</summary>
    public static long ResamplePolyLen(long nx, long up, long down)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NResamplePolyLen(ToSize(nx), ToSize(up), ToSize(down), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Output length of resamplePoly in samples (f32 entry).</summary>
    public static long ResamplePolyLenF32(long nx, long up, long down)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NResamplePolyLenF32(ToSize(nx), ToSize(up), ToSize(down), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Length of the Kaiser filter in samples.</summary>
    public static long KaiserFilterLen(long up, long down, long halfWidth)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NKaiserFilterLen(ToSize(up), ToSize(down), ToSize(halfWidth), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Length of the Kaiser filter in samples (f32 entry).</summary>
    public static long KaiserFilterLenF32(long up, long down, long halfWidth)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NKaiserFilterLenF32(ToSize(up), ToSize(down), ToSize(halfWidth), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Work length of savgolCoeffs in double values.</summary>
    public static long SavgolCoeffsWorkLen(long window, long degree)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NSavgolCoeffsWorkLen(ToSize(window), ToSize(degree), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Work length of savgolCoeffs in double values (f32 entry).</summary>
    public static long SavgolCoeffsWorkLenF32(long window, long degree)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NSavgolCoeffsWorkLenF32(ToSize(window), ToSize(degree), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Work length of savgolFilter in double values.</summary>
    public static long SavgolFilterWorkLen(long window, long degree)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NSavgolFilterWorkLen(ToSize(window), ToSize(degree), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Work length of savgolFilter in double values (f32 entry).</summary>
    public static long SavgolFilterWorkLenF32(long window, long degree)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NSavgolFilterWorkLenF32(ToSize(window), ToSize(degree), &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Length of the Gaussian kernel in samples.</summary>
    public static long GaussianKernelLen(double sigma, double truncate)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NGaussianKernelLen(sigma, truncate, &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Length of the Gaussian kernel in samples (f32).</summary>
    public static long GaussianKernelLen(float sigma, float truncate)
    {
        nuint o = 0;
        NativeDetail detail = default;
        int code = Native.NGaussianKernelLenF32(sigma, truncate, &o, &detail);
        return Finish(code, in detail, o);
    }

    /// <summary>Upsamples, filters and downsamples; returns the written count.</summary>
    public static long Upfirdn(ReadOnlySpan<double> x, ReadOnlySpan<double> h, long up, long down, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_h = h)
        fixed (double* f_output = output)
        {
            code = Native.NUpfirdn(P(f_x, dummy), (nuint)x.Length, P(f_h, dummy), (nuint)h.Length, ToSize(up), ToSize(down), P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Upsamples, filters and downsamples; returns the written count.</summary>
    public static long Upfirdn(ReadOnlySpan<float> x, ReadOnlySpan<float> h, long up, long down, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_h = h)
        fixed (float* f_output = output)
        {
            code = Native.NUpfirdnF32(P(f_x, dummy), (nuint)x.Length, P(f_h, dummy), (nuint)h.Length, ToSize(up), ToSize(down), P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As Upfirdn with standard uncertainties.</summary>
    public static long UpfirdnU(ReadOnlySpan<double> x, ReadOnlySpan<double> h, long up, long down, ReadOnlySpan<double> std_dev, Span<double> output, Span<double> out_std)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_h = h)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_output = output)
        fixed (double* f_out_std = out_std)
        {
            code = Native.NUpfirdnU(P(f_x, dummy), (nuint)x.Length, P(f_h, dummy), (nuint)h.Length, ToSize(up), ToSize(down), P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As Upfirdn with standard uncertainties.</summary>
    public static long UpfirdnU(ReadOnlySpan<float> x, ReadOnlySpan<float> h, long up, long down, ReadOnlySpan<float> std_dev, Span<float> output, Span<float> out_std)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_h = h)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_output = output)
        fixed (float* f_out_std = out_std)
        {
            code = Native.NUpfirdnUF32(P(f_x, dummy), (nuint)x.Length, P(f_h, dummy), (nuint)h.Length, ToSize(up), ToSize(down), P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Designs the Kaiser low-pass filter; returns the written length.</summary>
    public static long KaiserLowpass(long up, long down, long halfWidth, double beta, Span<double> h)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_h = h)
        {
            code = Native.NKaiserLowpass(ToSize(up), ToSize(down), ToSize(halfWidth), beta, P(f_h, dummy), (nuint)h.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Designs the Kaiser low-pass filter; returns the written length.</summary>
    public static long KaiserLowpass(long up, long down, long halfWidth, float beta, Span<float> h)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_h = h)
        {
            code = Native.NKaiserLowpassF32(ToSize(up), ToSize(down), ToSize(halfWidth), beta, P(f_h, dummy), (nuint)h.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Polyphase resampling by up/down with the given filter.</summary>
    public static long ResamplePoly(ReadOnlySpan<double> x, long up, long down, ReadOnlySpan<double> h, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_h = h)
        fixed (double* f_output = output)
        {
            code = Native.NResamplePoly(P(f_x, dummy), (nuint)x.Length, ToSize(up), ToSize(down), P(f_h, dummy), (nuint)h.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Polyphase resampling by up/down with the given filter.</summary>
    public static long ResamplePoly(ReadOnlySpan<float> x, long up, long down, ReadOnlySpan<float> h, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_h = h)
        fixed (float* f_output = output)
        {
            code = Native.NResamplePolyF32(P(f_x, dummy), (nuint)x.Length, ToSize(up), ToSize(down), P(f_h, dummy), (nuint)h.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As ResamplePoly with standard uncertainties.</summary>
    public static long ResamplePolyU(ReadOnlySpan<double> x, long up, long down, ReadOnlySpan<double> h, ReadOnlySpan<double> std_dev, Span<double> output, Span<double> out_std)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_h = h)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_output = output)
        fixed (double* f_out_std = out_std)
        {
            code = Native.NResamplePolyU(P(f_x, dummy), (nuint)x.Length, ToSize(up), ToSize(down), P(f_h, dummy), (nuint)h.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As ResamplePoly with standard uncertainties.</summary>
    public static long ResamplePolyU(ReadOnlySpan<float> x, long up, long down, ReadOnlySpan<float> h, ReadOnlySpan<float> std_dev, Span<float> output, Span<float> out_std)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_h = h)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_output = output)
        fixed (float* f_out_std = out_std)
        {
            code = Native.NResamplePolyUF32(P(f_x, dummy), (nuint)x.Length, ToSize(up), ToSize(down), P(f_h, dummy), (nuint)h.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Polyphase resampling with a Kaiser filter; the filter buffer receives the design.</summary>
    public static long ResamplePolyKaiser(ReadOnlySpan<double> x, long up, long down, long halfWidth, double beta, Span<double> output, Span<double> filter)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_output = output)
        fixed (double* f_filter = filter)
        {
            code = Native.NResamplePolyKaiser(P(f_x, dummy), (nuint)x.Length, ToSize(up), ToSize(down), ToSize(halfWidth), beta, P(f_output, dummy), (nuint)output.Length, P(f_filter, dummy), (nuint)filter.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Polyphase resampling with a Kaiser filter; the filter buffer receives the design.</summary>
    public static long ResamplePolyKaiser(ReadOnlySpan<float> x, long up, long down, long halfWidth, float beta, Span<float> output, Span<float> filter)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_output = output)
        fixed (float* f_filter = filter)
        {
            code = Native.NResamplePolyKaiserF32(P(f_x, dummy), (nuint)x.Length, ToSize(up), ToSize(down), ToSize(halfWidth), beta, P(f_output, dummy), (nuint)output.Length, P(f_filter, dummy), (nuint)filter.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Fourier resampling to the length of the output span.</summary>
    public static long ResampleFourier(ReadOnlySpan<double> x, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_output = output)
        {
            code = Native.NResampleFourier(P(f_x, dummy), (nuint)x.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Fourier resampling to the length of the output span.</summary>
    public static long ResampleFourier(ReadOnlySpan<float> x, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_output = output)
        {
            code = Native.NResampleFourierF32(P(f_x, dummy), (nuint)x.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As ResampleFourier with standard uncertainties.</summary>
    public static long ResampleFourierU(ReadOnlySpan<double> x, ReadOnlySpan<double> std_dev, Span<double> output, Span<double> out_std)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_output = output)
        fixed (double* f_out_std = out_std)
        {
            code = Native.NResampleFourierU(P(f_x, dummy), (nuint)x.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As ResampleFourier with standard uncertainties.</summary>
    public static long ResampleFourierU(ReadOnlySpan<float> x, ReadOnlySpan<float> std_dev, Span<float> output, Span<float> out_std)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_output = output)
        fixed (float* f_out_std = out_std)
        {
            code = Native.NResampleFourierUF32(P(f_x, dummy), (nuint)x.Length, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Savitzky-Golay weights; the work span holds double values.</summary>
    public static long SavgolCoeffs(long window, long degree, long deriv, double delta, Span<double> coeffs, Span<double> work)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_coeffs = coeffs)
        fixed (double* f_work = work)
        {
            code = Native.NSavgolCoeffs(ToSize(window), ToSize(degree), ToSize(deriv), delta, P(f_coeffs, dummy), (nuint)coeffs.Length, P(f_work, dummy), (nuint)work.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Savitzky-Golay weights; the work span holds double values.</summary>
    public static long SavgolCoeffs(long window, long degree, long deriv, float delta, Span<float> coeffs, Span<double> work)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_coeffs = coeffs)
        fixed (double* f_work = work)
        {
            code = Native.NSavgolCoeffsF32(ToSize(window), ToSize(degree), ToSize(deriv), delta, P(f_coeffs, dummy), (nuint)coeffs.Length, P(f_work, dummy), (nuint)work.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Savitzky-Golay smoothing or derivative; edge 0..4 is reflect, nearest, constant, periodic, polynomial.</summary>
    public static long SavgolFilter(ReadOnlySpan<double> x, long window, long degree, long deriv, double delta, int edge, double cval, Span<double> output, Span<double> work)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_output = output)
        fixed (double* f_work = work)
        {
            code = Native.NSavgolFilter(P(f_x, dummy), (nuint)x.Length, ToSize(window), ToSize(degree), ToSize(deriv), delta, edge, cval, P(f_output, dummy), (nuint)output.Length, P(f_work, dummy), (nuint)work.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Savitzky-Golay smoothing or derivative; edge 0..4 is reflect, nearest, constant, periodic, polynomial.</summary>
    public static long SavgolFilter(ReadOnlySpan<float> x, long window, long degree, long deriv, float delta, int edge, float cval, Span<float> output, Span<double> work)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_output = output)
        fixed (double* f_work = work)
        {
            code = Native.NSavgolFilterF32(P(f_x, dummy), (nuint)x.Length, ToSize(window), ToSize(degree), ToSize(deriv), delta, edge, cval, P(f_output, dummy), (nuint)output.Length, P(f_work, dummy), (nuint)work.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As SavgolFilter with standard uncertainties.</summary>
    public static long SavgolFilterU(ReadOnlySpan<double> x, long window, long degree, long deriv, double delta, int edge, double cval, ReadOnlySpan<double> std_dev, Span<double> output, Span<double> out_std, Span<double> work)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_output = output)
        fixed (double* f_out_std = out_std)
        fixed (double* f_work = work)
        {
            code = Native.NSavgolFilterU(P(f_x, dummy), (nuint)x.Length, ToSize(window), ToSize(degree), ToSize(deriv), delta, edge, cval, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As SavgolFilter with standard uncertainties.</summary>
    public static long SavgolFilterU(ReadOnlySpan<float> x, long window, long degree, long deriv, float delta, int edge, float cval, ReadOnlySpan<float> std_dev, Span<float> output, Span<float> out_std, Span<double> work)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_output = output)
        fixed (float* f_out_std = out_std)
        fixed (double* f_work = work)
        {
            code = Native.NSavgolFilterUF32(P(f_x, dummy), (nuint)x.Length, ToSize(window), ToSize(degree), ToSize(deriv), delta, edge, cval, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, P(f_work, dummy), (nuint)work.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Gaussian kernel taps; order is the derivative order 0, 1 or 2.</summary>
    public static long GaussianKernel(double sigma, long order, double truncate, Span<double> kernel)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_kernel = kernel)
        {
            code = Native.NGaussianKernel(sigma, ToSize(order), truncate, P(f_kernel, dummy), (nuint)kernel.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Gaussian kernel taps; order is the derivative order 0, 1 or 2.</summary>
    public static long GaussianKernel(float sigma, long order, float truncate, Span<float> kernel)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_kernel = kernel)
        {
            code = Native.NGaussianKernelF32(sigma, ToSize(order), truncate, P(f_kernel, dummy), (nuint)kernel.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Gaussian filter of a signal; edge 0..3 is reflect, nearest, constant, periodic.</summary>
    public static long GaussianFilter1d(ReadOnlySpan<double> x, double sigma, long order, double truncate, int edge, double cval, Span<double> kernel, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_kernel = kernel)
        fixed (double* f_output = output)
        {
            code = Native.NGaussianFilter1d(P(f_x, dummy), (nuint)x.Length, sigma, ToSize(order), truncate, edge, cval, P(f_kernel, dummy), (nuint)kernel.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Gaussian filter of a signal; edge 0..3 is reflect, nearest, constant, periodic.</summary>
    public static long GaussianFilter1d(ReadOnlySpan<float> x, float sigma, long order, float truncate, int edge, float cval, Span<float> kernel, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_kernel = kernel)
        fixed (float* f_output = output)
        {
            code = Native.NGaussianFilter1dF32(P(f_x, dummy), (nuint)x.Length, sigma, ToSize(order), truncate, edge, cval, P(f_kernel, dummy), (nuint)kernel.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As GaussianFilter1d with standard uncertainties.</summary>
    public static long GaussianFilter1dU(ReadOnlySpan<double> x, double sigma, long order, double truncate, int edge, double cval, ReadOnlySpan<double> std_dev, Span<double> kernel, Span<double> output, Span<double> out_std)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (double* f_std_dev = std_dev)
        fixed (double* f_kernel = kernel)
        fixed (double* f_output = output)
        fixed (double* f_out_std = out_std)
        {
            code = Native.NGaussianFilter1dU(P(f_x, dummy), (nuint)x.Length, sigma, ToSize(order), truncate, edge, cval, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_kernel, dummy), (nuint)kernel.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>As GaussianFilter1d with standard uncertainties.</summary>
    public static long GaussianFilter1dU(ReadOnlySpan<float> x, float sigma, long order, float truncate, int edge, float cval, ReadOnlySpan<float> std_dev, Span<float> kernel, Span<float> output, Span<float> out_std)
    {
        byte* dummy = stackalloc byte[16];
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (float* f_std_dev = std_dev)
        fixed (float* f_kernel = kernel)
        fixed (float* f_output = output)
        fixed (float* f_out_std = out_std)
        {
            code = Native.NGaussianFilter1dUF32(P(f_x, dummy), (nuint)x.Length, sigma, ToSize(order), truncate, edge, cval, P(f_std_dev, dummy), (nuint)std_dev.Length, P(f_kernel, dummy), (nuint)kernel.Length, P(f_output, dummy), (nuint)output.Length, P(f_out_std, dummy), (nuint)out_std.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Gaussian filter of a row-major image; shape, sigma and order have two values.</summary>
    public static long GaussianFilter2d(ReadOnlySpan<double> x, ReadOnlySpan<long> shape, ReadOnlySpan<double> sigma, ReadOnlySpan<long> order, double truncate, int edge, double cval, Span<double> kernel, Span<double> work, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 2);
        nuint[] a_order = ToSizes(order, 2);
        NeedAxes(sigma, 2);
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (double* f_sigma = sigma)
        fixed (nuint* f_order = a_order)
        fixed (double* f_kernel = kernel)
        fixed (double* f_work = work)
        fixed (double* f_output = output)
        {
            code = Native.NGaussianFilter2d(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_sigma, dummy), P(f_order, dummy), truncate, edge, cval, P(f_kernel, dummy), (nuint)kernel.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Gaussian filter of a row-major image; shape, sigma and order have two values.</summary>
    public static long GaussianFilter2d(ReadOnlySpan<float> x, ReadOnlySpan<long> shape, ReadOnlySpan<float> sigma, ReadOnlySpan<long> order, float truncate, int edge, float cval, Span<float> kernel, Span<float> work, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 2);
        nuint[] a_order = ToSizes(order, 2);
        NeedAxes(sigma, 2);
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (float* f_sigma = sigma)
        fixed (nuint* f_order = a_order)
        fixed (float* f_kernel = kernel)
        fixed (float* f_work = work)
        fixed (float* f_output = output)
        {
            code = Native.NGaussianFilter2dF32(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_sigma, dummy), P(f_order, dummy), truncate, edge, cval, P(f_kernel, dummy), (nuint)kernel.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Gaussian filter of a row-major volume; shape, sigma and order have three values.</summary>
    public static long GaussianFilter3d(ReadOnlySpan<double> x, ReadOnlySpan<long> shape, ReadOnlySpan<double> sigma, ReadOnlySpan<long> order, double truncate, int edge, double cval, Span<double> kernel, Span<double> work, Span<double> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_order = ToSizes(order, 3);
        NeedAxes(sigma, 3);
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (double* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (double* f_sigma = sigma)
        fixed (nuint* f_order = a_order)
        fixed (double* f_kernel = kernel)
        fixed (double* f_work = work)
        fixed (double* f_output = output)
        {
            code = Native.NGaussianFilter3d(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_sigma, dummy), P(f_order, dummy), truncate, edge, cval, P(f_kernel, dummy), (nuint)kernel.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }

    /// <summary>Gaussian filter of a row-major volume; shape, sigma and order have three values.</summary>
    public static long GaussianFilter3d(ReadOnlySpan<float> x, ReadOnlySpan<long> shape, ReadOnlySpan<float> sigma, ReadOnlySpan<long> order, float truncate, int edge, float cval, Span<float> kernel, Span<float> work, Span<float> output)
    {
        byte* dummy = stackalloc byte[16];
        nuint[] a_shape = ToSizes(shape, 3);
        nuint[] a_order = ToSizes(order, 3);
        NeedAxes(sigma, 3);
        nuint o = 0;
        NativeDetail detail = default;
        int code;
        fixed (float* f_x = x)
        fixed (nuint* f_shape = a_shape)
        fixed (float* f_sigma = sigma)
        fixed (nuint* f_order = a_order)
        fixed (float* f_kernel = kernel)
        fixed (float* f_work = work)
        fixed (float* f_output = output)
        {
            code = Native.NGaussianFilter3dF32(P(f_x, dummy), (nuint)x.Length, P(f_shape, dummy), P(f_sigma, dummy), P(f_order, dummy), truncate, edge, cval, P(f_kernel, dummy), (nuint)kernel.Length, P(f_work, dummy), (nuint)work.Length, P(f_output, dummy), (nuint)output.Length, &o, &detail);
        }

        return Finish(code, in detail, o);
    }
}
