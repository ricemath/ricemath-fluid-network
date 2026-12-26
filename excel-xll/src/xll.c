#include "xll_abi.h"
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_fluidnetwork.h"
#include "ricemath_fluid_network_uncertain.h"
#include <stdio.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stringapiset.h>
#include <winnls.h>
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
static int copy_range(const XLOPER12 *multi, double **out, size_t *n) {
    if ((multi->xltype & 0xfffU) != xltypeMulti || multi->val.array.rows < 0 || multi->val.array.columns < 0 || multi->val.array.lparray == NULL) { return 0; }
    size_t len = (size_t)multi->val.array.rows * (size_t)multi->val.array.columns;
    if (len > 1048576U) { return 0; } *out = malloc((len+1)*sizeof **out); if (*out == NULL) { return 0; } *n=len;
    for (size_t i = 0; i < len; ++i) { if (multi->val.array.lparray[i].xltype != xltypeNum) { return 0; } (*out)[i]=multi->val.array.lparray[i].val.num; } return 1;
}
static int range(XLOPER12 *input, double **out, size_t *n) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input,&type};
    if (input == NULL || callback == NULL || callback(xlCoerce,2,args,&multi) != xlretSuccess) { return 0; }
    int ok = copy_range(&multi,out,n); XLOPER12 *release[] = {&multi}; (void)callback(xlFree,1,release,NULL); return ok;
}
static XLOPER12 *solve(XLOPER12 *a, XLOPER12 *b) {
    double *ma = NULL; double *mb = NULL; size_t na = 0; size_t nb = 0;
    XLOPER12 *out = error_result(xlerrNum);
    if (range(a, &ma, &na) && range(b, &mb, &nb) && nb <= 1024 && na >= nb * nb && na + nb <= 1048576U) {
        size_t len = na + nb;
        double *data = malloc(len * sizeof *data);
        uint8_t *solve_scratch = malloc(len * sizeof(double) + 16);
        if (data != NULL && solve_scratch != NULL) {
            int32_t code = rm_fluidnetwork_ldlt_solve(ma, na, mb, nb, (RmSlice_u8){solve_scratch, len * sizeof(double) + 16}, NULL);
            if (code == 0) { memcpy(data, ma, na * sizeof *data); memcpy(data + na, mb, nb * sizeof *data); out = values(data, len, 1); }
            else { out = status_result(code); }
        } else { out = error_result(xlerrValue); }
        free(solve_scratch); free(data);
    }
    free(mb); free(ma); return out;
}

/* Packed models use counted records: junctions(2), fixed(1), tanks(5), pipes(7).
 * EPS appends law(kind,viscosity), counted pattern, pattern step, hydraulic step,
 * steps. Buffers contain counted work, junction and fixed records; results contain
 * counted heads, counted flows, then levels. All ranges are copied row by row. */
typedef struct { double *p; size_t n; int ok; } Reader;
typedef struct { double *x[8]; size_t n[8]; double s[3]; double v[16384]; size_t len; void *owned[16]; size_t used; int ok; } Call;
static void *owned(Call *c, size_t n, size_t width) {
    if (c->used == 16 || n > 1048576 || width > 1048576 || n > 16777216 / width) { c->ok = 0; return NULL; }
    void *p = calloc(n == 0 ? 1 : n,width); if (p == NULL) { c->ok = 0; } c->owned[c->used++] = p; return p;
}
static double take_number(Reader *r) { if (r->n == 0) { r->ok = 0; return 0; } double v = *r->p++; --r->n; return v; }
static size_t take_count(Reader *r) { size_t n = 0; if (!count_value(take_number(r),&n) || n > 1048576) { r->ok = 0; return 0; } return n; }
static double *take(Reader *r, size_t n) { double *p = r->p; if (n > r->n) { r->ok = 0; return NULL; } r->p += n; r->n -= n; return p; }
static RmSlice list(Reader *r) { size_t n = take_count(r); double *p = take(r,n); return (RmSlice){p,n}; }
static void *records(Call *c, Reader *r, size_t width, size_t *n) {
    *n = take_count(r); void *p = owned(c,*n,width*sizeof(double)); const double *a = take(r,*n*width);
    if (p != NULL && a != NULL) { memcpy(p,a,*n*width*sizeof(double)); } return p;
}
static int read_pipe(Reader *r, RmPipe *p) {
    p->start = take_count(r); p->end = take_count(r); p->length = take_number(r); p->diameter = take_number(r); p->roughness = take_number(r); p->minor_loss = take_number(r);
    size_t open = take_count(r); p->open = open == 1 ? 1 : 0; return r->ok && open <= 1;
}
static RmSlice_RmPipe_f64 pipes(Call *c, Reader *r) {
    size_t n = take_count(r); RmPipe *p = owned(c,n,sizeof *p);
    if (p != NULL) { for (size_t i = 0; i < n; ++i) { if (!read_pipe(r,p+i)) { r->ok = 0; break; } } } return (RmSlice_RmPipe_f64){p,n};
}
static RmSlice_u8 scratch(Call *c, size_t n) { size_t bytes = n <= 60000 ? 256*(n+1) : 0; if (bytes == 0) { c->ok = 0; } return (RmSlice_u8){owned(c,bytes,1),bytes}; }
static int32_t check_network(Call *c) {
    Reader r = {c->x[0],c->n[0],1}; RmNetwork net = {0};
    net.junctions.data = records(c,&r,2,&net.junctions.len); net.fixed.data = records(c,&r,1,&net.fixed.len); net.pipes = pipes(c,&r); net.scratch = scratch(c,net.junctions.len+net.fixed.len+net.pipes.len);
    c->len = 0; if (!c->ok || !r.ok || r.n != 0) { return 1; }
    return rm_fluidnetwork_check_slices(net,c->x[1],c->n[1],c->x[2],c->n[2],c->x[3],c->n[3],NULL);
}
static int32_t run_eps(Call *c, int mode) {
    Reader r = {c->x[0],c->n[0],1}; Reader b = {c->x[2],c->n[2],1}; Reader out = {c->x[3],c->n[3],1}; Reader opt = {c->x[1],c->n[1],1}; RmEpsModel m = {0};
    m.junctions.data = records(c,&r,2,&m.junctions.len); m.reservoirs.data = records(c,&r,1,&m.reservoirs.len); m.tanks.data = records(c,&r,5,&m.tanks.len); m.pipes = pipes(c,&r);
    size_t kind = take_count(&r); m.law = (RmLaw){kind <= 2 ? (int32_t)kind : -1,take_number(&r)}; m.pattern = list(&r); m.pattern_step = take_number(&r); m.hydraulic_step = take_number(&r); m.steps = take_count(&r);
    RmOptions options = {take_number(&opt),0}; options.max_iterations = take_count(&opt);
    size_t *curve_counts = NULL; double *curve_values = NULL; size_t nvalues = 0;
    if (mode != 0) {
        curve_counts = owned(c,m.tanks.len,sizeof *curve_counts); curve_values = owned(c,r.n/2+1,2*sizeof(double));
        for (size_t i = 0; curve_counts != NULL && curve_values != NULL && r.ok && i < m.tanks.len; ++i) {
            curve_counts[i] = take_count(&r); const double *pairs = take(&r,2*curve_counts[i]);
            if (pairs != NULL) { memcpy(curve_values+nvalues,pairs,2*curve_counts[i]*sizeof(double)); nvalues += 2*curve_counts[i]; }
        }
    }
    RmSlice work = list(&b); size_t nj = 0; size_t nf = 0; (void)records(c,&b,2,&nj); (void)records(c,&b,1,&nf);
    RmEpsResults results = {list(&out),{0},{0}}; results.flows = list(&out); results.levels = (RmSlice){out.p,out.n};
    c->len = results.heads.len+results.flows.len+results.levels.len;
    RmEpsBuffers buffers = {work,scratch(c,m.junctions.len+m.reservoirs.len+m.tanks.len+m.pipes.len+c->len+work.len)};
    if (!c->ok || !r.ok || r.n != 0 || !opt.ok || opt.n != 0 || !b.ok || b.n != 0 || !out.ok || c->len > 16384) { return 1; }
    if (nj < m.junctions.len || nf < m.reservoirs.len+m.tanks.len) { return 1; }
    RmEpsCurves curves = {{curve_counts,m.tanks.len},{curve_values,nvalues}};
    int32_t code = 0;
    if (mode == 0) { code = rm_fluidnetwork_eps_run(m,options,buffers,results,NULL); }
    else if (mode == 1) { code = rm_fluidnetwork_eps_run_curve_euler(m,curves,options,buffers,results,NULL); }
    else { code = rm_fluidnetwork_eps_run_curve_trap(m,curves,options,buffers,results,NULL); }
    if (code == 0) { memcpy(c->v,results.heads.data,results.heads.len*sizeof(double)); memcpy(c->v+results.heads.len,results.flows.data,results.flows.len*sizeof(double)); memcpy(c->v+results.heads.len+results.flows.len,results.levels.data,results.levels.len*sizeof(double)); } return code;
}
static uint8_t *input_bytes(Call *c) {
    uint8_t *bytes = owned(c,c->n[0],1); if (bytes == NULL) { return NULL; }
    for (size_t i = 0; i < c->n[0]; ++i) { size_t v = 0; if (!count_value(c->x[0][i],&v) || v > 255) { c->ok = 0; break; } bytes[i] = (uint8_t)v; } return bytes;
}
static int32_t count_inp(Call *c) {
    const uint8_t *bytes = input_bytes(c); RmInpCounts out = {0}; if (!c->ok) { return 1; }
    int32_t code = rm_fluidnetwork_inp_counts(bytes,c->n[0],&out,NULL); c->v[0]=(double)out.junctions; c->v[1]=(double)out.reservoirs; c->v[2]=(double)out.tanks; c->v[3]=(double)out.pipes; c->len=4; return code;
}
static int32_t read_inp(Call *c) {
    const uint8_t *bytes = input_bytes(c); Reader r = {c->x[1],c->n[1],1}; size_t sizes[4]; RmText *ids[4]; void *data[4]; const size_t widths[] = {sizeof(RmJunction),sizeof(RmFixedHead),sizeof(RmTank),sizeof(RmPipe)};
    for (size_t i = 0; i < 4; ++i) { sizes[i]=take_count(&r); ids[i]=owned(c,sizes[i],sizeof(RmText)); data[i]=owned(c,sizes[i],widths[i]); }
    RmInpTables t = {{ids[0],sizes[0]},{data[0],sizes[0]},{ids[1],sizes[1]},{data[1],sizes[1]},{ids[2],sizes[2]},{data[2],sizes[2]},{ids[3],sizes[3]},{data[3],sizes[3]},scratch(c,sizes[0]+sizes[1]+sizes[2]+sizes[3])}; RmInpOptions options = {0};
    if (!c->ok || !r.ok || r.n != 0 || 4*sizes[0]+3*sizes[1]+7*sizes[2]+9*sizes[3]+2 > 16384) { return 1; }
    int32_t code = rm_fluidnetwork_inp_read(bytes,c->n[0],t,&options,NULL); if (code != 0) { return code; } c->len=0;
    for (size_t i = 0; i < 4; ++i) {
        for (size_t j = 0; j < sizes[i]; ++j) { c->v[c->len++]=(double)(ids[i][j].data-bytes); c->v[c->len++]=(double)ids[i][j].len; }
        if (i < 3) { size_t n = sizes[i]*(widths[i]/sizeof(double)); memcpy(c->v+c->len,data[i],n*sizeof(double)); c->len+=n; }
        else { const RmPipe *p = data[i]; for (size_t j = 0; j < sizes[i]; ++j) { double row[] = {(double)p[j].start,(double)p[j].end,p[j].length,p[j].diameter,p[j].roughness,p[j].minor_loss,(double)p[j].open}; memcpy(c->v+c->len,row,sizeof row); c->len+=7; } }
    }
    c->v[c->len++]=(double)options.units; c->v[c->len++]=(double)options.headloss; return 0;
}
static int text_range(XLOPER12 *v, double **out, size_t *n) {
    if (v == NULL) { return 0; } if (v->xltype != xltypeStr) { return range(v,out,n); }
    if (v->val.str == NULL) { return 0; } int len = v->val.str[0];
    int bytes = WideCharToMultiByte(CP_UTF8,WC_ERR_INVALID_CHARS,v->val.str+1,len,NULL,0,NULL,NULL); if (len != 0 && bytes == 0) { return 0; }
    char *text_bytes = malloc((size_t)bytes+1); *out = malloc(((size_t)bytes+1)*sizeof **out);
    if (text_bytes == NULL || *out == NULL) { free(text_bytes); return 0; }
    (void)WideCharToMultiByte(CP_UTF8,WC_ERR_INVALID_CHARS,v->val.str+1,len,text_bytes,bytes,NULL,NULL); *n=(size_t)bytes;
    for (size_t i = 0; i < *n; ++i) { (*out)[i]=(unsigned char)text_bytes[i]; } free(text_bytes); return 1;
}

static const uint8_t *bytes_at(Call *c, size_t k) {
    uint8_t *bytes = owned(c,c->n[k],1); if (bytes == NULL) { return NULL; }
    for (size_t i = 0; i < c->n[k]; ++i) { size_t v = 0; if (!count_value(c->x[k][i],&v) || v > 255) { c->ok = 0; break; } bytes[i] = (uint8_t)v; } return bytes;
}
/* Tables as one number range: four counts, then per table (with ids: id offset, id length for each row, then) the rows. */
static int read_rows(Reader *r, size_t i, size_t n, void *data, size_t width) {
    if (i == 3) { RmPipe *p = data; for (size_t j = 0; j < n; ++j) { if (!read_pipe(r,p+j)) { return 0; } } return 1; }
    const double *a = take(r,n*width); if (a == NULL && n != 0) { return 0; }
    if (a != NULL) { memcpy(data,a,n*width*sizeof(double)); } return 1;
}
static int read_ids(Reader *r, RmText *ids, size_t n, const uint8_t *text, size_t text_len) {
    for (size_t j = 0; j < n; ++j) {
        size_t off = take_count(r); size_t len = take_count(r);
        if (!r->ok || off > text_len || len > text_len - off) { return 0; } ids[j] = (RmText){text + off,len};
    }
    return 1;
}
static int read_tables(Call *c, Reader *r, const uint8_t *text, size_t text_len, RmInpTables *t, int with_ids) {
    const size_t widths[] = {2,1,5,0}; size_t sizes[4]; RmText *ids[4]; void *data[4]; size_t total = 0;
    for (size_t i = 0; i < 4; ++i) { sizes[i] = take_count(r); total += sizes[i]; }
    if (!r->ok || total > 2048) { return 0; }
    for (size_t i = 0; i < 4; ++i) {
        ids[i] = owned(c,sizes[i],sizeof(RmText)); data[i] = owned(c,sizes[i],i < 3 ? widths[i]*sizeof(double) : sizeof(RmPipe)); if (!c->ok) { return 0; }
        if (with_ids != 0 && !read_ids(r,ids[i],sizes[i],text,text_len)) { return 0; }
        if (!read_rows(r,i,sizes[i],data[i],widths[i])) { return 0; }
    }
    *t = (RmInpTables){{ids[0],sizes[0]},{data[0],sizes[0]},{ids[1],sizes[1]},{data[1],sizes[1]},{ids[2],sizes[2]},{data[2],sizes[2]},{ids[3],sizes[3]},{data[3],sizes[3]},scratch(c,total)};
    return c->ok;
}
static int32_t convert_inp(Call *c) {
    size_t units = 0; Reader r = {c->x[0],c->n[0],1}; RmInpTables t = {0};
    if (!count_value(c->s[0],&units) || units > 9 || !read_tables(c,&r,NULL,0,&t,0) || r.n != 0) { return 1; }
    int32_t code = rm_fluidnetwork_inp_convert_si((int32_t)units,t,NULL); if (code != 0) { return code; }
    c->len = 0; c->v[c->len++] = (double)t.junctions.len; c->v[c->len++] = (double)t.reservoirs.len; c->v[c->len++] = (double)t.tanks.len; c->v[c->len++] = (double)t.pipes.len;
    const RmJunction *j = t.junctions.data; for (size_t i = 0; i < t.junctions.len; ++i) { c->v[c->len++] = j[i].elevation; c->v[c->len++] = j[i].demand; }
    const RmFixedHead *f = t.reservoirs.data; for (size_t i = 0; i < t.reservoirs.len; ++i) { c->v[c->len++] = f[i].head; }
    const RmTank *k = t.tanks.data; for (size_t i = 0; i < t.tanks.len; ++i) { c->v[c->len++] = k[i].elevation; c->v[c->len++] = k[i].init_level; c->v[c->len++] = k[i].min_level; c->v[c->len++] = k[i].max_level; c->v[c->len++] = k[i].diameter; }
    const RmPipe *p = t.pipes.data; for (size_t i = 0; i < t.pipes.len; ++i) { c->v[c->len++] = (double)p[i].start; c->v[c->len++] = (double)p[i].end; c->v[c->len++] = p[i].length; c->v[c->len++] = p[i].diameter; c->v[c->len++] = p[i].roughness; c->v[c->len++] = p[i].minor_loss; c->v[c->len++] = (double)p[i].open; }
    return 0;
}
static int32_t write_inp(Call *c) {
    const uint8_t *text = input_bytes(c); Reader r = {c->x[1],c->n[1],1}; RmInpTables t = {0}; uint8_t out[16384]; size_t written = 0;
    if (!c->ok || !read_tables(c,&r,text,c->n[0],&t,1)) { return 1; }
    RmInpOptions options = {(int32_t)take_count(&r),(int32_t)take_count(&r)}; if (!r.ok || r.n != 0) { return 1; }
    int32_t code = rm_fluidnetwork_inp_write(options,t,out,sizeof out,&written,NULL); if (code != 0) { return code; }
    for (size_t i = 0; i < written; ++i) { c->v[i] = out[i]; } c->len = written; return 0;
}
static int32_t read_pattern(Call *c) {
    const uint8_t *text = input_bytes(c); const uint8_t *id = bytes_at(c,1); size_t count = 0; if (!c->ok) { return 1; }
    int32_t code = rm_fluidnetwork_inp_pattern_read(text,c->n[0],id,c->n[1],c->v,16384,&count,NULL); c->len = count; return code;
}
static int32_t read_times(Call *c) {
    const uint8_t *text = input_bytes(c); RmInpTimes t = {0}; if (!c->ok) { return 1; }
    int32_t code = rm_fluidnetwork_inp_times_read(text,c->n[0],&t,NULL); c->v[0] = t.duration; c->v[1] = t.hydraulic_step; c->v[2] = t.pattern_step; c->len = 3; return code;
}
static void put_text(Call *c, RmText t, const uint8_t *base) { c->v[c->len++] = t.data == NULL ? 0 : (double)(t.data - base); c->v[c->len++] = (double)t.len; }
static int32_t read_pump(Call *c) {
    const uint8_t *text = input_bytes(c); size_t index = 0; RmInpPump p = {0}; if (!c->ok || !count_value(c->s[0],&index)) { return 1; }
    int32_t code = rm_fluidnetwork_inp_pump_read(text,c->n[0],index,&p,NULL); if (code != 0) { return code; }
    c->len = 0; c->v[c->len++] = (double)p.found; put_text(c,p.id,text); put_text(c,p.node1,text); put_text(c,p.node2,text); put_text(c,p.curve,text);
    c->v[c->len++] = (double)p.has_power; c->v[c->len++] = p.power; c->v[c->len++] = p.speed; return 0;
}
static int32_t read_valve(Call *c) {
    const uint8_t *text = input_bytes(c); size_t index = 0; RmInpValve p = {0}; if (!c->ok || !count_value(c->s[0],&index)) { return 1; }
    int32_t code = rm_fluidnetwork_inp_valve_read(text,c->n[0],index,&p,NULL); if (code != 0) { return code; }
    c->len = 0; c->v[c->len++] = (double)p.found; put_text(c,p.id,text); put_text(c,p.node1,text); put_text(c,p.node2,text);
    c->v[c->len++] = p.diameter; c->v[c->len++] = (double)p.kind; c->v[c->len++] = p.setting; c->v[c->len++] = p.minor_loss; return 0;
}
/* Controls: ranges are elevations, fixed heads, simple controls, rules, (heads), link states. Result: changed flag, then link states. */
static int32_t controls_out(Call *c, int32_t code, size_t changed, const double *links, size_t n) {
    if (code != 0) { return code; } c->v[0] = (double)changed; memcpy(c->v+1,links,n*sizeof(double)); c->len = n+1; return 0;
}
#define CONTROLS_HEAD c->x[0],c->n[0],c->x[1],c->n[1],c->x[2],c->n[2],c->x[3],c->n[3]
static int32_t controls_time(Call *c) {
    size_t has = 0; size_t changed = 0; size_t n = c->n[4]; if (!count_value(c->s[1],&has) || has > 1 || n > 16000 || n % 2 != 0) { return 1; }
    int32_t code = rm_fluidnetwork_controls_apply_time(CONTROLS_HEAD,c->s[0],(int32_t)has,c->s[2],c->x[4],n/2,scratch(c,1023),&changed,NULL);
    return c->ok ? controls_out(c,code,changed,c->x[4],n) : 1;
}
static int32_t controls_pressure(Call *c) {
    size_t changed = 0; size_t n = c->n[5]; if (n > 16000 || n % 2 != 0) { return 1; }
    int32_t code = rm_fluidnetwork_controls_apply_pressure(CONTROLS_HEAD,c->x[4],c->n[4],c->x[5],n/2,scratch(c,1023),&changed,NULL);
    return c->ok ? controls_out(c,code,changed,c->x[5],n) : 1;
}
static int32_t controls_rules(Call *c) {
    size_t changed = 0; size_t n = c->n[5]; double *next = owned(c,n,sizeof(double)); if (n > 16000 || n % 2 != 0 || next == NULL) { return 1; }
    memcpy(next,c->x[5],n*sizeof(double));
    int32_t code = rm_fluidnetwork_controls_apply_rules(CONTROLS_HEAD,c->x[4],c->n[4],c->s[0],c->x[5],next,n/2,scratch(c,1023),&changed,NULL);
    return c->ok ? controls_out(c,code,changed,next,n) : 1;
}
typedef int32_t (*Adapter)(Call *);
static XLOPER12 *apply(Adapter adapter, XLOPER12 **inputs, size_t n, const double scalars[3], int is_text) {
    Call c = {.s={scalars[0],scalars[1],scalars[2]},.len=1,.ok=1};
    for (size_t i = 0; i < n; ++i) { if (!((is_text == 2 || (is_text != 0 && i == 0)) ? text_range(inputs[i],&c.x[i],&c.n[i]) : range(inputs[i],&c.x[i],&c.n[i]))) { c.ok=0; break; } }
    XLOPER12 *out = error_result(xlerrNum);
    if (c.ok) { int32_t code = adapter(&c); if (code != 0) { out=status_result(code); } else if (c.len <= 1) { result=(XLOPER12){.val.num=c.len == 0 ? 0 : c.v[0],.xltype=xltypeNum}; out=&result; } else { out=values(c.v,c.len,0); } }
    for (size_t i = 0; i < 8; ++i) { free(c.x[i]); } for (size_t i = 0; i < c.used; ++i) { free(c.owned[i]); } return out;
}
#define ADAPTER(fn, valid, length, expression) static int32_t adapt_##fn(Call *c) { if (!(valid)) { return 1; } c->len=length; return (expression); }
#define TANK_VALID (c->n[0] == 5)
#define TANK_VALUE ((RmTank){c->x[0][0],c->x[0][1],c->x[0][2],c->x[0][3],c->x[0][4]})
#define CURVE ((const double (*)[2])c->x[0])
ADAPTER(inp_convert_si,1,1,convert_inp(c))
ADAPTER(inp_write,1,1,write_inp(c))
ADAPTER(inp_pattern_read,1,1,read_pattern(c))
ADAPTER(inp_times_read,1,3,read_times(c))
ADAPTER(inp_pump_read,1,1,read_pump(c))
ADAPTER(inp_valve_read,1,1,read_valve(c))
ADAPTER(controls_apply_time,1,1,controls_time(c))
ADAPTER(controls_apply_pressure,1,1,controls_pressure(c))
ADAPTER(controls_apply_rules,1,1,controls_rules(c))
ADAPTER(node_mix,c->n[0] == c->n[1],1,rm_fluidnetwork_node_mix(c->x[0],c->x[1],c->n[0],c->v,NULL))
ADAPTER(tank_fifo_outflow,c->n[0] == c->n[1],1,rm_fluidnetwork_tank_fifo_outflow(c->x[0],c->x[1],c->n[0],c->s[0],c->v,NULL))
ADAPTER(tank_lifo_outflow,c->n[0] == c->n[1],1,rm_fluidnetwork_tank_lifo_outflow(c->x[0],c->x[1],c->n[0],c->s[0],c->v,NULL))
static int32_t read_curve(Call *c) {
    const uint8_t *text = input_bytes(c); const uint8_t *id = bytes_at(c,1); size_t count = 0; if (!c->ok) { return 1; }
    int32_t code = rm_fluidnetwork_inp_curve_read(text,c->n[0],id,c->n[1],(double (*)[2])c->v,8192,&count,NULL); c->len = 2*count; return code;
}
ADAPTER(inp_curve_read,1,1,read_curve(c))
ADAPTER(tank_event_time_lin,TANK_VALID,2,rm_fluidnetwork_tank_event_time_lin(&TANK_VALUE,c->s[0],c->s[1],c->s[2],(double (*)[2])c->v,NULL))
ADAPTER(curve_tank_event_time_lin,c->n[0]%2 == 0,2,rm_fluidnetwork_curve_tank_event_time_lin(CURVE,c->n[0]/2,c->s[0],c->s[1],c->s[2],(double (*)[2])c->v,NULL))
ADAPTER(check_slices,1,0,check_network(c))
ADAPTER(eps_run,1,1,run_eps(c,0))
ADAPTER(eps_run_curve_euler,1,1,run_eps(c,1))
ADAPTER(eps_run_curve_trap,1,1,run_eps(c,2))
ADAPTER(inp_counts,1,4,count_inp(c))
ADAPTER(inp_read,1,1,read_inp(c))
ADAPTER(pump_curve_three_points,c->n[0] == 6,3,rm_fluidnetwork_pump_curve_three_points((const double (*)[3][2])c->x[0],(double (*)[3])c->v,NULL))
ADAPTER(pump_gain,c->n[0] == 3,2,rm_fluidnetwork_pump_gain((const double (*)[3])c->x[0],c->s[0],c->s[1],(double (*)[2])c->v,NULL))
ADAPTER(pump_flow_at_head,c->n[0] == 3,2,rm_fluidnetwork_pump_flow_at_head((const double (*)[3])c->x[0],c->s[0],c->s[1],(double (*)[2])c->v,NULL))
ADAPTER(tank_area,TANK_VALID,1,rm_fluidnetwork_tank_area(&TANK_VALUE,c->v,NULL))
ADAPTER(tank_volume,TANK_VALID,1,rm_fluidnetwork_tank_volume(&TANK_VALUE,c->s[0],c->v,NULL))
ADAPTER(tank_step,TANK_VALID,1,rm_fluidnetwork_tank_step(&TANK_VALUE,c->s[0],c->s[1],c->s[2],c->v,NULL))
ADAPTER(tank_fill_time,TANK_VALID,1,rm_fluidnetwork_tank_fill_time(&TANK_VALUE,c->s[0],c->s[1],c->v,NULL))
ADAPTER(pattern_factor,1,1,rm_fluidnetwork_pattern_factor(c->x[0],c->n[0],c->s[0],c->s[1],c->v,NULL))
ADAPTER(curve_tank_volume,c->n[0]%2 == 0,1,rm_fluidnetwork_curve_tank_volume(CURVE,c->n[0]/2,c->s[0],c->v,NULL))
ADAPTER(curve_tank_level,c->n[0]%2 == 0,1,rm_fluidnetwork_curve_tank_level(CURVE,c->n[0]/2,c->s[0],c->v,NULL))
ADAPTER(curve_tank_fill_time,c->n[0]%2 == 0,1,rm_fluidnetwork_curve_tank_fill_time(CURVE,c->n[0]/2,c->s[0],c->s[1],c->v,NULL))
ADAPTER(curve_tank_step,c->n[0]%2 == 0,1,rm_fluidnetwork_curve_tank_step(CURVE,c->n[0]/2,c->s[0],c->s[1],c->s[2],c->v,NULL))
static int32_t adapt_pipe_loss(Call *c) {
    if (c->n[0] != 2 || c->n[1] != 7) { return 1; } Reader r={c->x[1],7,1}; RmPipe p={0}; size_t kind=0;
    if (!read_pipe(&r,&p) || !count_value(c->x[0][0],&kind) || kind > 2) { return 1; } c->len=2;
    return rm_fluidnetwork_pipe_loss((RmLaw){(int32_t)kind,c->x[0][1]},&p,c->s[0],(double (*)[2])c->v,NULL);
}
#define BODY_S1(fn) size_t units=0; double v=0; if (!count_value(a,&units) || units > 9) { return error_result(xlerrNum); } int32_t code=rm_fluidnetwork_##fn((int32_t)units,&v,NULL); if (code != 0) { return status_result(code); } result=(XLOPER12){.val.num=v,.xltype=xltypeNum}; return &result;
#define BODY_S2(fn) double v=0; int32_t code=rm_fluidnetwork_##fn(a,b,&v,NULL); if (code != 0) { return status_result(code); } result=(XLOPER12){.val.num=v,.xltype=xltypeNum}; return &result;
#define BODY_S3(fn) double v=0; int32_t code=rm_fluidnetwork_##fn(a,b,c,&v,NULL); if (code != 0) { return status_result(code); } result=(XLOPER12){.val.num=v,.xltype=xltypeNum}; return &result;
#define BODY_PAIR2(fn) double v[2]; int32_t code=rm_fluidnetwork_##fn(a,b,&v,NULL); return code == 0 ? values(v,2,0) : status_result(code);
#define BODY_P2(fn) double v[3]; int32_t code=rm_fluidnetwork_##fn(a,b,&v,NULL); return code == 0 ? values(v,sizeof v/sizeof v[0],0) : status_result(code);
#define BODY_P4(fn) double v[2]; int32_t code=rm_fluidnetwork_##fn(a,b,c,d,&v,NULL); return code == 0 ? values(v,2,0) : status_result(code);
#define BODY_Q1(fn) return apply(adapt_##fn,(XLOPER12 *[]){a},1,(double[3]){0},strcmp(#fn,"inp_counts") == 0);
#define BODY_QB(fn) return apply(adapt_##fn,(XLOPER12 *[]){a},1,(double[3]){b,0,0},0);
#define BODY_QBB(fn) return apply(adapt_##fn,(XLOPER12 *[]){a},1,(double[3]){b,c,0},0);
#define BODY_QBBB(fn) return apply(adapt_##fn,(XLOPER12 *[]){a},1,(double[3]){b,c,d},0);
#define BODY_QQB(fn) return apply(adapt_##fn,(XLOPER12 *[]){a,b},2,(double[3]){c,0,0},0);
#define BODY_QQ(fn) return apply(adapt_##fn,(XLOPER12 *[]){a,b},2,(double[3]){0},1);
#define BODY_Q4(fn) return apply(adapt_##fn,(XLOPER12 *[]){a,b,c,d},4,(double[3]){0},0);
#define BODY_PAIR3(fn) double v[2]; int32_t code = rm_fluidnetwork_##fn(a,b,c,&v,NULL); return code == 0 ? values(v,2,0) : status_result(code);
#define BODY_PAIR5(fn) double v[2]; int32_t code = rm_fluidnetwork_##fn(a,b,c,d,e,&v,NULL); return code == 0 ? values(v,2,0) : status_result(code);
#define BODY_EVENT(fn) double v=0; size_t has=0; if (!count_value(c,&has) || has > 1) { return error_result(xlerrNum); } int32_t code=rm_fluidnetwork_##fn(a,b,(int32_t)has,&v,NULL); if (code != 0) { return status_result(code); } result=(XLOPER12){.val.num=v,.xltype=xltypeNum}; return &result;
#define BODY_T1(fn) return apply(adapt_##fn,(XLOPER12 *[]){a},1,(double[3]){0},1);
#define BODY_TB(fn) return apply(adapt_##fn,(XLOPER12 *[]){a},1,(double[3]){b,0,0},1);
#define BODY_TT(fn) return apply(adapt_##fn,(XLOPER12 *[]){a,b},2,(double[3]){0},2);
#define BODY_CT(fn) return apply(adapt_##fn,(XLOPER12 *[]){a,b,c,d,e},5,(double[3]){f,g,h},0);
#define BODY_CP(fn) return apply(adapt_##fn,(XLOPER12 *[]){a,b,c,d,e,f},6,(double[3]){0},0);
#define BODY_CR(fn) return apply(adapt_##fn,(XLOPER12 *[]){a,b,c,d,e,f},6,(double[3]){g,0,0},0);
#define BODY_SOLVE(fn) return solve(a,b);
#define BODY_COUNTS(fn) return counts(a,b);
#define UDF(fn, id, shape, help) XLL_EXPORT XllResult WINAPI xll_##fn(PARAM_##shape) { BODY_##shape(fn) }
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
#define UDFU(fn, id, n, m, names, help) {"xll_" #fn "_u", TYPE_U##n, "FLUIDNETWORK." #id "_U", help},
#include "udf_u_list.h"
#undef UDFU
};
static XLOPER12 text(const char *s, XCHAR *buf) {
    size_t n = strlen(s); if (n > 254) { n = 254; }
    buf[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buf[i + 1] = (XCHAR)(unsigned char)s[i]; }
    return (XLOPER12){.val.str = buf, .xltype = xltypeStr};
}
/* Uncertain twins: the plain inputs, then one standard deviation each (an empty cell is 0).
 * The result has one row [value, std_dev, note] for each output. An unavailable output has
 * #N/A in the first two cells and the reason in the note cell. */
typedef int32_t (*Propagate)(const double *, const double *, const double *, double *, double *, int32_t *, double *, RmFluidnetworkErrorDetail *);
static _Thread_local XLOPER12 u_cells[9];
static _Thread_local XCHAR u_text[3][256];
static void input_name(const char *names, size_t position, char *out, size_t capacity) {
    const char *p = names; out[0] = '\0';
    for (size_t i = 1; i < position && p != NULL; ++i) { p = strchr(p, ','); if (p != NULL) { ++p; } }
    if (p == NULL) { return; }
    size_t len = strcspn(p, ","); if (len >= capacity) { len = capacity - 1; }
    memcpy(out, p, len); out[len] = '\0';
}
static XLOPER12 *propagate_u(Propagate fn, size_t n, size_t m, const char *names, const double *both) {
    double out_value[3] = {0}; double out_sd[3] = {0}; int32_t out_note[3] = {0};
    int32_t code = fn(both, both + n, NULL, out_value, out_sd, out_note, NULL, NULL);
    if (code != 0) { return status_result(code); }
    for (size_t i = 0; i < m; ++i) {
        XLOPER12 *row = u_cells + 3 * i; char name[64]; char line[160] = "";
        int32_t kind = out_note[i] & 255; size_t position = (size_t)(out_note[i] >> 8);
        input_name(names, position, name, sizeof name);
        if (kind == RM_FLUID_NETWORK_NOTE_UNAVAILABLE) {
            (void)snprintf(line, sizeof line, "unavailable: %s", rm_fluid_network_note_text(out_note[i]));
            row[0] = (XLOPER12){.val.err = xlerrNA, .xltype = xltypeErr}; row[1] = row[0];
        } else {
            if (kind == RM_FLUID_NETWORK_NOTE_NEAR_LIMIT) { (void)snprintf(line, sizeof line, name[0] != '\0' ? "near_limit: %s" : "near_limit%s", name); }
            row[0] = (XLOPER12){.val.num = out_value[i], .xltype = xltypeNum}; row[1] = (XLOPER12){.val.num = out_sd[i], .xltype = xltypeNum};
        }
        row[2] = text(line, u_text[i]);
    }
    result = (XLOPER12){.val.array = {u_cells, (int32_t)m, 3}, .xltype = xltypeMulti}; return &result;
}
#define UDFU(fn, id, n, m, names, help) XLL_EXPORT XLOPER12 *WINAPI xll_##fn##_u(UPARAM_##n) { return propagate_u(rm_fluidnetwork_##fn##_propagate, n, m, names, (const double[]){UARGS_##n}); }
#include "udf_u_list.h"
#undef UDFU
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
