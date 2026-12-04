/* One gateway translation unit; adapters are generated from the C header. */
#include <math.h>
#include <string.h>
#include <stdio.h>
#include "mex.h"
#include "ricemath_fluidnetwork.h"
typedef int32_t (*Call)(const mxArray **, size_t, double *, RmFluidnetworkErrorDetail *);
typedef struct { const char *name; int inputs; int outputs; Call wide; Call narrow; } Entry;
static void bad_input(void) {
    mexErrMsgIdAndTxt("ricemath:fluidnetwork:invalid_input", "Invalid gateway arguments.");
}
static double read_number(const mxArray *arg, size_t item) {
    return ((const double *)mxGetData(arg))[item];
}
static size_t read_size_t(double value) {
    if (!isfinite(value) || value < 0 || value >= (double)SIZE_MAX || floor(value) != value) {
        bad_input();
    }
    return (size_t)value;
}
static int32_t read_int32_t(double value) {
    if (!isfinite(value) || value < INT32_MIN || value > INT32_MAX || floor(value) != value) {
        bad_input();
    }
    return (int32_t)value;
}
#include "ricemath_fluidnetwork_mex_table.h"
static void evaluate(const Entry *entry, mxArray **output, int nrhs, const mxArray **prhs) {
    if (nrhs != entry->inputs + 2 || !mxIsLogicalScalar(prhs[1])) { bad_input(); }
    const size_t count = mxGetNumberOfElements(prhs[2]);
    for (int arg = 2; arg < nrhs; ++arg) {
        if (!mxIsDouble(prhs[arg]) || mxIsComplex(prhs[arg]) || mxIsSparse(prhs[arg]) ||
            mxGetNumberOfElements(prhs[arg]) != count) { bad_input(); }
    }
    *output = mxCreateDoubleMatrix((mwSize)count, (mwSize)entry->outputs, mxREAL);
    for (size_t item = 0; item < count; ++item) {
        double values[3] = {0};
        RmFluidnetworkErrorDetail detail = {0};
        const Call call = mxIsLogicalScalarTrue(prhs[1]) ? entry->narrow : entry->wide;
        const int32_t status = call(prhs + 2, item, values, &detail);
        if (status != 0) {
            char identifier[100];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:fluidnetwork:%s",
                           rm_fluidnetwork_error_kind_name(status));
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
        }
        for (int col = 0; col < entry->outputs; ++col) {
            ((double *)mxGetData(*output))[item + count * (size_t)col] = values[col];
        }
    }
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[100];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { bad_input(); }
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_fluidnetwork_version());
        return;
    }
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix((mwSize)(count + 1), 1);
        mxSetCell(plhs[0], 0, mxCreateString("version"));
        for (size_t i = 0; i < count; ++i) {
            mxSetCell(plhs[0], (mwIndex)(i + 1), mxCreateString(entries[i].name));
        }
        return;
    }
    for (size_t i = 0; i < count; ++i) {
        if (strcmp(name, entries[i].name) == 0) {
            evaluate(&entries[i], &plhs[0], nrhs, prhs);
            return;
        }
    }
    bad_input();
}
