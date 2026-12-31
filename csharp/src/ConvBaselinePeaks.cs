// Baseline and peaks over capi/include/ricemath_conv.h.

using System;
using System.Runtime.InteropServices;

namespace RiceMath.Conv;

/// <summary>One peak of the f64 methods: indices are sample numbers, the other fields have the unit of the axis or the curve.</summary>
[StructLayout(LayoutKind.Sequential)]
public struct Peak
{
    public nuint Index;
    public double Position;
    public double Height;
    public double FitHeight;
    public double Prominence;
    public nuint LeftBase;
    public nuint RightBase;
    public double Width;
    public double LeftX;
    public double RightX;
}

/// <summary>One peak of the f32 methods.</summary>
[StructLayout(LayoutKind.Sequential)]
public struct PeakF32
{
    public nuint Index;
    public float Position;
    public float Height;
    public float FitHeight;
    public float Prominence;
    public nuint LeftBase;
    public nuint RightBase;
    public float Width;
    public float LeftX;
    public float RightX;
}


public static unsafe partial class Conv
{

    /// <summary>Calls rm_conv_baseline_asls_work_len; see docs/c-api.md.</summary>
    public static long BaselineAslsWorkLen(long n)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        code = Native.NBaselineAslsWorkLen(ToSize(n), &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_asls_work_len_f32; see docs/c-api.md.</summary>
    public static long BaselineAslsWorkLenF32(long n)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        code = Native.NBaselineAslsWorkLenF32(ToSize(n), &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_two_ranges; see docs/c-api.md.</summary>
    public static long BaselineTwoRanges(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> left, ReadOnlySpan<double> right, Span<double> baseline, Span<double> corrected)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        if (left.Length != 2) throw new ArgumentException("left needs 2 values.", nameof(left));
        if (right.Length != 2) throw new ArgumentException("right needs 2 values.", nameof(right));
        fixed (double* f_x = x)
        fixed (double* f_y = y)
        fixed (double* f_left = left)
        fixed (double* f_right = right)
        fixed (double* f_baseline = baseline)
        fixed (double* f_corrected = corrected)
            code = Native.NBaselineTwoRanges(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, f_left, f_right, P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_two_ranges_f32; see docs/c-api.md.</summary>
    public static long BaselineTwoRanges(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> left, ReadOnlySpan<float> right, Span<float> baseline, Span<float> corrected)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        if (left.Length != 2) throw new ArgumentException("left needs 2 values.", nameof(left));
        if (right.Length != 2) throw new ArgumentException("right needs 2 values.", nameof(right));
        fixed (float* f_x = x)
        fixed (float* f_y = y)
        fixed (float* f_left = left)
        fixed (float* f_right = right)
        fixed (float* f_baseline = baseline)
        fixed (float* f_corrected = corrected)
            code = Native.NBaselineTwoRangesF32(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, f_left, f_right, P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_polynomial; see docs/c-api.md.</summary>
    public static long BaselinePolynomial(ReadOnlySpan<double> x, ReadOnlySpan<double> y, long degree, long clips, Span<double> baseline, Span<double> corrected)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        fixed (double* f_x = x)
        fixed (double* f_y = y)
        fixed (double* f_baseline = baseline)
        fixed (double* f_corrected = corrected)
            code = Native.NBaselinePolynomial(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, ToSize(degree), ToSize(clips), P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_polynomial_f32; see docs/c-api.md.</summary>
    public static long BaselinePolynomial(ReadOnlySpan<float> x, ReadOnlySpan<float> y, long degree, long clips, Span<float> baseline, Span<float> corrected)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        fixed (float* f_x = x)
        fixed (float* f_y = y)
        fixed (float* f_baseline = baseline)
        fixed (float* f_corrected = corrected)
            code = Native.NBaselinePolynomialF32(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, ToSize(degree), ToSize(clips), P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_asls; see docs/c-api.md.</summary>
    public static long BaselineAsls(ReadOnlySpan<double> y, double lambda, double p, long maxIter, double tol, Span<double> baseline, Span<double> corrected, Span<double> work)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        fixed (double* f_y = y)
        fixed (double* f_baseline = baseline)
        fixed (double* f_corrected = corrected)
        fixed (double* f_work = work)
            code = Native.NBaselineAsls(P(f_y, dummy), (nuint)y.Length, lambda, p, ToSize(maxIter), tol, P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, P(f_work, dummy), (nuint)work.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_asls_f32; see docs/c-api.md.</summary>
    public static long BaselineAsls(ReadOnlySpan<float> y, float lambda, float p, long maxIter, float tol, Span<float> baseline, Span<float> corrected, Span<double> work)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        fixed (float* f_y = y)
        fixed (float* f_baseline = baseline)
        fixed (float* f_corrected = corrected)
        fixed (double* f_work = work)
            code = Native.NBaselineAslsF32(P(f_y, dummy), (nuint)y.Length, lambda, p, ToSize(maxIter), tol, P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, P(f_work, dummy), (nuint)work.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_blank; see docs/c-api.md.</summary>
    public static long BaselineBlank(ReadOnlySpan<double> y, ReadOnlySpan<double> blank, double scale, Span<double> baseline, Span<double> corrected)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        fixed (double* f_y = y)
        fixed (double* f_blank = blank)
        fixed (double* f_baseline = baseline)
        fixed (double* f_corrected = corrected)
            code = Native.NBaselineBlank(P(f_y, dummy), (nuint)y.Length, P(f_blank, dummy), (nuint)blank.Length, scale, P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_blank_f32; see docs/c-api.md.</summary>
    public static long BaselineBlank(ReadOnlySpan<float> y, ReadOnlySpan<float> blank, float scale, Span<float> baseline, Span<float> corrected)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        fixed (float* f_y = y)
        fixed (float* f_blank = blank)
        fixed (float* f_baseline = baseline)
        fixed (float* f_corrected = corrected)
            code = Native.NBaselineBlankF32(P(f_y, dummy), (nuint)y.Length, P(f_blank, dummy), (nuint)blank.Length, scale, P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_blank_u; see docs/c-api.md.</summary>
    public static long BaselineBlankU(ReadOnlySpan<double> y, ReadOnlySpan<double> blank, double scale, ReadOnlySpan<double> stdY, ReadOnlySpan<double> stdBlank, Span<double> baseline, Span<double> corrected, Span<double> outStd)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        fixed (double* f_y = y)
        fixed (double* f_blank = blank)
        fixed (double* f_std_y = stdY)
        fixed (double* f_std_blank = stdBlank)
        fixed (double* f_baseline = baseline)
        fixed (double* f_corrected = corrected)
        fixed (double* f_out_std = outStd)
            code = Native.NBaselineBlankU(P(f_y, dummy), (nuint)y.Length, P(f_blank, dummy), (nuint)blank.Length, scale, P(f_std_y, dummy), (nuint)stdY.Length, P(f_std_blank, dummy), (nuint)stdBlank.Length, P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, P(f_out_std, dummy), (nuint)outStd.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_baseline_blank_u_f32; see docs/c-api.md.</summary>
    public static long BaselineBlankU(ReadOnlySpan<float> y, ReadOnlySpan<float> blank, float scale, ReadOnlySpan<float> stdY, ReadOnlySpan<float> stdBlank, Span<float> baseline, Span<float> corrected, Span<float> outStd)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        fixed (float* f_y = y)
        fixed (float* f_blank = blank)
        fixed (float* f_std_y = stdY)
        fixed (float* f_std_blank = stdBlank)
        fixed (float* f_baseline = baseline)
        fixed (float* f_corrected = corrected)
        fixed (float* f_out_std = outStd)
            code = Native.NBaselineBlankUF32(P(f_y, dummy), (nuint)y.Length, P(f_blank, dummy), (nuint)blank.Length, scale, P(f_std_y, dummy), (nuint)stdY.Length, P(f_std_blank, dummy), (nuint)stdBlank.Length, P(f_baseline, dummy), (nuint)baseline.Length, P(f_corrected, dummy), (nuint)corrected.Length, P(f_out_std, dummy), (nuint)outStd.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_find_peaks_work_len; see docs/c-api.md.</summary>
    public static long FindPeaksWorkLen(long n)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        code = Native.NFindPeaksWorkLen(ToSize(n), &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_find_peaks_work_len_f32; see docs/c-api.md.</summary>
    public static long FindPeaksWorkLenF32(long n)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        code = Native.NFindPeaksWorkLenF32(ToSize(n), &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_find_peaks; see docs/c-api.md.</summary>
    public static long FindPeaks(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> limits, Span<Peak> peaks, Span<nuint> work)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        if (limits.Length != 5) throw new ArgumentException("limits needs 5 values.", nameof(limits));
        fixed (double* f_x = x)
        fixed (double* f_y = y)
        fixed (double* f_limits = limits)
        fixed (Peak* f_peaks = peaks)
        fixed (nuint* f_work = work)
            code = Native.NFindPeaks(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, f_limits, P(f_peaks, dummy), (nuint)peaks.Length, P(f_work, dummy), (nuint)work.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_find_peaks_f32; see docs/c-api.md.</summary>
    public static long FindPeaks(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> limits, Span<PeakF32> peaks, Span<nuint> work)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        nuint o_written = 0;
        if (limits.Length != 5) throw new ArgumentException("limits needs 5 values.", nameof(limits));
        fixed (float* f_x = x)
        fixed (float* f_y = y)
        fixed (float* f_limits = limits)
        fixed (PeakF32* f_peaks = peaks)
        fixed (nuint* f_work = work)
            code = Native.NFindPeaksF32(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, f_limits, P(f_peaks, dummy), (nuint)peaks.Length, P(f_work, dummy), (nuint)work.Length, &o_written, &detail);
        return Finish(code, in detail, o_written);
    }

    /// <summary>Calls rm_conv_peak_area; see docs/c-api.md.</summary>
    public static double PeakArea(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double lo, double hi)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        double o_value = 0;
        fixed (double* f_x = x)
        fixed (double* f_y = y)
            code = Native.NPeakArea(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, lo, hi, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_peak_area_f32; see docs/c-api.md.</summary>
    public static float PeakArea(ReadOnlySpan<float> x, ReadOnlySpan<float> y, float lo, float hi)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        float o_value = 0;
        fixed (float* f_x = x)
        fixed (float* f_y = y)
            code = Native.NPeakAreaF32(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, lo, hi, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_peak_area_baseline; see docs/c-api.md.</summary>
    public static double PeakAreaBaseline(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double lo, double hi)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        double o_value = 0;
        fixed (double* f_x = x)
        fixed (double* f_y = y)
            code = Native.NPeakAreaBaseline(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, lo, hi, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_peak_area_baseline_f32; see docs/c-api.md.</summary>
    public static float PeakAreaBaseline(ReadOnlySpan<float> x, ReadOnlySpan<float> y, float lo, float hi)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        float o_value = 0;
        fixed (float* f_x = x)
        fixed (float* f_y = y)
            code = Native.NPeakAreaBaselineF32(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, lo, hi, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_peak_area_u; see docs/c-api.md.</summary>
    public static (double Value, double StdDev) PeakAreaU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> stdY, double lo, double hi)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        double o_value = 0;
        double o_out_std = 0;
        fixed (double* f_x = x)
        fixed (double* f_y = y)
        fixed (double* f_std_y = stdY)
            code = Native.NPeakAreaU(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, P(f_std_y, dummy), (nuint)stdY.Length, lo, hi, &o_value, &o_out_std, &detail);
        Finish(code, in detail, 0);
        return (o_value, o_out_std);
    }

    /// <summary>Calls rm_conv_peak_area_u_f32; see docs/c-api.md.</summary>
    public static (float Value, float StdDev) PeakAreaU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> stdY, float lo, float hi)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        float o_value = 0;
        float o_out_std = 0;
        fixed (float* f_x = x)
        fixed (float* f_y = y)
        fixed (float* f_std_y = stdY)
            code = Native.NPeakAreaUF32(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, P(f_std_y, dummy), (nuint)stdY.Length, lo, hi, &o_value, &o_out_std, &detail);
        Finish(code, in detail, 0);
        return (o_value, o_out_std);
    }

    /// <summary>Calls rm_conv_peak_area_baseline_u; see docs/c-api.md.</summary>
    public static (double Value, double StdDev) PeakAreaBaselineU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> stdY, double lo, double hi)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        double o_value = 0;
        double o_out_std = 0;
        fixed (double* f_x = x)
        fixed (double* f_y = y)
        fixed (double* f_std_y = stdY)
            code = Native.NPeakAreaBaselineU(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, P(f_std_y, dummy), (nuint)stdY.Length, lo, hi, &o_value, &o_out_std, &detail);
        Finish(code, in detail, 0);
        return (o_value, o_out_std);
    }

    /// <summary>Calls rm_conv_peak_area_baseline_u_f32; see docs/c-api.md.</summary>
    public static (float Value, float StdDev) PeakAreaBaselineU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> stdY, float lo, float hi)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        float o_value = 0;
        float o_out_std = 0;
        fixed (float* f_x = x)
        fixed (float* f_y = y)
        fixed (float* f_std_y = stdY)
            code = Native.NPeakAreaBaselineUF32(P(f_x, dummy), (nuint)x.Length, P(f_y, dummy), (nuint)y.Length, P(f_std_y, dummy), (nuint)stdY.Length, lo, hi, &o_value, &o_out_std, &detail);
        Finish(code, in detail, 0);
        return (o_value, o_out_std);
    }

    /// <summary>Calls rm_conv_peak_resolution; see docs/c-api.md.</summary>
    public static double PeakResolution(Peak a, Peak b)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        double o_value = 0;
        code = Native.NPeakResolution(&a, &b, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_peak_resolution_f32; see docs/c-api.md.</summary>
    public static float PeakResolution(PeakF32 a, PeakF32 b)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        float o_value = 0;
        code = Native.NPeakResolutionF32(&a, &b, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_peak_resolution_u; see docs/c-api.md.</summary>
    public static (double Value, double StdDev) PeakResolutionU(Peak a, Peak b, ReadOnlySpan<double> stdPosition, ReadOnlySpan<double> stdWidth)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        double o_value = 0;
        double o_out_std = 0;
        if (stdPosition.Length != 2) throw new ArgumentException("std_position needs 2 values.", nameof(stdPosition));
        if (stdWidth.Length != 2) throw new ArgumentException("std_width needs 2 values.", nameof(stdWidth));
        fixed (double* f_std_position = stdPosition)
        fixed (double* f_std_width = stdWidth)
            code = Native.NPeakResolutionU(&a, &b, f_std_position, f_std_width, &o_value, &o_out_std, &detail);
        Finish(code, in detail, 0);
        return (o_value, o_out_std);
    }

    /// <summary>Calls rm_conv_peak_resolution_u_f32; see docs/c-api.md.</summary>
    public static (float Value, float StdDev) PeakResolutionU(PeakF32 a, PeakF32 b, ReadOnlySpan<float> stdPosition, ReadOnlySpan<float> stdWidth)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        float o_value = 0;
        float o_out_std = 0;
        if (stdPosition.Length != 2) throw new ArgumentException("std_position needs 2 values.", nameof(stdPosition));
        if (stdWidth.Length != 2) throw new ArgumentException("std_width needs 2 values.", nameof(stdWidth));
        fixed (float* f_std_position = stdPosition)
        fixed (float* f_std_width = stdWidth)
            code = Native.NPeakResolutionUF32(&a, &b, f_std_position, f_std_width, &o_value, &o_out_std, &detail);
        Finish(code, in detail, 0);
        return (o_value, o_out_std);
    }

    /// <summary>Calls rm_conv_noise_std; see docs/c-api.md.</summary>
    public static double NoiseStd(ReadOnlySpan<double> y)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        double o_value = 0;
        fixed (double* f_y = y)
            code = Native.NNoiseStd(P(f_y, dummy), (nuint)y.Length, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_noise_std_f32; see docs/c-api.md.</summary>
    public static float NoiseStd(ReadOnlySpan<float> y)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        float o_value = 0;
        fixed (float* f_y = y)
            code = Native.NNoiseStdF32(P(f_y, dummy), (nuint)y.Length, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_peak_snr; see docs/c-api.md.</summary>
    public static double PeakSnr(Peak peak, double noise)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        double o_value = 0;
        code = Native.NPeakSnr(&peak, noise, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_peak_snr_f32; see docs/c-api.md.</summary>
    public static float PeakSnr(PeakF32 peak, float noise)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        float o_value = 0;
        code = Native.NPeakSnrF32(&peak, noise, &o_value, &detail);
        Finish(code, in detail, 0);
        return o_value;
    }

    /// <summary>Calls rm_conv_peak_snr_u; see docs/c-api.md.</summary>
    public static (double Value, double StdDev) PeakSnrU(Peak peak, double noise, double stdProminence, double stdNoise)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        double o_value = 0;
        double o_out_std = 0;
        code = Native.NPeakSnrU(&peak, noise, stdProminence, stdNoise, &o_value, &o_out_std, &detail);
        Finish(code, in detail, 0);
        return (o_value, o_out_std);
    }

    /// <summary>Calls rm_conv_peak_snr_u_f32; see docs/c-api.md.</summary>
    public static (float Value, float StdDev) PeakSnrU(PeakF32 peak, float noise, float stdProminence, float stdNoise)
    {
        byte* dummy = stackalloc byte[16];
        NativeDetail detail = default; int code;
        float o_value = 0;
        float o_out_std = 0;
        code = Native.NPeakSnrUF32(&peak, noise, stdProminence, stdNoise, &o_value, &o_out_std, &detail);
        Finish(code, in detail, 0);
        return (o_value, o_out_std);
    }
}
