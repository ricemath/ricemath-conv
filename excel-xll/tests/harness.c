#include "xll_abi.h"
#include "ricemath_conv.h"
#include <minwindef.h>
#include <winnt.h>
#include <winnls.h>
#include <stringapiset.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stdint.h>
#include <stddef.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

static int failures;
_Static_assert(xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002, "special callback numbers");
_Static_assert(xlfRegister == 149 && xlerrNum == 36 && xlerrValue == 15, "registration and error numbers");
static const char *const names[] = {
#define UDF(fn, id, shape, help) "CONV." #id,
#include "udf_list.h"
#undef UDF
};
static unsigned seen[sizeof names / sizeof names[0]];
static const char *const procedures[] = {
#define UDF(fn, id, shape, help) "xll_" #fn,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {
#define LEN2 "QBB$"
#define LEN3 "QBBB$"
#define UDF(fn, id, shape, help) shape,
#include "udf_list.h"
#undef UDF
#undef LEN2
#undef LEN3
};
static int text_is(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; }
    }
    return 1;
}
static void record_registration(XLOPER12 **args, XLOPER12 *result) {
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (!text_is(args[3], names[i])) { continue; }
        ++seen[i];
        if (!text_is(args[2], types[i]) || !text_is(args[6], "ricemath conv") || !text_is(args[1], procedures[i])) { ++failures; }
        result->xltype = xltypeNum; result->val.num = (double)(i + 1); return;
    }
    ++failures;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName && count == 0) {
        result->xltype = xltypeStr; result->val.str = module;
    } else if (fn == xlFree && count == 1) { return xlretSuccess; }
    else if (fn == xlCoerce && count >= 1) { *result = *args[0]; }
    else if (fn == xlfRegister && count >= 10) { record_registration(args, result); }
    else if (fn != xlfUnregister) { ++failures; return 1; }
    return xlretSuccess;
}
static void check_result(const XLOPER12 *result, int32_t code, size_t expected) {
    double number = (double)expected;
    if (result == NULL) { ++failures; return; }
    if (code == RM_CONV_OK) {
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &result->val.num, sizeof actual_bits);
        memcpy(&expected_bits, &number, sizeof expected_bits);
        if (result->xltype != xltypeNum || actual_bits != expected_bits) { ++failures; }
    } else if (result->xltype != xltypeErr || result->val.err != xlerrNum) { ++failures; }
}
#define CHECK_LEN2(fn) static void check_##fn(HMODULE module) { \
    typedef XLOPER12 *(WINAPI *Call)(double, double); \
    FARPROC udf_address = GetProcAddress(module, "xll_" #fn); Call call = NULL; \
    memcpy((void *)&call, (const void *)&udf_address, sizeof call); \
    if (call == NULL) { ++failures; return; } \
    size_t out = 0; int32_t code = rm_conv_##fn(10, 4, &out, NULL); \
    check_result(call(10, 4), code, out); \
    check_result(call(0, 4), RM_CONV_INVALID_INPUT, 0); \
    check_result(call(10, 0), RM_CONV_INVALID_INPUT, 0); \
    check_result(call(-1, 4), RM_CONV_INVALID_INPUT, 0); \
    check_result(call(0x1p63, 0x1p63), RM_CONV_NO_VALUE, 0); \
    check_result(call(NAN, 4), RM_CONV_INVALID_INPUT, 0); \
    check_result(call(1.5, 4), RM_CONV_INVALID_INPUT, 0); \
    check_result(call(0x1p64, 4), RM_CONV_INVALID_INPUT, 0); \
}
#define CHECK_LEN3(fn) static void check_##fn(HMODULE module) { \
    typedef XLOPER12 *(WINAPI *Call)(double, double, double); \
    FARPROC udf_address = GetProcAddress(module, "xll_" #fn); Call call = NULL; \
    memcpy((void *)&call, (const void *)&udf_address, sizeof call); \
    if (call == NULL) { ++failures; return; } \
    for (int32_t mode = 0; mode <= 2; ++mode) { \
        size_t out = 0; int32_t code = rm_conv_##fn(10, 4, mode, &out, NULL); \
        check_result(call(10, 4, (double)mode), code, out); \
    } \
    check_result(call(0, 4, 0), RM_CONV_INVALID_INPUT, 0); \
    check_result(call(10, 4, 3), RM_CONV_INVALID_INPUT, 0); \
    check_result(call(0x1p63, 0x1p63 + 2048, 0), RM_CONV_NO_VALUE, 0); \
    check_result(call(4, 10, 2), RM_CONV_INVALID_INPUT, 0); \
    check_result(call(10, 4, 0.5), RM_CONV_INVALID_INPUT, 0); \
    check_result(call(10, 4, INFINITY), RM_CONV_INVALID_INPUT, 0); \
}
#define UDF(fn, id, shape, help) CHECK_##shape(fn)
#include "udf_list.h"
#undef UDF
#include "replay.c"
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    FARPROC address = GetProcAddress(module, "xlAutoOpen"); Lifecycle open = NULL;
    memcpy((void *)&open, (const void *)&address, sizeof open);
    if (open == NULL || open() != 1) { ++failures; }
    for (size_t i = 0; i < sizeof seen / sizeof seen[0]; ++i) { if (seen[i] != 1) { ++failures; } }
#define UDF(fn, id, shape, help) check_##fn(module);
#include "udf_list.h"
#undef UDF
    failures += replay(module, argc > 2 ? argv[2] : NULL);
    address = GetProcAddress(module, "xlAutoClose"); Lifecycle close = NULL;
    memcpy((void *)&close, (const void *)&address, sizeof close);
    if (close == NULL || close() != 1) { ++failures; }
    (void)FreeLibrary(module);
    (void)printf("XLL: four registrations and UDF checks, %d failures\n", failures);
    return failures == 0 ? 0 : 1;
}
