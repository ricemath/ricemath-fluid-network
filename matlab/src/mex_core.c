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
typedef int32_t (*SliceCall)(const mxArray **, mxArray **, RmFluidnetworkErrorDetail *);
typedef struct { const char *name; int inputs; SliceCall wide; SliceCall narrow; } SliceEntry;
static size_t vector_count(const mxArray *arg, size_t width) {
    if (!mxIsDouble(arg) || mxIsComplex(arg) || mxIsSparse(arg) ||
        mxGetNumberOfDimensions(arg) != 2 || (mxGetNumberOfElements(arg) != 0 &&
        (width == 1 ? (mxGetM(arg) != 1 && mxGetN(arg) != 1) : mxGetN(arg) != width))) {
        bad_input();
    }
    return mxGetNumberOfElements(arg) / width;
}
static double scalar_number(const mxArray *arg) {
    if (vector_count(arg, 1) != 1) { bad_input(); }
    return read_number(arg, 0);
}
static const mxArray *member_array(const mxArray *arg, const char *name) {
    if (!mxIsStruct(arg) || mxGetNumberOfElements(arg) != 1) { bad_input(); }
    const mxArray *value = mxGetField(arg, 0, name);
    if (value == NULL) { bad_input(); }
    return value;
}
static double scalar_member(const mxArray *arg, const char *name) {
    return scalar_number(member_array(arg, name));
}
static size_t scratch_bytes(size_t count) {
    /* Each staged model/result item fits 128 bytes, including alignment padding. */
    if (count >= SIZE_MAX / 128 - 1) { bad_input(); }
    return (count + 1) * 128;
}
static void loss_callback(size_t index, double q, double *pair, void *ctx) {
    mxArray *input[3] = {(mxArray *)ctx, mxCreateDoubleScalar((double)index),
                         mxCreateDoubleScalar(q)};
    mxArray *output = NULL;
    const int status = mexCallMATLAB(1, &output, 3, input, "feval");
    pair[0] = NAN; pair[1] = NAN;
    if (status == 0 && output != NULL && mxIsDouble(output) &&
        !mxIsComplex(output) && mxGetNumberOfElements(output) == 2) {
        pair[0] = read_number(output, 0); pair[1] = read_number(output, 1);
    }
    if (output != NULL) { mxDestroyArray(output); }
    mxDestroyArray(input[1]); mxDestroyArray(input[2]);
}
static void loss_callback_f32(size_t index, float q, float *pair, void *ctx) {
    double values[2];
    loss_callback(index, (double)q, values, ctx);
    pair[0] = (float)values[0]; pair[1] = (float)values[1];
}
static void check_status(int32_t status, const RmFluidnetworkErrorDetail *detail) {
    if (status != 0) {
        char identifier[100];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:fluidnetwork:%s",
                       rm_fluidnetwork_error_kind_name(status));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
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
        check_status(status, &detail);
        for (int col = 0; col < entry->outputs; ++col) {
            ((double *)mxGetData(*output))[item + count * (size_t)col] = values[col];
        }
    }
}
static void evaluate_slice(const SliceEntry *entry, mxArray **output,
                           int nrhs, const mxArray **prhs) {
    if (nrhs != entry->inputs + 2 || !mxIsLogicalScalar(prhs[1])) { bad_input(); }
    RmFluidnetworkErrorDetail detail = {0};
    const SliceCall call = mxIsLogicalScalarTrue(prhs[1]) ? entry->narrow : entry->wide;
    check_status(call(prhs + 2, output, &detail), &detail);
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
    const size_t slices = sizeof(slice_entries) / sizeof(slice_entries[0]);
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix((mwSize)(count + slices + 1), 1);
        mxSetCell(plhs[0], 0, mxCreateString("version"));
        for (size_t i = 0; i < count; ++i) {
            mxSetCell(plhs[0], (mwIndex)(i + 1), mxCreateString(entries[i].name));
        }
        for (size_t i = 0; i < slices; ++i) {
            mxSetCell(plhs[0], (mwIndex)(count + i + 1), mxCreateString(slice_entries[i].name));
        }
        return;
    }
    for (size_t i = 0; i < slices; ++i) {
        const SliceEntry *entry = &slice_entries[i];
        if (strcmp(name, entry->name) == 0) {
            evaluate_slice(entry, &plhs[0], nrhs, prhs);
            return;
        }
    }
    for (size_t i = 0; i < count; ++i) {
        if (strcmp(name, entries[i].name) == 0) {
            evaluate(&entries[i], &plhs[0], nrhs, prhs);
            return;
        }
    }
    bad_input();
}
