/* Expanded C API adapters. Copyright (c) 2026 Kevin J. Rice */
#include <inttypes.h>
#include <stdio.h>
#include <errno.h>
struct Extra {
    struct Work v;
    double *sd, *sk, *deviation, *work, *shape, *k_shape;
    size_t nd, nsk, nshape, nkshape, nwork;
    size_t dimensions[3], kernel_dimensions[3];
    double lambda, score, score_std;
};
static void extra_free(struct Extra *e) {
    free(e->sd); free(e->sk); free(e->deviation); free(e->work);
    free(e->shape); free(e->k_shape);
}
static int32_t extra_shapes(struct Extra *e) {
    if (e->nshape != 3 || e->nkshape != 3) { return RM_CONV_INVALID_INPUT; }
    for (size_t i = 0; i < 3; ++i) {
        if (!integer(e->shape[i], &e->dimensions[i]) ||
            !integer(e->k_shape[i], &e->kernel_dimensions[i])) { return RM_CONV_INVALID_INPUT; }
    }
    return RM_CONV_OK;
}
static int32_t extra_buffers(struct Extra *e) {
    if (e->v.no > INT32_MAX || e->v.nx > SIZE_MAX / 4 - e->v.nk) { return RM_CONV_NO_VALUE; }
    e->nwork = 2 * (e->v.nx + e->v.nk) + e->v.no;
    e->work = calloc(e->nwork + 1, sizeof *e->work);
    e->deviation = calloc(e->v.no + 1, sizeof *e->deviation);
    return e->work != NULL && e->deviation != NULL ? RM_CONV_OK : RM_CONV_NO_VALUE;
}
static XLOPER12 *extra_result(int32_t code, struct Extra *e, size_t n, int uncertain, int curve) {
    size_t rows_count = uncertain ? 2 : 1;
    if (curve) { ++rows_count; }
    free(cells); cells = NULL;
    if (code == 0) {
        if (n > INT32_MAX || n > SIZE_MAX / rows_count / sizeof *cells) { code = RM_CONV_NO_VALUE; }
        else { cells = calloc(n * rows_count + 1, sizeof *cells); if (cells == NULL) { code = RM_CONV_NO_VALUE; } }
    }
    (void)finish(code, 0);
    if (code == 0) {
        for (size_t i = 0; i < n; ++i) {
            cells[i].xltype = xltypeNum; cells[i].val.num = e->v.out[i];
            if (uncertain) { cells[n + i].xltype = xltypeNum; cells[n + i].val.num = e->deviation[i]; }
            if (curve) { cells[(rows_count - 1) * n + i].xltype = xltypeNum; cells[(rows_count - 1) * n + i].val.num = e->lambda; }
        }
        result.xltype = xltypeMulti; result.val.array.rows = (int32_t)rows_count;
        result.val.array.columns = (int32_t)n; result.val.array.lparray = cells;
    }
    extra_free(e); release(&e->v); return &result;
}
static int32_t exact_input(XLOPER12 *arg, int64_t **out, size_t *count) {
    XLOPER12 multi = {0}; XLOPER12 target = {.xltype = xltypeInt}; target.val.w = xltypeMulti;
    XLOPER12 *args[] = {arg, &target};
    if (arg == NULL || excel == NULL || excel(xlCoerce, 2, args, &multi) != xlretSuccess) { return RM_CONV_INVALID_INPUT; }
    int32_t code = RM_CONV_INVALID_INPUT;
    if ((multi.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && multi.val.array.rows >= 0 && multi.val.array.columns >= 0) {
        *count = (size_t)multi.val.array.rows * (size_t)multi.val.array.columns;
        *out = calloc(*count + 1, sizeof **out);
        if (*out != NULL && (*count == 0 || multi.val.array.lparray != NULL)) {
            code = RM_CONV_OK;
            for (size_t i = 0; i < *count; ++i) {
                const XLOPER12 *cell = multi.val.array.lparray + i;
                if (cell->xltype == xltypeNum && cell->val.num >= -0x1fffffffffffffp0 && cell->val.num <= 0x1fffffffffffffp0 && trunc(cell->val.num) == cell->val.num) {
                    (*out)[i] = (int64_t)cell->val.num;
                } else if (cell->xltype == xltypeStr && cell->val.str != NULL && cell->val.str[0] > 0 && cell->val.str[0] <= 20) {
                    char text_value[21] = {0};
                    for (size_t j = 0; j < cell->val.str[0]; ++j) {
                        XCHAR c = cell->val.str[j + 1];
                        if (!((c >= '0' && c <= '9') || (j == 0 && c == '-'))) { code = RM_CONV_INVALID_INPUT; break; }
                        text_value[j] = (char)c;
                    }
                    char *end = NULL; errno = 0;
                    (*out)[i] = strtoll(text_value, &end, 10);
                    if (errno == ERANGE || end == text_value || *end != '\0') { code = RM_CONV_INVALID_INPUT; }
                } else { code = RM_CONV_INVALID_INPUT; }
                if (code != 0) { break; }
            }
        }
    }
    XLOPER12 *free_args[] = {&multi}; (void)excel(xlFree, 1, free_args, NULL);
    return code;
}
static _Thread_local XCHAR *limb_text;
static XLOPER12 *exact_result(int32_t code, const uint64_t *lo, const int64_t *hi, size_t n) {
    free(cells); cells = NULL; free(limb_text); limb_text = NULL;
    if (code == 0) {
        if (n > INT32_MAX) { code = RM_CONV_NO_VALUE; }
        else {
            cells = calloc(2 * n + 1, sizeof *cells);
            limb_text = calloc(44 * n + 1, sizeof *limb_text);
            if (cells == NULL || limb_text == NULL) { code = RM_CONV_NO_VALUE; }
        }
    }
    (void)finish(code, 0);
    if (code != 0) { return &result; }
    for (size_t i = 0; i < 2 * n; ++i) {
        char digits[22];
        int length = i < n ? snprintf(digits, sizeof digits, "%" PRId64, hi[i]) : snprintf(digits, sizeof digits, "%" PRIu64, lo[i - n]);
        if (length < 0 || length > 20) { return finish(RM_CONV_NO_VALUE, 0); }
        XCHAR *text_value = limb_text + i * 22;
        text_value[0] = (XCHAR)length;
        for (int j = 0; j < length; ++j) { text_value[j + 1] = (unsigned char)digits[j]; }
        cells[i].xltype = xltypeStr; cells[i].val.str = text_value;
    }
    result.xltype = xltypeMulti; result.val.array.rows = 2; result.val.array.columns = (int32_t)n; result.val.array.lparray = cells;
    return &result;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_convolve_exact(XLOPER12 *x, XLOPER12 *k);
XLOPER12 *WINAPI xll_convolve_exact(XLOPER12 *x, XLOPER12 *k) {
    int64_t *signal = NULL, *kernel = NULL, *hi = NULL; uint64_t *lo = NULL, *scratch = NULL;
    size_t nx = 0, nk = 0, ns = 0, nout = 0, written = 0;
    int32_t code = exact_input(x, &signal, &nx);
    if (code == 0) { code = exact_input(k, &kernel, &nk); }
    if (code == 0) { code = rm_conv_output_len(nx, nk, 0, &nout, NULL); }
    if (code == 0) { code = rm_conv_exact_scratch_len(nx, nk, &ns, NULL); }
    if (code == 0 && nout > INT32_MAX) { code = RM_CONV_NO_VALUE; }
    if (code == 0) {
        hi = calloc(nout + 1, sizeof *hi); lo = calloc(nout + 1, sizeof *lo); scratch = calloc(ns + 1, sizeof *scratch);
        if (hi == NULL || lo == NULL || scratch == NULL) { code = RM_CONV_NO_VALUE; }
    }
    if (code == 0) { code = rm_conv_convolve_exact(signal, nx, kernel, nk, scratch, ns, lo, hi, nout, &written, NULL); }
    XLOPER12 *out = exact_result(code, lo, hi, written);
    free(signal); free(kernel); free(hi); free(lo); free(scratch); return out;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_convolve_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode);
XLOPER12 *WINAPI xll_convolve_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = slice(std_dev_k, &e.sk, &e.nsk); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = size_work(DIRECT, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_convolve_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.sd, e.nd, e.sk, e.nsk, (int32_t)e.v.a, e.deviation, e.v.no, e.work, e.nwork, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_correlate_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode);
XLOPER12 *WINAPI xll_correlate_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = slice(std_dev_k, &e.sk, &e.nsk); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = size_work(DIRECT, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_correlate_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.sd, e.nd, e.sk, e.nsk, (int32_t)e.v.a, e.deviation, e.v.no, e.work, e.nwork, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_fftconvolve_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode);
XLOPER12 *WINAPI xll_fftconvolve_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = slice(std_dev_k, &e.sk, &e.nsk); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = size_work(DIRECT, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_fftconvolve_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.sd, e.nd, e.sk, e.nsk, (int32_t)e.v.a, e.deviation, e.v.no, e.work, e.nwork, e.v.scratch, e.v.ns, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_fftcorrelate_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode);
XLOPER12 *WINAPI xll_fftcorrelate_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = slice(std_dev_k, &e.sk, &e.nsk); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = size_work(DIRECT, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_fftcorrelate_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.sd, e.nd, e.sk, e.nsk, (int32_t)e.v.a, e.deviation, e.v.no, e.work, e.nwork, e.v.scratch, e.v.ns, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_oaconvolve_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode);
XLOPER12 *WINAPI xll_oaconvolve_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = slice(std_dev_k, &e.sk, &e.nsk); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = size_work(DIRECT, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_oaconvolve_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.sd, e.nd, e.sk, e.nsk, (int32_t)e.v.a, e.deviation, e.v.no, e.work, e.nwork, e.v.scratch, e.v.ns, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_oacorrelate_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode);
XLOPER12 *WINAPI xll_oacorrelate_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = slice(std_dev_k, &e.sk, &e.nsk); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = size_work(DIRECT, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_oacorrelate_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.sd, e.nd, e.sk, e.nsk, (int32_t)e.v.a, e.deviation, e.v.no, e.work, e.nwork, e.v.scratch, e.v.ns, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_circular_convolve_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k);
XLOPER12 *WINAPI xll_circular_convolve_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = slice(std_dev_k, &e.sk, &e.nsk); }
    if (code == 0) { code = size_work(CIRC, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_circular_convolve_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.sd, e.nd, e.sk, e.nsk, e.deviation, e.v.no, e.work, e.nwork, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_circular_correlate_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k);
XLOPER12 *WINAPI xll_circular_correlate_u(XLOPER12 *x, XLOPER12 *k, XLOPER12 *std_dev, XLOPER12 *std_dev_k) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = slice(std_dev_k, &e.sk, &e.nsk); }
    if (code == 0) { code = size_work(CIRC, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_circular_correlate_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.sd, e.nd, e.sk, e.nsk, e.deviation, e.v.no, e.work, e.nwork, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_wiener_deconvolve_u(XLOPER12 *y, XLOPER12 *k, double snr, XLOPER12 *std_dev);
XLOPER12 *WINAPI xll_wiener_deconvolve_u(XLOPER12 *y, XLOPER12 *k, double snr, XLOPER12 *std_dev) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(y, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = size_work(WIENER, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_wiener_deconvolve_u(e.v.x, e.v.nx, e.v.k, e.v.nk, snr, e.sd, e.nd, e.deviation, e.v.no, e.work, e.nwork, e.v.scratch, e.v.ns, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_wiener_deconvolve_nsr_u(XLOPER12 *y, XLOPER12 *k, XLOPER12 *nsr, XLOPER12 *std_dev);
XLOPER12 *WINAPI xll_wiener_deconvolve_nsr_u(XLOPER12 *y, XLOPER12 *k, XLOPER12 *nsr, XLOPER12 *std_dev) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(y, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(nsr, &e.v.z, &e.v.nz); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = size_work(WIENER, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_wiener_deconvolve_nsr_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.v.z, e.v.nz, e.sd, e.nd, e.deviation, e.v.no, e.work, e.nwork, e.v.scratch, e.v.ns, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_tikhonov_lcurve_u(XLOPER12 *y, XLOPER12 *k, XLOPER12 *std_dev);
XLOPER12 *WINAPI xll_tikhonov_lcurve_u(XLOPER12 *y, XLOPER12 *k, XLOPER12 *std_dev) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(y, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = size_work(WIENER, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_tikhonov_lcurve_u(e.v.x, e.v.nx, e.v.k, e.v.nk, e.sd, e.nd, e.deviation, e.v.no, e.work, e.nwork, e.v.scratch, e.v.ns, e.v.out, e.v.no, &e.lambda, NULL); }
    if (code == 0) { n = e.v.no; }
    return extra_result(code, &e, n, 1, 1);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_tikhonov_lcurve(XLOPER12 *y, XLOPER12 *k);
XLOPER12 *WINAPI xll_tikhonov_lcurve(XLOPER12 *y, XLOPER12 *k) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(y, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = size_work(WIENER, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_tikhonov_lcurve(e.v.x, e.v.nx, e.v.k, e.v.nk, e.v.scratch, e.v.ns, e.v.out, e.v.no, &e.lambda, NULL); }
    if (code == 0) { n = e.v.no; }
    return extra_result(code, &e, n, 0, 1);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_tikhonov_gcv_u(XLOPER12 *y, XLOPER12 *k, double lambda, XLOPER12 *std_dev);
XLOPER12 *WINAPI xll_tikhonov_gcv_u(XLOPER12 *y, XLOPER12 *k, double lambda, XLOPER12 *std_dev) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(y, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = size_work(WIENER, &e.v); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_tikhonov_gcv_u(e.v.x, e.v.nx, e.v.k, e.v.nk, lambda, e.sd, e.nd, e.work, e.nwork, e.v.scratch, e.v.ns, &e.score, &e.score_std, NULL); }
    if (code == 0) { n = 1; e.v.out[0] = e.score; e.deviation[0] = e.score_std; }
    return extra_result(code, &e, n, 1, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_output_len_3d(XLOPER12 *shape, XLOPER12 *k_shape, double mode);
XLOPER12 *WINAPI xll_output_len_3d(XLOPER12 *shape, XLOPER12 *k_shape, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(shape, &e.shape, &e.nshape); }
    if (code == 0) { code = slice(k_shape, &e.k_shape, &e.nkshape); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = extra_shapes(&e); }
    if (code == 0) { code = rm_conv_output_len_3d(e.dimensions, e.kernel_dimensions, (int32_t)e.v.a, &n, NULL); }
    extra_free(&e); release(&e.v); return finish(code, n);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_u3_work_len(XLOPER12 *shape, XLOPER12 *k_shape, double mode);
XLOPER12 *WINAPI xll_u3_work_len(XLOPER12 *shape, XLOPER12 *k_shape, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(shape, &e.shape, &e.nshape); }
    if (code == 0) { code = slice(k_shape, &e.k_shape, &e.nkshape); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = extra_shapes(&e); }
    if (code == 0) { code = rm_conv_u3_work_len(e.dimensions, e.kernel_dimensions, (int32_t)e.v.a, &n, NULL); }
    extra_free(&e); release(&e.v); return finish(code, n);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_circular_convolve_3d(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *k, XLOPER12 *k_shape);
XLOPER12 *WINAPI xll_circular_convolve_3d(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *k, XLOPER12 *k_shape) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(shape, &e.shape, &e.nshape); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(k_shape, &e.k_shape, &e.nkshape); }
    if (code == 0) { code = extra_shapes(&e); }
    e.v.no = e.v.nx;
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_circular_convolve_3d(e.v.x, e.v.nx, e.dimensions, e.v.k, e.v.nk, e.kernel_dimensions, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 0, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_convolve_3d(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *k, XLOPER12 *k_shape, double mode);
XLOPER12 *WINAPI xll_convolve_3d(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *k, XLOPER12 *k_shape, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(shape, &e.shape, &e.nshape); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(k_shape, &e.k_shape, &e.nkshape); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = extra_shapes(&e); }
    if (code == 0) { code = rm_conv_output_len_3d(e.dimensions, e.kernel_dimensions, (int32_t)e.v.a, &e.v.no, NULL); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_convolve_3d(e.v.x, e.v.nx, e.dimensions, e.v.k, e.v.nk, e.kernel_dimensions, (int32_t)e.v.a, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 0, 0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_convolve_3d_u(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *k, XLOPER12 *k_shape, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode);
XLOPER12 *WINAPI xll_convolve_3d_u(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *k, XLOPER12 *k_shape, XLOPER12 *std_dev, XLOPER12 *std_dev_k, double mode) {
    struct Extra e = {0}; size_t n = 0; int32_t code = RM_CONV_OK;
    if (code == 0) { code = slice(x, &e.v.x, &e.v.nx); }
    if (code == 0) { code = slice(shape, &e.shape, &e.nshape); }
    if (code == 0) { code = slice(k, &e.v.k, &e.v.nk); }
    if (code == 0) { code = slice(k_shape, &e.k_shape, &e.nkshape); }
    if (code == 0) { code = slice(std_dev, &e.sd, &e.nd); }
    if (code == 0) { code = slice(std_dev_k, &e.sk, &e.nsk); }
    if (code == 0 && (!integer(mode, &e.v.a) || e.v.a > 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = extra_shapes(&e); }
    if (code == 0) { code = rm_conv_output_len_3d(e.dimensions, e.kernel_dimensions, (int32_t)e.v.a, &e.v.no, NULL); }
    if (code == 0) { code = extra_buffers(&e); }
    if (code == 0) { e.v.out = calloc(e.v.no + 1, sizeof *e.v.out); e.v.scratch = calloc(e.v.ns + 1, sizeof *e.v.scratch); if (e.v.out == NULL || e.v.scratch == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_convolve_3d_u(e.v.x, e.v.nx, e.dimensions, e.v.k, e.v.nk, e.kernel_dimensions, e.sd, e.nd, e.sk, e.nsk, (int32_t)e.v.a, e.deviation, e.v.no, e.work, e.nwork, e.v.out, e.v.no, &n, NULL); }
    return extra_result(code, &e, n, 1, 0);
}
