/* Resampling and smoothing adapters. Copyright (c) 2026 Kevin J. Rice */
/* Double precision only: Excel cells hold doubles. The _f32 C functions have no UDF. */
struct Rs {
    double *x, *h, *sd, *sigma, *grid, *order_in, *kernel, *work, *out, *dev;
    size_t nx, nh, nsd, nsigma, ngrid, norder_in, nkernel, nwork, nout;
    size_t shape[3], order[3];
};
static void rs_free(struct Rs *r) {
    free(r->x); free(r->h); free(r->sd); free(r->sigma); free(r->grid); free(r->order_in);
    free(r->kernel); free(r->work); free(r->out); free(r->dev);
}
static int32_t rs_alloc(struct Rs *r, int uncertain) {
    if (r->nout > INT32_MAX || r->nkernel > INT32_MAX || r->nwork > INT32_MAX) { return RM_CONV_NO_VALUE; }
    r->out = calloc(r->nout + 1, sizeof *r->out);
    r->kernel = calloc(r->nkernel + 1, sizeof *r->kernel);
    r->work = calloc(r->nwork + 1, sizeof *r->work);
    r->dev = uncertain ? calloc(r->nout + 1, sizeof *r->dev) : NULL;
    return r->out != NULL && r->kernel != NULL && r->work != NULL && (!uncertain || r->dev != NULL) ? RM_CONV_OK : RM_CONV_NO_VALUE;
}
/* The result is one row of values, and a second row of standard uncertainties when asked. */
static XLOPER12 *rs_result(int32_t code, struct Rs *r, size_t n, int uncertain) {
    size_t rows_count = uncertain ? 2 : 1;
    free(cells); cells = NULL;
    if (code == RM_CONV_OK) {
        if (n > r->nout || n > INT32_MAX) { code = RM_CONV_NO_VALUE; }
        else { cells = calloc(n * rows_count + 1, sizeof *cells); if (cells == NULL) { code = RM_CONV_NO_VALUE; } }
    }
    (void)finish(code, 0);
    if (code == RM_CONV_OK) {
        for (size_t i = 0; i < n; ++i) {
            cells[i].xltype = xltypeNum; cells[i].val.num = r->out[i];
            if (uncertain) { cells[n + i].xltype = xltypeNum; cells[n + i].val.num = r->dev[i]; }
        }
        result.xltype = xltypeMulti; result.val.array.rows = (int32_t)rows_count;
        result.val.array.columns = (int32_t)n; result.val.array.lparray = cells;
    }
    rs_free(r); return &result;
}
static int32_t rs_two(double a, double b, size_t *va, size_t *vb) {
    return integer(a, va) && integer(b, vb) ? RM_CONV_OK : RM_CONV_INVALID_INPUT;
}
static int32_t rs_edge(double edge, int32_t *out) {
    size_t value = 0;
    if (!integer(edge, &value) || value > 4) { return RM_CONV_INVALID_INPUT; }
    *out = (int32_t)value; return RM_CONV_OK;
}
#define RS_FN(name, params) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params; XLOPER12 *WINAPI xll_##name params
RS_FN(upfirdn_len, (double nx, double nh, double up, double down)) {
    size_t a = 0; size_t b = 0; size_t u = 0; size_t d = 0; size_t out = 0;
    if (rs_two(nx, nh, &a, &b) != 0 || rs_two(up, down, &u, &d) != 0) { return finish(RM_CONV_INVALID_INPUT, 0); }
    int32_t code = rm_conv_upfirdn_len(a, b, u, d, &out, NULL); return finish(code, out);
}
RS_FN(resample_poly_len, (double nx, double up, double down)) {
    size_t a = 0; size_t u = 0; size_t d = 0; size_t out = 0;
    if (rs_two(nx, up, &a, &u) != 0 || !integer(down, &d)) { return finish(RM_CONV_INVALID_INPUT, 0); }
    int32_t code = rm_conv_resample_poly_len(a, u, d, &out, NULL); return finish(code, out);
}
RS_FN(kaiser_filter_len, (double up, double down, double half_width)) {
    size_t u = 0; size_t d = 0; size_t w = 0; size_t out = 0;
    if (rs_two(up, down, &u, &d) != 0 || !integer(half_width, &w)) { return finish(RM_CONV_INVALID_INPUT, 0); }
    int32_t code = rm_conv_kaiser_filter_len(u, d, w, &out, NULL); return finish(code, out);
}
RS_FN(savgol_coeffs_work_len, (double window, double degree)) {
    size_t w = 0; size_t g = 0; size_t out = 0;
    if (rs_two(window, degree, &w, &g) != 0) { return finish(RM_CONV_INVALID_INPUT, 0); }
    int32_t code = rm_conv_savgol_coeffs_work_len(w, g, &out, NULL); return finish(code, out);
}
RS_FN(savgol_filter_work_len, (double window, double degree)) {
    size_t w = 0; size_t g = 0; size_t out = 0;
    if (rs_two(window, degree, &w, &g) != 0) { return finish(RM_CONV_INVALID_INPUT, 0); }
    int32_t code = rm_conv_savgol_filter_work_len(w, g, &out, NULL); return finish(code, out);
}
RS_FN(gaussian_kernel_len, (double sigma, double truncate)) {
    size_t out = 0; int32_t code = rm_conv_gaussian_kernel_len(sigma, truncate, &out, NULL); return finish(code, out);
}
RS_FN(upfirdn, (XLOPER12 *x, XLOPER12 *h, double up, double down)) {
    struct Rs r = {0}; size_t u = 0; size_t d = 0; size_t n = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = slice(h, &r.h, &r.nh); }
    if (code == 0) { code = rs_two(up, down, &u, &d); }
    if (code == 0) { code = rm_conv_upfirdn_len(r.nx, r.nh, u, d, &r.nout, NULL); }
    if (code == 0) { code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_upfirdn(r.x, r.nx, r.h, r.nh, u, d, r.out, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(upfirdn_u, (XLOPER12 *x, XLOPER12 *h, double up, double down, XLOPER12 *std_dev)) {
    struct Rs r = {0}; size_t u = 0; size_t d = 0; size_t n = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = slice(h, &r.h, &r.nh); }
    if (code == 0) { code = slice(std_dev, &r.sd, &r.nsd); }
    if (code == 0) { code = rs_two(up, down, &u, &d); }
    if (code == 0) { code = rm_conv_upfirdn_len(r.nx, r.nh, u, d, &r.nout, NULL); }
    if (code == 0) { code = rs_alloc(&r, 1); }
    if (code == 0) { code = rm_conv_upfirdn_u(r.x, r.nx, r.h, r.nh, u, d, r.sd, r.nsd, r.out, r.nout, r.dev, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 1);
}
RS_FN(kaiser_lowpass, (double up, double down, double half_width, double beta)) {
    struct Rs r = {0}; size_t u = 0; size_t d = 0; size_t w = 0; size_t n = 0;
    int32_t code = rs_two(up, down, &u, &d);
    if (code == 0 && !integer(half_width, &w)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rm_conv_kaiser_filter_len(u, d, w, &r.nout, NULL); }
    if (code == 0) { code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_kaiser_lowpass(u, d, w, beta, r.out, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(resample_poly, (XLOPER12 *x, double up, double down, XLOPER12 *h)) {
    struct Rs r = {0}; size_t u = 0; size_t d = 0; size_t n = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = slice(h, &r.h, &r.nh); }
    if (code == 0) { code = rs_two(up, down, &u, &d); }
    if (code == 0) { code = rm_conv_resample_poly_len(r.nx, u, d, &r.nout, NULL); }
    if (code == 0) { code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_resample_poly(r.x, r.nx, u, d, r.h, r.nh, r.out, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(resample_poly_u, (XLOPER12 *x, double up, double down, XLOPER12 *h, XLOPER12 *std_dev)) {
    struct Rs r = {0}; size_t u = 0; size_t d = 0; size_t n = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = slice(h, &r.h, &r.nh); }
    if (code == 0) { code = slice(std_dev, &r.sd, &r.nsd); }
    if (code == 0) { code = rs_two(up, down, &u, &d); }
    if (code == 0) { code = rm_conv_resample_poly_len(r.nx, u, d, &r.nout, NULL); }
    if (code == 0) { code = rs_alloc(&r, 1); }
    if (code == 0) { code = rm_conv_resample_poly_u(r.x, r.nx, u, d, r.h, r.nh, r.sd, r.nsd, r.out, r.nout, r.dev, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 1);
}
/* Only the resampled values come back; kaiser_lowpass gives the designed filter. */
RS_FN(resample_poly_kaiser, (XLOPER12 *x, double up, double down, double half_width, double beta)) {
    struct Rs r = {0}; size_t u = 0; size_t d = 0; size_t w = 0; size_t n = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = rs_two(up, down, &u, &d); }
    if (code == 0 && !integer(half_width, &w)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rm_conv_resample_poly_len(r.nx, u, d, &r.nout, NULL); }
    if (code == 0) { code = rm_conv_kaiser_filter_len(u, d, w, &r.nkernel, NULL); }
    if (code == 0) { code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_resample_poly_kaiser(r.x, r.nx, u, d, w, beta, r.out, r.nout, r.kernel, r.nkernel, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(resample_fourier, (XLOPER12 *x, double nout)) {
    struct Rs r = {0}; size_t n = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0 && !integer(nout, &r.nout)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_resample_fourier(r.x, r.nx, r.out, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(resample_fourier_u, (XLOPER12 *x, double nout, XLOPER12 *std_dev)) {
    struct Rs r = {0}; size_t n = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = slice(std_dev, &r.sd, &r.nsd); }
    if (code == 0 && !integer(nout, &r.nout)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rs_alloc(&r, 1); }
    if (code == 0) { code = rm_conv_resample_fourier_u(r.x, r.nx, r.sd, r.nsd, r.out, r.nout, r.dev, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 1);
}
RS_FN(savgol_coeffs, (double window, double degree, double deriv, double delta)) {
    struct Rs r = {0}; size_t w = 0; size_t g = 0; size_t v = 0; size_t n = 0;
    int32_t code = rs_two(window, degree, &w, &g);
    if (code == 0 && !integer(deriv, &v)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rm_conv_savgol_coeffs_work_len(w, g, &r.nwork, NULL); }
    if (code == 0) { r.nout = w; code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_savgol_coeffs(w, g, v, delta, r.out, r.nout, r.work, r.nwork, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(savgol_filter, (XLOPER12 *x, double window, double degree, double deriv, double delta, double edge, double cval)) {
    struct Rs r = {0}; size_t w = 0; size_t g = 0; size_t v = 0; size_t n = 0; int32_t e = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = rs_two(window, degree, &w, &g); }
    if (code == 0 && !integer(deriv, &v)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rs_edge(edge, &e); }
    if (code == 0) { code = rm_conv_savgol_filter_work_len(w, g, &r.nwork, NULL); }
    if (code == 0) { r.nout = r.nx; code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_savgol_filter(r.x, r.nx, w, g, v, delta, e, cval, r.out, r.nout, r.work, r.nwork, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(savgol_filter_u, (XLOPER12 *x, double window, double degree, double deriv, double delta, double edge, double cval, XLOPER12 *std_dev)) {
    struct Rs r = {0}; size_t w = 0; size_t g = 0; size_t v = 0; size_t n = 0; int32_t e = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = slice(std_dev, &r.sd, &r.nsd); }
    if (code == 0) { code = rs_two(window, degree, &w, &g); }
    if (code == 0 && !integer(deriv, &v)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rs_edge(edge, &e); }
    if (code == 0) { code = rm_conv_savgol_filter_work_len(w, g, &r.nwork, NULL); }
    if (code == 0) { r.nout = r.nx; code = rs_alloc(&r, 1); }
    if (code == 0) { code = rm_conv_savgol_filter_u(r.x, r.nx, w, g, v, delta, e, cval, r.sd, r.nsd, r.out, r.nout, r.dev, r.nout, r.work, r.nwork, &n, NULL); }
    return rs_result(code, &r, n, 1);
}
RS_FN(gaussian_kernel, (double sigma, double order, double truncate)) {
    struct Rs r = {0}; size_t o = 0; size_t n = 0;
    int32_t code = integer(order, &o) ? RM_CONV_OK : RM_CONV_INVALID_INPUT;
    if (code == 0) { code = rm_conv_gaussian_kernel_len(sigma, truncate, &r.nout, NULL); }
    if (code == 0) { code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_gaussian_kernel(sigma, o, truncate, r.out, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(gaussian_filter_1d, (XLOPER12 *x, double sigma, double order, double truncate, double edge, double cval)) {
    struct Rs r = {0}; size_t o = 0; size_t n = 0; int32_t e = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0 && !integer(order, &o)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rs_edge(edge, &e); }
    if (code == 0) { code = rm_conv_gaussian_kernel_len(sigma, truncate, &r.nkernel, NULL); }
    if (code == 0) { r.nout = r.nx; code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_gaussian_filter_1d(r.x, r.nx, sigma, o, truncate, e, cval, r.kernel, r.nkernel, r.out, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(gaussian_filter_1d_u, (XLOPER12 *x, double sigma, double order, double truncate, double edge, double cval, XLOPER12 *std_dev)) {
    struct Rs r = {0}; size_t o = 0; size_t n = 0; int32_t e = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = slice(std_dev, &r.sd, &r.nsd); }
    if (code == 0 && !integer(order, &o)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rs_edge(edge, &e); }
    if (code == 0) { code = rm_conv_gaussian_kernel_len(sigma, truncate, &r.nkernel, NULL); }
    if (code == 0) { r.nout = r.nx; code = rs_alloc(&r, 1); }
    if (code == 0) { code = rm_conv_gaussian_filter_1d_u(r.x, r.nx, sigma, o, truncate, e, cval, r.sd, r.nsd, r.kernel, r.nkernel, r.out, r.nout, r.dev, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 1);
}
/* Read shape, sigma and order for a grid with the given number of axes, and size the kernel. */
static int32_t rs_grid(struct Rs *r, size_t axes, XLOPER12 *shape, XLOPER12 *sigma, XLOPER12 *order, double truncate) {
    int32_t code = slice(shape, &r->grid, &r->ngrid);
    if (code == 0) { code = slice(sigma, &r->sigma, &r->nsigma); }
    if (code == 0) { code = slice(order, &r->order_in, &r->norder_in); }
    if (code == 0 && (r->ngrid != axes || r->nsigma != axes || r->norder_in != axes)) { code = RM_CONV_INVALID_INPUT; }
    for (size_t i = 0; code == 0 && i < axes; ++i) {
        size_t one = 0;
        if (!integer(r->grid[i], &r->shape[i]) || !integer(r->order_in[i], &r->order[i])) { code = RM_CONV_INVALID_INPUT; }
        else { code = rm_conv_gaussian_kernel_len(r->sigma[i], truncate, &one, NULL); }
        if (one > r->nkernel) { r->nkernel = one; }
    }
    return code;
}
RS_FN(gaussian_filter_2d, (XLOPER12 *x, XLOPER12 *shape, XLOPER12 *sigma, XLOPER12 *order, double truncate, double edge, double cval)) {
    struct Rs r = {0}; size_t n = 0; int32_t e = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = rs_grid(&r, 2, shape, sigma, order, truncate); }
    if (code == 0) { code = rs_edge(edge, &e); }
    if (code == 0) { r.nout = r.nx; r.nwork = r.nx; code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_gaussian_filter_2d(r.x, r.nx, r.shape, r.sigma, r.order, truncate, e, cval, r.kernel, r.nkernel, r.work, r.nwork, r.out, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
RS_FN(gaussian_filter_3d, (XLOPER12 *x, XLOPER12 *shape, XLOPER12 *sigma, XLOPER12 *order, double truncate, double edge, double cval)) {
    struct Rs r = {0}; size_t n = 0; int32_t e = 0;
    int32_t code = slice(x, &r.x, &r.nx);
    if (code == 0) { code = rs_grid(&r, 3, shape, sigma, order, truncate); }
    if (code == 0) { code = rs_edge(edge, &e); }
    if (code == 0) { r.nout = r.nx; r.nwork = r.nx; code = rs_alloc(&r, 0); }
    if (code == 0) { code = rm_conv_gaussian_filter_3d(r.x, r.nx, r.shape, r.sigma, r.order, truncate, e, cval, r.kernel, r.nkernel, r.work, r.nwork, r.out, r.nout, &n, NULL); }
    return rs_result(code, &r, n, 0);
}
