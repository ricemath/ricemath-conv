/* .Call wrappers over the C library (ricemath_conv.h). The R functions check
   argument types; the library checks the values. */
#include <string.h>

#define R_NO_REMAP
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>

#include "ricemath_conv.h"

/* The numbers match the calls in R/functions.R. */
enum {
    OP_CONVOLVE, OP_CORRELATE, OP_CIRCULAR_CONVOLVE, OP_CIRCULAR_CORRELATE,
    OP_FFTCONVOLVE, OP_FFTCORRELATE, OP_OACONVOLVE, OP_OACORRELATE,
    OP_CONVOLVE_AUTO, OP_CORRELATE_AUTO, OP_CIRCULAR_CONVOLVE_2D,
    OP_CIRCULAR_CORRELATE_2D, OP_BATCH_CONVOLVE, OP_BATCH_CORRELATE,
    OP_AXIS_CONVOLVE, OP_AXIS_CORRELATE, OP_OVERLAP_SAVE, OP_DIRECT_FIR,
    OP_WIENER, OP_WIENER_NSR, OP_TIKHONOV, OP_RICHARDSON_LUCY
};
enum {
    SZ_OUTPUT_LEN, SZ_FFT_LEN, SZ_FFT_SCRATCH_LEN, SZ_OA_BLOCK_LEN,
    SZ_OA_SCRATCH_LEN, SZ_STREAM_SCRATCH_LEN, SZ_WIENER_SCRATCH_LEN,
    SZ_METHOD_COST, SZ_CHOOSE_METHOD
};

/* A failed call becomes a list; R turns it into a condition. */
static SEXP failure(int32_t status, const RmConvErrorDetail *d)
{
    char field[sizeof d->field + 1], reason[sizeof d->reason + 1];
    const char *names[] = {"code", "kind", "field", "reason", ""};
    SEXP res = PROTECT(Rf_mkNamed(VECSXP, names));
    memcpy(field, d->field, sizeof d->field);
    field[sizeof d->field] = '\0';
    memcpy(reason, d->reason, sizeof d->reason);
    reason[sizeof d->reason] = '\0';
    SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(status));
    SET_VECTOR_ELT(res, 1, Rf_mkString(rm_conv_error_kind_name(status)));
    SET_VECTOR_ELT(res, 2, Rf_mkString(field));
    SET_VECTOR_ELT(res, 3, Rf_mkString(reason));
    UNPROTECT(1);
    return res;
}

#define T double
#define CX RmConvComplex
#define S(name) name##_f64
#define L(name) rm_conv_##name
#include "kernels.h"
#undef T
#undef CX
#undef S
#undef L
#define T float
#define CX RmConvComplex_f32
#define S(name) name##_f32
#define L(name) rm_conv_##name##_f32
#include "kernels.h"

static SEXP rmr_call(SEXP op, SEXP single, SEXP x, SEXP k, SEXP p, SEXP aux)
{
    int code = Rf_asInteger(op);
    return Rf_asLogical(single) ? call_f32(code, x, k, p, aux) : call_f64(code, x, k, p, aux);
}

static SEXP rmr_size(SEXP op, SEXP single, SEXP p)
{
    int code = Rf_asInteger(op);
    return Rf_asLogical(single) ? size_f32(code, REAL(p)) : size_f64(code, REAL(p));
}

static SEXP rmr_error_kind(SEXP code)
{
    return Rf_ScalarInteger(rm_conv_error_kind(Rf_asInteger(code)));
}

static SEXP rmr_error_kind_name(SEXP code)
{
    return Rf_mkString(rm_conv_error_kind_name(Rf_asInteger(code)));
}

static SEXP rmr_version(void)
{
    return Rf_mkString(rm_conv_version());
}

#include "new_bindings.h"
#include "resample_bindings.h"

static const R_CallMethodDef calls[] = {
    {"rmr_native", (DL_FUNC)&rmr_native, 2},
    {"rmr_resample", (DL_FUNC)&rmr_resample, 2},
    {"rmr_call", (DL_FUNC)&rmr_call, 6},
    {"rmr_size", (DL_FUNC)&rmr_size, 3},
    {"rmr_error_kind", (DL_FUNC)&rmr_error_kind, 1},
    {"rmr_error_kind_name", (DL_FUNC)&rmr_error_kind_name, 1},
    {"rmr_version", (DL_FUNC)&rmr_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathconv(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
