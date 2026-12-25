/* One gateway translation unit; adapters are generated from the C header. */
#include <math.h>
#include <string.h>
#include <stdio.h>
#include <stdbool.h>
#include "mex.h"
#include "ricemath_fluidnetwork.h"
#include "ricemath_fluid_network_uncertain.h"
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
static size_t scratch_bytes(size_t count) {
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
static mxArray *empty_matrix(void) {
    return mxCreateDoubleMatrix(0, 0, mxREAL);
}
static void clear_error(mxArray **err) {
    if (err != NULL) { *err = empty_matrix(); }
}
static double u64_number(uint64_t value) {
    return (double)value;
}
/* High bytes of a C status are the 1-based argument position; -1 means none. */
static double argument_position(int32_t status) {
    if (status < 256) {
        return -1.0;
    }
    const int32_t position = status / 256 - 1;
    return (double)position;
}
static mxArray *detail_struct(int32_t status, const RmFluidnetworkErrorDetail *detail) {
    const char *names[] = {
        "status", "kind_name", "field", "reason", "set", "position",
        "expected", "found", "index", "expected_value", "found_value"
    };
    mxArray *out = mxCreateStructMatrix(1, 1, 11, names);
    mxSetField(out, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_fluidnetwork_error_kind_name(status)));
    mxSetField(out, 0, "field", mxCreateString(detail->field));
    mxSetField(out, 0, "reason", mxCreateString(detail->reason));
    mxSetField(out, 0, "set", mxCreateDoubleScalar((double)detail->set));
    mxSetField(out, 0, "position", mxCreateDoubleScalar(argument_position(status)));
    mxSetField(out, 0, "expected", mxCreateDoubleScalar(u64_number(detail->expected)));
    mxSetField(out, 0, "found", mxCreateDoubleScalar(u64_number(detail->found)));
    mxSetField(out, 0, "index", mxCreateDoubleScalar(u64_number(detail->index)));
    mxSetField(out, 0, "expected_value", mxCreateDoubleScalar(detail->expected_value));
    mxSetField(out, 0, "found_value", mxCreateDoubleScalar(detail->found_value));
    return out;
}
static void check_status(int32_t status, const RmFluidnetworkErrorDetail *detail) {
    if (status != 0) {
        char identifier[100];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:fluidnetwork:%s",
                       rm_fluidnetwork_error_kind_name(status));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
}
static void report_status(int32_t status, const RmFluidnetworkErrorDetail *detail,
                          mxArray **result, mxArray **err) {
    if (status == 0) {
        if (err != NULL) {
            *err = empty_matrix();
        }
        return;
    }
    if (err != NULL) {
        if (*result != NULL) {
            mxDestroyArray(*result);
        }
        *result = empty_matrix();
        *err = detail_struct(status, detail);
        return;
    }
    if (*result != NULL) {
        mxDestroyArray(*result);
        *result = NULL;
    }
    check_status(status, detail);
}
/* Copy a MATLAB char row to a NUL-ended byte string; the caller frees it. */
static char *text_copy(const mxArray *arg, size_t *length) {
    if (!mxIsChar(arg) || mxGetNumberOfDimensions(arg) != 2 || mxGetM(arg) > 1) { bad_input(); }
    const size_t size = mxGetNumberOfElements(arg) + 1;
    char *buffer = mxCalloc(size, 1);
    if (mxGetString(arg, buffer, (mwSize)size) != 0) { bad_input(); }
    *length = strlen(buffer);
    return buffer;
}
static mxArray *text_value(RmText text) {
    char *buffer = mxCalloc(text.len + 1, 1);
    if (text.len != 0) { (void)memcpy(buffer, text.data, text.len); }
    mxArray *value = mxCreateString(buffer);
    mxFree(buffer);
    return value;
}
static double widen_value(double value) { return value; }
static double widen_value_f32(float value) { return (double)value; }
static double narrow_value(double value) { return value; }
static float narrow_value_f32(double value) { return (float)value; }
#define HT double
#define SUF
#include "mex_hand.h"
#undef HT
#undef SUF
#define HT float
#define SUF _f32
#include "mex_hand.h"
#undef HT
#undef SUF
#define HAND(name) {#name, 0, adapt_##name, adapt_##name##_f32}
static const SliceEntry hand_entries[] = {
    HAND(controls_apply_time), HAND(controls_apply_pressure), HAND(controls_apply_rules),
    HAND(inp_times_read), HAND(inp_pattern_read), HAND(inp_curve_read), HAND(inp_pump_read),
    HAND(inp_valve_read), HAND(inp_convert_si),
};
static const int hand_inputs[] = {7, 6, 7, 1, 2, 2, 2, 2, 2};
#define MEASURED_MAX_IN 6
#define MEASURED_MAX_OUT 3
typedef struct { double value[MEASURED_MAX_OUT]; double std_dev[MEASURED_MAX_OUT];
                 int32_t note[MEASURED_MAX_OUT]; double grad[MEASURED_MAX_IN * MEASURED_MAX_OUT]; } Propagated;
typedef int32_t (*WideProp)(const double *, const double *, const double *, double *, double *,
                            int32_t *, double *, RmFluidnetworkErrorDetail *);
typedef int32_t (*NarrowProp)(const float *, const float *, const float *, float *, float *,
                              int32_t *, float *, RmFluidnetworkErrorDetail *);
typedef struct { const char *name; const char *names; int inputs; int outputs;
                 WideProp wide; NarrowProp narrow; } MeasuredEntry;
#include "ricemath_fluidnetwork_mex_table.h"
#include "ricemath_fluidnetwork_mex_measured.h"
static void evaluate(const Entry *entry, mxArray **output, mxArray **err,
                     int nrhs, const mxArray **prhs) {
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
            report_status(status, &detail, output, err);
            return;
        }
        for (int col = 0; col < entry->outputs; ++col) {
            ((double *)mxGetData(*output))[item + count * (size_t)col] = values[col];
        }
    }
    clear_error(err);
}
static void evaluate_slice(const SliceEntry *entry, mxArray **output, mxArray **err,
                           int nrhs, const mxArray **prhs) {
    if (nrhs != entry->inputs + 2 || !mxIsLogicalScalar(prhs[1])) { bad_input(); }
    RmFluidnetworkErrorDetail detail = {0};
    const SliceCall calls[2] = {entry->wide, entry->narrow};
    mxArray *produced = NULL;
    const int32_t status = calls[mxIsLogicalScalarTrue(prhs[1])](prhs + 2, &produced, &detail);
    report_status(status, &detail, &produced, err);
    *output = produced == NULL ? empty_matrix() : produced;
}
static const MeasuredEntry *find_measured(const char *name) {
    const size_t total = sizeof(measured_entries) / sizeof(measured_entries[0]);
    for (size_t i = 0; i < total; ++i) {
        if (strcmp(name, measured_entries[i].name) == 0) { return &measured_entries[i]; }
    }
    bad_input();
    return NULL;
}
static int32_t run_measured(const MeasuredEntry *entry, bool narrow, const double *x,
                            const double *s, Propagated *out, RmFluidnetworkErrorDetail *detail) {
    if (!narrow) {
        return entry->wide(x, s, NULL, out->value, out->std_dev, out->note, out->grad, detail);
    }
    float fx[MEASURED_MAX_IN] = {0};
    float fs[MEASURED_MAX_IN] = {0};
    float fv[MEASURED_MAX_OUT] = {0};
    float fd[MEASURED_MAX_OUT] = {0};
    float fg[MEASURED_MAX_IN * MEASURED_MAX_OUT] = {0};
    for (int i = 0; i < MEASURED_MAX_IN; ++i) { fx[i] = (float)x[i]; fs[i] = (float)s[i]; }
    const int32_t status = entry->narrow(fx, fs, NULL, fv, fd, out->note, fg, detail);
    for (int k = 0; k < MEASURED_MAX_OUT; ++k) {
        out->value[k] = (double)fv[k]; out->std_dev[k] = (double)fd[k];
    }
    for (int i = 0; i < MEASURED_MAX_IN * MEASURED_MAX_OUT; ++i) { out->grad[i] = (double)fg[i]; }
    return status;
}
static mxArray *measured_struct(const MeasuredEntry *entry, const Propagated *out) {
    const char *names[] = {"value", "std_dev", "gradient", "note", "text", "inputs"};
    const mwSize rows = (mwSize)entry->outputs;
    const mwSize cols = (mwSize)entry->inputs;
    mxArray *result = mxCreateStructMatrix(1, 1, 6, names);
    mxArray *value = mxCreateDoubleMatrix(rows, 1, mxREAL);
    mxArray *dev = mxCreateDoubleMatrix(rows, 1, mxREAL);
    mxArray *note = mxCreateDoubleMatrix(rows, 1, mxREAL);
    mxArray *grad = mxCreateDoubleMatrix(rows, cols, mxREAL);
    mxArray *text = mxCreateCellMatrix(rows, 1);
    mxArray *inputs = mxCreateCellMatrix(1, cols);
    for (mwSize k = 0; k < rows; ++k) {
        ((double *)mxGetData(value))[k] = out->value[k];
        ((double *)mxGetData(dev))[k] = out->std_dev[k];
        ((double *)mxGetData(note))[k] = (double)out->note[k];
        mxSetCell(text, k, mxCreateString(rm_fluid_network_note_text(out->note[k])));
        for (mwSize i = 0; i < cols; ++i) {
            ((double *)mxGetData(grad))[k + rows * i] = out->grad[k * cols + i];
        }
    }
    const char *cursor = entry->names;
    for (mwSize i = 0; i < cols; ++i) {
        const char *end = strchr(cursor, ' ');
        const size_t length = end == NULL ? strlen(cursor) : (size_t)(end - cursor);
        char label[40] = {0};
        (void)memcpy(label, cursor, length < sizeof(label) - 1 ? length : sizeof(label) - 1);
        mxSetCell(inputs, i, mxCreateString(label));
        cursor += end == NULL ? length : length + 1;
    }
    mxSetField(result, 0, "value", value); mxSetField(result, 0, "std_dev", dev);
    mxSetField(result, 0, "gradient", grad); mxSetField(result, 0, "note", note);
    mxSetField(result, 0, "text", text); mxSetField(result, 0, "inputs", inputs);
    return result;
}
/* Arguments: "measured", function name, single flag, values row, standard deviations row. */
static void evaluate_measured(mxArray **output, mxArray **err, int nrhs, const mxArray **prhs) {
    char name[100];
    if (nrhs != 5 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof(name)) != 0 ||
        !mxIsLogicalScalar(prhs[2])) { bad_input(); }
    const MeasuredEntry *entry = find_measured(name);
    if (entry == NULL) { bad_input(); return; }
    const size_t width = (size_t)entry->inputs;
    if (vector_count(prhs[3], 1) != width || vector_count(prhs[4], 1) != width) { bad_input(); }
    double x[MEASURED_MAX_IN] = {0};
    double s[MEASURED_MAX_IN] = {0};
    for (size_t i = 0; i < width; ++i) { x[i] = read_number(prhs[3], i); s[i] = read_number(prhs[4], i); }
    Propagated out = {{0}, {0}, {0}, {0}};
    RmFluidnetworkErrorDetail detail = {0};
    const int32_t status = run_measured(entry, mxIsLogicalScalarTrue(prhs[2]), x, s, &out, &detail);
    mxArray *produced = status == 0 ? measured_struct(entry, &out) : NULL;
    report_status(status, &detail, &produced, err);
    *output = produced == NULL ? empty_matrix() : produced;
}
static bool run_hand(const char *name, mxArray **output, mxArray **err, int nrhs,
                     const mxArray **prhs) {
    for (size_t i = 0; i < sizeof(hand_entries) / sizeof(hand_entries[0]); ++i) {
        if (strcmp(name, hand_entries[i].name) == 0) {
            SliceEntry entry = hand_entries[i];
            entry.inputs = hand_inputs[i];
            evaluate_slice(&entry, output, err, nrhs, prhs);
            return true;
        }
    }
    return false;
}
static mxArray *list_functions(void) {
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    const size_t slices = sizeof(slice_entries) / sizeof(slice_entries[0]);
    const size_t hands = sizeof(hand_entries) / sizeof(hand_entries[0]);
    mxArray *list = mxCreateCellMatrix((mwSize)(count + slices + hands + 1), 1);
    mxSetCell(list, 0, mxCreateString("version"));
    for (size_t i = 0; i < count; ++i) {
        mxSetCell(list, (mwIndex)(i + 1), mxCreateString(entries[i].name));
    }
    for (size_t i = 0; i < slices; ++i) {
        mxSetCell(list, (mwIndex)(count + i + 1), mxCreateString(slice_entries[i].name));
    }
    for (size_t i = 0; i < hands; ++i) {
        mxSetCell(list, (mwIndex)(count + slices + i + 1), mxCreateString(hand_entries[i].name));
    }
    return list;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[100];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { bad_input(); }
    mxArray **err = nlhs > 1 ? &plhs[1] : NULL;
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_fluidnetwork_version());
        clear_error(err);
        return;
    }
    if (strcmp(name, "measured") == 0) {
        evaluate_measured(&plhs[0], err, nrhs, prhs);
        return;
    }
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    const size_t slices = sizeof(slice_entries) / sizeof(slice_entries[0]);
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = list_functions();
        clear_error(err);
        return;
    }
    for (size_t i = 0; i < slices; ++i) {
        const SliceEntry *entry = &slice_entries[i];
        if (strcmp(name, entry->name) == 0) {
            evaluate_slice(entry, &plhs[0], err, nrhs, prhs);
            return;
        }
    }
    if (run_hand(name, &plhs[0], err, nrhs, prhs)) { return; }
    for (size_t i = 0; i < count; ++i) {
        if (strcmp(name, entries[i].name) == 0) {
            evaluate(&entries[i], &plhs[0], err, nrhs, prhs);
            return;
        }
    }
    bad_input();
}
