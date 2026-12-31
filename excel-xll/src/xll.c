#include "xll_abi.h"
#include "ricemath_conv.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <stddef.h>
#include <math.h>
#include <string.h>

static ExcelCallback excel;
static _Thread_local XLOPER12 result;
static size_t registered;
static XLOPER12 *finish(int32_t code, size_t value) {
    int32_t kind = rm_conv_error_kind(code);
    result.xltype = kind == RM_CONV_OK ? xltypeNum : xltypeErr;
    if (kind == RM_CONV_OK) { result.val.num = (double)value; }
    else { result.val.err = kind == RM_CONV_INVALID_INPUT || kind == RM_CONV_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
static int integer(double value, size_t *out) {
    /* Exclude 2^64 before conversion: SIZE_MAX rounds upward as a double. */
    if (!(value >= 0 && value < 0x1p64) || floor(value) != value) { return 0; }
    *out = (size_t)value; return 1;
}
typedef int32_t (*Length2)(size_t, size_t, size_t *, RmConvErrorDetail *);
typedef int32_t (*Length3)(size_t, size_t, int32_t, size_t *, RmConvErrorDetail *);
static XLOPER12 *length2(Length2 fn, double nx, double nk) {
    size_t x = 0; size_t k = 0; size_t out = 0;
    if (!integer(nx, &x) || !integer(nk, &k)) { return finish(RM_CONV_INVALID_INPUT, 0); }
    int32_t code = fn(x, k, &out, NULL); return finish(code, out);
}
static XLOPER12 *length3(Length3 fn, double nx, double nk, double mode) {
    size_t x = 0; size_t k = 0; size_t m = 0; size_t out = 0;
    if (!integer(nx, &x) || !integer(nk, &k) || !integer(mode, &m) || m > 2) { return finish(RM_CONV_INVALID_INPUT, 0); }
    int32_t code = fn(x, k, (int32_t)m, &out, NULL); return finish(code, out);
}
#include <stdlib.h>
enum Shape { CIRC, CIRC2, DIRECT, FFT, BATCH, AXIS, STREAM, FIR, WIENER, NSR, GCV, RL };
struct Work {
    double *x, *k, *z, *out, *lane;
    size_t *indices;
    RmConvComplex *scratch;
    size_t nx, nk, nz, no, ns, nl, a, b;
};
static _Thread_local XLOPER12 *cells;
static int32_t slice(XLOPER12 *arg, double **data, size_t *length) {
    XLOPER12 multi = {0}; XLOPER12 target = {.xltype = xltypeInt}; target.val.w = xltypeMulti;
    XLOPER12 *args[] = {arg, &target};
    if (arg == NULL || excel == NULL || excel(xlCoerce, 2, args, &multi) != xlretSuccess) { return RM_CONV_INVALID_INPUT; }
    int32_t code = RM_CONV_INVALID_INPUT;
    if ((multi.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && multi.val.array.rows >= 0 && multi.val.array.columns >= 0) {
        *length = (size_t)multi.val.array.rows * (size_t)multi.val.array.columns;
        *data = calloc(*length + 1, sizeof **data);
        if (*data != NULL && (*length == 0 || multi.val.array.lparray != NULL)) {
            code = RM_CONV_OK;
            for (size_t i = 0; i < *length; ++i) {
                if (multi.val.array.lparray[i].xltype != xltypeNum) { code = RM_CONV_INVALID_INPUT; break; }
                (*data)[i] = multi.val.array.lparray[i].val.num;
            }
        }
    }
    XLOPER12 *free_args[] = {&multi}; (void)excel(xlFree, 1, free_args, NULL);
    return code; }
static void release(struct Work *v) {
    free(v->x); free(v->k); free(v->z); free(v->out); free(v->lane); free(v->indices); free(v->scratch);
}
static XLOPER12 *samples(int32_t code, struct Work *v, size_t n) {
    free(cells); cells = NULL;
    if (code == RM_CONV_OK) {
        if (n > INT32_MAX) { code = RM_CONV_NO_VALUE; }
        else { cells = calloc(n + 1, sizeof *cells); if (cells == NULL) { code = RM_CONV_NO_VALUE; } }
    }
    (void)finish(code, 0);
    if (code == RM_CONV_OK) {
        for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = v->out[i]; }
        result.xltype = xltypeMulti; result.val.array.lparray = cells;
        result.val.array.rows = 1; result.val.array.columns = (int32_t)n;
    }
    release(v); return &result; }
static int32_t linear_size(struct Work *v, size_t nx) {
    size_t ns = 0; size_t oa = 0;
    int32_t code = rm_conv_output_len(nx, v->nk, (int32_t)v->a, &v->no, NULL);
    if (code == 0) { code = rm_conv_fft_scratch_len(nx, v->nk, &ns, NULL); }
    if (code == 0) { code = rm_conv_oa_scratch_len(nx, v->nk, &oa, NULL); }
    if (ns > v->ns) { v->ns = ns; } if (oa > v->ns) { v->ns = oa; }
    return code; }
static int32_t grouped_size(enum Shape shape, struct Work *v) {
    v->indices = calloc(v->nz + 2, sizeof *v->indices);
    if (v->indices == NULL) { return RM_CONV_NO_VALUE; }
    for (size_t i = 0; i < v->nz; ++i) { if (!integer(v->z[i], &v->indices[i])) { return RM_CONV_INVALID_INPUT; } }
    if (shape == AXIS) {
        if (v->nz != 2 || v->b > 1) { return RM_CONV_INVALID_INPUT; }
        int32_t code = linear_size(v, v->indices[v->b]);
        v->nl = v->indices[0] + v->no;
        if (v->no != 0 && v->indices[1 - v->b] > SIZE_MAX / v->no) { return RM_CONV_NO_VALUE; }
        v->no *= v->indices[1 - v->b]; return code;
    }
    size_t total = 0;
    for (size_t i = 0; i < v->nz; ++i) {
        int32_t code = linear_size(v, v->indices[i]);
        if (code != 0) { return code; }
        if (v->no > SIZE_MAX - total) { return RM_CONV_NO_VALUE; } total += v->no;
    }
    v->no = total; return RM_CONV_OK;
}
static int32_t size_work(enum Shape shape, struct Work *v) {
    if (shape == DIRECT || shape == FFT) { return linear_size(v, v->nx); }
    if (shape == AXIS || shape == BATCH) { return grouped_size(shape, v); }
    v->no = v->nx;
    if (shape == STREAM || shape == FIR) {
        if (v->nk == 0) { return RM_CONV_INVALID_INPUT; }
        v->nl = v->nk - 1; v->no += v->nl;
        return shape == STREAM ? rm_conv_stream_scratch_len(v->nk, v->a, &v->ns, NULL) : RM_CONV_OK;
    }
    if (shape == RL) { v->nl = 4 * v->nx; return RM_CONV_OK; }
    if (shape == WIENER || shape == NSR || shape == GCV) { return rm_conv_wiener_scratch_len(v->nx, &v->ns, NULL); }
    return RM_CONV_OK; }
static int32_t prepare(enum Shape shape, struct Work *v, XLOPER12 *x, XLOPER12 *k, XLOPER12 *z, double a, double b, double unused) {
    (void)unused;
    int32_t code = slice(x, &v->x, &v->nx);
    if (code == 0) { code = slice(k, &v->k, &v->nk); }
    if (code == 0 && z != NULL) { code = slice(z, &v->z, &v->nz); }
    if (code == 0 && shape != WIENER && shape != GCV && (!integer(a, &v->a) || !integer(b, &v->b))) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0 && (shape == DIRECT || shape == FFT || shape == AXIS || shape == BATCH) && v->a > 2) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = size_work(shape, v); }
    if (code != 0) { return code; }
    if (v->no > INT32_MAX || v->ns > SIZE_MAX / sizeof *v->scratch || v->nl > SIZE_MAX / sizeof *v->lane) { return RM_CONV_NO_VALUE; }
    v->out = calloc(v->no + 1, sizeof *v->out); v->scratch = calloc(v->ns + 1, sizeof *v->scratch); v->lane = calloc(v->nl + 1, sizeof *v->lane);
    return v->out != NULL && v->scratch != NULL && v->lane != NULL ? RM_CONV_OK : RM_CONV_NO_VALUE;
}
#define LEN2(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double nx, double nk); XLOPER12 *WINAPI xll_##fn(double nx, double nk) { return length2(rm_conv_##fn, nx, nk); }
#define LEN3(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double nx, double nk, double mode); XLOPER12 *WINAPI xll_##fn(double nx, double nk, double mode) { return length3(rm_conv_##fn, nx, nk, mode); }
#define LEN1(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a); XLOPER12 *WINAPI xll_##fn(double a) { size_t value = 0; size_t n = 0; if (!integer(a, &value)) { return finish(RM_CONV_INVALID_INPUT, 0); } int32_t code = rm_conv_##fn(value, &n, NULL); return finish(code, n); }
#define COST(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d); XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d) { size_t va=0; size_t vb=0; size_t vc=0; size_t vd=0; size_t n=0; if (!integer(a,&va) || !integer(b,&vb) || !integer(c,&vc) || !integer(d,&vd) || va > 2 || vd > 1) { return finish(RM_CONV_INVALID_INPUT, 0); } int32_t code = rm_conv_##fn((int32_t)va,vb,vc,(int32_t)vd,&n,NULL); return finish(code,n); }
#define CHOOSE(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d); XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d) { size_t va=0; size_t vb=0; size_t vc=0; size_t vd=0; size_t n=0; if (!integer(a,&va) || !integer(b,&vb) || !integer(c,&vc) || !integer(d,&vd) || vc > 1 || vd > 1) { return finish(RM_CONV_INVALID_INPUT, 0); } int32_t choice=0; int32_t code = rm_conv_##fn(va,vb,(int32_t)vc,(int32_t)vd,&choice,NULL); n=(size_t)choice; return finish(code,n); }
#define CIRC(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(CIRC, &v, x,k,NULL,0,0,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define CIRC2(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, double a, XLOPER12 *k, double b); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, double a, XLOPER12 *k, double b) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(CIRC2, &v, x,k,NULL,a,b,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.a, v.k, v.nk, v.b, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define DIRECT(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(DIRECT, &v, x,k,NULL,a,0,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.k, v.nk, (int32_t)v.a, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define FFT(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(FFT, &v, x,k,NULL,a,0,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.k, v.nk, (int32_t)v.a, v.scratch, v.ns, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define BATCH(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *z, XLOPER12 *k, double a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *z, XLOPER12 *k, double a) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(BATCH, &v, x,k,z,a,0,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.indices, v.nz, v.k, v.nk, (int32_t)v.a, v.scratch, v.ns, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define AXIS(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *z, double b, XLOPER12 *k, double a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *z, double b, XLOPER12 *k, double a) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(AXIS, &v, x,k,z,a,b,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.indices, v.b, v.k, v.nk, (int32_t)v.a, v.scratch, v.ns, v.lane, v.nl, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define STREAM(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(STREAM, &v, x,k,NULL,a,0,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.a, v.scratch, v.ns, v.lane, v.nl, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define FIR(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(FIR, &v, x,k,NULL,0,0,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.lane, v.nl, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define WIENER(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(WIENER, &v, x,k,NULL,a,0,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.k, v.nk, a, v.scratch, v.ns, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define NSR(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, XLOPER12 *z); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, XLOPER12 *z) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(NSR, &v, x,k,z,0,0,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.z, v.nz, v.scratch, v.ns, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#define GCV(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a) { struct Work v = {0}; int32_t code = prepare(GCV, &v, x,k,NULL,a,0,0); double score = 0; if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.k, v.nk, a, v.scratch, v.ns, &score, NULL); } release(&v); (void)finish(code,0); if (code == 0) { result.val.num = score; } return &result; }
#define RL(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *k, double a) { struct Work v = {0}; size_t n = 0; int32_t code = prepare(RL, &v, x,k,NULL,a,0,0); if (code == 0) { code = rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.a, v.lane, v.nl, v.out, v.no, &n, NULL); } return samples(code, &v, n); }
#include "extended.inc"
#include "resample.inc"
#include "peaks.inc"
#define PK_LEN(fn)
#define PK_TWO_RANGES(fn)
#define PK_POLY(fn)
#define PK_ASLS(fn)
#define PK_BLANK(fn)
#define PK_BLANK_U(fn)
#define PK_FIND(fn)
#define PK_AREA(fn)
#define PK_AREA_U(fn)
#define PK_RES(fn)
#define PK_RES_U(fn)
#define PK_NOISE(fn)
#define PK_SNR(fn)
#define PK_SNR_U(fn)
#define RS_UPFIRDN_LEN(fn)
#define RS_UPFIRDN(fn)
#define RS_UPFIRDN_U(fn)
#define RS_RESAMPLE_POLY_LEN(fn)
#define RS_KAISER_FILTER_LEN(fn)
#define RS_KAISER_LOWPASS(fn)
#define RS_RESAMPLE_POLY(fn)
#define RS_RESAMPLE_POLY_U(fn)
#define RS_RESAMPLE_POLY_KAISER(fn)
#define RS_RESAMPLE_FOURIER(fn)
#define RS_RESAMPLE_FOURIER_U(fn)
#define RS_SAVGOL_COEFFS_WORK_LEN(fn)
#define RS_SAVGOL_FILTER_WORK_LEN(fn)
#define RS_SAVGOL_COEFFS(fn)
#define RS_SAVGOL_FILTER(fn)
#define RS_SAVGOL_FILTER_U(fn)
#define RS_GAUSSIAN_KERNEL_LEN(fn)
#define RS_GAUSSIAN_KERNEL(fn)
#define RS_GAUSSIAN_FILTER_1D(fn)
#define RS_GAUSSIAN_FILTER_1D_U(fn)
#define RS_GAUSSIAN_FILTER_2D(fn)
#define RS_GAUSSIAN_FILTER_3D(fn)
#define EXT_CONVOLVE_U(fn)
#define EXT_CORRELATE_U(fn)
#define EXT_FFTCONVOLVE_U(fn)
#define EXT_FFTCORRELATE_U(fn)
#define EXT_OACONVOLVE_U(fn)
#define EXT_OACORRELATE_U(fn)
#define EXT_CIRCULAR_CONVOLVE_U(fn)
#define EXT_CIRCULAR_CORRELATE_U(fn)
#define EXT_WIENER_DECONVOLVE_U(fn)
#define EXT_WIENER_DECONVOLVE_NSR_U(fn)
#define EXT_TIKHONOV_LCURVE_U(fn)
#define EXT_TIKHONOV_LCURVE(fn)
#define EXT_TIKHONOV_GCV_U(fn)
#define EXT_OUTPUT_LEN_3D(fn)
#define EXT_U3_WORK_LEN(fn)
#define EXT_CIRCULAR_CONVOLVE_3D(fn)
#define EXT_CONVOLVE_3D(fn)
#define EXT_CONVOLVE_3D_U(fn)
#define EXT_CONVOLVE_EXACT(fn)
#define VERSION(fn)
#define UDF(fn, id, shape, help) shape(fn)
#include "udf_list.h"
#undef UDF
#undef VERSION
#undef LEN2
#undef LEN3
#undef LEN1
#undef COST
#undef CHOOSE
#undef CIRC
#undef CIRC2
#undef DIRECT
#undef FFT
#undef BATCH
#undef AXIS
#undef STREAM
#undef FIR
#undef WIENER
#undef NSR
#undef GCV
#undef RL
#undef PK_LEN
#undef PK_TWO_RANGES
#undef PK_POLY
#undef PK_ASLS
#undef PK_BLANK
#undef PK_BLANK_U
#undef PK_FIND
#undef PK_AREA
#undef PK_AREA_U
#undef PK_RES
#undef PK_RES_U
#undef PK_NOISE
#undef PK_SNR
#undef PK_SNR_U
#undef RS_UPFIRDN_LEN
#undef RS_UPFIRDN
#undef RS_UPFIRDN_U
#undef RS_RESAMPLE_POLY_LEN
#undef RS_KAISER_FILTER_LEN
#undef RS_KAISER_LOWPASS
#undef RS_RESAMPLE_POLY
#undef RS_RESAMPLE_POLY_U
#undef RS_RESAMPLE_POLY_KAISER
#undef RS_RESAMPLE_FOURIER
#undef RS_RESAMPLE_FOURIER_U
#undef RS_SAVGOL_COEFFS_WORK_LEN
#undef RS_SAVGOL_FILTER_WORK_LEN
#undef RS_SAVGOL_COEFFS
#undef RS_SAVGOL_FILTER
#undef RS_SAVGOL_FILTER_U
#undef RS_GAUSSIAN_KERNEL_LEN
#undef RS_GAUSSIAN_KERNEL
#undef RS_GAUSSIAN_FILTER_1D
#undef RS_GAUSSIAN_FILTER_1D_U
#undef RS_GAUSSIAN_FILTER_2D
#undef RS_GAUSSIAN_FILTER_3D
#undef EXT_CONVOLVE_U
#undef EXT_CORRELATE_U
#undef EXT_FFTCONVOLVE_U
#undef EXT_FFTCORRELATE_U
#undef EXT_OACONVOLVE_U
#undef EXT_OACORRELATE_U
#undef EXT_CIRCULAR_CONVOLVE_U
#undef EXT_CIRCULAR_CORRELATE_U
#undef EXT_WIENER_DECONVOLVE_U
#undef EXT_WIENER_DECONVOLVE_NSR_U
#undef EXT_TIKHONOV_LCURVE_U
#undef EXT_TIKHONOV_LCURVE
#undef EXT_TIKHONOV_GCV_U
#undef EXT_OUTPUT_LEN_3D
#undef EXT_U3_WORK_LEN
#undef EXT_CIRCULAR_CONVOLVE_3D
#undef EXT_CONVOLVE_3D
#undef EXT_CONVOLVE_3D_U
#undef EXT_CONVOLVE_EXACT
struct Row { const char *procedure; const char *types; const char *name; const char *arguments; const char *help; int count; };
static const struct Row rows[] = {
#define VERSION "Q$"
#define ARGS_VERSION ""
#define LEN2 "QBB$"
#define LEN3 "QBBB$"
#define ARGS_LEN2 "nx,nk"
#define ARGS_LEN3 "nx,nk,mode"
#define LEN1 "QB$"
#define ARGS_LEN1 "ny"
#define COST "QBBBB$"
#define ARGS_COST "method,nx,nk,complex"
#define CHOOSE "QBBBB$"
#define ARGS_CHOOSE "nx,nk,complex,finite"
#define CIRC "QQQ$"
#define ARGS_CIRC "x,k"
#define CIRC2 "QQBQB$"
#define ARGS_CIRC2 "x,rows,k,k_rows"
#define DIRECT "QQQB$"
#define ARGS_DIRECT "x,k,mode"
#define FFT "QQQB$"
#define ARGS_FFT "x,k,mode"
#define BATCH "QQQQB$"
#define ARGS_BATCH "x,lens,k,mode"
#define AXIS "QQQBQB$"
#define ARGS_AXIS "x,shape,axis,k,mode"
#define STREAM "QQQB$"
#define ARGS_STREAM "x,k,block"
#define FIR "QQQ$"
#define ARGS_FIR "x,k"
#define WIENER "QQQB$"
#define ARGS_WIENER "y,k,snr"
#define NSR "QQQQ$"
#define ARGS_NSR "y,k,nsr"
#define GCV "QQQB$"
#define ARGS_GCV "y,k,lambda"
#define RL "QQQB$"
#define ARGS_RL "y,k,iterations"
#define EXT_CONVOLVE_U "QQQQQB$"
#define ARGS_EXT_CONVOLVE_U "x,k,std_dev,std_dev_k,mode"
#define EXT_CORRELATE_U "QQQQQB$"
#define ARGS_EXT_CORRELATE_U "x,k,std_dev,std_dev_k,mode"
#define EXT_FFTCONVOLVE_U "QQQQQB$"
#define ARGS_EXT_FFTCONVOLVE_U "x,k,std_dev,std_dev_k,mode"
#define EXT_FFTCORRELATE_U "QQQQQB$"
#define ARGS_EXT_FFTCORRELATE_U "x,k,std_dev,std_dev_k,mode"
#define EXT_OACONVOLVE_U "QQQQQB$"
#define ARGS_EXT_OACONVOLVE_U "x,k,std_dev,std_dev_k,mode"
#define EXT_OACORRELATE_U "QQQQQB$"
#define ARGS_EXT_OACORRELATE_U "x,k,std_dev,std_dev_k,mode"
#define EXT_CIRCULAR_CONVOLVE_U "QQQQQ$"
#define ARGS_EXT_CIRCULAR_CONVOLVE_U "x,k,std_dev,std_dev_k"
#define EXT_CIRCULAR_CORRELATE_U "QQQQQ$"
#define ARGS_EXT_CIRCULAR_CORRELATE_U "x,k,std_dev,std_dev_k"
#define EXT_WIENER_DECONVOLVE_U "QQQBQ$"
#define ARGS_EXT_WIENER_DECONVOLVE_U "y,k,snr,std_dev"
#define EXT_WIENER_DECONVOLVE_NSR_U "QQQQQ$"
#define ARGS_EXT_WIENER_DECONVOLVE_NSR_U "y,k,nsr,std_dev"
#define EXT_TIKHONOV_LCURVE_U "QQQQ$"
#define ARGS_EXT_TIKHONOV_LCURVE_U "y,k,std_dev"
#define EXT_TIKHONOV_LCURVE "QQQ$"
#define ARGS_EXT_TIKHONOV_LCURVE "y,k"
#define EXT_TIKHONOV_GCV_U "QQQBQ$"
#define ARGS_EXT_TIKHONOV_GCV_U "y,k,lambda,std_dev"
#define EXT_OUTPUT_LEN_3D "QQQB$"
#define ARGS_EXT_OUTPUT_LEN_3D "shape,k_shape,mode"
#define EXT_U3_WORK_LEN "QQQB$"
#define ARGS_EXT_U3_WORK_LEN "shape,k_shape,mode"
#define EXT_CIRCULAR_CONVOLVE_3D "QQQQQ$"
#define ARGS_EXT_CIRCULAR_CONVOLVE_3D "x,shape,k,k_shape"
#define EXT_CONVOLVE_3D "QQQQQB$"
#define ARGS_EXT_CONVOLVE_3D "x,shape,k,k_shape,mode"
#define EXT_CONVOLVE_3D_U "QQQQQQQB$"
#define ARGS_EXT_CONVOLVE_3D_U "x,shape,k,k_shape,std_dev,std_dev_k,mode"
#define EXT_CONVOLVE_EXACT "QQQ$"
#define ARGS_EXT_CONVOLVE_EXACT "x,k"
#define RS_UPFIRDN_LEN "QBBBB$"
#define ARGS_RS_UPFIRDN_LEN "nx,nh,up,down"
#define RS_UPFIRDN "QQQBB$"
#define ARGS_RS_UPFIRDN "x,h,up,down"
#define RS_UPFIRDN_U "QQQBBQ$"
#define ARGS_RS_UPFIRDN_U "x,h,up,down,std_dev"
#define RS_RESAMPLE_POLY_LEN "QBBB$"
#define ARGS_RS_RESAMPLE_POLY_LEN "nx,up,down"
#define RS_KAISER_FILTER_LEN "QBBB$"
#define ARGS_RS_KAISER_FILTER_LEN "up,down,half_width"
#define RS_KAISER_LOWPASS "QBBBB$"
#define ARGS_RS_KAISER_LOWPASS "up,down,half_width,beta"
#define RS_RESAMPLE_POLY "QQBBQ$"
#define ARGS_RS_RESAMPLE_POLY "x,up,down,h"
#define RS_RESAMPLE_POLY_U "QQBBQQ$"
#define ARGS_RS_RESAMPLE_POLY_U "x,up,down,h,std_dev"
#define RS_RESAMPLE_POLY_KAISER "QQBBBB$"
#define ARGS_RS_RESAMPLE_POLY_KAISER "x,up,down,half_width,beta"
#define RS_RESAMPLE_FOURIER "QQB$"
#define ARGS_RS_RESAMPLE_FOURIER "x,nout"
#define RS_RESAMPLE_FOURIER_U "QQBQ$"
#define ARGS_RS_RESAMPLE_FOURIER_U "x,nout,std_dev"
#define RS_SAVGOL_COEFFS_WORK_LEN "QBB$"
#define ARGS_RS_SAVGOL_COEFFS_WORK_LEN "window,degree"
#define RS_SAVGOL_FILTER_WORK_LEN "QBB$"
#define ARGS_RS_SAVGOL_FILTER_WORK_LEN "window,degree"
#define RS_SAVGOL_COEFFS "QBBBB$"
#define ARGS_RS_SAVGOL_COEFFS "window,degree,deriv,delta"
#define RS_SAVGOL_FILTER "QQBBBBBB$"
#define ARGS_RS_SAVGOL_FILTER "x,window,degree,deriv,delta,edge,cval"
#define RS_SAVGOL_FILTER_U "QQBBBBBBQ$"
#define ARGS_RS_SAVGOL_FILTER_U "x,window,degree,deriv,delta,edge,cval,std_dev"
#define RS_GAUSSIAN_KERNEL_LEN "QBB$"
#define ARGS_RS_GAUSSIAN_KERNEL_LEN "sigma,truncate"
#define RS_GAUSSIAN_KERNEL "QBBB$"
#define ARGS_RS_GAUSSIAN_KERNEL "sigma,order,truncate"
#define RS_GAUSSIAN_FILTER_1D "QQBBBBB$"
#define ARGS_RS_GAUSSIAN_FILTER_1D "x,sigma,order,truncate,edge,cval"
#define RS_GAUSSIAN_FILTER_1D_U "QQBBBBBQ$"
#define ARGS_RS_GAUSSIAN_FILTER_1D_U "x,sigma,order,truncate,edge,cval,std_dev"
#define RS_GAUSSIAN_FILTER_2D "QQQQBBB$"
#define ARGS_RS_GAUSSIAN_FILTER_2D "x,shape,sigma,order,truncate,edge,cval"
#define RS_GAUSSIAN_FILTER_3D "QQQQBBB$"
#define ARGS_RS_GAUSSIAN_FILTER_3D "x,shape,sigma,order,truncate,edge,cval"
#define PK_LEN "QB$"
#define ARGS_PK_LEN "n"
#define PK_TWO_RANGES "QQQQQ$"
#define ARGS_PK_TWO_RANGES "x,y,left,right"
#define PK_POLY "QQQBB$"
#define ARGS_PK_POLY "x,y,degree,clips"
#define PK_ASLS "QQBBBB$"
#define ARGS_PK_ASLS "y,lambda,weight,max_iter,tol"
#define PK_BLANK "QQQB$"
#define ARGS_PK_BLANK "y,blank,scale"
#define PK_BLANK_U "QQQBQQ$"
#define ARGS_PK_BLANK_U "y,blank,scale,std_y,std_blank"
#define PK_FIND "QQQQ$"
#define ARGS_PK_FIND "x,y,limits"
#define PK_AREA "QQQBB$"
#define ARGS_PK_AREA "x,y,lo,hi"
#define PK_AREA_U "QQQQBB$"
#define ARGS_PK_AREA_U "x,y,std_y,lo,hi"
#define PK_RES "QQQ$"
#define ARGS_PK_RES "peak_a,peak_b"
#define PK_RES_U "QQQQQ$"
#define ARGS_PK_RES_U "peak_a,peak_b,std_position,std_width"
#define PK_NOISE "QQ$"
#define ARGS_PK_NOISE "y"
#define PK_SNR "QQB$"
#define ARGS_PK_SNR "peak,noise"
#define PK_SNR_U "QQBBB$"
#define ARGS_PK_SNR_U "peak,noise,std_prominence,std_noise"
#define UDF(fn, id, shape, help) {"xll_" #fn, shape, "CONV." #id, ARGS_##shape, help, sizeof(shape) - 3},
#include "udf_list.h"
#undef UDF
#undef LEN2
#undef LEN3
};
static XLOPER12 registrations[sizeof rows / sizeof rows[0]];
static void text(XLOPER12 *value, XCHAR buffer[256], const char *ascii) {
    size_t n = strlen(ascii);
    if (n > 255) { n = 255; }
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)ascii[i]; }
    buffer[0] = (XCHAR)n; value->xltype = xltypeStr; value->val.str = buffer;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_version(void);
XLOPER12 *WINAPI xll_version(void) {
    static _Thread_local XCHAR version[256];
    text(&result, version, rm_conv_version()); return &result;
}
int WINAPI xlAutoClose(void) {
    while (registered > 0) {
        --registered;
        XLOPER12 *args[] = {&registrations[registered]}; XLOPER12 ignored = {0};
        (void)excel(xlfUnregister, 1, args, &ignored);
    }
    return 1;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&excel, (const void *)&address, sizeof excel);
    if (excel == NULL) { return 0; }
    if (registered != 0) { return 1; }
    XLOPER12 module = {0};
    if (excel(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        const struct Row *row = &rows[i]; XLOPER12 operands[32] = {0};
        XLOPER12 *args[32]; XCHAR strings[32][256];
        for (size_t j = 0; j < 32; ++j) { args[j] = &operands[j]; text(args[j], strings[j], ""); }
        *args[0] = module;
        text(args[1], strings[1], row->procedure); text(args[2], strings[2], row->types);
        text(args[3], strings[3], row->name); text(args[4], strings[4], row->arguments);
        args[5]->xltype = xltypeNum; args[5]->val.num = 1;
        text(args[6], strings[6], "ricemath conv"); text(args[9], strings[9], row->help);
        for (int j = 0; j < row->count; ++j) { text(args[10 + j], strings[10 + j], "Samples, sample counts, or unitless codes and ratios; see function help."); }
        if (registered >= sizeof registrations / sizeof registrations[0] ||
            excel(xlfRegister, 10 + row->count, args, &registrations[registered]) != xlretSuccess ||
            registrations[registered].xltype != xltypeNum) { ok = 0; break; }
        ++registered;
    }
    XLOPER12 *free_args[] = {&module}; (void)excel(xlFree, 1, free_args, NULL);
    if (!ok) { (void)xlAutoClose(); }
    return ok;
}
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return finish(RM_CONV_UNKNOWN_ERROR, 0); }
    text(&result, name, "ricemath conv"); return &result;
}
