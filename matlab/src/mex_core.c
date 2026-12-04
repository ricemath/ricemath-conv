/* Scalar MEX boundary. Copyright (c) 2026 Kevin J. Rice */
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
            mxIsSparse(prhs[j]) || mxGetNumberOfDimensions(prhs[j]) !=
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
