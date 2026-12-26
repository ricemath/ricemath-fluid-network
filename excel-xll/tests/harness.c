#include <wchar.h>
#include "xll_abi.h"
#include <stddef.h>
#include <stdlib.h>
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
/* Replay helpers are kept in this translation unit by the fixed gate. */
static const char *const fixture_names[] = {
    "emitter_flow", "pressure_demand", "reynolds", "darcy_friction_factor", "darcy_weisbach_loss", "colebrook_friction_factor", "churchill_friction_factor", "haaland_friction_factor", "hazen_williams_resistance", "hazen_williams_loss", "work_len", "check_slices", "ldlt_solve", "gga_solve", "inp_counts", "inp_read", "flow_unit_factor", "manning_loss", "minor_loss", "pipe_loss", "pump_curve_one_point", "pump_curve_three_points", "pump_gain", "pump_flow_at_head", "tank_area", "tank_volume", "tank_step", "pattern_factor", "curve_tank_volume", "curve_tank_level", "tank_fill_time", "curve_tank_fill_time", "curve_tank_step", "eps_run"
};
static size_t decode_bits(const char *s, double *out, size_t capacity) {
    if (strcmp(s, "-") == 0) { return 0; }
    size_t n = 0; const char *next = s;
    while (*next != '\0' && n < capacity) {
        char *end = NULL; uint64_t word = strtoull(next, &end, 16);
        if (end - next != 16 || (*end != ',' && *end != '\0')) { return capacity + 1; }
        memcpy(out + n, &word, sizeof word); ++n;
        next = *end == ',' ? end + 1 : end;
    }
    return *next == '\0' ? n : capacity + 1;
}
static XLOPER12 replay_range(const double *a, size_t n, XLOPER12 **storage) {
    *storage = calloc(n == 0 ? 1 : n, sizeof **storage);
    if (*storage == NULL || n > 1048576) { return (XLOPER12){.xltype = xltypeErr}; }
    for (size_t i = 0; i < n; ++i) { (*storage)[i] = (XLOPER12){.val.num = a[i], .xltype = xltypeNum}; }
    return (XLOPER12){.val.array = {*storage, 1, (int32_t)n}, .xltype = xltypeMulti};
}
static size_t skip_records(const double *a, size_t n, size_t p, size_t width) {
    if (p >= n || a[p] < 0 || a[p] > (double)n || floor(a[p]) != a[p]) { return n + 1; }
    size_t count = (size_t)a[p]; return count <= (n - p - 1) / width ? p + 1 + count * width : n + 1;
}
static int replay_parts(unsigned fn, const double *a, size_t n, size_t ends[4]) {
    ends[0] = n; ends[1] = n; ends[2] = n; ends[3] = n;
    switch (fn) {
    case 11: ends[0] = skip_records(a,n,skip_records(a,n,skip_records(a,n,0,2),1),7); ends[1] = skip_records(a,n,ends[0],1); ends[2] = skip_records(a,n,ends[1],1); break;
    case 12: case 15: ends[0] = skip_records(a,n,0,1); break;
    case 19: ends[0] = 2; ends[1] = 9; break;
    case 22: case 23: ends[0] = 3; break;
    case 24: case 25: case 26: case 30: ends[0] = 5; break;
    case 27: ends[0] = skip_records(a,n,0,1); break;
    case 28: case 29: case 31: case 32: ends[0] = skip_records(a,n,0,2); break;
    case 33: {
        size_t p = skip_records(a,n,skip_records(a,n,skip_records(a,n,skip_records(a,n,0,2),1),5),7);
        if (p > n || n - p < 2) { return 0; } ends[0] = skip_records(a,n,p+2,1)+3; ends[1] = ends[0]+2;
        p = skip_records(a,n,ends[1],1); p = skip_records(a,n,p,2); ends[2] = skip_records(a,n,p,1); break;
    }
    default: break;
    }
    return ends[0] <= ends[1] && ends[1] <= ends[2] && ends[2] <= n;
}
#define CALL_EVENT CALL_PAIR3
#define CALL_T1 CALL_Q1
#define CALL_TB CALL_QB
#define CALL_TT CALL_SOLVE
#define CALL_CT p(&q[0],&q[1],&q[2],&q[3],&q[0],a[0],a[0],a[0])
#define CALL_CP p(&q[0],&q[1],&q[2],&q[3],&q[0],&q[1])
#define CALL_CR p(&q[0],&q[1],&q[2],&q[3],&q[0],&q[1],a[0])
#define CALL_PAIR3 p(a[0],a[1],a[2])
#define CALL_PAIR5 p(a[0],a[1],a[2],a[3],a[4])
#define CALL_SOLVE p(&q[0],&q[1])
#define CALL_COUNTS p(a[0],a[1])
#define CALL_S1 p(a[0])
#define CALL_S2 CALL_COUNTS
#define CALL_S3 CALL_PAIR3
#define CALL_P2 CALL_COUNTS
#define CALL_PAIR2 CALL_COUNTS
#define CALL_P4 p(a[0],a[1],a[2],a[3])
#define CALL_Q1 p(&q[0])
#define CALL_QB p(&q[0],a[ends[0]])
#define CALL_QBB p(&q[0],a[ends[0]],a[ends[0]+1])
#define CALL_QBBB p(&q[0],a[ends[0]],a[ends[0]+1],a[ends[0]+2])
#define CALL_QQB p(&q[0],&q[1],a[ends[1]])
#define CALL_QQ CALL_SOLVE
#define CALL_Q4 p(&q[0],&q[1],&q[2],&q[3])
#define UDF(f, id, shape, help) static XLOPER12 *invoke_##f(HMODULE dll, const double *a, XLOPER12 *q, const size_t *ends) { (void)a; (void)q; (void)ends; XLOPER12 *(WINAPI *p)(PARAM_##shape) = NULL; load(dll,"xll_" #f,(void *)&p,sizeof p); return p == NULL ? NULL : CALL_##shape; }
#include "udf_list.h"
#undef UDF
static const struct { const char *name; XLOPER12 *(*invoke)(HMODULE,const double *,XLOPER12 *,const size_t *); } invocations[] = {
#define UDF(f, id, shape, help) {#f,invoke_##f},
#include "udf_list.h"
#undef UDF
};
static XLOPER12 *replay_call(HMODULE dll, const char *name, double *a, size_t n, unsigned fn, XLOPER12 **storage) {
    size_t ends[4]; XLOPER12 q[4];
    if (!replay_parts(fn,a,n,ends)) { return NULL; }
    size_t start = 0;
    for (size_t i = 0; i < 4; ++i) {
        size_t offset = (i == 0 && (fn == 12 || fn == 15 || fn == 27 || fn == 28 || fn == 29 || fn == 31 || fn == 32)) || (fn == 11 && (i == 1 || i == 2)) ? 1 : 0;
        if (ends[i]-start < offset) { return NULL; } q[i] = replay_range(a+start+offset,ends[i]-start-offset,&storage[i]); start = ends[i];
    }
    for (size_t i = 0; i < sizeof invocations/sizeof invocations[0]; ++i) { if (strcmp(name,invocations[i].name) == 0) { return invocations[i].invoke(dll,a,q,ends); } } return NULL;
}
typedef struct { unsigned total, rows, skipped, differences; unsigned valid[34]; } Replay;
static int matches(const XLOPER12 *v, const double *expected, size_t n, int code) {
    if (v == NULL) { return 0; }
    if (code != 0) { int kind=code & 255; return v->xltype == xltypeErr && v->val.err == (kind == 1 || kind == 4 ? xlerrNum : xlerrValue); }
    if (n == 0) { return v->xltype == xltypeNum && v->val.num == 0; }
    size_t nv=0; if (v->xltype == xltypeNum) { nv=1; } else if (v->xltype == xltypeMulti) { nv=(size_t)v->val.array.rows*(size_t)v->val.array.columns; } if (nv != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { const XLOPER12 *cell = v->xltype == xltypeNum ? v : v->val.array.lparray+i; uint64_t x=0; uint64_t y=0; memcpy(&x,&cell->val.num,8); memcpy(&y,expected+i,8); if (cell->xltype != xltypeNum || x != y) { return 0; } } return 1;
}
static int fields_from(char *line, char *fields[8]) {
    char *pos=line;
    for (size_t i = 0; i < 8; ++i) { fields[i]=pos; pos=strpbrk(pos,"\t\r\n"); if (pos == NULL) { return 0; } *pos='\0'; ++pos; }
    return strcmp(fields[0],"R") == 0;
}
static int replay_line(HMODULE dll, char *line, double *a, double *expected, Replay *state) {
    char *fields[8]; if (!fields_from(line,fields)) { return 0; }
    if (strtoul(fields[3],NULL,10) != state->total++) { return 0; }
    if (strcmp(fields[1],"f64") != 0) { ++state->skipped; return strcmp(fields[1],"f32") == 0; }
    unsigned fn=(unsigned)strtoul(fields[2],NULL,10); if (fn >= 34) { return 0; }
    if (fn == 13) { ++state->skipped; return 1; }
    size_t na=decode_bits(fields[4],a,1048576); size_t ne=decode_bits(fields[5],expected,1048576); if (na > 1048576 || ne > 1048576) { return 0; }
    XLOPER12 *storage[4]={NULL}; const XLOPER12 *v=replay_call(dll,fixture_names[fn],a,na,fn,storage); int code=(int)strtol(fields[6],NULL,10); int ok=matches(v,expected,ne,code);
    if (ok && code == 0) { ++state->valid[fn]; }
    if (!ok) { if (state->differences < 10) { (void)fprintf(stderr,"replay difference: %s case %s\n",fixture_names[fn],fields[3]); } ++state->differences; }
    for (size_t i = 0; i < 4; ++i) { free(storage[i]); } ++state->rows; return 1;
}
static int replay(HMODULE dll, const char *path) {
    FILE *file=fopen(path,"r"); if (file == NULL) { (void)fprintf(stderr,"missing results file: %s\n",path); return 1; }
    char *line=malloc(1048576); double *a=malloc(1048576*sizeof *a); double *expected=malloc(1048576*sizeof *expected); Replay state={0}; int ended=0;
    if (line != NULL && a != NULL && expected != NULL) {
        while (fgets(line,1048576,file) != NULL) {
            if (strncmp(line,"END ",4) == 0) { ended=strtoul(line+4,NULL,10) == state.total && fgetc(file) == EOF; break; }
            if (!replay_line(dll,line,a,expected,&state)) { ++state.differences; break; }
        }
    }
    for (size_t i = 0; i < 34; ++i) { if (i != 13 && state.valid[i] == 0) { (void)fprintf(stderr,"missing successful UDF: rm_fluidnetwork_%s\n",fixture_names[i]); ++state.differences; } }
    (void)printf("XLL replay: %u lines, %u replayed, %u unregistered/other precision, %u differences\n",state.total,state.rows,state.skipped,state.differences);
    free(expected); free(a); free(line); (void)fclose(file); return state.differences != 0 || !ended;
}

/* The fixed gate compiles only this harness translation unit. */
#include "docs.h"
#include "uncertain.h"
#include "plain_more.h"
/* One step of the network of tests/eps_curve.rs through a curve run; returns the new level, or -1 for an error cell. */
static double curve_step(HMODULE dll, const char *name, double level, double dt, int good) {
    double model[80]; size_t m = 0;
    const double head[] = {1, 0, 0, 1, 60, 1, 40, level, 0, 6, 3, 2, 1, 0, 400, 0.3, 120, 0, 1, 0, 2, 400, 0.3, 120, 0, 1, 0, 1e-6, 1, 1, dt, dt, 1};
    for (size_t i = 0; i < sizeof head/sizeof head[0]; ++i) { model[m++] = head[i]; }
    const double full[] = {4, 0, 0, 2, 10, 3, 30, 6, 45}; const double shorter[] = {2, 0, 0, 5, 9};
    const double *tail = good ? full : shorter; size_t tail_n = good ? sizeof full/sizeof full[0] : sizeof shorter/sizeof shorter[0];
    for (size_t i = 0; i < tail_n; ++i) { model[m++] = tail[i]; }
    const double options[] = {1e-12, 100}; double work[71] = {64}; work[65] = 1; work[68] = 2;
    const double out[] = {1, 0, 2, 0, 0, 0, 0};
    XLOPER12 *storage[4] = {NULL, NULL, NULL, NULL}; XLOPER12 q[4];
    q[0] = replay_range(model, m, &storage[0]); q[1] = replay_range(options, 2, &storage[1]);
    q[2] = replay_range(work, 71, &storage[2]); q[3] = replay_range(out, 7, &storage[3]);
    XLOPER12 *(WINAPI *p)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *) = NULL;
    load(dll, name, (void *)&p, sizeof p);
    double level_out = -1;
    XLOPER12 *v = p == NULL ? NULL : p(&q[0], &q[1], &q[2], &q[3]);
    if (v != NULL && v->xltype == xltypeMulti && v->val.array.rows * v->val.array.columns == 5 && v->val.array.lparray[4].xltype == xltypeNum) { level_out = v->val.array.lparray[4].val.num; }
    for (size_t i = 0; i < 4; ++i) { free(storage[i]); }
    return level_out;
}
static void curve_runs(HMODULE dll, const char *path) {
    FILE *f = fopen(path, "r"); unsigned rows = 0; char line[256];
    check(f != NULL); if (f == NULL) { return; }
    while (fgets(line, sizeof line, f) != NULL) {
        double col[4] = {0, 0, 0, 0}; const char *cursor = line; int got = 0;
        while (line[0] != '#' && got < 4) { char *end = NULL; col[got] = strtod(cursor, &end); if (end == cursor) { break; } cursor = end; ++got; }
        if (got != 4) { continue; }
        double level = col[0]; double dt = col[1]; double euler = col[2]; double trap = col[3];
        double e = curve_step(dll, "xll_eps_run_curve_euler", level, dt, 1); double t = curve_step(dll, "xll_eps_run_curve_trap", level, dt, 1);
        check(fabs(e - euler) <= 1e-8 * fabs(euler)); check(fabs(t - trap) <= 1e-8 * fabs(trap)); ++rows;
    }
    (void)fclose(f); check(rows == 4);
    check(curve_step(dll, "xll_eps_run_curve_euler", 2, 10, 0) < 0); check(curve_step(dll, "xll_eps_run_curve_trap", 2, 10, 0) < 0);
}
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
    check(open_xll() == 1); check(registrations == 77);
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
    XLOPER12 * (WINAPI *rhw)(double, double, double, double) = NULL;
    XLOPER12 * (WINAPI *cw)(double, double, double, double, double) = NULL;
    load(dll, "xll_hazen_williams_loss_rhw", (void *)&rhw, sizeof rhw); load(dll, "xll_darcy_weisbach_loss_cw", (void *)&cw, sizeof cw);
    check(rhw != NULL && cw != NULL);
    if (rhw != NULL && cw != NULL) {
        check(rm_fluidnetwork_hazen_williams_loss_rhw(0.05, 100, 0.2, 120, &pair, NULL) == 0); bits(rhw(0.05, 100, 0.2, 120), pair, 2);
        error_is(rhw(0.05, 100, 0.2, -1), xlerrNum);
        check(rm_fluidnetwork_darcy_weisbach_loss_cw(0.05, 100, 0.2, 0.0001, 1e-6, &pair, NULL) == 0); bits(cw(0.05, 100, 0.2, 0.0001, 1e-6), pair, 2);
        error_is(cw(0.05, 100, 0.2, 0.0001, -1), xlerrNum);
    }
    new_edges(dll); plain_more(dll);
    check(docs_check(dll));
    check(argc >= 3); if (argc >= 3) { check(replay(dll,argv[2]) == 0); }
    u_edges(dll); u_new(dll); check(argc >= 5); if (argc >= 5) { check(u_table(dll,argv[4]) == 0); }
    check(argc >= 6); if (argc >= 6) { curve_runs(dll,argv[5]); }
    check(close_xll() == 1); check(FreeLibrary(dll) != 0);
    (void)printf("XLL: 77 registrations and 55 UDFs and 22 _U UDFs, %d failures\n", failures);
    return failures != 0 ? 1 : 0;
}
