#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h>
#include <minwindef.h> // IWYU pragma: export
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL supports 64-bit Windows only.
#endif
/* Excel C API facts: public Microsoft reference, own declarations.
   The largest union member occupies 24 bytes; the 4-byte type follows it.
   Alignment to 8 bytes adds 4 trailing bytes, giving 32 bytes in all. */
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t xbool;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(XLOPER12) == 32, "64-bit Excel operand size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "64-bit Excel type offset");
enum {
    xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeErr = 16,
    xltypeMulti = 64, xltypeMissing = 128, xltypeNil = 256, xltypeInt = 2048,
    xlbitXLFree = 0x1000, xlbitDLLFree = 0x4000,
    xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
    xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
    xlGetName = xlSpecial | 9, xlfRegister = 149, xlfUnregister = 201
};
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#endif
