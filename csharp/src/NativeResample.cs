// Calls of the resampling and smoothing exports of capi/include/ricemath_conv.h.
using System.Runtime.InteropServices;

namespace RiceMath.Conv;

internal static unsafe partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_conv_upfirdn_len")]
    internal static partial int NUpfirdnLen(nuint nx, nuint nh, nuint up, nuint down, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_upfirdn_len_f32")]
    internal static partial int NUpfirdnLenF32(nuint nx, nuint nh, nuint up, nuint down, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_poly_len")]
    internal static partial int NResamplePolyLen(nuint nx, nuint up, nuint down, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_poly_len_f32")]
    internal static partial int NResamplePolyLenF32(nuint nx, nuint up, nuint down, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_kaiser_filter_len")]
    internal static partial int NKaiserFilterLen(nuint up, nuint down, nuint half_width, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_kaiser_filter_len_f32")]
    internal static partial int NKaiserFilterLenF32(nuint up, nuint down, nuint half_width, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_coeffs_work_len")]
    internal static partial int NSavgolCoeffsWorkLen(nuint window, nuint degree, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_coeffs_work_len_f32")]
    internal static partial int NSavgolCoeffsWorkLenF32(nuint window, nuint degree, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_filter_work_len")]
    internal static partial int NSavgolFilterWorkLen(nuint window, nuint degree, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_filter_work_len_f32")]
    internal static partial int NSavgolFilterWorkLenF32(nuint window, nuint degree, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_kernel_len")]
    internal static partial int NGaussianKernelLen(double sigma, double truncate, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_kernel_len_f32")]
    internal static partial int NGaussianKernelLenF32(float sigma, float truncate, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_upfirdn")]
    internal static partial int NUpfirdn(double* x, nuint nx, double* h, nuint nh, nuint up, nuint down, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_upfirdn_f32")]
    internal static partial int NUpfirdnF32(float* x, nuint nx, float* h, nuint nh, nuint up, nuint down, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_upfirdn_u")]
    internal static partial int NUpfirdnU(double* x, nuint nx, double* h, nuint nh, nuint up, nuint down, double* std_dev, nuint nstd_dev, double* output, nuint nout, double* out_std, nuint nout_std, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_upfirdn_u_f32")]
    internal static partial int NUpfirdnUF32(float* x, nuint nx, float* h, nuint nh, nuint up, nuint down, float* std_dev, nuint nstd_dev, float* output, nuint nout, float* out_std, nuint nout_std, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_kaiser_lowpass")]
    internal static partial int NKaiserLowpass(nuint up, nuint down, nuint half_width, double beta, double* h, nuint nh, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_kaiser_lowpass_f32")]
    internal static partial int NKaiserLowpassF32(nuint up, nuint down, nuint half_width, float beta, float* h, nuint nh, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_poly")]
    internal static partial int NResamplePoly(double* x, nuint nx, nuint up, nuint down, double* h, nuint nh, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_poly_f32")]
    internal static partial int NResamplePolyF32(float* x, nuint nx, nuint up, nuint down, float* h, nuint nh, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_poly_u")]
    internal static partial int NResamplePolyU(double* x, nuint nx, nuint up, nuint down, double* h, nuint nh, double* std_dev, nuint nstd_dev, double* output, nuint nout, double* out_std, nuint nout_std, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_poly_u_f32")]
    internal static partial int NResamplePolyUF32(float* x, nuint nx, nuint up, nuint down, float* h, nuint nh, float* std_dev, nuint nstd_dev, float* output, nuint nout, float* out_std, nuint nout_std, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_poly_kaiser")]
    internal static partial int NResamplePolyKaiser(double* x, nuint nx, nuint up, nuint down, nuint half_width, double beta, double* output, nuint nout, double* filter, nuint nfilter, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_poly_kaiser_f32")]
    internal static partial int NResamplePolyKaiserF32(float* x, nuint nx, nuint up, nuint down, nuint half_width, float beta, float* output, nuint nout, float* filter, nuint nfilter, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_fourier")]
    internal static partial int NResampleFourier(double* x, nuint nx, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_fourier_f32")]
    internal static partial int NResampleFourierF32(float* x, nuint nx, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_fourier_u")]
    internal static partial int NResampleFourierU(double* x, nuint nx, double* std_dev, nuint nstd_dev, double* output, nuint nout, double* out_std, nuint nout_std, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_resample_fourier_u_f32")]
    internal static partial int NResampleFourierUF32(float* x, nuint nx, float* std_dev, nuint nstd_dev, float* output, nuint nout, float* out_std, nuint nout_std, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_coeffs")]
    internal static partial int NSavgolCoeffs(nuint window, nuint degree, nuint deriv, double delta, double* coeffs, nuint ncoeffs, double* work, nuint nwork, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_coeffs_f32")]
    internal static partial int NSavgolCoeffsF32(nuint window, nuint degree, nuint deriv, float delta, float* coeffs, nuint ncoeffs, double* work, nuint nwork, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_filter")]
    internal static partial int NSavgolFilter(double* x, nuint nx, nuint window, nuint degree, nuint deriv, double delta, int edge, double cval, double* output, nuint nout, double* work, nuint nwork, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_filter_f32")]
    internal static partial int NSavgolFilterF32(float* x, nuint nx, nuint window, nuint degree, nuint deriv, float delta, int edge, float cval, float* output, nuint nout, double* work, nuint nwork, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_filter_u")]
    internal static partial int NSavgolFilterU(double* x, nuint nx, nuint window, nuint degree, nuint deriv, double delta, int edge, double cval, double* std_dev, nuint nstd_dev, double* output, nuint nout, double* out_std, nuint nout_std, double* work, nuint nwork, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_savgol_filter_u_f32")]
    internal static partial int NSavgolFilterUF32(float* x, nuint nx, nuint window, nuint degree, nuint deriv, float delta, int edge, float cval, float* std_dev, nuint nstd_dev, float* output, nuint nout, float* out_std, nuint nout_std, double* work, nuint nwork, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_kernel")]
    internal static partial int NGaussianKernel(double sigma, nuint order, double truncate, double* kernel, nuint nkernel, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_kernel_f32")]
    internal static partial int NGaussianKernelF32(float sigma, nuint order, float truncate, float* kernel, nuint nkernel, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_filter_1d")]
    internal static partial int NGaussianFilter1d(double* x, nuint nx, double sigma, nuint order, double truncate, int edge, double cval, double* kernel, nuint nkernel, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_filter_1d_f32")]
    internal static partial int NGaussianFilter1dF32(float* x, nuint nx, float sigma, nuint order, float truncate, int edge, float cval, float* kernel, nuint nkernel, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_filter_1d_u")]
    internal static partial int NGaussianFilter1dU(double* x, nuint nx, double sigma, nuint order, double truncate, int edge, double cval, double* std_dev, nuint nstd_dev, double* kernel, nuint nkernel, double* output, nuint nout, double* out_std, nuint nout_std, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_filter_1d_u_f32")]
    internal static partial int NGaussianFilter1dUF32(float* x, nuint nx, float sigma, nuint order, float truncate, int edge, float cval, float* std_dev, nuint nstd_dev, float* kernel, nuint nkernel, float* output, nuint nout, float* out_std, nuint nout_std, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_filter_2d")]
    internal static partial int NGaussianFilter2d(double* x, nuint nx, nuint* shape, double* sigma, nuint* order, double truncate, int edge, double cval, double* kernel, nuint nkernel, double* work, nuint nwork, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_filter_2d_f32")]
    internal static partial int NGaussianFilter2dF32(float* x, nuint nx, nuint* shape, float* sigma, nuint* order, float truncate, int edge, float cval, float* kernel, nuint nkernel, float* work, nuint nwork, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_filter_3d")]
    internal static partial int NGaussianFilter3d(double* x, nuint nx, nuint* shape, double* sigma, nuint* order, double truncate, int edge, double cval, double* kernel, nuint nkernel, double* work, nuint nwork, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_gaussian_filter_3d_f32")]
    internal static partial int NGaussianFilter3dF32(float* x, nuint nx, nuint* shape, float* sigma, nuint* order, float truncate, int edge, float cval, float* kernel, nuint nkernel, float* work, nuint nwork, float* output, nuint nout, nuint* written, NativeDetail* detail);
}
