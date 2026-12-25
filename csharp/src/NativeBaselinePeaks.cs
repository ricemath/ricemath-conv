// Baseline and peaks over capi/include/ricemath_conv.h.

using System.Runtime.InteropServices;

namespace RiceMath.Conv;


internal static unsafe partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_asls_work_len")]
    internal static partial int NBaselineAslsWorkLen(nuint n, nuint* output, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_asls_work_len_f32")]
    internal static partial int NBaselineAslsWorkLenF32(nuint n, nuint* output, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_two_ranges")]
    internal static partial int NBaselineTwoRanges(double* x, nuint nx, double* y, nuint ny, double* left, double* right, double* baseline, nuint nbaseline, double* corrected, nuint ncorrected, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_two_ranges_f32")]
    internal static partial int NBaselineTwoRangesF32(float* x, nuint nx, float* y, nuint ny, float* left, float* right, float* baseline, nuint nbaseline, float* corrected, nuint ncorrected, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_polynomial")]
    internal static partial int NBaselinePolynomial(double* x, nuint nx, double* y, nuint ny, nuint degree, nuint clips, double* baseline, nuint nbaseline, double* corrected, nuint ncorrected, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_polynomial_f32")]
    internal static partial int NBaselinePolynomialF32(float* x, nuint nx, float* y, nuint ny, nuint degree, nuint clips, float* baseline, nuint nbaseline, float* corrected, nuint ncorrected, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_asls")]
    internal static partial int NBaselineAsls(double* y, nuint ny, double lambda, double p, nuint max_iter, double tol, double* baseline, nuint nbaseline, double* corrected, nuint ncorrected, double* work, nuint nwork, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_asls_f32")]
    internal static partial int NBaselineAslsF32(float* y, nuint ny, float lambda, float p, nuint max_iter, float tol, float* baseline, nuint nbaseline, float* corrected, nuint ncorrected, double* work, nuint nwork, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_blank")]
    internal static partial int NBaselineBlank(double* y, nuint ny, double* blank, nuint nblank, double scale, double* baseline, nuint nbaseline, double* corrected, nuint ncorrected, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_blank_f32")]
    internal static partial int NBaselineBlankF32(float* y, nuint ny, float* blank, nuint nblank, float scale, float* baseline, nuint nbaseline, float* corrected, nuint ncorrected, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_blank_u")]
    internal static partial int NBaselineBlankU(double* y, nuint ny, double* blank, nuint nblank, double scale, double* std_y, nuint nstd_y, double* std_blank, nuint nstd_blank, double* baseline, nuint nbaseline, double* corrected, nuint ncorrected, double* out_std, nuint nout_std, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_baseline_blank_u_f32")]
    internal static partial int NBaselineBlankUF32(float* y, nuint ny, float* blank, nuint nblank, float scale, float* std_y, nuint nstd_y, float* std_blank, nuint nstd_blank, float* baseline, nuint nbaseline, float* corrected, nuint ncorrected, float* out_std, nuint nout_std, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_find_peaks_work_len")]
    internal static partial int NFindPeaksWorkLen(nuint n, nuint* output, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_find_peaks_work_len_f32")]
    internal static partial int NFindPeaksWorkLenF32(nuint n, nuint* output, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_find_peaks")]
    internal static partial int NFindPeaks(double* x, nuint nx, double* y, nuint ny, double* limits, Peak* peaks, nuint npeaks, nuint* work, nuint nwork, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_find_peaks_f32")]
    internal static partial int NFindPeaksF32(float* x, nuint nx, float* y, nuint ny, float* limits, PeakF32* peaks, nuint npeaks, nuint* work, nuint nwork, nuint* written, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_area")]
    internal static partial int NPeakArea(double* x, nuint nx, double* y, nuint ny, double lo, double hi, double* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_area_f32")]
    internal static partial int NPeakAreaF32(float* x, nuint nx, float* y, nuint ny, float lo, float hi, float* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_area_baseline")]
    internal static partial int NPeakAreaBaseline(double* x, nuint nx, double* y, nuint ny, double lo, double hi, double* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_area_baseline_f32")]
    internal static partial int NPeakAreaBaselineF32(float* x, nuint nx, float* y, nuint ny, float lo, float hi, float* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_area_u")]
    internal static partial int NPeakAreaU(double* x, nuint nx, double* y, nuint ny, double* std_y, nuint nstd_y, double lo, double hi, double* value, double* out_std, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_area_u_f32")]
    internal static partial int NPeakAreaUF32(float* x, nuint nx, float* y, nuint ny, float* std_y, nuint nstd_y, float lo, float hi, float* value, float* out_std, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_area_baseline_u")]
    internal static partial int NPeakAreaBaselineU(double* x, nuint nx, double* y, nuint ny, double* std_y, nuint nstd_y, double lo, double hi, double* value, double* out_std, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_area_baseline_u_f32")]
    internal static partial int NPeakAreaBaselineUF32(float* x, nuint nx, float* y, nuint ny, float* std_y, nuint nstd_y, float lo, float hi, float* value, float* out_std, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_resolution")]
    internal static partial int NPeakResolution(Peak* a, Peak* b, double* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_resolution_f32")]
    internal static partial int NPeakResolutionF32(PeakF32* a, PeakF32* b, float* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_resolution_u")]
    internal static partial int NPeakResolutionU(Peak* a, Peak* b, double* std_position, double* std_width, double* value, double* out_std, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_resolution_u_f32")]
    internal static partial int NPeakResolutionUF32(PeakF32* a, PeakF32* b, float* std_position, float* std_width, float* value, float* out_std, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_noise_std")]
    internal static partial int NNoiseStd(double* y, nuint ny, double* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_noise_std_f32")]
    internal static partial int NNoiseStdF32(float* y, nuint ny, float* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_snr")]
    internal static partial int NPeakSnr(Peak* peak, double noise, double* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_snr_f32")]
    internal static partial int NPeakSnrF32(PeakF32* peak, float noise, float* value, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_snr_u")]
    internal static partial int NPeakSnrU(Peak* peak, double noise, double std_prominence, double std_noise, double* value, double* out_std, NativeDetail* detail);
    [LibraryImport(Lib, EntryPoint = "rm_conv_peak_snr_u_f32")]
    internal static partial int NPeakSnrUF32(PeakF32* peak, float noise, float std_prominence, float std_noise, float* value, float* out_std, NativeDetail* detail);
}
