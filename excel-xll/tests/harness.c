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
#define VERSION "Q$"
#define LEN2 "QBB$"
#define LEN3 "QBBB$"
#define LEN1 "QB$"
#define COST "QBBBB$"
#define CHOOSE "QBBBB$"
#define CIRC "QQQ$"
#define CIRC2 "QQBQB$"
#define DIRECT "QQQB$"
#define FFT "QQQB$"
#define BATCH "QQQQB$"
#define AXIS "QQQBQB$"
#define STREAM "QQQB$"
#define FIR "QQQ$"
#define WIENER "QQQB$"
#define NSR "QQQQ$"
#define GCV "QQQB$"
#define RL "QQQB$"
#define EXT_CONVOLVE_U "QQQQQB$"
#define EXT_CORRELATE_U "QQQQQB$"
#define EXT_FFTCONVOLVE_U "QQQQQB$"
#define EXT_FFTCORRELATE_U "QQQQQB$"
#define EXT_OACONVOLVE_U "QQQQQB$"
#define EXT_OACORRELATE_U "QQQQQB$"
#define EXT_CIRCULAR_CONVOLVE_U "QQQQQ$"
#define EXT_CIRCULAR_CORRELATE_U "QQQQQ$"
#define EXT_WIENER_DECONVOLVE_U "QQQBQ$"
#define EXT_WIENER_DECONVOLVE_NSR_U "QQQQQ$"
#define EXT_TIKHONOV_LCURVE_U "QQQQ$"
#define EXT_TIKHONOV_LCURVE "QQQ$"
#define EXT_TIKHONOV_GCV_U "QQQBQ$"
#define EXT_OUTPUT_LEN_3D "QQQB$"
#define EXT_U3_WORK_LEN "QQQB$"
#define EXT_CIRCULAR_CONVOLVE_3D "QQQQQ$"
#define EXT_CONVOLVE_3D "QQQQQB$"
#define EXT_CONVOLVE_3D_U "QQQQQQQB$"
#define EXT_CONVOLVE_EXACT "QQQ$"
#define RS_UPFIRDN_LEN "QBBBB$"
#define RS_UPFIRDN "QQQBB$"
#define RS_UPFIRDN_U "QQQBBQ$"
#define RS_RESAMPLE_POLY_LEN "QBBB$"
#define RS_KAISER_FILTER_LEN "QBBB$"
#define RS_KAISER_LOWPASS "QBBBB$"
#define RS_RESAMPLE_POLY "QQBBQ$"
#define RS_RESAMPLE_POLY_U "QQBBQQ$"
#define RS_RESAMPLE_POLY_KAISER "QQBBBB$"
#define RS_RESAMPLE_FOURIER "QQB$"
#define RS_RESAMPLE_FOURIER_U "QQBQ$"
#define RS_SAVGOL_COEFFS_WORK_LEN "QBB$"
#define RS_SAVGOL_FILTER_WORK_LEN "QBB$"
#define RS_SAVGOL_COEFFS "QBBBB$"
#define RS_SAVGOL_FILTER "QQBBBBBB$"
#define RS_SAVGOL_FILTER_U "QQBBBBBBQ$"
#define RS_GAUSSIAN_KERNEL_LEN "QBB$"
#define RS_GAUSSIAN_KERNEL "QBBB$"
#define RS_GAUSSIAN_FILTER_1D "QQBBBBB$"
#define RS_GAUSSIAN_FILTER_1D_U "QQBBBBBQ$"
#define RS_GAUSSIAN_FILTER_2D "QQQQBBB$"
#define RS_GAUSSIAN_FILTER_3D "QQQQBBB$"
#define PK_LEN "QB$"
#define PK_TWO_RANGES "QQQQQ$"
#define PK_POLY "QQQBB$"
#define PK_ASLS "QQBBBB$"
#define PK_BLANK "QQQB$"
#define PK_BLANK_U "QQQBQQ$"
#define PK_FIND "QQQQ$"
#define PK_AREA "QQQBB$"
#define PK_AREA_U "QQQQBB$"
#define PK_RES "QQQ$"
#define PK_RES_U "QQQQQ$"
#define PK_NOISE "QQ$"
#define PK_SNR "QQB$"
#define PK_SNR_U "QQBBB$"
#define UDF(fn, id, shape, help) shape,
#include "udf_list.h"
#undef UDF
#undef VERSION
#undef LEN2
#undef LEN3
#undef LEN1
#undef COST
#undef CHOOSE
#undef CIRC
#undef CIRC2
#undef DIRECT
#undef FFT
#undef BATCH
#undef AXIS
#undef STREAM
#undef FIR
#undef WIENER
#undef NSR
#undef GCV
#undef RL
};
static int text_is(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; }
    }
    return 1;
}
static void record_registration(int count, XLOPER12 **args, XLOPER12 *result) {
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (!text_is(args[3], names[i])) { continue; }
        ++seen[i];
        if (strcmp(names[i], "CONV.VERSION") == 0 && (count != 10 || !text_is(args[4], ""))) { ++failures; }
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
    else if (fn == xlfRegister && count >= 10) { record_registration(count, args, result); }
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
/* Given the loaded XLL, when VERSION is called repeatedly, then it returns the C version as text. */
static void check_version(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Call)(void);
    FARPROC address = GetProcAddress(module, "xll_version"); Call call = NULL;
    memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { (void)fprintf(stderr, "XLL missing xll_version\n"); ++failures; return; }
    const char *expected = rm_conv_version();
    if (expected == NULL || *expected == '\0') { ++failures; return; }
    for (size_t i = 0; i < 2; ++i) {
        const XLOPER12 *value = call();
        if (value == NULL || !text_is(value, expected)) { ++failures; }
    }
}
struct Operands;
static XLOPER12 *invoke_VERSION(FARPROC address, struct Operands *unused);
#include "replay.inc"
static XLOPER12 *invoke_VERSION(FARPROC address, struct Operands *unused) {
    typedef XLOPER12 *(WINAPI *Call)(void); Call call = NULL;
    (void)unused;
    memcpy((void *)&call, (const void *)&address, sizeof call); return call();
}
#include "docs.inc"
#include "resample.inc"
#include "peaks.inc"
#define CHECK_VERSION(fn)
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
#define CHECK_LEN1(fn) static void check_##fn(HMODULE module) { size_t n=0; int32_t code=rm_conv_##fn(4,&n,NULL); double wire[]={ 4 }; double want[8]={0}; want[0]=(double)n; n=1; struct Operands o={0}; if (code!=0 || !unpack("LEN1",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } free(o.cells); }
#define CHECK_COST(fn) static void check_##fn(HMODULE module) { size_t n=0; int32_t code=rm_conv_##fn(0,4,1,0,&n,NULL); double wire[]={ 0,4,1,0 }; double want[8]={0}; want[0]=(double)n; n=1; struct Operands o={0}; if (code!=0 || !unpack("COST",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } free(o.cells); }
#define CHECK_CHOOSE(fn) static void check_##fn(HMODULE module) { size_t n=0; int32_t choice=0; int32_t code=rm_conv_##fn(4,1,0,1,&choice,NULL); double wire[]={ 4,1,0,1 }; double want[8]={0}; want[0]=(double)choice; n=1; struct Operands o={0}; if (code!=0 || !unpack("CHOOSE",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } free(o.cells); }
#define CHECK_CIRC(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.out, v.no, &n, NULL); double wire[]={ 4,1,2,3,4,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("CIRC",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_CIRC2(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; v.a=2; v.b=1; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.a, v.k, v.nk, v.b, v.out, v.no, &n, NULL); double wire[]={ 2,1,4,1,2,3,4,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("CIRC2",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_DIRECT(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.k, v.nk, (int32_t)v.a, v.out, v.no, &n, NULL); double wire[]={ 0,4,1,2,3,4,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("DIRECT",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_FFT(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.k, v.nk, (int32_t)v.a, v.scratch, v.ns, v.out, v.no, &n, NULL); double wire[]={ 0,4,1,2,3,4,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("FFT",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_BATCH(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.indices, v.nz, v.k, v.nk, (int32_t)v.a, v.scratch, v.ns, v.out, v.no, &n, NULL); double wire[]={ 0,4,2,1,2,3,4,2,2,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("BATCH",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_AXIS(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.indices, v.b, v.k, v.nk, (int32_t)v.a, v.scratch, v.ns, v.lane, v.nl, v.out, v.no, &n, NULL); double wire[]={ 2,2,1,0,4,1,2,3,4,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("AXIS",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_STREAM(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; v.a=2; v.nl=0; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.a, v.scratch, v.ns, v.lane, v.nl, v.out, v.no, &n, NULL); double wire[]={ 2,4,1,2,3,4,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("STREAM",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_FIR(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; v.nl=0; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.lane, v.nl, v.out, v.no, &n, NULL); double wire[]={ 4,1,2,3,4,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("FIR",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_WIENER(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.k, v.nk, 1, v.scratch, v.ns, v.out, v.no, &n, NULL); double wire[]={ 1,4,1,2,3,4,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("WIENER",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_NSR(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; v.nz=4; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.z, v.nz, v.scratch, v.ns, v.out, v.no, &n, NULL); double wire[]={ 4,1,1,2,3,4,1,1,1,1,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("NSR",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_GCV(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; (void)v; size_t n=0; double score=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.k, v.nk, 1, v.scratch, v.ns, &score, NULL); double wire[]={ 1,4,1,2,3,4,1 }; double want[8]={0}; want[0]=score; n=1; struct Operands o={0}; if (code!=0 || !unpack("GCV",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#define CHECK_RL(fn) static void check_##fn(HMODULE module) { double x[]={1,2,3,4}; double k[]={1}; double z[]={1,1,1,1}; double out[8]={0}; double lane[32]={0}; size_t indices[]={2,2}; RmConvComplex scratch[64]={{0}}; struct { double *x,*k,*z,*out,*lane; size_t nx,nk,nz,no,ns,nl,a,b; size_t *indices; RmConvComplex *scratch; } v={x,k,z,out,lane,4,1,2,8,64,32,0,1,indices,scratch}; v.a=1; (void)v; size_t n=0; int32_t code=rm_conv_##fn(v.x, v.nx, v.k, v.nk, v.a, v.lane, v.nl, v.out, v.no, &n, NULL); double wire[]={ 1,4,1,2,3,4,1 }; double want[8]={0}; memcpy(want,out,n*sizeof *want); struct Operands o={0}; if (code!=0 || !unpack("RL",wire,sizeof wire/sizeof wire[0],&o) || !equal_result(invoke(module,#fn,&o),want,n,code)) { (void)fprintf(stderr,"XLL valid: rm_conv_%s differs\n",#fn); ++failures; } if (o.cells!=NULL) { o.x.val.array.lparray[0].xltype=xltypeErr; if (!equal_result(invoke(module,#fn,&o),NULL,0,RM_CONV_INVALID_INPUT)) { ++failures; } } free(o.cells); }
#include "extended.inc"
#define CHECK_EXT_CONVOLVE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_CORRELATE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_FFTCONVOLVE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_FFTCORRELATE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_OACONVOLVE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_OACORRELATE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_CIRCULAR_CONVOLVE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_CIRCULAR_CORRELATE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_WIENER_DECONVOLVE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_WIENER_DECONVOLVE_NSR_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_TIKHONOV_LCURVE_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_TIKHONOV_LCURVE(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_TIKHONOV_GCV_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_OUTPUT_LEN_3D(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_U3_WORK_LEN(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_CIRCULAR_CONVOLVE_3D(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_CONVOLVE_3D(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_CONVOLVE_3D_U(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_EXT_CONVOLVE_EXACT(fn) static void check_##fn(HMODULE module) { check_extended(module, #fn); }
#define CHECK_RS_UPFIRDN_LEN(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_UPFIRDN(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_UPFIRDN_U(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_RESAMPLE_POLY_LEN(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_KAISER_FILTER_LEN(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_KAISER_LOWPASS(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_RESAMPLE_POLY(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_RESAMPLE_POLY_U(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_RESAMPLE_POLY_KAISER(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_RESAMPLE_FOURIER(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_RESAMPLE_FOURIER_U(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_SAVGOL_COEFFS_WORK_LEN(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_SAVGOL_FILTER_WORK_LEN(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_SAVGOL_COEFFS(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_SAVGOL_FILTER(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_SAVGOL_FILTER_U(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_GAUSSIAN_KERNEL_LEN(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_GAUSSIAN_KERNEL(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_GAUSSIAN_FILTER_1D(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_GAUSSIAN_FILTER_1D_U(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_GAUSSIAN_FILTER_2D(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_RS_GAUSSIAN_FILTER_3D(fn) static void check_##fn(HMODULE module) { (void)module; }
#define CHECK_PK_LEN(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_TWO_RANGES(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_POLY(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_ASLS(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_BLANK(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_BLANK_U(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_FIND(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_AREA(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_AREA_U(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_RES(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_RES_U(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_NOISE(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_SNR(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define CHECK_PK_SNR_U(fn) static void check_##fn(HMODULE module) { check_peaks(module, #fn); }
#define UDF(fn, id, shape, help) CHECK_##shape(fn)
#include "udf_list.h"
#undef UDF
/* A name that the page lists on its "Not in this language:" line needs no UDF. */
static int named_on_page(const char *name) {
    FILE *page=fopen("docs/excel-xll.md","r");
    if (page==NULL) { return 0; }
    static char text[4096]; int found=0;
    while (fgets(text,sizeof text,page)!=NULL) {
        if (strncmp(text,"Not in this language: ",22)!=0) { continue; }
        const char *at=text+22; const size_t length=strlen(name);
        while (at!=NULL && *at!='\0') {
            const int end=at[length]==','||at[length]=='\n'||at[length]=='\0';
            if (strncmp(at,name,length)==0 && end) { found=1; break; }
            at=strchr(at,','); if (at!=NULL) { ++at; while (*at==' ') { ++at; } }
        }
    }
    (void)fclose(page); return found;
}
static int export_coverage(void) {
    FILE *file=fopen("capi/include/ricemath_conv.h","r");
    if (file==NULL) { return 1; }
    char line[2048]; int missing=shape_of("version")==NULL ? 1 : 0;
    while (fgets(line,sizeof line,file)!=NULL) {
        char name[128]={0};
        if (sscanf(line,"int32_t rm_conv_%127[a-zA-Z0-9_]",name)!=1 || strstr(name,"_f32")!=NULL || strcmp(name,"error_kind")==0) { continue; }
        if (shape_of(name)==NULL && !named_on_page(name)) { (void)fprintf(stderr,"XLL missing UDF: rm_conv_%s\n",name); ++missing; }
    }
    (void)fclose(file); return missing;
}
int main(int argc, char **argv) {
    failures += export_coverage();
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
    check_version(module);
    failures += check_docs(module);
    failures += check_resample_rows(module);
    failures += check_resample_doc(module);
    failures += replay(module, argc > 2 ? argv[2] : NULL);
    address = GetProcAddress(module, "xlAutoClose"); Lifecycle close = NULL;
    memcpy((void *)&close, (const void *)&address, sizeof close);
    if (close == NULL || close() != 1) { ++failures; }
    (void)FreeLibrary(module);
    (void)printf("XLL: %u registrations and UDF checks, %d failures\n", (unsigned)(sizeof names / sizeof names[0]), failures);
    return failures == 0 ? 0 : 1;
}
