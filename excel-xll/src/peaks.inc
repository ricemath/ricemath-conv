/* Baseline and peak adapters. Copyright (c) 2026 Kevin J. Rice */
/* Double precision only: Excel cells hold doubles. The _f32 C functions have no UDF. */
/* A peak is one range of 10 cells: index, position, height, fit_height, prominence,
   left_base, right_base, width, left_x, right_x (the order of the C struct RmConvPeak). */
struct Pk {
    double *in[5];
    size_t n[5];
    double *out, *work;
    size_t *indices;
    RmConvPeak *peaks;
};
static void pk_free(struct Pk *p) {
    for (size_t i = 0; i < 5; ++i) { free(p->in[i]); }
    free(p->out); free(p->work); free(p->indices); free(p->peaks);
}
static int32_t pk_in(struct Pk *p, size_t i, XLOPER12 *arg) { return slice(arg, &p->in[i], &p->n[i]); }
/* Reserve rows * cols output values. */
static int32_t pk_out(struct Pk *p, size_t rows, size_t cols) {
    if (cols == 0 || rows == 0 || cols > INT32_MAX || rows > INT32_MAX / 2 || cols > SIZE_MAX / rows / sizeof *p->out - 1) { return RM_CONV_INVALID_INPUT; }
    p->out = calloc(rows * cols + 1, sizeof *p->out);
    return p->out != NULL ? RM_CONV_OK : RM_CONV_NO_VALUE;
}
/* The result is a grid of rows * cols numbers, row after row. */
static XLOPER12 *pk_grid(int32_t code, struct Pk *p, size_t rows, size_t cols) {
    free(cells); cells = NULL;
    if (code == RM_CONV_OK) {
        if (rows == 0 || cols == 0 || rows > INT32_MAX || cols > INT32_MAX || rows > SIZE_MAX / cols / sizeof *cells - 1) { code = RM_CONV_NO_VALUE; }
        else { cells = calloc(rows * cols + 1, sizeof *cells); if (cells == NULL) { code = RM_CONV_NO_VALUE; } }
    }
    (void)finish(code, 0);
    if (code == RM_CONV_OK) {
        for (size_t i = 0; i < rows * cols; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = p->out[i]; }
        result.xltype = xltypeMulti; result.val.array.rows = (int32_t)rows;
        result.val.array.columns = (int32_t)cols; result.val.array.lparray = cells;
    }
    pk_free(p); return &result;
}
static XLOPER12 *pk_number(int32_t code, struct Pk *p, double value) {
    (void)finish(code, 0);
    if (code == RM_CONV_OK) { result.val.num = value; }
    pk_free(p); return &result;
}
static int32_t pk_peak(struct Pk *p, size_t i, XLOPER12 *arg, RmConvPeak *peak) {
    int32_t code = pk_in(p, i, arg);
    if (code == RM_CONV_OK && p->n[i] != 10) { code = RM_CONV_INVALID_INPUT; }
    if (code != RM_CONV_OK) { return code; }
    const double *v = p->in[i];
    if (!integer(v[0], &peak->index) || !integer(v[5], &peak->left_base) || !integer(v[6], &peak->right_base)) { return RM_CONV_INVALID_INPUT; }
    peak->position = v[1]; peak->height = v[2]; peak->fit_height = v[3]; peak->prominence = v[4];
    peak->width = v[7]; peak->left_x = v[8]; peak->right_x = v[9];
    return RM_CONV_OK;
}
#define PK_FN(name, params) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params; XLOPER12 *WINAPI xll_##name params
/* Work lengths: one whole number in, one whole number out. */
#define PK_LEN_FN(name) \
    PK_FN(name, (double n)) { \
        size_t a = 0; size_t out = 0; \
        if (!integer(n, &a)) { return finish(RM_CONV_INVALID_INPUT, 0); } \
        int32_t code = rm_conv_##name(a, &out, NULL); return finish(code, out); \
    }
PK_LEN_FN(baseline_asls_work_len)
PK_LEN_FN(find_peaks_work_len)
/* Two rows: the baseline, then the corrected curve. */
PK_FN(baseline_two_ranges, (XLOPER12 *x, XLOPER12 *y, XLOPER12 *left, XLOPER12 *right)) {
    struct Pk p = {0}; size_t w = 0;
    int32_t code = pk_in(&p, 0, x);
    if (code == 0) { code = pk_in(&p, 1, y); }
    if (code == 0) { code = pk_in(&p, 2, left); }
    if (code == 0) { code = pk_in(&p, 3, right); }
    if (code == 0 && (p.n[2] != 2 || p.n[3] != 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = pk_out(&p, 2, p.n[0]); }
    if (code == 0) { code = rm_conv_baseline_two_ranges(p.in[0], p.n[0], p.in[1], p.n[1], p.in[2], p.in[3], p.out, p.n[0], p.out + p.n[0], p.n[0], &w, NULL); }
    if (code == 0 && w != p.n[0]) { code = RM_CONV_NO_VALUE; }
    return pk_grid(code, &p, 2, p.n[0]);
}
PK_FN(baseline_polynomial, (XLOPER12 *x, XLOPER12 *y, double degree, double clips)) {
    struct Pk p = {0}; size_t w = 0; size_t g = 0; size_t c = 0;
    int32_t code = pk_in(&p, 0, x);
    if (code == 0) { code = pk_in(&p, 1, y); }
    if (code == 0) { code = rs_two(degree, clips, &g, &c); }
    if (code == 0) { code = pk_out(&p, 2, p.n[0]); }
    if (code == 0) { code = rm_conv_baseline_polynomial(p.in[0], p.n[0], p.in[1], p.n[1], g, c, p.out, p.n[0], p.out + p.n[0], p.n[0], &w, NULL); }
    if (code == 0 && w != p.n[0]) { code = RM_CONV_NO_VALUE; }
    return pk_grid(code, &p, 2, p.n[0]);
}
PK_FN(baseline_asls, (XLOPER12 *y, double lambda, double weight, double max_iter, double tol)) {
    struct Pk p = {0}; size_t w = 0; size_t m = 0; size_t nwork = 0;
    int32_t code = pk_in(&p, 0, y);
    if (code == 0 && !integer(max_iter, &m)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rm_conv_baseline_asls_work_len(p.n[0], &nwork, NULL); }
    if (code == 0) { code = pk_out(&p, 2, p.n[0]); }
    if (code == 0 && nwork > INT32_MAX) { code = RM_CONV_NO_VALUE; }
    if (code == 0) { p.work = calloc(nwork + 1, sizeof *p.work); if (p.work == NULL) { code = RM_CONV_NO_VALUE; } }
    if (code == 0) { code = rm_conv_baseline_asls(p.in[0], p.n[0], lambda, weight, m, tol, p.out, p.n[0], p.out + p.n[0], p.n[0], p.work, nwork, &w, NULL); }
    return pk_grid(code, &p, 2, p.n[0]);
}
PK_FN(baseline_blank, (XLOPER12 *y, XLOPER12 *blank, double scale)) {
    struct Pk p = {0}; size_t w = 0;
    int32_t code = pk_in(&p, 0, y);
    if (code == 0) { code = pk_in(&p, 1, blank); }
    if (code == 0) { code = pk_out(&p, 2, p.n[0]); }
    if (code == 0) { code = rm_conv_baseline_blank(p.in[0], p.n[0], p.in[1], p.n[1], scale, p.out, p.n[0], p.out + p.n[0], p.n[0], &w, NULL); }
    if (code == 0 && w != p.n[0]) { code = RM_CONV_NO_VALUE; }
    return pk_grid(code, &p, 2, p.n[0]);
}
/* Three rows: the baseline, the corrected curve, then the standard uncertainties. */
PK_FN(baseline_blank_u, (XLOPER12 *y, XLOPER12 *blank, double scale, XLOPER12 *std_y, XLOPER12 *std_blank)) {
    struct Pk p = {0}; size_t w = 0;
    int32_t code = pk_in(&p, 0, y);
    if (code == 0) { code = pk_in(&p, 1, blank); }
    if (code == 0) { code = pk_in(&p, 2, std_y); }
    if (code == 0) { code = pk_in(&p, 3, std_blank); }
    if (code == 0) { code = pk_out(&p, 3, p.n[0]); }
    if (code == 0) { code = rm_conv_baseline_blank_u(p.in[0], p.n[0], p.in[1], p.n[1], scale, p.in[2], p.n[2], p.in[3], p.n[3], p.out, p.n[0], p.out + p.n[0], p.n[0], p.out + 2 * p.n[0], p.n[0], &w, NULL); }
    if (code == 0 && w != p.n[0]) { code = RM_CONV_NO_VALUE; }
    return pk_grid(code, &p, 3, p.n[0]);
}
/* One row for each peak, 10 columns. No peak found gives #NUM!. */
PK_FN(find_peaks, (XLOPER12 *x, XLOPER12 *y, XLOPER12 *limits)) {
    struct Pk p = {0}; size_t w = 0; size_t nwork = 0;
    int32_t code = pk_in(&p, 0, x);
    if (code == 0) { code = pk_in(&p, 1, y); }
    if (code == 0) { code = pk_in(&p, 2, limits); }
    if (code == 0 && p.n[2] != 5) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = rm_conv_find_peaks_work_len(p.n[0], &nwork, NULL); }
    if (code == 0 && nwork > INT32_MAX) { code = RM_CONV_NO_VALUE; }
    if (code == 0) {
        p.indices = calloc(nwork + 1, sizeof *p.indices); p.peaks = calloc(512, sizeof *p.peaks);
        if (p.indices == NULL || p.peaks == NULL) { code = RM_CONV_NO_VALUE; }
    }
    if (code == 0) { code = rm_conv_find_peaks(p.in[0], p.n[0], p.in[1], p.n[1], p.in[2], p.peaks, 512, p.indices, nwork, &w, NULL); }
    if (code == 0 && (w == 0 || w > 512)) { code = RM_CONV_NO_VALUE; }
    if (code == 0) { code = pk_out(&p, w, 10); }
    for (size_t i = 0; code == 0 && i < w; ++i) {
        const RmConvPeak *q = &p.peaks[i]; double *row = p.out + 10 * i;
        row[0] = (double)q->index; row[1] = q->position; row[2] = q->height; row[3] = q->fit_height; row[4] = q->prominence;
        row[5] = (double)q->left_base; row[6] = (double)q->right_base; row[7] = q->width; row[8] = q->left_x; row[9] = q->right_x;
    }
    return pk_grid(code, &p, w, 10);
}
PK_FN(peak_area, (XLOPER12 *x, XLOPER12 *y, double lo, double hi)) {
    struct Pk p = {0}; double value = 0;
    int32_t code = pk_in(&p, 0, x);
    if (code == 0) { code = pk_in(&p, 1, y); }
    if (code == 0) { code = rm_conv_peak_area(p.in[0], p.n[0], p.in[1], p.n[1], lo, hi, &value, NULL); }
    return pk_number(code, &p, value);
}
PK_FN(peak_area_baseline, (XLOPER12 *x, XLOPER12 *y, double lo, double hi)) {
    struct Pk p = {0}; double value = 0;
    int32_t code = pk_in(&p, 0, x);
    if (code == 0) { code = pk_in(&p, 1, y); }
    if (code == 0) { code = rm_conv_peak_area_baseline(p.in[0], p.n[0], p.in[1], p.n[1], lo, hi, &value, NULL); }
    return pk_number(code, &p, value);
}
/* One row: the value and its standard uncertainty. */
PK_FN(peak_area_u, (XLOPER12 *x, XLOPER12 *y, XLOPER12 *std_y, double lo, double hi)) {
    struct Pk p = {0}; double value = 0; double sd = 0;
    int32_t code = pk_in(&p, 0, x);
    if (code == 0) { code = pk_in(&p, 1, y); }
    if (code == 0) { code = pk_in(&p, 2, std_y); }
    if (code == 0) { code = pk_out(&p, 1, 2); }
    if (code == 0) { code = rm_conv_peak_area_u(p.in[0], p.n[0], p.in[1], p.n[1], p.in[2], p.n[2], lo, hi, &value, &sd, NULL); }
    if (code == 0) { p.out[0] = value; p.out[1] = sd; }
    return pk_grid(code, &p, 1, 2);
}
PK_FN(peak_area_baseline_u, (XLOPER12 *x, XLOPER12 *y, XLOPER12 *std_y, double lo, double hi)) {
    struct Pk p = {0}; double value = 0; double sd = 0;
    int32_t code = pk_in(&p, 0, x);
    if (code == 0) { code = pk_in(&p, 1, y); }
    if (code == 0) { code = pk_in(&p, 2, std_y); }
    if (code == 0) { code = pk_out(&p, 1, 2); }
    if (code == 0) { code = rm_conv_peak_area_baseline_u(p.in[0], p.n[0], p.in[1], p.n[1], p.in[2], p.n[2], lo, hi, &value, &sd, NULL); }
    if (code == 0) { p.out[0] = value; p.out[1] = sd; }
    return pk_grid(code, &p, 1, 2);
}
PK_FN(peak_resolution, (XLOPER12 *peak_a, XLOPER12 *peak_b)) {
    struct Pk p = {0}; RmConvPeak a = {0}; RmConvPeak b = {0}; double value = 0;
    int32_t code = pk_peak(&p, 0, peak_a, &a);
    if (code == 0) { code = pk_peak(&p, 1, peak_b, &b); }
    if (code == 0) { code = rm_conv_peak_resolution(&a, &b, &value, NULL); }
    return pk_number(code, &p, value);
}
PK_FN(peak_resolution_u, (XLOPER12 *peak_a, XLOPER12 *peak_b, XLOPER12 *std_position, XLOPER12 *std_width)) {
    struct Pk p = {0}; RmConvPeak a = {0}; RmConvPeak b = {0}; double value = 0; double sd = 0;
    int32_t code = pk_peak(&p, 0, peak_a, &a);
    if (code == 0) { code = pk_peak(&p, 1, peak_b, &b); }
    if (code == 0) { code = pk_in(&p, 2, std_position); }
    if (code == 0) { code = pk_in(&p, 3, std_width); }
    if (code == 0 && (p.n[2] != 2 || p.n[3] != 2)) { code = RM_CONV_INVALID_INPUT; }
    if (code == 0) { code = pk_out(&p, 1, 2); }
    if (code == 0) { code = rm_conv_peak_resolution_u(&a, &b, p.in[2], p.in[3], &value, &sd, NULL); }
    if (code == 0) { p.out[0] = value; p.out[1] = sd; }
    return pk_grid(code, &p, 1, 2);
}
PK_FN(noise_std, (XLOPER12 *y)) {
    struct Pk p = {0}; double value = 0;
    int32_t code = pk_in(&p, 0, y);
    if (code == 0) { code = rm_conv_noise_std(p.in[0], p.n[0], &value, NULL); }
    return pk_number(code, &p, value);
}
PK_FN(peak_snr, (XLOPER12 *peak, double noise)) {
    struct Pk p = {0}; RmConvPeak q = {0}; double value = 0;
    int32_t code = pk_peak(&p, 0, peak, &q);
    if (code == 0) { code = rm_conv_peak_snr(&q, noise, &value, NULL); }
    return pk_number(code, &p, value);
}
PK_FN(peak_snr_u, (XLOPER12 *peak, double noise, double std_prominence, double std_noise)) {
    struct Pk p = {0}; RmConvPeak q = {0}; double value = 0; double sd = 0;
    int32_t code = pk_peak(&p, 0, peak, &q);
    if (code == 0) { code = pk_out(&p, 1, 2); }
    if (code == 0) { code = rm_conv_peak_snr_u(&q, noise, std_prominence, std_noise, &value, &sd, NULL); }
    if (code == 0) { p.out[0] = value; p.out[1] = sd; }
    return pk_grid(code, &p, 1, 2);
}
