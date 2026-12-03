/* Example of the ricemath-conv C library: typical calls and one failed call. C99. */
#include <stdio.h>

#include "ricemath_conv.h"

static void show(const char *label, const double *v, size_t n)
{
    size_t i;
    printf("%s:", label);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void)
{
    const double x[4] = {1.0, 2.0, 3.0, 4.0};
    const double k[2] = {0.5, 0.25};
    const float xf[3] = {1.5f, 2.5f, 3.5f};
    const float kf[2] = {0.5f, 0.125f};
    double out[8] = {0.0};
    float outf[8] = {0.0f};
    RmConvComplex scratch[16];
    RmConvErrorDetail detail;
    size_t n = 0u;
    int32_t code;

    printf("version %s\n", rm_conv_version());
    code = rm_conv_convolve(x, 4u, k, 2u, 0, out, 8u, &n, &detail);
    printf("convolve code %d\n", (int)code);
    show("convolve", out, n);
    code = rm_conv_fftconvolve(x, 4u, k, 2u, 0, scratch, 16u, out, 8u, &n, &detail);
    printf("fftconvolve code %d\n", (int)code);
    show("fftconvolve", out, n);
    code = rm_conv_circular_correlate(x, 4u, k, 2u, out, 8u, &n, &detail);
    printf("circular_correlate code %d\n", (int)code);
    show("circular_correlate", out, n);
    code = rm_conv_convolve_f32(xf, 3u, kf, 2u, 0, outf, 8u, &n, &detail);
    printf("convolve_f32 code %d: %.6g %.6g %.6g %.6g\n", (int)code, (double)outf[0],
           (double)outf[1], (double)outf[2], (double)outf[3]);
    code = rm_conv_output_len(4u, 2u, 99, &n, &detail);
    printf("output_len code %d\n", (int)code);
    printf("kind %d (%s), position %d\n", (int)rm_conv_error_kind(code),
           rm_conv_error_kind_name(code), (int)(code / 256 - 1));
    printf("field '%s', reason '%s'\n", detail.field, detail.reason);
    return 0;
}
