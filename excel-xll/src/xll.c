#include "xll_abi.h"
#include "ricemath_fluidnetwork.h"
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
static XllCallback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 *cells;
static XLOPER12 *error_result(int error) {
    result = (XLOPER12){.val.err = error, .xltype = xltypeErr}; return &result;
}
static XLOPER12 *status_result(int32_t code) {
    int32_t kind = rm_fluidnetwork_error_kind(code);
    return error_result(kind == RM_FLUIDNETWORK_INVALID_INPUT || kind == RM_FLUIDNETWORK_NO_VALUE ? xlerrNum : xlerrValue);
}
static XLOPER12 *values(const double *data, size_t n, int column) {
    if (n == 0 || n > (column != 0 ? 1048576U : 16384U)) { return error_result(xlerrNum); }
    XLOPER12 *next = realloc(cells, n * sizeof *cells);
    if (next == NULL) { return error_result(xlerrValue); }
    cells = next;
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.val.num = data[i], .xltype = xltypeNum}; }
    result = (XLOPER12){.val.array = {cells, column != 0 ? (int32_t)n : 1, column != 0 ? 1 : (int32_t)n}, .xltype = xltypeMulti};
    return &result;
}
static int count_value(double v, size_t *out) {
    /* Exclude values not exactly representable as an Excel integer or size_t. */
    if (!(v >= 0) || v > 9007199254740991.0 || floor(v) != v) { return 0; }
    *out = (size_t)v; return 1;
}
static XLOPER12 *counts(double a, double b) {
    size_t na = 0; size_t nb = 0; size_t n = 0;
    if (!count_value(a, &na) || !count_value(b, &nb)) { return error_result(xlerrNum); }
    int32_t code = rm_fluidnetwork_work_len(na, nb, &n, NULL);
    if (code != 0) { return status_result(code); }
    if (n > 9007199254740991ULL) { return error_result(xlerrNum); }
    result = (XLOPER12){.val.num = (double)n, .xltype = xltypeNum}; return &result;
}
static int range(XLOPER12 *input, double **out, size_t *n) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (callback == NULL || callback(xlCoerce, 2, args, &multi) != xlretSuccess) { return 0; }
    int ok = 0;
    if ((multi.xltype & 0xfffU) == xltypeMulti && multi.val.array.rows > 0 && multi.val.array.columns > 0 && multi.val.array.lparray != NULL) {
        size_t len = (size_t)multi.val.array.rows * (size_t)multi.val.array.columns;
        if (len <= 1048576U) {
            *out = malloc(len * sizeof **out);
            if (*out != NULL) {
                ok = 1; *n = len;
                for (size_t i = 0; i < len; ++i) {
                    if (multi.val.array.lparray[i].xltype != xltypeNum) { ok = 0; break; }
                    (*out)[i] = multi.val.array.lparray[i].val.num;
                }
            }
        }
    }
    XLOPER12 *release[] = {&multi};
    (void)callback(xlFree, 1, release, NULL); return ok;
}
static XLOPER12 *solve(XLOPER12 *a, XLOPER12 *b) {
    double *ma = NULL; double *mb = NULL; size_t na = 0; size_t nb = 0;
    XLOPER12 *out = error_result(xlerrNum);
    if (range(a, &ma, &na) && range(b, &mb, &nb) && nb <= 1023 && na == nb * nb && na + nb <= 1048576U) {
        size_t len = na + nb;
        double *data = malloc(len * sizeof *data);
        uint8_t *scratch = malloc(len * sizeof(double) + 16);
        if (data != NULL && scratch != NULL) {
            int32_t code = rm_fluidnetwork_ldlt_solve(ma, na, mb, nb, (RmSlice_u8){scratch, len * sizeof(double) + 16}, NULL);
            if (code == 0) { memcpy(data, ma, na * sizeof *data); memcpy(data + na, mb, nb * sizeof *data); out = values(data, len, 1); }
            else { out = status_result(code); }
        } else { out = error_result(xlerrValue); }
        free(scratch); free(data);
    }
    free(mb); free(ma); return out;
}
#define BODY_PAIR3(fn) double v[2]; int32_t code = rm_fluidnetwork_##fn(a,b,c,&v,NULL); return code == 0 ? values(v,2,0) : status_result(code);
#define BODY_PAIR5(fn) double v[2]; int32_t code = rm_fluidnetwork_##fn(a,b,c,d,e,&v,NULL); return code == 0 ? values(v,2,0) : status_result(code);
#define BODY_SOLVE(fn) return solve(a,b);
#define BODY_COUNTS(fn) return counts(a,b);
// NOLINTNEXTLINE(bugprone-macro-parentheses): expands complete function definitions from the registration list.
#define UDF(fn, id, shape, help) XLL_EXPORT XLOPER12 *WINAPI xll_##fn(PARAM_##shape) { BODY_##shape(fn) }
#include "udf_list.h"
#undef UDF
#define TYPE_PAIR3 "QBBB$"
#define TYPE_PAIR5 "QBBBBB$"
#define TYPE_SOLVE "QQQ$"
#define TYPE_COUNTS "QBB$"
static const struct { const char *proc, *type, *name, *help; } rows[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "FLUIDNETWORK." #id, help},
#include "udf_list.h"
#undef UDF
};
static XLOPER12 text(const char *s, XCHAR *buf) {
    size_t n = strlen(s); if (n > 254) { n = 254; }
    buf[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buf[i + 1] = (XCHAR)(unsigned char)s[i]; }
    return (XLOPER12){.val.str = buf, .xltype = xltypeStr};
}
XLL_EXPORT int WINAPI xlAutoOpen(void) {
    FARPROC proc = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof callback == sizeof proc, "callback pointer size");
    if (proc == NULL) { return 0; } memcpy((void *)&callback, (const void *)&proc, sizeof callback);
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        const char *strings[] = {rows[i].proc, rows[i].type, rows[i].name, "", "", "ricemath fluidnetwork", "", "", rows[i].help};
        XCHAR buffers[9][256]; XLOPER12 args[10]; XLOPER12 registered = {0}; XLOPER12 *ptrs[10];
        args[0] = module; ptrs[0] = &args[0];
        for (size_t j = 0; j < 9; ++j) { args[j + 1] = text(strings[j], buffers[j]); ptrs[j + 1] = &args[j + 1]; }
        XLOPER12 function_type = {.val.num = 1, .xltype = xltypeNum}; ptrs[5] = &function_type;
        if (callback(xlfRegister, 10, ptrs, &registered) != xlretSuccess || registered.xltype != xltypeNum) { ok = 0; }
    }
    XLOPER12 *release[] = {&module}; (void)callback(xlFree, 1, release, NULL); return ok;
}
XLL_EXPORT int WINAPI xlAutoClose(void) { free(cells); cells = NULL; return 1; }
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error_result(xlerrValue); }
    result = text("ricemath fluidnetwork", name); return &result;
}
