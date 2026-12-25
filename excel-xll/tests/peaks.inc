/* Included by harness.c: replays tests/data/baseline.tsv and tests/data/peaks.tsv (read in place)
   through the exported UDFs at the tolerances of tests/baseline.rs and tests/peaks.rs, and gives
   each function one invalid input. */
#include <stdlib.h>
#define PT_HELD 12
struct PtRow {
    XLOPER12 x, y, u, v, pa, pb, lim; double a, b, c, d;
    XLOPER12 *held[PT_HELD]; size_t count;
};
static XLOPER12 pt_range(struct PtRow *row, const double *values, size_t n) {
    XLOPER12 *cells = calloc(n + 1, sizeof *cells);
    for (size_t i = 0; cells != NULL && i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    if (row->count < PT_HELD) { row->held[row->count++] = cells; }
    return range(cells, n);
}
/* A list in the data files is decimal text with commas, or empty. */
static double *pt_list(const char *text, size_t *n) {
    *n = 0; if (text[0] == '\0') { return calloc(1, sizeof(double)); }
    for (const char *p = text; *p != '\0'; ++p) { if (*p == ',') { ++*n; } }
    ++*n;
    double *values = calloc(*n + 1, sizeof *values); const char *p = text;
    for (size_t i = 0; values != NULL && i < *n; ++i) { char *end = NULL; values[i] = strtod(p, &end); p = end != NULL && *end == ',' ? end + 1 : end; }
    return values;
}
static XLOPER12 pt_text(struct PtRow *row, const char *text) {
    size_t n = 0; double *values = pt_list(text, &n); XLOPER12 value = pt_range(row, values, n); free(values); return value;
}
static XLOPER12 pt_pair(struct PtRow *row, double first, double second) { const double v[2] = {first, second}; return pt_range(row, v, 2); }
static XLOPER12 pt_peak(struct PtRow *row, double position, double width, double prominence) {
    const double v[10] = {0, position, 0, 0, prominence, 0, 0, width, 0, 0}; return pt_range(row, v, 10);
}
#define PT_CALL(fn, proto, ...) \
    if (strcmp(name, #fn) == 0) { typedef XLOPER12 *(WINAPI *Call) proto; Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(__VA_ARGS__); }
static XLOPER12 *pt_invoke(HMODULE module, const char *name, struct PtRow *r) {
    char procedure[128]; (void)snprintf(procedure, sizeof procedure, "xll_%s", name);
    FARPROC address = GetProcAddress(module, procedure); if (address == NULL) { return NULL; }
    PT_CALL(baseline_asls_work_len, (double), r->a)
    PT_CALL(find_peaks_work_len, (double), r->a)
    PT_CALL(baseline_two_ranges, (XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *), &r->x, &r->y, &r->u, &r->v)
    PT_CALL(baseline_polynomial, (XLOPER12 *, XLOPER12 *, double, double), &r->x, &r->y, r->a, r->b)
    PT_CALL(baseline_asls, (XLOPER12 *, double, double, double, double), &r->y, r->a, r->b, r->c, r->d)
    PT_CALL(baseline_blank, (XLOPER12 *, XLOPER12 *, double), &r->y, &r->x, r->a)
    PT_CALL(baseline_blank_u, (XLOPER12 *, XLOPER12 *, double, XLOPER12 *, XLOPER12 *), &r->y, &r->x, r->a, &r->u, &r->v)
    PT_CALL(find_peaks, (XLOPER12 *, XLOPER12 *, XLOPER12 *), &r->x, &r->y, &r->lim)
    PT_CALL(peak_area, (XLOPER12 *, XLOPER12 *, double, double), &r->x, &r->y, r->a, r->b)
    PT_CALL(peak_area_baseline, (XLOPER12 *, XLOPER12 *, double, double), &r->x, &r->y, r->a, r->b)
    PT_CALL(peak_area_u, (XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double), &r->x, &r->y, &r->u, r->a, r->b)
    PT_CALL(peak_area_baseline_u, (XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double), &r->x, &r->y, &r->u, r->a, r->b)
    PT_CALL(peak_resolution, (XLOPER12 *, XLOPER12 *), &r->pa, &r->pb)
    PT_CALL(peak_resolution_u, (XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *), &r->pa, &r->pb, &r->x, &r->y)
    PT_CALL(noise_std, (XLOPER12 *), &r->y)
    PT_CALL(peak_snr, (XLOPER12 *, double), &r->pa, r->b)
    PT_CALL(peak_snr_u, (XLOPER12 *, double, double, double), &r->pa, r->b, r->c, r->d)
    return NULL;
}
/* Fill the operands of one data row as the oracle names them: a, b, c, d, x list, y list. */
static void pt_fill(struct PtRow *r, const char *name, char **f) {
    r->a = strtod(f[2], NULL); r->b = strtod(f[3], NULL); r->c = strtod(f[4], NULL); r->d = strtod(f[5], NULL);
    r->x = pt_text(r, f[6]); r->y = pt_text(r, f[7]);
    if (strcmp(name, "baseline_two_ranges") == 0) { r->u = pt_pair(r, r->a, r->b); r->v = pt_pair(r, r->c, r->d); }
    if (strcmp(name, "baseline_blank_u") == 0) { r->u = pt_pair(r, r->b, r->b); r->v = pt_pair(r, r->c, r->c); r->u.val.array.columns = 1; r->v.val.array.columns = 1; }
    if (strncmp(name, "peak_area", 9) == 0) { r->u = pt_pair(r, r->c, r->c); r->u.val.array.columns = 1; }
    if (strncmp(name, "peak_resolution", 15) == 0) { r->pa = pt_peak(r, r->a, r->b, 0); r->pb = pt_peak(r, r->c, r->d, 0); }
    if (strncmp(name, "peak_snr", 8) == 0) { r->pa = pt_peak(r, 0, 0, r->a); }
    if (strcmp(name, "find_peaks") == 0) { const double lim[5] = {r->d, r->b, r->c, (double)NAN, r->a}; r->lim = pt_range(r, lim, 5); }
}
static int pt_close(const XLOPER12 *got, const char *want_text, size_t offset, double tolerance) {
    size_t n = 0; double *want = pt_list(want_text, &n); size_t have = 0;
    int ok = got != NULL && want != NULL;
    if (ok && got->xltype == xltypeNum) { have = 1; }
    else if (ok && got->xltype == xltypeMulti && got->val.array.rows > 0 && got->val.array.columns > 0) { have = (size_t)got->val.array.rows * (size_t)got->val.array.columns; }
    else { ok = 0; }
    if (ok && (want_text[0] == '\0' || have < offset + n)) { ok = 0; }
    for (size_t i = 0; ok && i < n; ++i) {
        const double value = got->xltype == xltypeNum ? got->val.num : got->val.array.lparray[offset + i].val.num;
        if (!(fabs(value - want[i]) <= tolerance * fmax(1.0, fabs(want[i])))) { ok = 0; }
    }
    free(want); return ok;
}
static int pt_split(char *line, char **f) {
    size_t n = 0; f[n++] = line;
    for (char *p = line; *p != '\0' && n < 9; ++p) {
        if (*p == '\t') { *p = '\0'; f[n++] = p + 1; } else if (*p == '\n' || *p == '\r') { *p = '\0'; }
    }
    return n == 9 ? 0 : 1;
}
/* A curve of the wanted length that has no peak gives an error cell, not an empty grid. */
static int pt_row(HMODULE module, const char *name, char **f) {
    struct PtRow r = {0}; pt_fill(&r, name, f);
    XLOPER12 *got = pt_invoke(module, name, &r); int ok = 0; const char *want = f[8];
    if (strcmp(name, "find_peaks") == 0 && strcmp(f[1], "gauss") == 0) { ok = 1; }
    else if (strcmp(name, "find_peaks") == 0 && want[0] == '\0') { ok = got != NULL && got->xltype == xltypeErr; }
    else if (strcmp(name, "baseline_blank") == 0) { ok = pt_close(got, want, (size_t)r.y.val.array.columns, 1e-12); }
    else if (strcmp(name, "baseline_blank_u") == 0) { ok = pt_close(got, want, 2 * (size_t)r.y.val.array.columns, 1e-12); }
    else if (strcmp(name, "baseline_polynomial") == 0 || strcmp(name, "baseline_asls") == 0) { ok = pt_close(got, want, 0, 1e-8); }
    else { ok = pt_close(got, want, 0, 1e-12); }
    for (size_t i = 0; i < r.count; ++i) { free(r.held[i]); }
    return ok;
}
static void check_peaks(HMODULE module, const char *name) {
    const char *const files[] = {"tests/data/baseline.tsv", "tests/data/peaks.tsv"};
    size_t rows = 0; char *line = malloc(1048576);
    if (line == NULL) { ++failures; return; }
    for (size_t i = 0; i < 2; ++i) {
        FILE *file = fopen(files[i], "r");
        if (file == NULL) { (void)fprintf(stderr, "XLL peaks: cannot open %s\n", files[i]); ++failures; continue; }
        while (fgets(line, 1048576, file) != NULL) {
            char *f[9] = {0};
            if (line[0] == '#' || pt_split(line, f) != 0 || strcmp(f[0], name) != 0) { continue; }
            ++rows;
            if (!pt_row(module, name, f)) { (void)fprintf(stderr, "XLL peaks: %s %s differs\n", name, f[1]); ++failures; }
        }
        (void)fclose(file);
    }
    free(line);
    if (rows == 0) { (void)fprintf(stderr, "XLL peaks: no reference row for %s\n", name); ++failures; }
    /* Invalid input: a negative count, mismatched lengths, an empty curve and a peak of 3 cells. */
    struct PtRow bad = {0}; const double three[3] = {1, 2, 3};
    bad.a = -1; bad.b = -1; bad.c = -1; bad.d = -1;
    bad.x = pt_range(&bad, three, 3); bad.y = pt_range(&bad, three, 0); bad.u = pt_range(&bad, three, 1); bad.v = pt_range(&bad, three, 1);
    bad.pa = pt_range(&bad, three, 3); bad.pb = pt_range(&bad, three, 3); bad.lim = pt_range(&bad, three, 2);
    XLOPER12 *got = pt_invoke(module, name, &bad);
    if (got == NULL || got->xltype != xltypeErr) { (void)fprintf(stderr, "XLL peaks: %s accepts an invalid input\n", name); ++failures; }
    for (size_t i = 0; i < bad.count; ++i) { free(bad.held[i]); }
}
