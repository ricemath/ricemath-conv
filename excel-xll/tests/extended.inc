/* Replay each added signature against the C library. Copyright (c) 2026 Kevin J. Rice */
static int extra_equal(const XLOPER12 *got, const double *out, const double *sd,
                       size_t n, double lambda, int uncertain, int curve) {
    int32_t rows_count = 1 + uncertain + curve;
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.rows != rows_count ||
        got->val.array.columns < 0 || (size_t)got->val.array.columns != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        if (got->val.array.lparray[i].xltype != xltypeNum || !same_bits(got->val.array.lparray[i].val.num, out[i])) { return 0; }
        if (uncertain && (got->val.array.lparray[n + i].xltype != xltypeNum || !same_bits(got->val.array.lparray[n + i].val.num, sd[i]))) { return 0; }
        if (curve && !same_bits(got->val.array.lparray[(size_t)(rows_count - 1) * n + i].val.num, lambda)) { return 0; }
    }
    return 1;
}
static void verify_convolve_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_convolve_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_convolve_u(values, 4, kernel, 1, sigma, 1, sigma, 1, 0, deviation, 8, work, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, &sd, &sd, 0);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL convolve_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &sd, &sd, 0);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_correlate_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_correlate_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_correlate_u(values, 4, kernel, 1, sigma, 1, sigma, 1, 0, deviation, 8, work, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, &sd, &sd, 0);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL correlate_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &sd, &sd, 0);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_fftconvolve_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_fftconvolve_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_fftconvolve_u(values, 4, kernel, 1, sigma, 1, sigma, 1, 0, deviation, 8, work, 64, scratch, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, &sd, &sd, 0);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL fftconvolve_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &sd, &sd, 0);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_fftcorrelate_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_fftcorrelate_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_fftcorrelate_u(values, 4, kernel, 1, sigma, 1, sigma, 1, 0, deviation, 8, work, 64, scratch, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, &sd, &sd, 0);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL fftcorrelate_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &sd, &sd, 0);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_oaconvolve_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_oaconvolve_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_oaconvolve_u(values, 4, kernel, 1, sigma, 1, sigma, 1, 0, deviation, 8, work, 64, scratch, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, &sd, &sd, 0);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL oaconvolve_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &sd, &sd, 0);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_oacorrelate_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_oacorrelate_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_oacorrelate_u(values, 4, kernel, 1, sigma, 1, sigma, 1, 0, deviation, 8, work, 64, scratch, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, &sd, &sd, 0);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL oacorrelate_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &sd, &sd, 0);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_circular_convolve_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xll_circular_convolve_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_circular_convolve_u(values, 4, kernel, 1, sigma, 1, sigma, 1, deviation, 8, work, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, &sd, &sd);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL circular_convolve_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &sd, &sd);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_circular_correlate_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xll_circular_correlate_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_circular_correlate_u(values, 4, kernel, 1, sigma, 1, sigma, 1, deviation, 8, work, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, &sd, &sd);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL circular_correlate_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &sd, &sd);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_wiener_deconvolve_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xll_wiener_deconvolve_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_wiener_deconvolve_u(values, 4, kernel, 1, 10, sigma, 1, deviation, 8, work, 64, scratch, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, 10, &sd);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL wiener_deconvolve_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, 10, &sd);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_wiener_deconvolve_nsr_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xll_wiener_deconvolve_nsr_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 nsr_cells[4] = {0};
    for (size_t i = 0; i < 4; ++i) { nsr_cells[i].xltype = xltypeNum; nsr_cells[i].val.num = 0.1; }
    XLOPER12 nsr = range(nsr_cells, 4);
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    const double nsr_values[] = {0.1, 0.1, 0.1, 0.1};
    int32_t status = rm_conv_wiener_deconvolve_nsr_u(values, 4, kernel, 1, nsr_values, 4, sigma, 1, deviation, 8, work, 64, scratch, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &k, &nsr, &sd);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL wiener_deconvolve_nsr_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &nsr, &sd);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_tikhonov_lcurve_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xll_tikhonov_lcurve_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_tikhonov_lcurve_u(values, 4, kernel, 1, sigma, 1, deviation, 8, work, 64, scratch, 64, out, 8, &lambda, NULL);
    n = 4;
    const XLOPER12 *got = call(&x, &k, &sd);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 1)) { (void)fprintf(stderr, "XLL tikhonov_lcurve_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, &sd);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_tikhonov_lcurve(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xll_tikhonov_lcurve"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_tikhonov_lcurve(values, 4, kernel, 1, scratch, 64, out, 8, &lambda, NULL);
    n = 4;
    const XLOPER12 *got = call(&x, &k);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 0, 1)) { (void)fprintf(stderr, "XLL tikhonov_lcurve differs\n"); ++failures; }
}
static void verify_tikhonov_gcv_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xll_tikhonov_gcv_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_tikhonov_gcv_u(values, 4, kernel, 1, 0.1, sigma, 1, work, 64, scratch, 64, out, deviation, NULL);
    n = 1;
    const XLOPER12 *got = call(&x, &k, 0.1, &sd);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL tikhonov_gcv_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &k, 0.1, &sd);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_output_len_3d(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_output_len_3d"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    int32_t status = rm_conv_output_len_3d(dims, kdims, 0, &n, NULL);
    check_result(call(&shape, &ks, 0), status, n);
}
static void verify_u3_work_len(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_u3_work_len"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    int32_t status = rm_conv_u3_work_len(dims, kdims, 0, &n, NULL);
    check_result(call(&shape, &ks, 0), status, n);
}
static void verify_circular_convolve_3d(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xll_circular_convolve_3d"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_circular_convolve_3d(values, 4, dims, kernel, 1, kdims, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &shape, &k, &ks);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 0, 0)) { (void)fprintf(stderr, "XLL circular_convolve_3d differs\n"); ++failures; }
}
static void verify_convolve_3d(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_convolve_3d"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_convolve_3d(values, 4, dims, kernel, 1, kdims, 0, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &shape, &k, &ks, 0);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 0, 0)) { (void)fprintf(stderr, "XLL convolve_3d differs\n"); ++failures; }
}
static void verify_convolve_3d_u(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    FARPROC address = GetProcAddress(module, "xll_convolve_3d_u"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    size_t dims[] = {1, 1, 4}; size_t kdims[] = {1, 1, 1}; size_t n = 0;
    (void)dims; (void)kdims;
    double values[] = {1, 2, 3, 4}; double kernel[] = {1}; double sigma[] = {0.1};
    double out[8] = {0}; double deviation[8] = {0}; double work[64] = {0}; double lambda = 0;
    RmConvComplex scratch[64] = {{0}};
    (void)values; (void)kernel; (void)sigma; (void)out; (void)deviation; (void)work; (void)lambda; (void)scratch;
    int32_t status = rm_conv_convolve_3d_u(values, 4, dims, kernel, 1, kdims, sigma, 1, sigma, 1, 0, deviation, 8, work, 64, out, 8, &n, NULL);
    const XLOPER12 *got = call(&x, &shape, &k, &ks, &sd, &sd, 0);
    if (status != 0 || !extra_equal(got, out, deviation, n, lambda, 1, 0)) { (void)fprintf(stderr, "XLL convolve_3d_u differs\n"); ++failures; }
    dc[0].val.num = -1; got = call(&x, &shape, &k, &ks, &sd, &sd, 0);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrNum) { ++failures; }
}
static void verify_convolve_exact(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xll_convolve_exact"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { ++failures; return; }
    XLOPER12 xc[4] = {0}; XLOPER12 kc[1] = {0}; XLOPER12 dc[1] = {0}; XLOPER12 sc[3] = {0}; XLOPER12 tc[3] = {0};
    for (size_t i = 0; i < 4; ++i) { xc[i].xltype = xltypeNum; xc[i].val.num = (double)(i + 1); }
    kc[0].xltype = xltypeNum; kc[0].val.num = 1;
    dc[0].xltype = xltypeNum; dc[0].val.num = 0.1;
    for (size_t i = 0; i < 3; ++i) { sc[i].xltype = xltypeNum; tc[i].xltype = xltypeNum; sc[i].val.num = i == 2 ? 4 : 1; tc[i].val.num = 1; }
    XLOPER12 x = range(xc, 4); XLOPER12 k = range(kc, 1); XLOPER12 sd = range(dc, 1); XLOPER12 shape = range(sc, 3); XLOPER12 ks = range(tc, 3);
    (void)x; (void)k; (void)sd; (void)shape; (void)ks;
    const XLOPER12 *got = call(&x, &k);
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.rows != 2 || got->val.array.columns != 4) { ++failures; return; }
    for (size_t i = 0; i < 4; ++i) {
        const char digit[2] = {(char)('1' + i), '\0'};
        if (!text_is(got->val.array.lparray + i, "0") || !text_is(got->val.array.lparray + 4 + i, digit)) { ++failures; }
    }
    XCHAR big[] = {19,'1','1','5','2','9','2','1','5','0','4','6','0','6','8','4','6','9','7','6'};
    xc[0].xltype = xltypeStr; xc[0].val.str = big; x = range(xc, 1); k = x;
    got = call(&x, &k);
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.rows != 2 || got->val.array.columns != 1 ||
        !text_is(got->val.array.lparray, "72057594037927936") || !text_is(got->val.array.lparray + 1, "0")) { ++failures; }
}
static void check_extended(HMODULE module, const char *name) {
    static const struct { const char *name; void (*verify)(HMODULE); } checks[] = {
        {"convolve_u", verify_convolve_u},
        {"correlate_u", verify_correlate_u},
        {"fftconvolve_u", verify_fftconvolve_u},
        {"fftcorrelate_u", verify_fftcorrelate_u},
        {"oaconvolve_u", verify_oaconvolve_u},
        {"oacorrelate_u", verify_oacorrelate_u},
        {"circular_convolve_u", verify_circular_convolve_u},
        {"circular_correlate_u", verify_circular_correlate_u},
        {"wiener_deconvolve_u", verify_wiener_deconvolve_u},
        {"wiener_deconvolve_nsr_u", verify_wiener_deconvolve_nsr_u},
        {"tikhonov_lcurve_u", verify_tikhonov_lcurve_u},
        {"tikhonov_lcurve", verify_tikhonov_lcurve},
        {"tikhonov_gcv_u", verify_tikhonov_gcv_u},
        {"output_len_3d", verify_output_len_3d},
        {"u3_work_len", verify_u3_work_len},
        {"circular_convolve_3d", verify_circular_convolve_3d},
        {"convolve_3d", verify_convolve_3d},
        {"convolve_3d_u", verify_convolve_3d_u},
        {"convolve_exact", verify_convolve_exact},
    };
    for (size_t i = 0; i < sizeof checks / sizeof checks[0]; ++i) {
        if (strcmp(name, checks[i].name) == 0) { checks[i].verify(module); return; }
    }
    ++failures;
}
