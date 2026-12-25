// Generated from capi/include/ricemath_conv.h. Do not edit by hand.
using System.Runtime.InteropServices;

namespace RiceMath.Conv;

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_conv_capi";

    static Native()
    {
        NativeLoader.Install();
    }

    [LibraryImport(Lib, EntryPoint = "rm_conv_fft_len")]
    internal static partial int NFftLen(nuint nx, nuint nk, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fft_len_f32")]
    internal static partial int NFftLenF32(nuint nx, nuint nk, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fft_scratch_len")]
    internal static partial int NFftScratchLen(nuint nx, nuint nk, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fft_scratch_len_f32")]
    internal static partial int NFftScratchLenF32(nuint nx, nuint nk, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oa_block_len")]
    internal static partial int NOaBlockLen(nuint nx, nuint nk, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oa_block_len_f32")]
    internal static partial int NOaBlockLenF32(nuint nx, nuint nk, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oa_scratch_len")]
    internal static partial int NOaScratchLen(nuint nx, nuint nk, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oa_scratch_len_f32")]
    internal static partial int NOaScratchLenF32(nuint nx, nuint nk, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_stream_scratch_len")]
    internal static partial int NStreamScratchLen(nuint nk, nuint block, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_stream_scratch_len_f32")]
    internal static partial int NStreamScratchLenF32(nuint nk, nuint block, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_scratch_len")]
    internal static partial int NWienerScratchLen(nuint ny, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_scratch_len_f32")]
    internal static partial int NWienerScratchLenF32(nuint ny, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_convolve")]
    internal static partial int NCircularConvolve(double* x, nuint nx, double* k, nuint nk, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_convolve_f32")]
    internal static partial int NCircularConvolveF32(float* x, nuint nx, float* k, nuint nk, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_correlate")]
    internal static partial int NCircularCorrelate(double* x, nuint nx, double* k, nuint nk, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_correlate_f32")]
    internal static partial int NCircularCorrelateF32(float* x, nuint nx, float* k, nuint nk, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_convolve_2d")]
    internal static partial int NCircularConvolve2d(double* x, nuint nx, nuint rows, double* k, nuint nk, nuint k_rows, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_convolve_2d_f32")]
    internal static partial int NCircularConvolve2dF32(float* x, nuint nx, nuint rows, float* k, nuint nk, nuint k_rows, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_correlate_2d")]
    internal static partial int NCircularCorrelate2d(double* x, nuint nx, nuint rows, double* k, nuint nk, nuint k_rows, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_correlate_2d_f32")]
    internal static partial int NCircularCorrelate2dF32(float* x, nuint nx, nuint rows, float* k, nuint nk, nuint k_rows, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve")]
    internal static partial int NConvolve(double* x, nuint nx, double* k, nuint nk, int mode, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_f32")]
    internal static partial int NConvolveF32(float* x, nuint nx, float* k, nuint nk, int mode, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate")]
    internal static partial int NCorrelate(double* x, nuint nx, double* k, nuint nk, int mode, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate_f32")]
    internal static partial int NCorrelateF32(float* x, nuint nx, float* k, nuint nk, int mode, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fftconvolve")]
    internal static partial int NFftconvolve(double* x, nuint nx, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fftconvolve_f32")]
    internal static partial int NFftconvolveF32(float* x, nuint nx, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fftcorrelate")]
    internal static partial int NFftcorrelate(double* x, nuint nx, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fftcorrelate_f32")]
    internal static partial int NFftcorrelateF32(float* x, nuint nx, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_output_len")]
    internal static partial int NOutputLen(nuint nx, nuint nk, int mode, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_output_len_f32")]
    internal static partial int NOutputLenF32(nuint nx, nuint nk, int mode, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_method_cost")]
    internal static partial int NMethodCost(int method, nuint nx, nuint nk, int complex, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_method_cost_f32")]
    internal static partial int NMethodCostF32(int method, nuint nx, nuint nk, int complex, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_choose_method")]
    internal static partial int NChooseMethod(nuint nx, nuint nk, int complex, int finite, int* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_choose_method_f32")]
    internal static partial int NChooseMethodF32(nuint nx, nuint nk, int complex, int finite, int* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oaconvolve")]
    internal static partial int NOaconvolve(double* x, nuint nx, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oaconvolve_f32")]
    internal static partial int NOaconvolveF32(float* x, nuint nx, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oacorrelate")]
    internal static partial int NOacorrelate(double* x, nuint nx, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oacorrelate_f32")]
    internal static partial int NOacorrelateF32(float* x, nuint nx, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_auto")]
    internal static partial int NConvolveAuto(double* x, nuint nx, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_auto_f32")]
    internal static partial int NConvolveAutoF32(float* x, nuint nx, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate_auto")]
    internal static partial int NCorrelateAuto(double* x, nuint nx, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate_auto_f32")]
    internal static partial int NCorrelateAutoF32(float* x, nuint nx, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_batch")]
    internal static partial int NConvolveBatch(double* x, nuint nx, nuint* lens, nuint nlens, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_batch_f32")]
    internal static partial int NConvolveBatchF32(float* x, nuint nx, nuint* lens, nuint nlens, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate_batch")]
    internal static partial int NCorrelateBatch(double* x, nuint nx, nuint* lens, nuint nlens, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate_batch_f32")]
    internal static partial int NCorrelateBatchF32(float* x, nuint nx, nuint* lens, nuint nlens, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_axis")]
    internal static partial int NConvolveAxis(double* x, nuint nx, nuint* shape, nuint axis, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* lane, nuint nlane, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_axis_f32")]
    internal static partial int NConvolveAxisF32(float* x, nuint nx, nuint* shape, nuint axis, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* lane, nuint nlane, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate_axis")]
    internal static partial int NCorrelateAxis(double* x, nuint nx, nuint* shape, nuint axis, double* k, nuint nk, int mode, ComplexF64* scratch, nuint nscratch, double* lane, nuint nlane, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate_axis_f32")]
    internal static partial int NCorrelateAxisF32(float* x, nuint nx, nuint* shape, nuint axis, float* k, nuint nk, int mode, ComplexF32* scratch, nuint nscratch, float* lane, nuint nlane, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_overlap_save")]
    internal static partial int NOverlapSave(double* x, nuint nx, double* k, nuint nk, nuint block, ComplexF64* scratch, nuint nscratch, double* history, nuint nhistory, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_overlap_save_f32")]
    internal static partial int NOverlapSaveF32(float* x, nuint nx, float* k, nuint nk, nuint block, ComplexF32* scratch, nuint nscratch, float* history, nuint nhistory, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_direct_fir")]
    internal static partial int NDirectFir(double* x, nuint nx, double* k, nuint nk, double* history, nuint nhistory, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_direct_fir_f32")]
    internal static partial int NDirectFirF32(float* x, nuint nx, float* k, nuint nk, float* history, nuint nhistory, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_deconvolve")]
    internal static partial int NWienerDeconvolve(double* y, nuint ny, double* k, nuint nk, double snr, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_deconvolve_f32")]
    internal static partial int NWienerDeconvolveF32(float* y, nuint ny, float* k, nuint nk, float snr, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_deconvolve_nsr")]
    internal static partial int NWienerDeconvolveNsr(double* y, nuint ny, double* k, nuint nk, double* nsr, nuint nnsr, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_deconvolve_nsr_f32")]
    internal static partial int NWienerDeconvolveNsrF32(float* y, nuint ny, float* k, nuint nk, float* nsr, nuint nnsr, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_tikhonov_gcv")]
    internal static partial int NTikhonovGcv(double* y, nuint ny, double* k, nuint nk, double lambda, ComplexF64* scratch, nuint nscratch, double* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_tikhonov_gcv_f32")]
    internal static partial int NTikhonovGcvF32(float* y, nuint ny, float* k, nuint nk, float lambda, ComplexF32* scratch, nuint nscratch, float* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_richardson_lucy")]
    internal static partial int NRichardsonLucy(double* y, nuint ny, double* k, nuint nk, nuint iterations, double* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_richardson_lucy_f32")]
    internal static partial int NRichardsonLucyF32(float* y, nuint ny, float* k, nuint nk, nuint iterations, float* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_u_work_len")]
    internal static partial int NUWorkLen(nuint nx, nuint nk, int mode, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_u_work_len_f32")]
    internal static partial int NUWorkLenF32(nuint nx, nuint nk, int mode, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_u")]
    internal static partial int NConvolveU(double* x, nuint nx, double* k, nuint nk, double* std_dev, nuint nstd_dev, double* std_dev_k, nuint nstd_dev_k, int mode, double* out_std, nuint nout_std, double* work, nuint nwork, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_u_f32")]
    internal static partial int NConvolveUF32(float* x, nuint nx, float* k, nuint nk, float* std_dev, nuint nstd_dev, float* std_dev_k, nuint nstd_dev_k, int mode, float* out_std, nuint nout_std, float* work, nuint nwork, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate_u")]
    internal static partial int NCorrelateU(double* x, nuint nx, double* k, nuint nk, double* std_dev, nuint nstd_dev, double* std_dev_k, nuint nstd_dev_k, int mode, double* out_std, nuint nout_std, double* work, nuint nwork, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_correlate_u_f32")]
    internal static partial int NCorrelateUF32(float* x, nuint nx, float* k, nuint nk, float* std_dev, nuint nstd_dev, float* std_dev_k, nuint nstd_dev_k, int mode, float* out_std, nuint nout_std, float* work, nuint nwork, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fftconvolve_u")]
    internal static partial int NFftconvolveU(double* x, nuint nx, double* k, nuint nk, double* std_dev, nuint nstd_dev, double* std_dev_k, nuint nstd_dev_k, int mode, double* out_std, nuint nout_std, double* work, nuint nwork, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fftconvolve_u_f32")]
    internal static partial int NFftconvolveUF32(float* x, nuint nx, float* k, nuint nk, float* std_dev, nuint nstd_dev, float* std_dev_k, nuint nstd_dev_k, int mode, float* out_std, nuint nout_std, float* work, nuint nwork, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fftcorrelate_u")]
    internal static partial int NFftcorrelateU(double* x, nuint nx, double* k, nuint nk, double* std_dev, nuint nstd_dev, double* std_dev_k, nuint nstd_dev_k, int mode, double* out_std, nuint nout_std, double* work, nuint nwork, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_fftcorrelate_u_f32")]
    internal static partial int NFftcorrelateUF32(float* x, nuint nx, float* k, nuint nk, float* std_dev, nuint nstd_dev, float* std_dev_k, nuint nstd_dev_k, int mode, float* out_std, nuint nout_std, float* work, nuint nwork, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oaconvolve_u")]
    internal static partial int NOaconvolveU(double* x, nuint nx, double* k, nuint nk, double* std_dev, nuint nstd_dev, double* std_dev_k, nuint nstd_dev_k, int mode, double* out_std, nuint nout_std, double* work, nuint nwork, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oaconvolve_u_f32")]
    internal static partial int NOaconvolveUF32(float* x, nuint nx, float* k, nuint nk, float* std_dev, nuint nstd_dev, float* std_dev_k, nuint nstd_dev_k, int mode, float* out_std, nuint nout_std, float* work, nuint nwork, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oacorrelate_u")]
    internal static partial int NOacorrelateU(double* x, nuint nx, double* k, nuint nk, double* std_dev, nuint nstd_dev, double* std_dev_k, nuint nstd_dev_k, int mode, double* out_std, nuint nout_std, double* work, nuint nwork, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_oacorrelate_u_f32")]
    internal static partial int NOacorrelateUF32(float* x, nuint nx, float* k, nuint nk, float* std_dev, nuint nstd_dev, float* std_dev_k, nuint nstd_dev_k, int mode, float* out_std, nuint nout_std, float* work, nuint nwork, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_convolve_u")]
    internal static partial int NCircularConvolveU(double* x, nuint nx, double* k, nuint nk, double* std_dev, nuint nstd_dev, double* std_dev_k, nuint nstd_dev_k, double* out_std, nuint nout_std, double* work, nuint nwork, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_convolve_u_f32")]
    internal static partial int NCircularConvolveUF32(float* x, nuint nx, float* k, nuint nk, float* std_dev, nuint nstd_dev, float* std_dev_k, nuint nstd_dev_k, float* out_std, nuint nout_std, float* work, nuint nwork, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_correlate_u")]
    internal static partial int NCircularCorrelateU(double* x, nuint nx, double* k, nuint nk, double* std_dev, nuint nstd_dev, double* std_dev_k, nuint nstd_dev_k, double* out_std, nuint nout_std, double* work, nuint nwork, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_correlate_u_f32")]
    internal static partial int NCircularCorrelateUF32(float* x, nuint nx, float* k, nuint nk, float* std_dev, nuint nstd_dev, float* std_dev_k, nuint nstd_dev_k, float* out_std, nuint nout_std, float* work, nuint nwork, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_deconvolve_u")]
    internal static partial int NWienerDeconvolveU(double* y, nuint ny, double* k, nuint nk, double snr, double* std_dev, nuint nstd_dev, double* out_std, nuint nout_std, double* work, nuint nwork, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_deconvolve_u_f32")]
    internal static partial int NWienerDeconvolveUF32(float* y, nuint ny, float* k, nuint nk, float snr, float* std_dev, nuint nstd_dev, float* out_std, nuint nout_std, float* work, nuint nwork, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_deconvolve_nsr_u")]
    internal static partial int NWienerDeconvolveNsrU(double* y, nuint ny, double* k, nuint nk, double* nsr, nuint nnsr, double* std_dev, nuint nstd_dev, double* out_std, nuint nout_std, double* work, nuint nwork, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_wiener_deconvolve_nsr_u_f32")]
    internal static partial int NWienerDeconvolveNsrUF32(float* y, nuint ny, float* k, nuint nk, float* nsr, nuint nnsr, float* std_dev, nuint nstd_dev, float* out_std, nuint nout_std, float* work, nuint nwork, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_tikhonov_lcurve_u")]
    internal static partial int NTikhonovLcurveU(double* y, nuint ny, double* k, nuint nk, double* std_dev, nuint nstd_dev, double* out_std, nuint nout_std, double* work, nuint nwork, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, double* lambda, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_tikhonov_lcurve_u_f32")]
    internal static partial int NTikhonovLcurveUF32(float* y, nuint ny, float* k, nuint nk, float* std_dev, nuint nstd_dev, float* out_std, nuint nout_std, float* work, nuint nwork, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, float* lambda, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_tikhonov_lcurve")]
    internal static partial int NTikhonovLcurve(double* y, nuint ny, double* k, nuint nk, ComplexF64* scratch, nuint nscratch, double* output, nuint nout, double* lambda, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_tikhonov_lcurve_f32")]
    internal static partial int NTikhonovLcurveF32(float* y, nuint ny, float* k, nuint nk, ComplexF32* scratch, nuint nscratch, float* output, nuint nout, float* lambda, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_tikhonov_gcv_u")]
    internal static partial int NTikhonovGcvU(double* y, nuint ny, double* k, nuint nk, double lambda, double* std_dev, nuint nstd_dev, double* work, nuint nwork, ComplexF64* scratch, nuint nscratch, double* score, double* score_std, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_tikhonov_gcv_u_f32")]
    internal static partial int NTikhonovGcvUF32(float* y, nuint ny, float* k, nuint nk, float lambda, float* std_dev, nuint nstd_dev, float* work, nuint nwork, ComplexF32* scratch, nuint nscratch, float* score, float* score_std, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_output_len_3d")]
    internal static partial int NOutputLen3d(nuint* shape, nuint* k_shape, int mode, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_output_len_3d_f32")]
    internal static partial int NOutputLen3dF32(nuint* shape, nuint* k_shape, int mode, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_u3_work_len")]
    internal static partial int NU3WorkLen(nuint* shape, nuint* k_shape, int mode, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_u3_work_len_f32")]
    internal static partial int NU3WorkLenF32(nuint* shape, nuint* k_shape, int mode, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_convolve_3d")]
    internal static partial int NCircularConvolve3d(double* x, nuint nx, nuint* shape, double* k, nuint nk, nuint* k_shape, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_circular_convolve_3d_f32")]
    internal static partial int NCircularConvolve3dF32(float* x, nuint nx, nuint* shape, float* k, nuint nk, nuint* k_shape, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_3d")]
    internal static partial int NConvolve3d(double* x, nuint nx, nuint* shape, double* k, nuint nk, nuint* k_shape, int mode, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_3d_f32")]
    internal static partial int NConvolve3dF32(float* x, nuint nx, nuint* shape, float* k, nuint nk, nuint* k_shape, int mode, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_3d_u")]
    internal static partial int NConvolve3dU(double* x, nuint nx, nuint* shape, double* k, nuint nk, nuint* k_shape, double* std_dev, nuint nstd_dev, double* std_dev_k, nuint nstd_dev_k, int mode, double* out_std, nuint nout_std, double* work, nuint nwork, double* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_3d_u_f32")]
    internal static partial int NConvolve3dUF32(float* x, nuint nx, nuint* shape, float* k, nuint nk, nuint* k_shape, float* std_dev, nuint nstd_dev, float* std_dev_k, nuint nstd_dev_k, int mode, float* out_std, nuint nout_std, float* work, nuint nwork, float* output, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_exact_scratch_len")]
    internal static partial int NExactScratchLen(nuint nx, nuint nk, nuint* output, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_convolve_exact")]
    internal static partial int NConvolveExact(long* x, nuint nx, long* k, nuint nk, ulong* scratch, nuint nscratch, ulong* out_lo, long* out_hi, nuint nout, nuint* written, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_conv_error_kind")]
    internal static partial int ErrorKind(int code);

    [LibraryImport(Lib, EntryPoint = "rm_conv_error_kind_name")]
    internal static partial nint ErrorKindName(int code);

    [LibraryImport(Lib, EntryPoint = "rm_conv_version")]
    internal static partial nint Version();
}
