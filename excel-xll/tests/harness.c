#include <wchar.h>
#include "xll_abi.h"
#include <stddef.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "ricemath_fluidnetwork.h"
#include <stdio.h>
#include <math.h>
#include <string.h>
#include <stdint.h>

#define TYPE_PAIR3 "QBBB$"
#define TYPE_PAIR5 "QBBBBB$"
#define TYPE_SOLVE "QQQ$"
#define TYPE_COUNTS "QBB$"
static int failures;
static unsigned registrations;
static const char *const procedures[] = {
#define UDF(fn, id, shape, help) "xll_" #fn,
#include "udf_list.h"
#undef UDF
};
static const char *const names[] = {
#define UDF(fn, id, shape, help) #id,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {
#define UDF(fn, id, shape, help) TYPE_##shape,
#include "udf_list.h"
#undef UDF
};
static unsigned seen[sizeof procedures/sizeof procedures[0]];
static void check(int ok) { if (!ok) { ++failures; (void)fprintf(stderr, "check failed\n"); } }
static int equal(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s);
    if ((v->xltype & 0xfffU) != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
XLL_EXPORT int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
XLL_EXPORT int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR module[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
    if (fn == xlGetName) { *out = (XLOPER12){.val.str = module, .xltype = xltypeStr}; return xlretSuccess; }
    if (fn == xlFree) { return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { ++failures; return 1; }
    ++registrations;
    for (size_t i = 0; i < sizeof seen/sizeof seen[0]; ++i) {
        char name[80];
        int written = snprintf(name, sizeof name, "FLUIDNETWORK.%s", names[i]);
        check(written > 0 && (size_t)written < sizeof name);
        if (equal(args[3], name)) { ++seen[i]; check(equal(args[2], types[i])); check(equal(args[1], procedures[i])); }
    }
    check(equal(args[6], "ricemath fluidnetwork"));
    *out = (XLOPER12){.val.num = 1, .xltype = xltypeNum};
    return xlretSuccess;
}
static void load(HMODULE dll, const char *name, void *dest, size_t size) {
    FARPROC proc = GetProcAddress(dll, name);
    check(proc != NULL && size == sizeof proc);
    if (proc != NULL && size == sizeof proc) { memcpy(dest, (const void *)&proc, size); }
}
static void error_is(const XLOPER12 *v, int error) { check(v != NULL && v->xltype == xltypeErr && v->val.err == error); }
static void bits(const XLOPER12 *v, const double *expected, size_t n) {
    check(v != NULL && v->xltype == xltypeMulti);
    if (v == NULL || v->xltype != xltypeMulti) { return; }
    check((size_t)v->val.array.rows * (size_t)v->val.array.columns == n);
    for (size_t i = 0; i < n; ++i) {
        if (i >= (size_t)v->val.array.rows * (size_t)v->val.array.columns) { break; }
        check(v->val.array.lparray[i].xltype == xltypeNum);
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &v->val.array.lparray[i].val.num, sizeof actual_bits); memcpy(&expected_bits, &expected[i], sizeof expected_bits); check(actual_bits == expected_bits);
    }
}
/* The fixed gate compiles only this harness translation unit. */
#include "replay.c" // NOLINT(bugprone-suspicious-include): The fixed gate builds the replay in the harness translation unit.
/* The document check shares the fixed gate's harness translation unit. */
#define XLL_DOCS_SOURCE "docs.c"
#include XLL_DOCS_SOURCE
static void new_edges(HMODULE dll) {
    XLOPER12 *(WINAPI *unit)(double) = NULL; XLOPER12 *(WINAPI *curve)(XLOPER12 *,double) = NULL; XLOPER12 *(WINAPI *count)(XLOPER12 *) = NULL;
    load(dll,"xll_flow_unit_factor",(void *)&unit,sizeof unit); load(dll,"xll_curve_tank_volume",(void *)&curve,sizeof curve); load(dll,"xll_inp_counts",(void *)&count,sizeof count);
    if (unit == NULL || curve == NULL || count == NULL) { return; }
    error_is(unit(-1),xlerrNum); error_is(unit(0.5),xlerrNum); error_is(unit(10),xlerrNum); error_is(unit(HUGE_VAL),xlerrNum);
    XLOPER12 cell={.val.num=0,.xltype=xltypeNum}; XLOPER12 odd={.val.array={&cell,1,1},.xltype=xltypeMulti}; error_is(curve(&odd,0),xlerrNum);
    XCHAR empty[]={0}; XLOPER12 text_input={.val.str=empty,.xltype=xltypeStr}; RmInpCounts expected_counts={0}; const uint8_t empty_bytes[]={0};
    check(rm_fluidnetwork_inp_counts(empty_bytes,0,&expected_counts,NULL) == 0); const double expected[]={ (double)expected_counts.junctions,(double)expected_counts.reservoirs,(double)expected_counts.tanks,(double)expected_counts.pipes }; bits(count(&text_input),expected,4);
}
int main(int argc, char **argv) {
    wchar_t path[1024];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    int (WINAPI *open_xll)(void) = NULL;
    int (WINAPI *close_xll)(void) = NULL;
    XLOPER12 * (WINAPI *emitter)(double, double, double) = NULL;
    XLOPER12 * (WINAPI *pressure)(double, double, double, double, double) = NULL;
    XLOPER12 * (WINAPI *solve)(XLOPER12 *, XLOPER12 *) = NULL;
    XLOPER12 * (WINAPI *work)(double, double) = NULL;
    load(dll, "xlAutoOpen", (void *)&open_xll, sizeof open_xll); load(dll, "xlAutoClose", (void *)&close_xll, sizeof close_xll);
    load(dll, "xll_emitter_flow", (void *)&emitter, sizeof emitter); load(dll, "xll_pressure_demand", (void *)&pressure, sizeof pressure);
    load(dll, "xll_ldlt_solve", (void *)&solve, sizeof solve); load(dll, "xll_work_len", (void *)&work, sizeof work);
    if (failures != 0 || open_xll == NULL || close_xll == NULL || emitter == NULL || pressure == NULL || solve == NULL || work == NULL) { (void)FreeLibrary(dll); return 1; }
    check(open_xll() == 1); check(registrations == 33);
    for (size_t i = 0; i < sizeof seen/sizeof seen[0]; ++i) { check(seen[i] == 1); }
    double pair[2];
    check(rm_fluidnetwork_emitter_flow(0.2, 0.5, 9, &pair, NULL) == 0); bits(emitter(0.2, 0.5, 9), pair, 2);
    error_is(emitter(-1, 0.5, 9), xlerrNum); error_is(emitter(1e308, 2, 1e308), xlerrNum);
    check(rm_fluidnetwork_pressure_demand(0.1, 2, 20, 10, 0.5, &pair, NULL) == 0);
    bits(pressure(0.1, 2, 20, 10, 0.5), pair, 2); error_is(pressure(-1, 2, 20, 10, 0.5), xlerrNum);
    size_t length = 0;
    check(rm_fluidnetwork_work_len(3, 4, &length, NULL) == 0);
    const XLOPER12 *v = work(3, 4); check(v->xltype == xltypeNum && v->val.num == (double)length);
    error_is(work(-1, 4), xlerrNum); error_is(work(0.5, 4), xlerrNum); error_is(work(HUGE_VAL, 4), xlerrNum);
    double a[] = {4, 1, 1, 3}; double b[] = {1, 2}; double expected[6];
    XLOPER12 ac[4]; XLOPER12 bc[2];
    for (size_t i = 0; i < 4; ++i) { ac[i] = (XLOPER12){.val.num = a[i], .xltype = xltypeNum}; }
    for (size_t i = 0; i < 2; ++i) { bc[i] = (XLOPER12){.val.num = b[i], .xltype = xltypeNum}; }
    XLOPER12 av = {.val.array = {ac, 2, 2}, .xltype = xltypeMulti};
    XLOPER12 bv = {.val.array = {bc, 2, 1}, .xltype = xltypeMulti};
    uint8_t scratch[128];
    check(rm_fluidnetwork_ldlt_solve(a, 4, b, 2, (RmSlice_u8){scratch, sizeof scratch}, NULL) == 0);
    memcpy(expected, a, sizeof a); memcpy(expected + 4, b, sizeof b); bits(solve(&av, &bv), expected, 6);
    XLOPER12 invalid = {.xltype = xltypeErr}; XLOPER12 bad = {.val.array = {&invalid, 1, 1}, .xltype = xltypeMulti};
    error_is(solve(&bad, &bv), xlerrNum);
    XLOPER12 negative = {.val.num = -1, .xltype = xltypeNum}; XLOPER12 singular = {.val.array = {&negative, 1, 1}, .xltype = xltypeMulti};
    error_is(solve(&singular, &singular), xlerrValue);
    new_edges(dll);
    check(docs_check(dll));
    check(argc >= 3); if (argc >= 3) { check(replay(dll,argv[2]) == 0); }
    check(close_xll() == 1); check(FreeLibrary(dll) != 0);
    (void)printf("XLL: 33 registrations and 33 UDFs, %d failures\n", failures);
    return failures != 0 ? 1 : 0;
}
