/* MEX boundary. Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <stdbool.h>
#include <limits.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_conv.h"

typedef struct {
    const char *name;
    int nargs;
    int32_t (*call)(const double *, bool, double *, RmConvErrorDetail *);
    mxArray *(*vector)(const mxArray **, bool);
} Entry;

static double checked(double value, bool size)
{
    const double limit = size ? ldexp(1.0, (int)(sizeof(size_t) * CHAR_BIT)) : 2147483648.0;
    if (!isfinite(value) || trunc(value) != value || value >= limit ||
        value < (size ? 0.0 : -2147483648.0)) {
        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Integer argument out of range");
    }
    return value;
}

static void check_code(int32_t code, const RmConvErrorDetail *detail)
{
    if (code != 0) {
        char identifier[80];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:conv:%s",
            rm_conv_error_kind_name(code));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
}

static size_t add_size(size_t a, size_t b)
{
    if (a > SIZE_MAX - b) { mexErrMsgIdAndTxt("ricemath:conv:no_value", "Size overflow"); }
    return a + b;
}

static size_t mul_size(size_t a, size_t b)
{
    if (b != 0 && a > SIZE_MAX / b) {
        mexErrMsgIdAndTxt("ricemath:conv:no_value", "Size overflow");
    }
    return a * b;
}

static void *buffer(size_t count, size_t width)
{
    return mxCalloc(count == 0 ? 1 : mul_size(count, width), count == 0 ? width : 1);
}

static double number(const mxArray *a, size_t i)
{
    return mxIsSingle(a) ? (double)((const float *)mxGetData(a))[i] : mxGetPr(a)[i];
}

static double scalar(const mxArray *a, bool size)
{
    if (mxGetNumberOfElements(a) != 1) {
        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Expected a scalar");
    }
    return checked(number(a, 0), size);
}

static void *input(const mxArray *a, bool single, bool integer)
{
    const size_t count = mxGetNumberOfElements(a);
    const size_t width = single ? sizeof(float) : sizeof(double);
    void *data = buffer(count, integer ? sizeof(size_t) : width);
    for (size_t i = 0; i < count; ++i) {
        const double value = number(a, i);
        if (integer) { ((size_t *)data)[i] = (size_t)checked(value, true); }
        else if (single) { ((float *)data)[i] = (float)value; }
        else { ((double *)data)[i] = value; }
    }
    return data;
}

static double real_scalar(const mxArray *a)
{
    if (mxGetNumberOfElements(a) != 1) {
        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Expected a scalar");
    }
    return number(a, 0);
}

static size_t output_size(size_t nx, size_t nk, int32_t mode)
{
    size_t count = 0;
    RmConvErrorDetail detail = {0};
    check_code(rm_conv_output_len(nx, nk, mode, &count, &detail), &detail);
    return count;
}

#include "ricemath_conv_mex_table.h"

static const Entry *lookup(const char *name)
{
    for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (strcmp(name, entries[i].name) == 0) { return &entries[i]; }
    }
    mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Unknown function");
    return NULL;
}

static mxArray *functions(void)
{
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    mxArray *result = mxCreateCellMatrix((mwSize)(count + 1), 1);
    for (size_t i = 0; i < count; ++i) {
        mxSetCell(result, (mwIndex)i, mxCreateString(entries[i].name));
    }
    mxSetCell(result, (mwIndex)count, mxCreateString("version"));
    return result;
}

static void validate(const Entry *entry, int nrhs, const mxArray *prhs[])
{
    if (nrhs != entry->nargs + 1) {
        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Wrong argument count");
    }
    for (int j = 1; j < nrhs; ++j) {
        if ((!mxIsDouble(prhs[j]) && !mxIsSingle(prhs[j])) || mxIsComplex(prhs[j]) ||
            mxIsSparse(prhs[j])) {
            mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Expected full real floating arrays");
        }
        if (entry->vector != NULL) {
            if (mxGetNumberOfDimensions(prhs[j]) > 2 ||
                (mxGetM(prhs[j]) > 1 && mxGetN(prhs[j]) > 1)) {
                mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Expected a real vector");
            }
        } else if (mxGetNumberOfDimensions(prhs[j]) !=
            mxGetNumberOfDimensions(prhs[1]) || memcmp(mxGetDimensions(prhs[j]),
            mxGetDimensions(prhs[1]), (size_t)mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Expected matching real arrays");
        }
    }
}

static mxArray *evaluate(const Entry *entry, int nrhs, const mxArray *prhs[])
{
    validate(entry, nrhs, prhs);
    bool single = false;
    for (int j = 1; j < nrhs; ++j) { single = single || mxIsSingle(prhs[j]); }
    if (entry->vector != NULL) { return entry->vector(prhs + 1, single); }
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
        mxGetDimensions(prhs[1]), single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (size_t i = 0; i < mxGetNumberOfElements(result); ++i) {
        double args[8] = {0};
        for (int j = 1; j < nrhs; ++j) {
            args[j - 1] = mxIsSingle(prhs[j]) ?
                (double)((const float *)mxGetData(prhs[j]))[i] : mxGetPr(prhs[j])[i];
        }
        double value = 0;
        RmConvErrorDetail detail = {0};
        const int32_t code = entry->call(args, single, &value, &detail);
        if (code != 0) {
            char identifier[80];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:conv:%s",
                rm_conv_error_kind_name(code));
            mxDestroyArray(result);
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
        }
        if (single) { ((float *)mxGetData(result))[i] = (float)value; }
        else { mxGetPr(result)[i] = value; }
    }
    return result;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0])) {
        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Expected a function name and one output");
    }
    char *name = mxArrayToString(prhs[0]);
    const bool version = strcmp(name, "version") == 0;
    const bool listing = strcmp(name, "functions") == 0;
    if ((version || listing) && nrhs != 1) {
        mxFree(name);
        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Command takes no arguments");
    }
    const Entry *entry = (version || listing) ? NULL : lookup(name);
    mxFree(name);
    if (version) { plhs[0] = mxCreateString(rm_conv_version()); }
    else if (listing) { plhs[0] = functions(); }
    else { plhs[0] = evaluate(entry, nrhs, prhs); }
}
