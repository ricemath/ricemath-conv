/* Included by harness.c: replays tests/data/resample.tsv and tests/data/smoothing.tsv (read in place)
   through the exported UDFs at the tolerances of tests/resample.rs and tests/smoothing.rs. */
#include <stdlib.h>
#define RS_HELD 8
struct RsRow { XLOPER12 *held[RS_HELD]; size_t count; char *f[12]; };
static double rs_num(const char *text) { return strtod(text, NULL); }
static size_t rs_count(const char *text) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 1;
    for (const char *p = text; *p != '\0'; ++p) { if (*p == ',') { ++n; } }
    return n;
}
/* Parse a comma separated list into doubles; the caller frees the result. */
static double *rs_list(const char *text, size_t *n) {
    *n = rs_count(text);
    double *values = calloc(*n + 1, sizeof *values);
    const char *p = text;
    for (size_t i = 0; values != NULL && i < *n; ++i) {
        char *end = NULL; values[i] = strtod(p, &end); p = end != NULL && *end == ',' ? end + 1 : end;
    }
    return values;
}
static XLOPER12 rs_cells(struct RsRow *row, const double *values, size_t n) {
    XLOPER12 *cells = calloc(n + 1, sizeof *cells);
    for (size_t i = 0; cells != NULL && values != NULL && i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    if (row->count < RS_HELD) { row->held[row->count++] = cells; }
    return range(cells, n);
}
static XLOPER12 rs_text(struct RsRow *row, const char *text) {
    size_t n = 0; double *values = rs_list(text, &n); XLOPER12 value = rs_cells(row, values, n); free(values); return value;
}
static int32_t rs_edge_code(const char *name) {
    static const char *const edges[] = {"reflect", "nearest", "constant", "periodic"};
    for (int32_t i = 0; i < 4; ++i) { if (strcmp(name, edges[i]) == 0) { return i; } }
    return 4;
}
/* The UDF result must be a row (or rows) of columns equal to the wanted list within the tolerance. */
static int rs_close(const XLOPER12 *got, const char *want_text, double tolerance, int32_t line) {
    size_t n = 0; double *want = rs_list(want_text, &n); int ok = got != NULL && got->xltype == xltypeMulti && got->val.array.rows >= line + 1 && (size_t)got->val.array.columns == n;
    for (size_t i = 0; ok && i < n; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[(size_t)line * n + i];
        ok = cell->xltype == xltypeNum && fabs(cell->val.num - want[i]) <= tolerance;
    }
    free(want); return ok;
}
static int rs_number(const XLOPER12 *got, double want) {
    return got != NULL && got->xltype == xltypeNum && got->val.num == want;
}
/* One replayed row: the parsed numbers and arguments that every case function reads. */
struct RsCase {
    HMODULE module; struct RsRow *r; char **f; const char *name;
    double a, b, c, d, e, up, down, scale, tol;
    XLOPER12 x, h, s, aux; size_t nx, ns; double *sv;
};
typedef int (*RsRun)(struct RsCase *);
struct RsEntry { const char *name; RsRun run; };
typedef XLOPER12 *(WINAPI *RsXhh)(XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *RsXhhU)(XLOPER12 *, XLOPER12 *, double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Rs4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Rs3)(double, double, double);
typedef XLOPER12 *(WINAPI *Rs2)(double, double);
typedef XLOPER12 *(WINAPI *RsPoly)(XLOPER12 *, double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *RsPolyU)(XLOPER12 *, double, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *RsPolyK)(XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(WINAPI *RsFourier)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *RsFourierU)(XLOPER12 *, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Sg)(XLOPER12 *, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *SgU)(XLOPER12 *, double, double, double, double, double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *G1)(XLOPER12 *, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *G1U)(XLOPER12 *, double, double, double, double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Gn)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double);
/* Look up the exported UDF "xll_<name>" and store its address in the function pointer at slot. */
static void rs_load(HMODULE module, const char *name, void *slot, size_t size) {
    char procedure[128]; (void)snprintf(procedure, sizeof procedure, "xll_%s", name);
    FARPROC address = GetProcAddress(module, procedure); memcpy(slot, (const void *)&address, size);
}
/* The standard deviation list of a row, widened to one value for each sample. */
static XLOPER12 rs_wide(const struct RsCase *k) {
    double *wide = calloc(k->nx + 1, sizeof *wide);
    for (size_t i = 0; wide != NULL && i < k->nx; ++i) { wide[i] = k->ns == 1 ? k->sv[0] : k->sv[i]; }
    XLOPER12 value = rs_cells(k->r, wide, k->nx); free(wide); return value;
}
static int rs_upfirdn(struct RsCase *k) {
    RsXhh call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_close(call(&k->x, &k->h, k->up, k->down), k->f[7], 0, 0);
}
static int rs_upfirdn_u(struct RsCase *k) {
    RsXhhU call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call); XLOPER12 std = rs_wide(k);
    return call != NULL && rs_close(call(&k->x, &k->h, k->up, k->down, &std), k->f[7], 1e-13, 1);
}
static int rs_upfirdn_len(struct RsCase *k) {
    Rs4 call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return k->ns == 2 && call != NULL && rs_number(call(k->sv[0], k->sv[1], k->up, k->down), rs_num(k->f[7]));
}
static int rs_poly_len(struct RsCase *k) {
    Rs3 call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_number(call(rs_num(k->f[4]), k->up, k->down), rs_num(k->f[7]));
}
static int rs_kaiser_len(struct RsCase *k) {
    Rs3 call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_number(call(k->up, k->down, rs_num(k->f[4])), rs_num(k->f[7]));
}
static int rs_kaiser_lowpass(struct RsCase *k) {
    Rs4 call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return k->ns == 2 && call != NULL && rs_close(call(k->up, k->down, k->sv[0], k->sv[1]), k->f[7], k->tol, 0);
}
static int rs_poly(struct RsCase *k) {
    RsPoly call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_close(call(&k->x, k->up, k->down, &k->h), k->f[7], 1e-13 * k->scale, 0);
}
static int rs_poly_u(struct RsCase *k) {
    RsPolyU call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call); XLOPER12 std = rs_wide(k);
    return call != NULL && rs_close(call(&k->x, k->up, k->down, &k->h, &std), k->f[7], k->tol, 1);
}
static int rs_poly_kaiser(struct RsCase *k) {
    RsPolyK call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return k->ns == 2 && call != NULL
        && rs_close(call(&k->x, k->up, k->down, k->sv[0], k->sv[1]), k->f[7], 1e-13 * k->scale, 0);
}
static int rs_fourier(struct RsCase *k) {
    RsFourier call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_close(call(&k->x, (double)rs_count(k->f[7])), k->f[7], k->tol, 0);
}
static int rs_fourier_u(struct RsCase *k) {
    RsFourierU call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    const XLOPER12 *got = call == NULL ? NULL : call(&k->x, k->up, &k->s);
    return got != NULL && got->xltype == xltypeMulti && got->val.array.rows == 2 && (double)got->val.array.columns == k->up;
}
static int rs_run_table(struct RsCase *k, const struct RsEntry *table, size_t count) {
    for (size_t i = 0; i < count; ++i) { if (strcmp(k->name, table[i].name) == 0) { return table[i].run(k); } }
    return 1;
}
static int rs_row_resample(HMODULE module, struct RsRow *r, const char *name) {
    static const struct RsEntry table[] = {
        {"upfirdn", rs_upfirdn}, {"upfirdn_u", rs_upfirdn_u}, {"upfirdn_len", rs_upfirdn_len},
        {"resample_poly_len", rs_poly_len}, {"kaiser_filter_len", rs_kaiser_len},
        {"kaiser_lowpass", rs_kaiser_lowpass}, {"resample_poly", rs_poly}, {"resample_poly_u", rs_poly_u},
        {"resample_poly_kaiser", rs_poly_kaiser}, {"resample_fourier", rs_fourier},
        {"resample_fourier_u", rs_fourier_u}};
    char **f = r->f; struct RsCase k = {.module = module, .r = r, .f = f, .name = name};
    k.scale = rs_num(f[8]); k.up = rs_num(f[2]); k.down = rs_num(f[3]); k.tol = 1e-13 * (k.scale > 1 ? k.scale : 1);
    k.x = rs_text(r, f[5]); k.h = rs_text(r, f[6]); k.s = rs_text(r, f[4]);
    k.nx = rs_count(f[5]); k.sv = rs_list(f[4], &k.ns);
    int ok = rs_run_table(&k, table, sizeof table / sizeof table[0]); free(k.sv); return ok;
}
static int rs_len_work(struct RsCase *k) {
    Rs2 call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_number(call(k->a, k->b), rs_num(k->f[9]));
}
static int rs_coeffs(struct RsCase *k) {
    Rs4 call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_close(call(k->a, k->b, k->c, k->d), k->f[9], 1e-13, 0);
}
static int rs_savgol(struct RsCase *k) {
    Sg call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_close(call(&k->x, k->a, k->b, k->c, k->d, k->e, 0), k->f[9], 1e-12, 0);
}
static int rs_savgol_u(struct RsCase *k) {
    SgU call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_close(call(&k->x, k->a, k->b, k->c, k->d, k->e, 0, &k->aux), k->f[9], 1e-12, 1);
}
static int rs_kernel_len(struct RsCase *k) {
    Rs2 call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_number(call(k->a, k->c), rs_num(k->f[9]));
}
static int rs_kernel(struct RsCase *k) {
    Rs3 call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_close(call(k->a, k->b, k->c), k->f[9], 1e-13, 0);
}
static int rs_gauss1(struct RsCase *k) {
    G1 call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_close(call(&k->x, k->a, k->b, k->c, k->e, 0), k->f[9], 1e-13, 0);
}
static int rs_gauss1_u(struct RsCase *k) {
    G1U call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    return call != NULL && rs_close(call(&k->x, k->a, k->b, k->c, k->e, 0, &k->aux), k->f[9], 1e-13, 1);
}
static int rs_gaussn(struct RsCase *k) {
    char *parts[4] = {NULL, NULL, NULL, NULL}; char *context = NULL; size_t n = 0;
    for (char *part = strtok_s(k->f[8], "|", &context); part != NULL && n < 4; part = strtok_s(NULL, "|", &context)) { parts[n++] = part; }
    Gn call = NULL; rs_load(k->module, k->name, (void *)&call, sizeof call);
    if (n != 4 || call == NULL) { return 0; }
    XLOPER12 shape = rs_text(k->r, parts[0]); XLOPER12 sigma = rs_text(k->r, parts[1]); XLOPER12 order = rs_text(k->r, parts[2]);
    return rs_close(call(&k->x, &shape, &sigma, &order, rs_num(parts[3]), k->e, 0), k->f[9], 1e-13, 0);
}
static int rs_row_smoothing(HMODULE module, struct RsRow *r, const char *name) {
    static const struct RsEntry table[] = {
        {"savgol_coeffs_work_len", rs_len_work}, {"savgol_filter_work_len", rs_len_work},
        {"savgol_coeffs", rs_coeffs}, {"savgol_filter", rs_savgol}, {"savgol_filter_u", rs_savgol_u},
        {"gaussian_kernel_len", rs_kernel_len}, {"gaussian_kernel", rs_kernel},
        {"gaussian_filter_1d", rs_gauss1}, {"gaussian_filter_1d_u", rs_gauss1_u},
        {"gaussian_filter_2d", rs_gaussn}, {"gaussian_filter_3d", rs_gaussn}};
    char **f = r->f; struct RsCase k = {.module = module, .r = r, .f = f, .name = name};
    k.a = rs_num(f[2]); k.b = rs_num(f[3]); k.c = rs_num(f[4]); k.d = rs_num(f[5]);
    k.e = (double)rs_edge_code(f[6]); k.x = rs_text(r, f[7]); k.aux = rs_text(r, f[8]);
    return rs_run_table(&k, table, sizeof table / sizeof table[0]);
}
static void rs_release(struct RsRow *r) { for (size_t i = 0; i < r->count; ++i) { free(r->held[i]); } r->count = 0; }
static int rs_replay_file(HMODULE module, const char *path, int smoothing, size_t *checked) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL: cannot open %s\n", path); return 1; }
    char *line = malloc(65536); int failed = 0;
    while (line != NULL && fgets(line, 65536, file) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        struct RsRow r = {0}; char *context = NULL; size_t n = 0;
        for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && n < 10; part = strtok_s(NULL, "\t\r\n", &context)) { r.f[n++] = part; }
        if (n < 9 + (smoothing ? 1u : 0u)) { ++failed; continue; }
        char name[96]; (void)snprintf(name, sizeof name, "%.90s", r.f[0]);
        int ok = smoothing ? rs_row_smoothing(module, &r, name) : rs_row_resample(module, &r, name);
        if (!ok) { (void)fprintf(stderr, "XLL resample: %s %s differs\n", name, r.f[1]); ++failed; }
        ++*checked; rs_release(&r);
    }
    free(line); (void)fclose(file); return failed;
}
/* Given invalid input, when a UDF runs, then it returns #NUM! and not a number. */
static int rs_invalid(HMODULE module) {
    int failed = 0; const double one[] = {1, 2}; struct RsRow r = {0}; XLOPER12 x = rs_cells(&r, one, 2); XLOPER12 h = rs_cells(&r, one, 1);
    RsPoly poly = NULL; rs_load(module, "resample_poly", (void *)&poly, sizeof poly);
    Rs4 len = NULL; rs_load(module, "upfirdn_len", (void *)&len, sizeof len);
    Rs2 kernel = NULL; rs_load(module, "gaussian_kernel_len", (void *)&kernel, sizeof kernel);
    const XLOPER12 *a = poly == NULL ? NULL : poly(&x, 0, 1, &h);
    failed += a == NULL || a->xltype != xltypeErr || a->val.err != xlerrNum;
    const XLOPER12 *b = len == NULL ? NULL : len(2, 1, 1, 0);
    failed += b == NULL || b->xltype != xltypeErr || b->val.err != xlerrNum;
    const XLOPER12 *c = kernel == NULL ? NULL : kernel(-1, 4);
    failed += c == NULL || c->xltype != xltypeErr || c->val.err != xlerrNum;
    rs_release(&r); return failed;
}
static int check_resample_rows(HMODULE module) {
    size_t checked = 0;
    int failed = rs_replay_file(module, "tests/data/resample.tsv", 0, &checked) + rs_replay_file(module, "tests/data/smoothing.tsv", 1, &checked) + rs_invalid(module);
    if (checked < 100) { ++failed; }
    (void)printf("XLL resample: %llu reference rows, %d failures\n", (unsigned long long)checked, failed);
    return failed;
}
/* The documented example: the gate evaluates these UDF calls and compares them with docs/excel-xll.md. */
static int rs_print(const XLOPER12 *value, const char *name, char *line, size_t capacity) {
    int count = snprintf(line, capacity, "%s:", name);
    if (value == NULL || count < 0 || (size_t)count >= capacity) { return 0; }
    size_t used = (size_t)count;
    if (value->xltype == xltypeErr) { count = snprintf(line + used, capacity - used, " #NUM!"); return count > 0; }
    if (value->xltype == xltypeNum) { count = snprintf(line + used, capacity - used, " %.12g", value->val.num); return count > 0; }
    if (value->xltype != xltypeMulti || value->val.array.lparray == NULL) { return 0; }
    for (int32_t i = 0; i < value->val.array.columns; ++i) {
        count = snprintf(line + used, capacity - used, " %.12g", value->val.array.lparray[i].val.num);
        if (count < 0 || (size_t)count >= capacity - used) { return 0; }
        used += (size_t)count;
    }
    return 1;
}
static int rs_example(HMODULE module, char lines[5][256]) {
    struct RsRow r = {0}; const double xs[] = {1, 2}; const double hs[] = {1, 1};
    XLOPER12 x = rs_cells(&r, xs, 2); XLOPER12 h = rs_cells(&r, hs, 2);
    RsXhh fir = NULL; rs_load(module, "upfirdn", (void *)&fir, sizeof fir);
    Rs3 poly_len = NULL; rs_load(module, "resample_poly_len", (void *)&poly_len, sizeof poly_len);
    Rs2 kernel_len = NULL; rs_load(module, "gaussian_kernel_len", (void *)&kernel_len, sizeof kernel_len);
    Rs4 coeffs = NULL; rs_load(module, "savgol_coeffs", (void *)&coeffs, sizeof coeffs);
    RsPoly poly = NULL; rs_load(module, "resample_poly", (void *)&poly, sizeof poly);
    int ok = fir != NULL && poly_len != NULL && kernel_len != NULL && coeffs != NULL && poly != NULL;
    ok = ok && rs_print(fir(&x, &h, 2, 1), "upfirdn", lines[0], 256) && rs_print(poly_len(10, 3, 2), "resample_poly_len", lines[1], 256)
        && rs_print(kernel_len(1, 4), "gaussian_kernel_len", lines[2], 256) && rs_print(coeffs(5, 2, 0, 1), "savgol_coeffs", lines[3], 256)
        && rs_print(poly(&x, 0, 1, &h), "resample_poly", lines[4], 256);
    rs_release(&r); return ok;
}
static int check_resample_doc(HMODULE module) {
    char expected[5][256] = {{0}};
    if (!rs_example(module, expected)) { (void)fprintf(stderr, "XLL docs: could not evaluate the resampling example\n"); return 1; }
    for (size_t i = 0; i < 5; ++i) { (void)puts(expected[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r"); char line[2048]; int found = 0; int failed = 0;
    while (file != NULL && fgets(line, sizeof line, file) != NULL) {
        if (strcmp(line, "<!-- expected output of the XLL resample example -->\n") != 0) { continue; }
        found = 1; failed += fgets(line, sizeof line, file) == NULL || strcmp(line, "```text\n") != 0;
        for (size_t i = 0; i < 5 && failed == 0; ++i) {
            failed += fgets(line, sizeof line, file) == NULL; line[strcspn(line, "\r\n")] = '\0';
            if (strcmp(line, expected[i]) != 0) { (void)fprintf(stderr, "XLL docs: resample line %llu differs: %s\n", (unsigned long long)i + 1, line); ++failed; }
        }
    }
    if (file != NULL) { (void)fclose(file); }
    if (!found || file == NULL) { (void)fprintf(stderr, "XLL docs: missing resample example marker\n"); ++failed; }
    return failed;
}
