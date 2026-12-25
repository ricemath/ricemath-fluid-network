/* Fixture replay of the XLL user functions as its own translation unit.
 * It needs the Windows XLL ABI; the program that links it defines load(). */
#ifdef _WIN32
#include "xll_abi.h"
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
void load(HMODULE dll, const char *name, void *dest, size_t size);
int replay(HMODULE dll, const char *path);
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
#define CALL_EVENT CALL_PAIR3
#define CALL_T1 CALL_Q1
#define CALL_TB CALL_QB
#define CALL_TT CALL_SOLVE
#define CALL_CT p(&q[0],&q[1],&q[2],&q[3],&q[0],a[0],a[0],a[0])
#define CALL_CP p(&q[0],&q[1],&q[2],&q[3],&q[0],&q[1])
#define CALL_CR p(&q[0],&q[1],&q[2],&q[3],&q[0],&q[1],a[0])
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
int replay(HMODULE dll, const char *path) {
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
#else
/* ISO C needs one declaration in a translation unit. */
typedef int replay_needs_windows;
#endif
