/* C99 smoke test for the ricemath-conv C library: layouts, values, full error codes, detail. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_conv.h"

#define NX 4u
#define NK 2u
#define NOUT 32u
#define NSCR 256u

static int g_checks = 0;
static int g_failed = 0;

static const double g_xd[NX] = {1.0, 2.0, 3.0, 4.0};
static const double g_kd[NK] = {1.0, 2.0};
static const size_t g_lens[2] = {2u, 2u};
static const size_t g_shape[2] = {2u, 2u};

static double g_x[NX];
static double g_k[NK];
static double g_out[NOUT];
static double g_lane[16];
static double g_hist[4];
static RmConvComplex g_scr[NSCR];

/* One macro writes every check: it counts, and a failure prints one line naming the check. */
#define CHECK(name, cond)                                          \
    do {                                                           \
        g_checks++;                                                \
        if (!(cond)) {                                             \
            g_failed = 1;                                          \
            printf("FAIL %s (line %d)\n", (name), __LINE__);       \
        }                                                          \
    } while (0)

static void check_err(const char *name, int32_t code, const RmConvErrorDetail *d, int32_t want,
                      const char *field, const char *reason, uint32_t set)
{
    int ok = code == want && d->code == want && strcmp(d->field, field) == 0 &&
             strcmp(d->reason, reason) == 0 && d->set == set;
    g_checks++;
    if (!ok) {
        g_failed = 1;
        printf("FAIL %s: code %d detail %d field '%s' reason '%s' set %u\n", name, (int)code,
               (int)d->code, d->field, d->reason, (unsigned)d->set);
    }
}

#define ERR(label, call, want, field, reason, set)        \
    do {                                                  \
        memset(&d, 0, sizeof d);                          \
        n = 73u;                                          \
        check_err(label, (call), &d, want, field, reason, set); \
        CHECK(label " writes nothing", n == 73u);         \
    } while (0)

/* Reference values by the definitions, computed in the program. */
static void ref_conv(double *out, int reverse)
{
    size_t i;
    size_t j;
    for (i = 0; i < NX + NK - 1u; i++) {
        out[i] = 0.0;
    }
    for (i = 0; i < NX; i++) {
        for (j = 0; j < NK; j++) {
            size_t kj = reverse ? NK - 1u - j : j;
            out[i + j] += g_xd[i] * g_kd[kj];
        }
    }
}

static void ref_circular(double *out, int correlate)
{
    size_t i;
    size_t j;
    for (i = 0; i < NX; i++) {
        out[i] = 0.0;
        for (j = 0; j < NK; j++) {
            size_t at = correlate ? (i + j) % NX : (i + NX - j) % NX;
            out[i] += g_xd[at] * g_kd[j];
        }
    }
}

#define NEAR(S, T)                                                                      \
    static int near_##S(const T *a, const double *b, size_t count, double tol)          \
    {                                                                                   \
        size_t i;                                                                       \
        for (i = 0; i < count; i++) {                                                   \
            if (fabs((double)a[i] - b[i]) > tol) {                                      \
                return 0;                                                               \
            }                                                                           \
        }                                                                               \
        return 1;                                                                       \
    }

#define LAYOUT(CX, CT)                                                                  \
    CHECK(#CX " size", sizeof(CX) == 2u * sizeof(CT));                                  \
    CHECK(#CX " re offset", offsetof(CX, re) == 0u);                                    \
    CHECK(#CX " im offset", offsetof(CX, im) == sizeof(CT))

/* One macro writes the checks of both types: S is the type tag, SX the function suffix. */
#define SMOKE(S, T, CX, SX, TOL)                                                        \
    NEAR(S, T)                                                                          \
    static void run_##S(void)                                                           \
    {                                                                                   \
        T x[NX];                                                                        \
        T k[NK];                                                                        \
        T out[NOUT];                                                                    \
        T lane[16];                                                                     \
        T hist[4];                                                                      \
        T gcv = 0;                                                                      \
        CX scr[NSCR];                                                                   \
        RmConvErrorDetail d;                                                            \
        double ref[8];                                                                  \
        size_t n = 0;                                                                   \
        size_t w = 0;                                                                   \
        size_t i;                                                                       \
        int32_t m = -1;                                                                 \
        for (i = 0; i < NX; i++) {                                                      \
            x[i] = (T)g_xd[i];                                                          \
        }                                                                               \
        for (i = 0; i < NK; i++) {                                                      \
            k[i] = (T)g_kd[i];                                                          \
        }                                                                               \
        memset(scr, 0, sizeof scr);                                                     \
        memset(out, 0, sizeof out);                                                     \
        memset(hist, 0, sizeof hist);                                                   \
        memset(lane, 0, sizeof lane);                                                   \
        LAYOUT(CX, T);                                                                  \
        RUN(#S " output_len", rm_conv_output_len##SX(NX, NK, 0, &n, &d));               \
        CHECK(#S " output_len value", n == NX + NK - 1u);                               \
        RUN(#S " fft_len", rm_conv_fft_len##SX(NX, NK, &n, &d));                        \
        CHECK(#S " fft_len covers full", n >= NX + NK - 1u);                            \
        RUN(#S " fft_scratch_len", rm_conv_fft_scratch_len##SX(NX, NK, &n, &d));        \
        CHECK(#S " fft_scratch_len fits", n > 0u && n <= NSCR);                         \
        RUN(#S " oa_block_len", rm_conv_oa_block_len##SX(NX, NK, &n, &d));              \
        CHECK(#S " oa_block_len", n > 0u);                                              \
        RUN(#S " oa_scratch_len", rm_conv_oa_scratch_len##SX(NX, NK, &n, &d));          \
        CHECK(#S " oa_scratch_len fits", n > 0u && n <= NSCR);                          \
        RUN(#S " stream_scratch_len", rm_conv_stream_scratch_len##SX(NK, NX, &n, &d));  \
        CHECK(#S " stream_scratch_len fits", n > 0u && n <= NSCR);                      \
        RUN(#S " wiener_scratch_len", rm_conv_wiener_scratch_len##SX(NX, &n, &d));      \
        CHECK(#S " wiener_scratch_len fits", n > 0u && n <= NSCR);                      \
        RUN(#S " method_cost", rm_conv_method_cost##SX(0, NX, NK, 0, &n, &d));          \
        CHECK(#S " method_cost", n > 0u);                                               \
        RUN(#S " choose_method", rm_conv_choose_method##SX(NX, NK, 0, 1, &m, &d));      \
        CHECK(#S " choose_method range", m >= 0 && m <= 2);                             \
        ref_circular(ref, 0);                                                           \
        RUN(#S " circular_convolve", rm_conv_circular_convolve##SX(x, NX, k, NK, out, NOUT, &w, &d)); \
        CHECK(#S " circular_convolve value", w == NX && near_##S(out, ref, w, 0.0));    \
        ref_circular(ref, 1);                                                           \
        RUN(#S " circular_correlate", rm_conv_circular_correlate##SX(x, NX, k, NK, out, NOUT, &w, &d)); \
        CHECK(#S " circular_correlate value", w == NX && near_##S(out, ref, w, 0.0));   \
        RUN(#S " circular_convolve_2d", rm_conv_circular_convolve_2d##SX(x, NX, 2u, k, NK, 1u, out, NOUT, &w, &d)); \
        CHECK(#S " circular_convolve_2d count", w == NX);                               \
        RUN(#S " circular_correlate_2d", rm_conv_circular_correlate_2d##SX(x, NX, 2u, k, NK, 1u, out, NOUT, &w, &d)); \
        CHECK(#S " circular_correlate_2d count", w == NX);                              \
        ref_conv(ref, 0);                                                               \
        RUN(#S " convolve", rm_conv_convolve##SX(x, NX, k, NK, 0, out, NOUT, &w, &d));  \
        CHECK(#S " convolve value", w == NX + NK - 1u && near_##S(out, ref, w, 0.0));   \
        ref_conv(ref, 1);                                                               \
        RUN(#S " correlate", rm_conv_correlate##SX(x, NX, k, NK, 0, out, NOUT, &w, &d)); \
        CHECK(#S " correlate value", w == NX + NK - 1u && near_##S(out, ref, w, 0.0));  \
        ref_conv(ref, 0);                                                               \
        RUN(#S " fftconvolve", rm_conv_fftconvolve##SX(x, NX, k, NK, 0, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " fftconvolve value", w == NX + NK - 1u && near_##S(out, ref, w, TOL)); \
        RUN(#S " oaconvolve", rm_conv_oaconvolve##SX(x, NX, k, NK, 0, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " oaconvolve value", w == NX + NK - 1u && near_##S(out, ref, w, TOL)); \
        RUN(#S " convolve_auto", rm_conv_convolve_auto##SX(x, NX, k, NK, 0, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " convolve_auto value", w == NX + NK - 1u && near_##S(out, ref, w, TOL)); \
        ref_conv(ref, 1);                                                               \
        RUN(#S " fftcorrelate", rm_conv_fftcorrelate##SX(x, NX, k, NK, 0, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " fftcorrelate value", w == NX + NK - 1u && near_##S(out, ref, w, TOL)); \
        RUN(#S " oacorrelate", rm_conv_oacorrelate##SX(x, NX, k, NK, 0, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " oacorrelate value", w == NX + NK - 1u && near_##S(out, ref, w, TOL)); \
        RUN(#S " correlate_auto", rm_conv_correlate_auto##SX(x, NX, k, NK, 0, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " correlate_auto value", w == NX + NK - 1u && near_##S(out, ref, w, TOL)); \
        RUN(#S " convolve_batch", rm_conv_convolve_batch##SX(x, NX, g_lens, 2u, k, NK, 0, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " convolve_batch count", w == 2u * (2u + NK - 1u));                    \
        RUN(#S " correlate_batch", rm_conv_correlate_batch##SX(x, NX, g_lens, 2u, k, NK, 0, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " correlate_batch count", w == 2u * (2u + NK - 1u));                   \
        RUN(#S " convolve_axis", rm_conv_convolve_axis##SX(x, NX, g_shape, 0u, k, NK, 0, scr, NSCR, lane, 16u, out, NOUT, &w, &d)); \
        CHECK(#S " convolve_axis count", w > 0u);                                       \
        RUN(#S " correlate_axis", rm_conv_correlate_axis##SX(x, NX, g_shape, 1u, k, NK, 0, scr, NSCR, lane, 16u, out, NOUT, &w, &d)); \
        CHECK(#S " correlate_axis count", w > 0u);                                      \
        RUN(#S " overlap_save", rm_conv_overlap_save##SX(x, NX, k, NK, NX, scr, NSCR, hist, NK - 1u, out, NOUT, &w, &d)); \
        CHECK(#S " overlap_save count", w == NX);                                       \
        memset(hist, 0, sizeof hist);                                                   \
        RUN(#S " direct_fir", rm_conv_direct_fir##SX(x, NX, k, NK, hist, NK - 1u, out, NOUT, &w, &d)); \
        CHECK(#S " direct_fir value", w == NX && (double)out[0] == 1.0 && (double)out[1] == 4.0 && (double)out[3] == 10.0); \
        RUN(#S " wiener_deconvolve", rm_conv_wiener_deconvolve##SX(x, NX, k, NK, 100, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " wiener_deconvolve count", w == NX);                                  \
        RUN(#S " wiener_deconvolve_nsr", rm_conv_wiener_deconvolve_nsr##SX(x, NX, k, NK, x, NX, scr, NSCR, out, NOUT, &w, &d)); \
        CHECK(#S " wiener_deconvolve_nsr count", w == NX);                              \
        RUN(#S " tikhonov_gcv", rm_conv_tikhonov_gcv##SX(x, NX, k, NK, 1, scr, NSCR, &gcv, &d)); \
        CHECK(#S " tikhonov_gcv finite", isfinite((double)gcv));                        \
        RUN(#S " richardson_lucy", rm_conv_richardson_lucy##SX(x, NX, k, NK, 3u, out, NOUT, lane, 16u, &w, &d)); \
        CHECK(#S " richardson_lucy count", w == NX);                                    \
        /* null out: null pointer code at the position of out, no write, text in detail */ \
        n = 73u;                                                                        \
        memset(&d, 0, sizeof d);                                                        \
        CHECK(#S " null out code", rm_conv_output_len##SX(1u, 1u, 0, NULL, &d) == 1024 + RM_CONV_NULL_POINTER); \
        CHECK(#S " null out field", strcmp(d.field, "out") == 0 && strcmp(d.reason, "the pointer is null") == 0); \
        /* null detail: the code still returns, and out is not written */              \
        CHECK(#S " null detail code", rm_conv_output_len##SX(1u, 1u, 99, &n, NULL) == 768 + RM_CONV_INVALID_INPUT); \
        CHECK(#S " null detail no write", n == 73u);                                    \
        CHECK(#S " null detail ok", rm_conv_output_len##SX(NX, NK, 0, &n, NULL) == RM_CONV_OK && n == NX + NK - 1u); \
    }

#define RUN(label, call)                                       \
    do {                                                       \
        int32_t code_ = 1;                                     \
        memset(&d, 0, sizeof d);                               \
        code_ = (call);                                        \
        CHECK(label " returns 0", code_ == 0);                 \
        CHECK(label " detail empty", d.code == 0 && d.set == 0u); \
    } while (0)

SMOKE(f64, double, RmConvComplex, , 1e-9)
SMOKE(f32, float, RmConvComplex_f32, _f32, 1e-4)

static void run_layout(void)
{
    CHECK("detail size 208", sizeof(RmConvErrorDetail) == 208u);
    CHECK("detail code offset", offsetof(RmConvErrorDetail, code) == 0u);
    CHECK("detail set offset", offsetof(RmConvErrorDetail, set) == 4u);
    CHECK("detail expected offset", offsetof(RmConvErrorDetail, expected) == 8u);
    CHECK("detail found offset", offsetof(RmConvErrorDetail, found) == 16u);
    CHECK("detail index offset", offsetof(RmConvErrorDetail, index) == 24u);
    CHECK("detail expected_value offset", offsetof(RmConvErrorDetail, expected_value) == 32u);
    CHECK("detail found_value offset", offsetof(RmConvErrorDetail, found_value) == 40u);
    CHECK("detail field offset", offsetof(RmConvErrorDetail, field) == 48u);
    CHECK("detail reason offset", offsetof(RmConvErrorDetail, reason) == 80u);
    CHECK("complex f64 size", sizeof(RmConvComplex) == 16u);
    CHECK("complex f32 size", sizeof(RmConvComplex_f32) == 8u);
}

static void run_kinds(void)
{
    CHECK("kind of 0", rm_conv_error_kind(0) == RM_CONV_OK);
    CHECK("kind of 257", rm_conv_error_kind(257) == RM_CONV_INVALID_INPUT);
    CHECK("kind of 1027", rm_conv_error_kind(1027) == RM_CONV_NULL_POINTER);
    CHECK("kind of 4", rm_conv_error_kind(4) == RM_CONV_PANIC);
    CHECK("kind of 9999", rm_conv_error_kind(9999) != RM_CONV_OK);
    CHECK("kind name is text", strlen(rm_conv_error_kind_name(257)) > 0u);
    CHECK("kind names differ", strcmp(rm_conv_error_kind_name(0), rm_conv_error_kind_name(257)) != 0);
    CHECK("version is text", strlen(rm_conv_version()) > 0u);
}

/* One error per module, with the full code, field, reason and set mask. */
static void run_errors(void)
{
    RmConvErrorDetail d;
    size_t n = 73u;
    double gcv = 0.0;
    ERR("mode", rm_conv_output_len(0u, 1u, 0, &n, &d), 257, "nx", "must not be 0", 0u);
    ERR("fft len", rm_conv_fft_len(0u, 1u, &n, &d), 257, "nx", "must not be 0", 0u);
    ERR("circular", rm_conv_circular_convolve(g_x, 0u, g_k, NK, g_out, NOUT, &n, &d), 513, "nx", "must not be 0", 0u);
    ERR("convolve", rm_conv_convolve(g_x, 0u, g_k, NK, 0, g_out, NOUT, &n, &d), 513, "nx", "must not be 0", 0u);
    ERR("fft", rm_conv_fftconvolve(g_x, 0u, g_k, NK, 0, g_scr, NSCR, g_out, NOUT, &n, &d), 513, "nx", "must not be 0", 0u);
    ERR("method", rm_conv_method_cost(9, NX, NK, 0, &n, &d), 257, "method", "must be 0, 1 or 2", 0u);
    ERR("overlap-add", rm_conv_oaconvolve(g_x, 0u, g_k, NK, 0, g_scr, NSCR, g_out, NOUT, &n, &d), 513, "nx", "must not be 0", 0u);
    ERR("auto", rm_conv_convolve_auto(g_x, 0u, g_k, NK, 0, g_scr, NSCR, g_out, NOUT, &n, &d), 513, "nx", "must not be 0", 0u);
    ERR("batch", rm_conv_convolve_batch(g_x, 0u, g_lens, 2u, g_k, NK, 0, g_scr, NSCR, g_out, NOUT, &n, &d), 513, "nx", "must not be 0", 0u);
    ERR("axis", rm_conv_convolve_axis(g_x, 0u, g_shape, 0u, g_k, NK, 0, g_scr, NSCR, g_lane, 16u, g_out, NOUT, &n, &d), 513, "nx", "must not be 0", 0u);
    ERR("stream save", rm_conv_overlap_save(g_x, 0u, g_k, NK, NX, g_scr, NSCR, g_hist, NK - 1u, g_out, NOUT, &n, &d), 513, "nx", "must not be 0", 0u);
    ERR("stream fir", rm_conv_direct_fir(g_x, 0u, g_k, NK, g_hist, NK - 1u, g_out, NOUT, &n, &d), 513, "nx", "must not be 0", 0u);
    ERR("wiener", rm_conv_wiener_deconvolve(g_x, 0u, g_k, NK, 1.0, g_scr, NSCR, g_out, NOUT, &n, &d), 513, "ny", "must not be 0", 0u);
    ERR("tikhonov", rm_conv_tikhonov_gcv(g_x, 0u, g_k, NK, 1.0, g_scr, NSCR, &gcv, &d), 513, "ny", "must not be 0", 0u);
    ERR("richardson", rm_conv_richardson_lucy(g_x, 0u, g_k, NK, 3u, g_out, NOUT, g_lane, 16u, &n, &d), 513, "ny", "must not be 0", 0u);
}

int main(void)
{
    size_t i;
    for (i = 0; i < NX; i++) {
        g_x[i] = g_xd[i];
    }
    for (i = 0; i < NK; i++) {
        g_k[i] = g_kd[i];
    }
    memset(g_scr, 0, sizeof g_scr);
    run_layout();
    run_kinds();
    run_f64();
    run_f32();
    run_errors();
    printf("checks: %d\n", g_checks);
    return g_failed;
}
