/* Copyright (c) 2026 Kevin J. Rice. */
#include "ricemath_conv.h"
int32_t rm_conv_wiener_deconvolve_f32_cob(const float *y, size_t ny, const float *k, size_t nk, double snr, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
int32_t rm_conv_wiener_deconvolve_f32_cob(const float *y, size_t ny, const float *k, size_t nk, double snr, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail) {
    return rm_conv_wiener_deconvolve_f32(y, ny, k, nk, (float)snr, scratch, nscratch, out, nout, written, detail);
}
int32_t rm_conv_tikhonov_gcv_f32_cob(const float *y, size_t ny, const float *k, size_t nk, double lambda, RmConvComplex_f32 *scratch, size_t nscratch, float *written, RmConvErrorDetail *detail);
int32_t rm_conv_tikhonov_gcv_f32_cob(const float *y, size_t ny, const float *k, size_t nk, double lambda, RmConvComplex_f32 *scratch, size_t nscratch, float *written, RmConvErrorDetail *detail) {
    return rm_conv_tikhonov_gcv_f32(y, ny, k, nk, (float)lambda, scratch, nscratch, written, detail);
}
int32_t rm_conv_wiener_deconvolve_u_f32_cob(const float *y, size_t ny, const float *k, size_t nk, double snr, const float *std_dev, size_t nstd_dev, float *out_std, size_t nout_std, float *work, size_t nwork, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
int32_t rm_conv_wiener_deconvolve_u_f32_cob(const float *y, size_t ny, const float *k, size_t nk, double snr, const float *std_dev, size_t nstd_dev, float *out_std, size_t nout_std, float *work, size_t nwork, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail) {
    return rm_conv_wiener_deconvolve_u_f32(y, ny, k, nk, (float)snr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written, detail);
}
int32_t rm_conv_tikhonov_gcv_u_f32_cob(const float *y, size_t ny, const float *k, size_t nk, double lambda, const float *std_dev, size_t nstd_dev, float *work, size_t nwork, RmConvComplex_f32 *scratch, size_t nscratch, float *score, float *score_std, RmConvErrorDetail *detail);
int32_t rm_conv_tikhonov_gcv_u_f32_cob(const float *y, size_t ny, const float *k, size_t nk, double lambda, const float *std_dev, size_t nstd_dev, float *work, size_t nwork, RmConvComplex_f32 *scratch, size_t nscratch, float *score, float *score_std, RmConvErrorDetail *detail) {
    return rm_conv_tikhonov_gcv_u_f32(y, ny, k, nk, (float)lambda, std_dev, nstd_dev, work, nwork, scratch, nscratch, score, score_std, detail);
}
