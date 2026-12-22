/* C reference values for functions without oracle rows. */
#include "ricemath_conv.h"
#include <stdio.h>

#define REPLAY(SUFFIX, REAL, COMPLEX) \
static int replay##SUFFIX(void) { \
    REAL x[] = {1, 2, 3, 4}; \
    REAL k[] = {1}; \
    REAL out[4] = {0}; \
    REAL lane[16] = {0}; \
    REAL history[1] = {0}; \
    REAL nsr[] = {1, 1, 1, 1}; \
    REAL real_scratch[16] = {0}; \
    COMPLEX scratch[64] = {{0}}; \
    size_t shape[] = {2, 2}; \
    size_t lens[] = {2, 2}; \
    size_t written = 0; \
    RmConvErrorDetail detail = {0}; \
    int32_t status = 0; \
    REAL gcv = 0; \
    const char *names[] = {"circular_convolve_2d", "circular_correlate_2d", \
        "convolve_batch", "correlate_batch", "convolve_axis", "correlate_axis", \
        "direct_fir", "wiener_deconvolve_nsr", "tikhonov_gcv", "richardson_lucy"}; \
    size_t i; \
    for (i = 0; i < 10; ++i) { \
        size_t j; \
        switch (i) { \
        case 0: status = rm_conv_circular_convolve_2d##SUFFIX(x, 4, 2, k, 1, 1, out, 4, &written, &detail); break; \
        case 1: status = rm_conv_circular_correlate_2d##SUFFIX(x, 4, 2, k, 1, 1, out, 4, &written, &detail); break; \
        case 2: status = rm_conv_convolve_batch##SUFFIX(x, 4, lens, 2, k, 1, 0, scratch, 64, out, 4, &written, &detail); break; \
        case 3: status = rm_conv_correlate_batch##SUFFIX(x, 4, lens, 2, k, 1, 0, scratch, 64, out, 4, &written, &detail); break; \
        case 4: status = rm_conv_convolve_axis##SUFFIX(x, 4, shape, 0, k, 1, 0, scratch, 64, lane, 16, out, 4, &written, &detail); break; \
        case 5: status = rm_conv_correlate_axis##SUFFIX(x, 4, shape, 0, k, 1, 0, scratch, 64, lane, 16, out, 4, &written, &detail); break; \
        case 6: status = rm_conv_direct_fir##SUFFIX(x, 4, k, 1, history, 0, out, 4, &written, &detail); break; \
        case 7: status = rm_conv_wiener_deconvolve_nsr##SUFFIX(x, 4, k, 1, nsr, 4, scratch, 64, out, 4, &written, &detail); break; \
        case 8: status = rm_conv_tikhonov_gcv##SUFFIX(x, 4, k, 1, (REAL)0.5, scratch, 64, &gcv, &detail); written = 1; out[0] = gcv; break; \
        default: status = rm_conv_richardson_lucy##SUFFIX(x, 4, k, 1, 2, real_scratch, 16, out, 4, &written, &detail); break; \
        } \
        if (status != 0) { (void)fprintf(stderr, "%s: %s %s\n", names[i], detail.field, detail.reason); return 1; } \
        (void)printf("%s%s", names[i], #SUFFIX); \
        for (j = 0; j < written; ++j) (void)printf("\t%a", (double)out[j]); \
        (void)printf("\n"); \
    } \
    return 0; \
}
REPLAY(, double, RmConvComplex)
REPLAY(_f32, float, RmConvComplex_f32)

int main(void) {
    if (replay() != 0) return 1;
    return replay_f32();
}
