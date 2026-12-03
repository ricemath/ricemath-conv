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

static void check(const char *name, int ok, int line)
{
    g_checks++;
    if (!ok) {
        g_failed = 1;
        printf("FAIL %s (line %d)\n", name, line);
    }
}

#define CHECK(name, cond) check((name), (cond), __LINE__)

static void check_err(const char *name, int32_t code, const RmConvErrorDetail *d, int32_t want,
                      const char *field, const char *reason, uint32_t set)
{
    int ok = code == want && d->code == want && strcmp(d->field, field) == 0 &&
             strcmp(d->reason, reason) == 0 && d->set == set &&
             d->expected == 0u && d->found == 0u && d->index == 0u &&
             d->expected_value == 0.0 && d->found_value == 0.0;
    g_checks++;
    if (!ok) {
        g_failed = 1;
        printf("FAIL %s: code %d detail %d field '%s' reason '%s' set %u\n", name, (int)code,
               (int)d->code, d->field, d->reason, (unsigned)d->set);
    }
}

#define ERR(label, call, want, field, reason, set) \
    (memset(&d, 0, sizeof d), n = 73u, gcv = 73.0, g_out[0] = 73.0, \
     check_err(label, (call), &d, want, field, reason, set), \
     CHECK(label " writes nothing", n == 73u && gcv == 73.0 && g_out[0] == 73.0))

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
            if (!(fabs((double)a[i] - b[i]) <= tol)) {                                      \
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
#define SMOKE(S, T, CX, SX, TOL) \
    NEAR(S, T) \
    typedef struct { \
        T x[NX], k[NK], out[NOUT], lane[16], hist[4], gcv; \
        CX scr[NSCR]; \
        RmConvErrorDetail d; \
        double ref[8]; \
        size_t n, w; \
        int32_t m; \
    } Context_##S; \
    static void init_##S(Context_##S *ctx) \
    { \
        size_t i; \
        memset(ctx, 0, sizeof *ctx); \
        for (i = 0; i < NX; i++) { \
            ctx->x[i] = (T)g_xd[i]; \
        } \
        for (i = 0; i < NK; i++) { \
            ctx->k[i] = (T)g_kd[i]; \
        } \
    } \
    static void length_##S(Context_##S *ctx) \
    { \
        LAYOUT(CX, T); \
        RUN(#S " output_len", rm_conv_output_len##SX(NX, NK, 0, &ctx->n, &ctx->d)); \
        CHECK(#S " output_len value", ctx->n == NX + NK - 1u); \
        RUN(#S " fft_len", rm_conv_fft_len##SX(NX, NK, &ctx->n, &ctx->d)); \
        CHECK(#S " fft_len covers full", ctx->n >= NX + NK - 1u); \
        RUN(#S " fft_scratch_len", rm_conv_fft_scratch_len##SX(NX, NK, &ctx->n, &ctx->d)); \
        CHECK(#S " fft_scratch_len fits", ctx->n > 0u && ctx->n <= NSCR); \
        RUN(#S " oa_block_len", rm_conv_oa_block_len##SX(NX, NK, &ctx->n, &ctx->d)); \
        CHECK(#S " oa_block_len", ctx->n > 0u); \
        RUN(#S " oa_scratch_len", rm_conv_oa_scratch_len##SX(NX, NK, &ctx->n, &ctx->d)); \
        CHECK(#S " oa_scratch_len fits", ctx->n > 0u && ctx->n <= NSCR); \
        RUN(#S " stream_scratch_len", rm_conv_stream_scratch_len##SX(NK, NX, &ctx->n, &ctx->d)); \
        CHECK(#S " stream_scratch_len fits", ctx->n > 0u && ctx->n <= NSCR); \
        RUN(#S " wiener_scratch_len", rm_conv_wiener_scratch_len##SX(NX, &ctx->n, &ctx->d)); \
        CHECK(#S " wiener_scratch_len fits", ctx->n > 0u && ctx->n <= NSCR); \
        RUN(#S " method_cost", rm_conv_method_cost##SX(0, NX, NK, 0, &ctx->n, &ctx->d)); \
        CHECK(#S " method_cost", ctx->n > 0u); \
        RUN(#S " choose_method", rm_conv_choose_method##SX(NX, NK, 0, 1, &ctx->m, &ctx->d)); \
        CHECK(#S " choose_method range", ctx->m >= 0 && ctx->m <= 2); \
    } \
    static void direct_##S(Context_##S *ctx) \
    { \
        /* values.tsv and values_f32.tsv: convolve/len1/r/full. */ \
        const T sample[1] = {(T)1.5}; \
        const T kernel[1] = {(T)-2.25}; \
        RUN(#S " fixture len1", rm_conv_convolve##SX(sample, 1u, kernel, 1u, 0, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " fixture exact value", ctx->w == 1u && (double)ctx->out[0] == -3.375); \
        ref_circular(ctx->ref, 0); \
        RUN(#S " circular_convolve", rm_conv_circular_convolve##SX(ctx->x, NX, ctx->k, NK, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " circular_convolve value", ctx->w == NX && near_##S(ctx->out, ctx->ref, ctx->w, 0.0)); \
        ref_circular(ctx->ref, 1); \
        RUN(#S " circular_correlate", rm_conv_circular_correlate##SX(ctx->x, NX, ctx->k, NK, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " circular_correlate value", ctx->w == NX && near_##S(ctx->out, ctx->ref, ctx->w, 0.0)); \
        RUN(#S " circular_convolve_2d", rm_conv_circular_convolve_2d##SX(ctx->x, NX, 2u, ctx->k, NK, 1u, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " circular_convolve_2d count", ctx->w == NX); \
        RUN(#S " circular_correlate_2d", rm_conv_circular_correlate_2d##SX(ctx->x, NX, 2u, ctx->k, NK, 1u, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " circular_correlate_2d count", ctx->w == NX); \
        ref_conv(ctx->ref, 0); \
        RUN(#S " convolve", rm_conv_convolve##SX(ctx->x, NX, ctx->k, NK, 0, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " convolve value", ctx->w == NX + NK - 1u && near_##S(ctx->out, ctx->ref, ctx->w, 0.0)); \
        ref_conv(ctx->ref, 1); \
        RUN(#S " correlate", rm_conv_correlate##SX(ctx->x, NX, ctx->k, NK, 0, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " correlate value", ctx->w == NX + NK - 1u && near_##S(ctx->out, ctx->ref, ctx->w, 0.0)); \
        ref_conv(ctx->ref, 0); \
    } \
    static void fft_##S(Context_##S *ctx) \
    { \
        RUN(#S " fftconvolve", rm_conv_fftconvolve##SX(ctx->x, NX, ctx->k, NK, 0, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " fftconvolve value", ctx->w == NX + NK - 1u && near_##S(ctx->out, ctx->ref, ctx->w, TOL)); \
        RUN(#S " oaconvolve", rm_conv_oaconvolve##SX(ctx->x, NX, ctx->k, NK, 0, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " oaconvolve value", ctx->w == NX + NK - 1u && near_##S(ctx->out, ctx->ref, ctx->w, TOL)); \
        RUN(#S " convolve_auto", rm_conv_convolve_auto##SX(ctx->x, NX, ctx->k, NK, 0, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " convolve_auto value", ctx->w == NX + NK - 1u && near_##S(ctx->out, ctx->ref, ctx->w, TOL)); \
        ref_conv(ctx->ref, 1); \
        RUN(#S " fftcorrelate", rm_conv_fftcorrelate##SX(ctx->x, NX, ctx->k, NK, 0, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " fftcorrelate value", ctx->w == NX + NK - 1u && near_##S(ctx->out, ctx->ref, ctx->w, TOL)); \
        RUN(#S " oacorrelate", rm_conv_oacorrelate##SX(ctx->x, NX, ctx->k, NK, 0, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " oacorrelate value", ctx->w == NX + NK - 1u && near_##S(ctx->out, ctx->ref, ctx->w, TOL)); \
        RUN(#S " correlate_auto", rm_conv_correlate_auto##SX(ctx->x, NX, ctx->k, NK, 0, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " correlate_auto value", ctx->w == NX + NK - 1u && near_##S(ctx->out, ctx->ref, ctx->w, TOL)); \
    } \
    static void batch_##S(Context_##S *ctx) \
    { \
        RUN(#S " convolve_batch", rm_conv_convolve_batch##SX(ctx->x, NX, g_lens, 2u, ctx->k, NK, 0, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " convolve_batch count", ctx->w == (size_t)2u * (2u + NK - 1u)); \
        RUN(#S " correlate_batch", rm_conv_correlate_batch##SX(ctx->x, NX, g_lens, 2u, ctx->k, NK, 0, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " correlate_batch count", ctx->w == (size_t)2u * (2u + NK - 1u)); \
        RUN(#S " convolve_axis", rm_conv_convolve_axis##SX(ctx->x, NX, g_shape, 0u, ctx->k, NK, 0, ctx->scr, NSCR, ctx->lane, 16u, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " convolve_axis count", ctx->w > 0u); \
        RUN(#S " correlate_axis", rm_conv_correlate_axis##SX(ctx->x, NX, g_shape, 1u, ctx->k, NK, 0, ctx->scr, NSCR, ctx->lane, 16u, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " correlate_axis count", ctx->w > 0u); \
    } \
    static void stream_##S(Context_##S *ctx) \
    { \
        RUN(#S " overlap_save", rm_conv_overlap_save##SX(ctx->x, NX, ctx->k, NK, NX, ctx->scr, NSCR, ctx->hist, NK - 1u, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " overlap_save count", ctx->w == NX + NK - 1u); \
        memset(ctx->hist, 0, sizeof ctx->hist); \
        RUN(#S " direct_fir", rm_conv_direct_fir##SX(ctx->x, NX, ctx->k, NK, ctx->hist, NK - 1u, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " direct_fir value", ctx->w == NX + NK - 1u && (double)ctx->out[0] == 1.0 && (double)ctx->out[1] == 4.0 && (double)ctx->out[3] == 10.0); \
    } \
    static void deconv_##S(Context_##S *ctx) \
    { \
        RUN(#S " wiener_deconvolve", rm_conv_wiener_deconvolve##SX(ctx->x, NX, ctx->k, NK, 100, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " wiener_deconvolve count", ctx->w == NX); \
        RUN(#S " wiener_deconvolve_nsr", rm_conv_wiener_deconvolve_nsr##SX(ctx->x, NX, ctx->k, NK, ctx->x, NX, ctx->scr, NSCR, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " wiener_deconvolve_nsr count", ctx->w == NX); \
        RUN(#S " tikhonov_gcv", rm_conv_tikhonov_gcv##SX(ctx->x, NX, ctx->k, NK, 1, ctx->scr, NSCR, &ctx->gcv, &ctx->d)); \
        CHECK(#S " tikhonov_gcv finite", isfinite((double)ctx->gcv)); \
        RUN(#S " richardson_lucy", rm_conv_richardson_lucy##SX(ctx->x, NX, ctx->k, NK, 3u, ctx->lane, 16u, ctx->out, NOUT, &ctx->w, &ctx->d)); \
        CHECK(#S " richardson_lucy count", ctx->w == NX); \
    } \
    static void nulls_##S(Context_##S *ctx) \
    { \
        /* Null outputs are checked before input values. */ \
        ctx->n = 73u; \
        memset(&ctx->d, 0, sizeof ctx->d); \
        CHECK(#S " null out code", rm_conv_output_len##SX(1u, 1u, 0, NULL, &ctx->d) == 1024 + RM_CONV_NULL_POINTER); \
        check_err(#S " null out detail", ctx->d.code, &ctx->d, 1027, "out", "the pointer is null", 0u); \
        ctx->w = 73u; \
        check_err(#S " null sample out", rm_conv_convolve##SX(ctx->x, NX, ctx->k, NK, 0, NULL, NOUT, &ctx->w, &ctx->d), &ctx->d, 1539, "out", "the pointer is null", 0u); \
        CHECK(#S " null sample out no write", ctx->w == 73u); \
        /* A null detail still returns the full error code. */ \
        CHECK(#S " null detail code", rm_conv_output_len##SX(1u, 1u, 99, &ctx->n, NULL) == 768 + RM_CONV_INVALID_INPUT); \
        CHECK(#S " null detail no write", ctx->n == 73u); \
        CHECK(#S " null detail ok", rm_conv_output_len##SX(NX, NK, 0, &ctx->n, NULL) == RM_CONV_OK && ctx->n == NX + NK - 1u); \
    } \
    static void run_##S(void) \
    { \
        Context_##S ctx; \
        init_##S(&ctx); \
        length_##S(&ctx); \
        direct_##S(&ctx); \
        fft_##S(&ctx); \
        batch_##S(&ctx); \
        stream_##S(&ctx); \
        deconv_##S(&ctx); \
        nulls_##S(&ctx); \
    }

static void check_run(const char *label, int32_t code, const RmConvErrorDetail *detail)
{
    CHECK(label, code == 0 && detail->code == 0 && detail->set == 0u);
}

#define RUN(label, call) \
    (memset(&ctx->d, 0, sizeof ctx->d), check_run(label, (call), &ctx->d))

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
    ERR("circular", rm_conv_circular_convolve(g_x, 0u, g_k, NK, g_out, NOUT, &n, &d), 257, "x", "must not be empty", 0u);
    ERR("convolve", rm_conv_convolve(g_x, 0u, g_k, NK, 0, g_out, NOUT, &n, &d), 257, "x", "must not be empty", 0u);
    ERR("fft", rm_conv_fftconvolve(g_x, 0u, g_k, NK, 0, g_scr, NSCR, g_out, NOUT, &n, &d), 257, "x", "must not be empty", 0u);
    ERR("method", rm_conv_method_cost(9, NX, NK, 0, &n, &d), 257, "method", "must be 0, 1 or 2", 0u);
    ERR("overlap-add", rm_conv_oaconvolve(g_x, 0u, g_k, NK, 0, g_scr, NSCR, g_out, NOUT, &n, &d), 257, "x", "must not be empty", 0u);
    ERR("auto", rm_conv_convolve_auto(g_x, 0u, g_k, NK, 0, g_scr, NSCR, g_out, NOUT, &n, &d), 257, "x", "must not be empty", 0u);
    ERR("batch", rm_conv_convolve_batch(g_x, 0u, g_lens, 2u, g_k, NK, 0, g_scr, NSCR, g_out, NOUT, &n, &d), 257, "x", "must not be empty", 0u);
    ERR("axis", rm_conv_convolve_axis(g_x, 0u, g_shape, 0u, g_k, NK, 0, g_scr, NSCR, g_lane, 16u, g_out, NOUT, &n, &d), 257, "x", "must not be empty", 0u);
    ERR("stream save", rm_conv_overlap_save(g_x, 0u, g_k, NK, NX, g_scr, NSCR, g_hist, NK - 1u, g_out, NOUT, &n, &d), 257, "x", "must not be empty", 0u);
    ERR("stream fir", rm_conv_direct_fir(g_x, 0u, g_k, NK, g_hist, NK - 1u, g_out, NOUT, &n, &d), 257, "x", "must not be empty", 0u);
    ERR("wiener", rm_conv_wiener_deconvolve(g_x, 0u, g_k, NK, 1.0, g_scr, NSCR, g_out, NOUT, &n, &d), 257, "y", "length must be a nonzero power of two", 0u);
    ERR("tikhonov", rm_conv_tikhonov_gcv(g_x, 0u, g_k, NK, 1.0, g_scr, NSCR, &gcv, &d), 257, "y", "length must be a nonzero power of two", 0u);
    ERR("richardson", rm_conv_richardson_lucy(g_x, 0u, g_k, NK, 3u, g_lane, 16u, g_out, NOUT, &n, &d), 257, "y", "must not be empty", 0u);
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
