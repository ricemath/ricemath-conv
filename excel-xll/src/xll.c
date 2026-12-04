#include "xll_abi.h"
#include "ricemath_conv.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <stddef.h>
#include <math.h>
#include <string.h>

static ExcelCallback excel;
static _Thread_local XLOPER12 result;
static size_t registered;
static XLOPER12 *finish(int32_t code, size_t value) {
    int32_t kind = rm_conv_error_kind(code);
    result.xltype = kind == RM_CONV_OK ? xltypeNum : xltypeErr;
    if (kind == RM_CONV_OK) { result.val.num = (double)value; }
    else { result.val.err = kind == RM_CONV_INVALID_INPUT || kind == RM_CONV_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
static int integer(double value, size_t *out) {
    /* Exclude 2^64 before conversion: SIZE_MAX rounds upward as a double. */
    if (!(value >= 0 && value < 0x1p64) || floor(value) != value) { return 0; }
    *out = (size_t)value; return 1;
}
typedef int32_t (*Length2)(size_t, size_t, size_t *, RmConvErrorDetail *);
typedef int32_t (*Length3)(size_t, size_t, int32_t, size_t *, RmConvErrorDetail *);
static XLOPER12 *length2(Length2 fn, double nx, double nk) {
    size_t x = 0; size_t k = 0; size_t out = 0;
    if (!integer(nx, &x) || !integer(nk, &k)) { return finish(RM_CONV_INVALID_INPUT, 0); }
    int32_t code = fn(x, k, &out, NULL); return finish(code, out);
}
static XLOPER12 *length3(Length3 fn, double nx, double nk, double mode) {
    size_t x = 0; size_t k = 0; size_t m = 0; size_t out = 0;
    if (!integer(nx, &x) || !integer(nk, &k) || !integer(mode, &m) || m > 2) { return finish(RM_CONV_INVALID_INPUT, 0); }
    int32_t code = fn(x, k, (int32_t)m, &out, NULL); return finish(code, out);
}
#define LEN2(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double nx, double nk); \
    XLOPER12 *WINAPI xll_##fn(double nx, double nk) { return length2(rm_conv_##fn, nx, nk); }
#define LEN3(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double nx, double nk, double mode); \
    XLOPER12 *WINAPI xll_##fn(double nx, double nk, double mode) { return length3(rm_conv_##fn, nx, nk, mode); }
#define UDF(fn, id, shape, help) shape(fn)
#include "udf_list.h"
#undef UDF
#undef LEN2
#undef LEN3
struct Row { const char *procedure; const char *types; const char *name; const char *arguments; const char *help; int count; };
static const struct Row rows[] = {
#define LEN2 "QBB$"
#define LEN3 "QBBB$"
#define ARGS_LEN2 "nx,nk"
#define ARGS_LEN3 "nx,nk,mode"
#define COUNT_LEN2 2
#define COUNT_LEN3 3
#define UDF(fn, id, shape, help) {"xll_" #fn, shape, "CONV." #id, ARGS_##shape, help, COUNT_##shape},
#include "udf_list.h"
#undef UDF
#undef LEN2
#undef LEN3
};
static XLOPER12 registrations[sizeof rows / sizeof rows[0]];
static void text(XLOPER12 *value, XCHAR buffer[256], const char *ascii) {
    size_t n = strlen(ascii);
    if (n > 255) { n = 255; }
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)ascii[i]; }
    buffer[0] = (XCHAR)n; value->xltype = xltypeStr; value->val.str = buffer;
}
int WINAPI xlAutoClose(void) {
    while (registered > 0) {
        --registered;
        XLOPER12 *args[] = {&registrations[registered]}; XLOPER12 ignored = {0};
        (void)excel(xlfUnregister, 1, args, &ignored);
    }
    return 1;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&excel, (const void *)&address, sizeof excel);
    if (excel == NULL) { return 0; }
    if (registered != 0) { return 1; }
    XLOPER12 module = {0};
    if (excel(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        const struct Row *row = &rows[i]; XLOPER12 operands[13] = {0};
        XLOPER12 *args[13]; XCHAR strings[13][256];
        for (size_t j = 0; j < 13; ++j) { args[j] = &operands[j]; text(args[j], strings[j], ""); }
        *args[0] = module;
        text(args[1], strings[1], row->procedure); text(args[2], strings[2], row->types);
        text(args[3], strings[3], row->name); text(args[4], strings[4], row->arguments);
        args[5]->xltype = xltypeNum; args[5]->val.num = 1;
        text(args[6], strings[6], "ricemath conv"); text(args[9], strings[9], row->help);
        text(args[10], strings[10], "Signal length in samples, nonnegative integer.");
        text(args[11], strings[11], "Kernel length in samples, nonnegative integer.");
        text(args[12], strings[12], "Mode code: 0 full, 1 same, 2 valid (unitless integer).");
        if (registered >= sizeof registrations / sizeof registrations[0] ||
            excel(xlfRegister, 10 + row->count, args, &registrations[registered]) != xlretSuccess ||
            registrations[registered].xltype != xltypeNum) { ok = 0; break; }
        ++registered;
    }
    XLOPER12 *free_args[] = {&module}; (void)excel(xlFree, 1, free_args, NULL);
    if (!ok) { (void)xlAutoClose(); }
    return ok;
}
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return finish(RM_CONV_UNKNOWN_ERROR, 0); }
    text(&result, name, "ricemath conv"); return &result;
}
