/* .Call wrappers over ricemath_fluidnetwork.h. Each gives list(code, kind, field, reason, value). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <string.h>
#include <ricemath_fluidnetwork.h>
#include <ricemath_fluid_network_uncertain.h>

typedef RmFluidnetworkErrorDetail Detail;

static double num(SEXP x) { return Rf_asReal(x); }
static size_t count(SEXP x) { double v = Rf_asReal(x); return (v >= 0.0 && v < 1e9) ? (size_t)v : 0; }
static const double *vec(SEXP x, R_xlen_t n) {
    if (TYPEOF(x) != REALSXP || (n >= 0 && XLENGTH(x) != n)) Rf_error("internal: bad numeric vector");
    return REAL(x);
}
static void *zeros(size_t n, size_t size) {
    void *p = R_alloc(n + 1, (int)size);
    memset(p, 0, (n + 1) * size);
    return p;
}
static SEXP reals(const double *v, size_t n) {
    SEXP s = Rf_allocVector(REALSXP, (R_xlen_t)n);
    if (n > 0) memcpy(REAL(s), v, n * sizeof *v);
    return s;
}
static SEXP result(int32_t code, const Detail *d, SEXP value) {
    const char *names[] = {"code", "kind", "field", "reason", "value", ""};
    char field[33] = {0}, reason[129] = {0};
    PROTECT(value);
    SEXP out = PROTECT(Rf_mkNamed(VECSXP, names));
    memcpy(field, d->field, sizeof d->field);
    memcpy(reason, d->reason, sizeof d->reason);
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(rm_fluidnetwork_error_kind(code)));
    SET_VECTOR_ELT(out, 1, Rf_mkString(rm_fluidnetwork_error_kind_name(code)));
    SET_VECTOR_ELT(out, 2, Rf_mkString(field));
    SET_VECTOR_ELT(out, 3, Rf_mkString(reason));
    SET_VECTOR_ELT(out, 4, code == RM_FLUIDNETWORK_OK ? value : R_NilValue);
    UNPROTECT(2);
    return out;
}

#define SCALAR(name, call) do { Detail d = {0}; double o = 0; int32_t c = call; return result(c, &d, Rf_ScalarReal(o)); } while (0)
#define ARRAY(n, call) do { Detail d = {0}; double o[n] = {0}; int32_t c = call; return result(c, &d, reals(o, n)); } while (0)
#define N1(f) static SEXP w_##f(SEXP a) { SCALAR(f, rm_fluidnetwork_##f(num(a), &o, &d)); }
#define S2(f) static SEXP w_##f(SEXP a, SEXP b) { SCALAR(f, rm_fluidnetwork_##f(num(a), num(b), &o, &d)); }
#define S3(f) static SEXP w_##f(SEXP a, SEXP b, SEXP e) { SCALAR(f, rm_fluidnetwork_##f(num(a), num(b), num(e), &o, &d)); }
#define P2(f) static SEXP w_##f(SEXP a, SEXP b) { ARRAY(2, rm_fluidnetwork_##f(num(a), num(b), &o, &d)); }
#define P3(f) static SEXP w_##f(SEXP a, SEXP b, SEXP e) { ARRAY(2, rm_fluidnetwork_##f(num(a), num(b), num(e), &o, &d)); }
#define P4(f) static SEXP w_##f(SEXP a, SEXP b, SEXP e, SEXP g) { ARRAY(2, rm_fluidnetwork_##f(num(a), num(b), num(e), num(g), &o, &d)); }
#define P5(f) static SEXP w_##f(SEXP a, SEXP b, SEXP e, SEXP g, SEXP h) { ARRAY(2, rm_fluidnetwork_##f(num(a), num(b), num(e), num(g), num(h), &o, &d)); }

P3(emitter_flow) P5(pressure_demand) S3(reynolds) S2(darcy_friction_factor) P5(darcy_weisbach_loss)
P2(colebrook_friction_factor) S2(churchill_friction_factor) S2(haaland_friction_factor)
S3(hazen_williams_resistance) P4(hazen_williams_loss) P4(manning_loss) P3(minor_loss)

static SEXP w_work_len(SEXP nj, SEXP np) {
    Detail d = {0}; size_t o = 0;
    int32_t c = rm_fluidnetwork_work_len(count(nj), count(np), &o, &d);
    return result(c, &d, Rf_ScalarReal((double)o));
}
static SEXP w_flow_unit_factor(SEXP u) { SCALAR(flow_unit_factor, rm_fluidnetwork_flow_unit_factor(Rf_asInteger(u), &o, &d)); }

/* pipes: a matrix with 7 columns (start, end, length, diameter, roughness, minor_loss, open), nodes from 1. */
static RmPipe *pipes_of(SEXP m, size_t *np) {
    size_t n = (size_t)XLENGTH(m) / 7;
    const double *v = vec(m, (R_xlen_t)(n * 7));
    RmPipe *p = zeros(n, sizeof *p);
    for (size_t i = 0; i < n; i++) {
        double s = v[i], e = v[n + i];
        p[i].start = (s >= 1 && s < 1e9) ? (size_t)s - 1 : (size_t)-1;
        p[i].end = (e >= 1 && e < 1e9) ? (size_t)e - 1 : (size_t)-1;
        p[i].length = v[2 * n + i];
        p[i].diameter = v[3 * n + i];
        p[i].roughness = v[4 * n + i];
        p[i].minor_loss = v[5 * n + i];
        p[i].open = v[6 * n + i] != 0;
    }
    *np = n;
    return p;
}
static RmJunction *junctions_of(SEXP m, size_t *nj) {
    size_t n = (size_t)XLENGTH(m) / 2;
    const double *v = vec(m, (R_xlen_t)(n * 2));
    RmJunction *j = zeros(n, sizeof *j);
    for (size_t i = 0; i < n; i++) { j[i].elevation = v[i]; j[i].demand = v[n + i]; }
    *nj = n;
    return j;
}
static RmTank tank_of(const double *v, size_t n, size_t i) {
    RmTank t = {v[i], v[n + i], v[2 * n + i], v[3 * n + i], v[4 * n + i]};
    return t;
}
static RmLaw law_of(SEXP kind, SEXP viscosity) {
    RmLaw l = {Rf_asInteger(kind), num(viscosity)};
    return l;
}
static SEXP w_pipe_loss(SEXP kind, SEXP visc, SEXP pipe, SEXP q) {
    size_t np; RmPipe *p = pipes_of(pipe, &np);
    if (np != 1) Rf_error("internal: one pipe expected");
    ARRAY(2, rm_fluidnetwork_pipe_loss(law_of(kind, visc), p, num(q), &o, &d));
}
static SEXP w_pump_curve_one_point(SEXP f, SEXP h) { ARRAY(3, rm_fluidnetwork_pump_curve_one_point(num(f), num(h), &o, &d)); }
static SEXP w_pump_curve_three_points(SEXP m) {
    const double *v = vec(m, 6);
    double p[3][2];
    for (int i = 0; i < 3; i++) { p[i][0] = v[i]; p[i][1] = v[3 + i]; }
    ARRAY(3, rm_fluidnetwork_pump_curve_three_points((const double (*)[3][2])&p, &o, &d));
}
static SEXP w_pump_gain(SEXP curve, SEXP speed, SEXP q) {
    const double (*cv)[3] = (const double (*)[3])vec(curve, 3);
    ARRAY(2, rm_fluidnetwork_pump_gain(cv, num(speed), num(q), &o, &d));
}
static SEXP w_pump_flow_at_head(SEXP curve, SEXP speed, SEXP head) {
    const double (*cv)[3] = (const double (*)[3])vec(curve, 3);
    ARRAY(2, rm_fluidnetwork_pump_flow_at_head(cv, num(speed), num(head), &o, &d));
}
#define TANK const double *v = vec(t, 5); RmTank tk = tank_of(v, 1, 0)
static SEXP w_tank_area(SEXP t) { TANK; SCALAR(tank_area, rm_fluidnetwork_tank_area(&tk, &o, &d)); }
static SEXP w_tank_volume(SEXP t, SEXP level) { TANK; SCALAR(tank_volume, rm_fluidnetwork_tank_volume(&tk, num(level), &o, &d)); }
static SEXP w_tank_step(SEXP t, SEXP level, SEXP inflow, SEXP dt) { TANK; SCALAR(tank_step, rm_fluidnetwork_tank_step(&tk, num(level), num(inflow), num(dt), &o, &d)); }
static SEXP w_tank_fill_time(SEXP t, SEXP level, SEXP inflow) { TANK; SCALAR(tank_fill_time, rm_fluidnetwork_tank_fill_time(&tk, num(level), num(inflow), &o, &d)); }
static SEXP w_pattern_factor(SEXP f, SEXP step, SEXP time) {
    const double *v = vec(f, -1);
    SCALAR(pattern_factor, rm_fluidnetwork_pattern_factor(v, (size_t)XLENGTH(f), num(step), num(time), &o, &d));
}
/* curve: a matrix with 2 columns (level, volume). */
static const double (*curve_of(SEXP m, size_t *n))[2] {
    *n = (size_t)XLENGTH(m) / 2;
    const double *v = vec(m, (R_xlen_t)(*n * 2));
    double (*c)[2] = zeros(*n, sizeof *c);
    for (size_t i = 0; i < *n; i++) { c[i][0] = v[i]; c[i][1] = v[*n + i]; }
    return (const double (*)[2])c;
}
#define CURVE size_t n; const double (*cv)[2] = curve_of(m, &n)
static SEXP w_curve_tank_volume(SEXP m, SEXP level) { CURVE; SCALAR(a, rm_fluidnetwork_curve_tank_volume(cv, n, num(level), &o, &d)); }
static SEXP w_curve_tank_level(SEXP m, SEXP volume) { CURVE; SCALAR(a, rm_fluidnetwork_curve_tank_level(cv, n, num(volume), &o, &d)); }
static SEXP w_curve_tank_fill_time(SEXP m, SEXP level, SEXP inflow) { CURVE; SCALAR(a, rm_fluidnetwork_curve_tank_fill_time(cv, n, num(level), num(inflow), &o, &d)); }
static SEXP w_curve_tank_step(SEXP m, SEXP level, SEXP inflow, SEXP dt) { CURVE; SCALAR(a, rm_fluidnetwork_curve_tank_step(cv, n, num(level), num(inflow), num(dt), &o, &d)); }

static RmNetwork network_of(SEXP j, SEXP fixed, SEXP pipes) {
    RmNetwork net;
    size_t nj, np, nf = (size_t)XLENGTH(fixed);
    const double *v = vec(fixed, -1);
    RmFixedHead *f = zeros(nf, sizeof *f);
    for (size_t i = 0; i < nf; i++) f[i].head = v[i];
    net.junctions.data = junctions_of(j, &nj); net.junctions.len = nj;
    net.fixed.data = f; net.fixed.len = nf;
    net.pipes.data = pipes_of(pipes, &np); net.pipes.len = np;
    net.scratch.len = 256 * (nj + nf + np + 1) + 1024;
    net.scratch.data = zeros(net.scratch.len, 1);
    return net;
}
static SEXP w_check_slices(SEXP j, SEXP fixed, SEXP pipes, SEXP work_len, SEXP heads_len, SEXP flows_len) {
    Detail d = {0};
    RmNetwork net = network_of(j, fixed, pipes);
    size_t w = count(work_len), h = count(heads_len), q = count(flows_len);
    int32_t c = rm_fluidnetwork_check_slices(net, zeros(w, 8), w, zeros(h, 8), h, zeros(q, 8), q, &d);
    return result(c, &d, Rf_ScalarLogical(1));
}
/* a: n by n matrix in row order (symmetric), b: n values. Gives list(a, b) after the solve. */
static SEXP w_ldlt_solve(SEXP a, SEXP b) {
    Detail d = {0};
    size_t na = (size_t)XLENGTH(a), nb = (size_t)XLENGTH(b);
    SEXP ac = PROTECT(reals(vec(a, -1), na)), bc = PROTECT(reals(vec(b, -1), nb));
    RmSlice_u8 s;
    s.len = 8 * (na + nb) + 1024;
    s.data = zeros(s.len, 1);
    int32_t c = rm_fluidnetwork_ldlt_solve(REAL(ac), na, REAL(bc), nb, s, &d);
    SEXP out = result(c, &d, bc);
    UNPROTECT(2);
    return out;
}

/* Loss of pipe k: an R function (pipe from 1, flow) or the C pipe loss of the law. */
typedef struct { SEXP fn; RmLaw law; const RmPipe *pipes; } Loss;
static void loss_cb(size_t k, double q, double *out, void *ctx) {
    Loss *l = ctx;
    out[0] = out[1] = NAN;
    if (l->fn == R_NilValue) {
        double o[2];
        if (rm_fluidnetwork_pipe_loss(l->law, &l->pipes[k], q, &o, NULL) == RM_FLUIDNETWORK_OK) { out[0] = o[0]; out[1] = o[1]; }
        return;
    }
    /* R_tryEvalSilent: an R error must not jump over the frames of the library. */
    SEXP idx = PROTECT(Rf_ScalarInteger((int)k + 1)), flow = PROTECT(Rf_ScalarReal(q));
    SEXP call = PROTECT(Rf_lang3(l->fn, idx, flow));
    int failed = 0;
    SEXP r = PROTECT(R_tryEvalSilent(call, R_GlobalEnv, &failed));
    if (!failed && TYPEOF(r) == REALSXP && XLENGTH(r) == 2) { out[0] = REAL(r)[0]; out[1] = REAL(r)[1]; }
    UNPROTECT(4);
}
static SEXP w_gga_solve(SEXP j, SEXP fixed, SEXP pipes, SEXP kind, SEXP visc, SEXP fn, SEXP tol, SEXP iters) {
    Detail d = {0};
    RmNetwork net = network_of(j, fixed, pipes);
    size_t nj = net.junctions.len, np = net.pipes.len, wl = 0;
    int32_t c = rm_fluidnetwork_work_len(nj, np, &wl, &d);
    if (c != RM_FLUIDNETWORK_OK) return result(c, &d, R_NilValue);
    double *work = zeros(wl, 8);
    SEXP heads = PROTECT(reals(zeros(nj, 8), nj)), flows = PROTECT(reals(zeros(np, 8), np));
    Loss l = {fn, law_of(kind, visc), net.pipes.data};
    RmOptions opt = {num(tol), count(iters)};
    RmStats st = {0, 0};
    c = rm_fluidnetwork_gga_solve(net, loss_cb, &l, opt, work, wl, REAL(heads), nj, REAL(flows), np, &st, &d);
    const char *names[] = {"heads", "flows", "iterations", "change", ""};
    SEXP v = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(v, 0, heads);
    SET_VECTOR_ELT(v, 1, flows);
    SET_VECTOR_ELT(v, 2, Rf_ScalarReal((double)st.iterations));
    SET_VECTOR_ELT(v, 3, Rf_ScalarReal(st.change));
    SEXP out = result(c, &d, v);
    UNPROTECT(3);
    return out;
}
static SEXP run_eps(SEXP j, SEXP res, SEXP tanks, SEXP pipes, SEXP pattern, SEXP kind, SEXP visc,
                    SEXP pstep, SEXP hstep, SEXP steps_, SEXP tol, SEXP iters, SEXP counts_, SEXP cvals, int mode) {
    Detail d = {0};
    RmEpsModel m;
    size_t nj, np, nr = (size_t)XLENGTH(res), nt = (size_t)XLENGTH(tanks) / 5, npat = (size_t)XLENGTH(pattern);
    size_t steps = count(steps_);
    const double *rv = vec(res, -1), *tv = vec(tanks, (R_xlen_t)(nt * 5));
    RmFixedHead *r = zeros(nr, sizeof *r);
    RmTank *t = zeros(nt, sizeof *t);
    for (size_t i = 0; i < nr; i++) r[i].head = rv[i];
    for (size_t i = 0; i < nt; i++) t[i] = tank_of(tv, nt, i);
    m.junctions.data = junctions_of(j, &nj); m.junctions.len = nj;
    m.reservoirs.data = r; m.reservoirs.len = nr;
    m.tanks.data = t; m.tanks.len = nt;
    m.pipes.data = pipes_of(pipes, &np); m.pipes.len = np;
    m.law = law_of(kind, visc);
    m.pattern.data = REAL(pattern); (void)vec(pattern, -1); m.pattern.len = npat;
    m.pattern_step = num(pstep); m.hydraulic_step = num(hstep); m.steps = steps;
    double cells = ((double)steps + 1) * (double)(nj + np + nt + 1);
    if (cells > 2e7) Rf_error("steps is too large for this network");
    size_t nh = steps * nj, nq = steps * np, nl = (steps + 1) * nt, wl = 0;
    int32_t c = rm_fluidnetwork_work_len(nj, np, &wl, &d);
    if (c != RM_FLUIDNETWORK_OK) return result(c, &d, R_NilValue);
    RmEpsBuffers b;
    size_t extra = mode == 2 ? nj + np : 0;
    b.work.data = zeros(wl + extra, 8); b.work.len = wl + extra;
    b.scratch.len = 256 * (nj + nr + nt + np + 1) + 8 * (npat + nh + nq + nl) + 1024;
    b.scratch.data = zeros(b.scratch.len, 1);
    SEXP heads = PROTECT(reals(zeros(nh, 8), nh)), flows = PROTECT(reals(zeros(nq, 8), nq));
    SEXP levels = PROTECT(reals(zeros(nl, 8), nl));
    RmEpsResults out_ = {{REAL(heads), nh}, {REAL(flows), nq}, {REAL(levels), nl}};
    RmOptions opt = {num(tol), count(iters)};
    if (mode == 0) {
        c = rm_fluidnetwork_eps_run(m, opt, b, out_, &d);
    } else {
        size_t *cn = zeros(nt, sizeof *cn);
        const double *cv = vec(counts_, (R_xlen_t)nt);
        size_t total = 0;
        for (size_t i = 0; i < nt; i++) {
            cn[i] = (size_t)cv[i];
            total += cn[i];
        }
        RmEpsCurves cur = {{cn, nt}, {REAL(cvals), (size_t)XLENGTH(cvals)}};
        (void)total;
        c = mode == 1 ? rm_fluidnetwork_eps_run_curve_euler(m, cur, opt, b, out_, &d)
                      : rm_fluidnetwork_eps_run_curve_trap(m, cur, opt, b, out_, &d);
    }
    const char *names[] = {"heads", "flows", "levels", ""};
    SEXP v = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(v, 0, heads);
    SET_VECTOR_ELT(v, 1, flows);
    SET_VECTOR_ELT(v, 2, levels);
    SEXP out = result(c, &d, v);
    UNPROTECT(4);
    return out;
}
static SEXP w_eps_run(SEXP j, SEXP res, SEXP tanks, SEXP pipes, SEXP pattern, SEXP kind, SEXP visc,
                      SEXP pstep, SEXP hstep, SEXP steps_, SEXP tol, SEXP iters) {
    return run_eps(j, res, tanks, pipes, pattern, kind, visc, pstep, hstep, steps_, tol, iters, R_NilValue,
                   R_NilValue, 0);
}
static SEXP w_eps_run_curve_euler(SEXP j, SEXP res, SEXP tanks, SEXP pipes, SEXP pattern, SEXP kind, SEXP visc,
                                  SEXP pstep, SEXP hstep, SEXP steps_, SEXP tol, SEXP iters, SEXP counts_,
                                  SEXP cvals) {
    return run_eps(j, res, tanks, pipes, pattern, kind, visc, pstep, hstep, steps_, tol, iters, counts_, cvals, 1);
}
static SEXP w_eps_run_curve_trap(SEXP j, SEXP res, SEXP tanks, SEXP pipes, SEXP pattern, SEXP kind, SEXP visc,
                                 SEXP pstep, SEXP hstep, SEXP steps_, SEXP tol, SEXP iters, SEXP counts_,
                                 SEXP cvals) {
    return run_eps(j, res, tanks, pipes, pattern, kind, visc, pstep, hstep, steps_, tol, iters, counts_, cvals, 2);
}

static SEXP w_inp_counts(SEXP text) {
    Detail d = {0};
    RmInpCounts n = {0, 0, 0, 0};
    int32_t c = rm_fluidnetwork_inp_counts(RAW(text), (size_t)XLENGTH(text), &n, &d);
    double v[4] = {(double)n.junctions, (double)n.reservoirs, (double)n.tanks, (double)n.pipes};
    return result(c, &d, reals(v, 4));
}
static SEXP ids_of(const RmText *t, size_t n) {
    SEXP s = PROTECT(Rf_allocVector(STRSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++)
        SET_STRING_ELT(s, (R_xlen_t)i, Rf_mkCharLenCE((const char *)t[i].data, (int)t[i].len, CE_UTF8));
    UNPROTECT(1);
    return s;
}
/* Tables as column-major vectors; node numbers from 1. */
static int32_t read_tables(SEXP text, RmInpTables *out, RmInpOptions *opt, Detail *d) {
    RmInpCounts n = {0, 0, 0, 0};
    const uint8_t *bytes = RAW(text);
    size_t len = (size_t)XLENGTH(text);
    int32_t c = rm_fluidnetwork_inp_counts(bytes, len, &n, d);
    if (c != RM_FLUIDNETWORK_OK) return c;
    size_t nj = n.junctions, nr = n.reservoirs, nt = n.tanks, np = n.pipes;
    RmInpTables tb;
    tb.junction_ids.data = zeros(nj, sizeof(RmText)); tb.junction_ids.len = nj;
    tb.junctions.data = zeros(nj, sizeof(RmJunction)); tb.junctions.len = nj;
    tb.reservoir_ids.data = zeros(nr, sizeof(RmText)); tb.reservoir_ids.len = nr;
    tb.reservoirs.data = zeros(nr, sizeof(RmFixedHead)); tb.reservoirs.len = nr;
    tb.tank_ids.data = zeros(nt, sizeof(RmText)); tb.tank_ids.len = nt;
    tb.tanks.data = zeros(nt, sizeof(RmTank)); tb.tanks.len = nt;
    tb.pipe_ids.data = zeros(np, sizeof(RmText)); tb.pipe_ids.len = np;
    tb.pipes.data = zeros(np, sizeof(RmPipe)); tb.pipes.len = np;
    tb.scratch.len = 256 * (nj + nr + nt + np + 1) + 1024;
    tb.scratch.data = zeros(tb.scratch.len, 1);
    c = rm_fluidnetwork_inp_read(bytes, len, tb, opt, d);
    *out = tb;
    return c;
}
static SEXP tables_value(const RmInpTables *tbp, const RmInpOptions *optp, int32_t c, Detail *dp) {
    RmInpTables tb = *tbp;
    RmInpOptions opt = *optp;
    Detail d = *dp;
    size_t nj = tb.junctions.len, nr = tb.reservoirs.len, nt = tb.tanks.len, np = tb.pipes.len;
    const char *names[] = {"junction_ids", "junctions", "reservoir_ids", "reservoirs", "tank_ids", "tanks",
                           "pipe_ids", "pipes", "units", "headloss", ""};
    SEXP v = PROTECT(Rf_mkNamed(VECSXP, names));
    SEXP j = Rf_allocVector(REALSXP, (R_xlen_t)(2 * nj)); SET_VECTOR_ELT(v, 1, j);
    for (size_t i = 0; i < nj; i++) { REAL(j)[i] = tb.junctions.data[i].elevation; REAL(j)[nj + i] = tb.junctions.data[i].demand; }
    SEXP r = Rf_allocVector(REALSXP, (R_xlen_t)nr); SET_VECTOR_ELT(v, 3, r);
    for (size_t i = 0; i < nr; i++) REAL(r)[i] = tb.reservoirs.data[i].head;
    SEXP t = Rf_allocVector(REALSXP, (R_xlen_t)(5 * nt)); SET_VECTOR_ELT(v, 5, t);
    for (size_t i = 0; i < nt; i++) {
        RmTank k = tb.tanks.data[i];
        double f[5] = {k.elevation, k.init_level, k.min_level, k.max_level, k.diameter};
        for (size_t c2 = 0; c2 < 5; c2++) REAL(t)[c2 * nt + i] = f[c2];
    }
    SEXP p = Rf_allocVector(REALSXP, (R_xlen_t)(7 * np)); SET_VECTOR_ELT(v, 7, p);
    for (size_t i = 0; i < np; i++) {
        RmPipe k = tb.pipes.data[i];
        double f[7] = {(double)k.start + 1, (double)k.end + 1, k.length, k.diameter, k.roughness, k.minor_loss, k.open != 0};
        for (size_t c2 = 0; c2 < 7; c2++) REAL(p)[c2 * np + i] = f[c2];
    }
    SET_VECTOR_ELT(v, 0, ids_of(tb.junction_ids.data, nj));
    SET_VECTOR_ELT(v, 2, ids_of(tb.reservoir_ids.data, nr));
    SET_VECTOR_ELT(v, 4, ids_of(tb.tank_ids.data, nt));
    SET_VECTOR_ELT(v, 6, ids_of(tb.pipe_ids.data, np));
    SET_VECTOR_ELT(v, 8, Rf_ScalarInteger(opt.units));
    SET_VECTOR_ELT(v, 9, Rf_ScalarInteger(opt.headloss));
    SEXP out = result(c, &d, v);
    UNPROTECT(1);
    return out;
}
static SEXP w_inp_read(SEXP text) {
    Detail d = {0};
    RmInpTables tb;
    RmInpOptions opt = {0, 0};
    int32_t c = read_tables(text, &tb, &opt, &d);
    if (c != RM_FLUIDNETWORK_OK) return result(c, &d, R_NilValue);
    return tables_value(&tb, &opt, c, &d);
}
/* Read the text, convert the tables in place to SI with the units of the file, and give the same list. */
static SEXP w_inp_convert_si(SEXP text) {
    Detail d = {0};
    RmInpTables tb;
    RmInpOptions opt = {0, 0};
    int32_t c = read_tables(text, &tb, &opt, &d);
    if (c == RM_FLUIDNETWORK_OK) c = rm_fluidnetwork_inp_convert_si(opt.units, tb, &d);
    if (c != RM_FLUIDNETWORK_OK) return result(c, &d, R_NilValue);
    return tables_value(&tb, &opt, c, &d);
}
/* inp_write: the list of inp_read (ids and column-major tables, node numbers from 1) goes back to text. */
static RmText *texts_of(SEXP ids, size_t n) {
    if (TYPEOF(ids) != STRSXP || (size_t)XLENGTH(ids) != n) Rf_error("internal: ids do not match the table");
    RmText *t = zeros(n, sizeof *t);
    for (size_t i = 0; i < n; i++) {
        const char *ch = Rf_translateCharUTF8(STRING_ELT(ids, (R_xlen_t)i));
        t[i].data = (const uint8_t *)ch;
        t[i].len = strlen(ch);
    }
    return t;
}
static SEXP w_inp_write(SEXP junction_ids, SEXP junctions, SEXP reservoir_ids, SEXP reservoirs, SEXP tank_ids,
                        SEXP tanks, SEXP pipe_ids, SEXP pipes, SEXP units, SEXP headloss) {
    Detail d = {0};
    size_t nj, np;
    RmJunction *jv = junctions_of(junctions, &nj);
    RmPipe *pv = pipes_of(pipes, &np);
    size_t nr = (size_t)XLENGTH(reservoirs), nt = (size_t)XLENGTH(tanks) / 5;
    const double *rh = vec(reservoirs, (R_xlen_t)nr), *tv = vec(tanks, (R_xlen_t)(nt * 5));
    RmFixedHead *rf = zeros(nr, sizeof *rf);
    for (size_t i = 0; i < nr; i++) rf[i].head = rh[i];
    RmTank *tk = zeros(nt, sizeof *tk);
    for (size_t i = 0; i < nt; i++) tk[i] = tank_of(tv, nt, i);
    RmInpTables tb;
    tb.junction_ids.data = texts_of(junction_ids, nj); tb.junction_ids.len = nj;
    tb.junctions.data = jv; tb.junctions.len = nj;
    tb.reservoir_ids.data = texts_of(reservoir_ids, nr); tb.reservoir_ids.len = nr;
    tb.reservoirs.data = rf; tb.reservoirs.len = nr;
    tb.tank_ids.data = texts_of(tank_ids, nt); tb.tank_ids.len = nt;
    tb.tanks.data = tk; tb.tanks.len = nt;
    tb.pipe_ids.data = texts_of(pipe_ids, np); tb.pipe_ids.len = np;
    tb.pipes.data = pv; tb.pipes.len = np;
    tb.scratch.len = 256 * (nj + nr + nt + np + 1) + 1024;
    tb.scratch.data = zeros(tb.scratch.len, 1);
    RmInpOptions opt = {Rf_asInteger(units), Rf_asInteger(headloss)};
    size_t cap = 1024 + 256 * (nj + nr + nt + np), written = 0;
    uint8_t *buf = zeros(cap, 1);
    int32_t c = rm_fluidnetwork_inp_write(opt, tb, buf, cap, &written, &d);
    SEXP raw = PROTECT(Rf_allocVector(RAWSXP, (R_xlen_t)written));
    if (written > 0) memcpy(RAW(raw), buf, written);
    SEXP out = result(c, &d, raw);
    UNPROTECT(1);
    return out;
}
/* Propagation: one entry point for every scoped function. It gives list(code, kind, field, reason, value) where
   value is list(value, std_dev, note, grad); grad is row-major, one row per output. */
typedef int32_t (*PropFn)(const double *, const double *, const double *, double *, double *, int32_t *, double *,
                          Detail *);
typedef struct { const char *name; int inputs; int outputs; PropFn call; } PropEntry;
#define PR(f, n, k) {#f, n, k, rm_fluidnetwork_##f##_propagate}
static const PropEntry props[] = {
    PR(emitter_flow, 3, 2), PR(pressure_demand, 5, 2), PR(reynolds, 3, 1), PR(darcy_friction_factor, 2, 1),
    PR(darcy_weisbach_loss, 5, 2), PR(colebrook_friction_factor, 2, 2), PR(churchill_friction_factor, 2, 1),
    PR(haaland_friction_factor, 2, 1), PR(hazen_williams_resistance, 3, 1), PR(hazen_williams_loss, 4, 2),
    PR(manning_loss, 4, 2), PR(minor_loss, 3, 2), PR(pump_curve_one_point, 2, 3),
    PR(bulk_decay, 3, 1), PR(wall_rate_first_order, 3, 1), PR(pipe_travel_time, 3, 1),
    PR(pipe_step_outlet_lag, 5, 1), PR(tank_cmix_step, 6, 1), PR(hazen_williams_loss_rhw, 4, 2),
    PR(darcy_weisbach_loss_cw, 5, 2)};
static SEXP w_propagate(SEXP which, SEXP nominal, SEXP sd, SEXP corr) {
    int id = Rf_asInteger(which);
    if (id < 0 || (size_t)id >= sizeof props / sizeof props[0]) Rf_error("internal: unknown propagation function");
    const PropEntry *e = &props[id];
    size_t n = (size_t)e->inputs, k = (size_t)e->outputs;
    const double *x = vec(nominal, (R_xlen_t)n), *s = vec(sd, (R_xlen_t)n);
    const double *r = Rf_isNull(corr) ? NULL : vec(corr, (R_xlen_t)(n * n));
    Detail d = {0};
    double ov[3] = {0}, os[3] = {0}, og[15] = {0};
    int32_t on[3] = {0};
    int32_t c = e->call(x, s, r, ov, os, on, og, &d);
    const char *names[] = {"value", "std_dev", "note", "grad", ""};
    SEXP v = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(v, 0, reals(ov, k));
    SET_VECTOR_ELT(v, 1, reals(os, k));
    SEXP notes = Rf_allocVector(INTSXP, (R_xlen_t)k);
    SET_VECTOR_ELT(v, 2, notes);
    for (size_t i = 0; i < k; i++) INTEGER(notes)[i] = on[i];
    SET_VECTOR_ELT(v, 3, reals(og, k * n));
    SEXP out = result(c, &d, v);
    UNPROTECT(1);
    return out;
}

/* Water quality, law variants and tank events (plain numbers). */
S3(bulk_decay) S3(wall_rate_first_order) S3(pipe_travel_time)
P4(hazen_williams_loss_rhw) P5(darcy_weisbach_loss_cw)
static SEXP w_pipe_step_outlet_lag(SEXP a, SEXP b, SEXP k, SEXP tt, SEXP t) {
    SCALAR(a, rm_fluidnetwork_pipe_step_outlet_lag(num(a), num(b), num(k), num(tt), num(t), &o, &d));
}
static SEXP w_tank_cmix_step(SEXP vol, SEXP cc, SEXP ci, SEXP qi, SEXP qo, SEXP dt) {
    SCALAR(a, rm_fluidnetwork_tank_cmix_step(num(vol), num(cc), num(ci), num(qi), num(qo), num(dt), &o, &d));
}
static SEXP w_node_mix(SEXP f, SEXP cs) {
    const double *a = vec(f, -1), *b = vec(cs, -1);
    size_t n = (size_t)XLENGTH(f);
    if ((size_t)XLENGTH(cs) != n) Rf_error("flows and concs need one length");
    SCALAR(a, rm_fluidnetwork_node_mix(a, b, n, &o, &d));
}
static SEXP w_tank_fifo_outflow(SEXP f, SEXP cs, SEXP ov) {
    const double *a = vec(f, -1), *b = vec(cs, -1);
    size_t n = (size_t)XLENGTH(f);
    if ((size_t)XLENGTH(cs) != n) Rf_error("volumes and concs need one length");
    SCALAR(a, rm_fluidnetwork_tank_fifo_outflow(a, b, n, num(ov), &o, &d));
}
static SEXP w_tank_lifo_outflow(SEXP f, SEXP cs, SEXP ov) {
    const double *a = vec(f, -1), *b = vec(cs, -1);
    size_t n = (size_t)XLENGTH(f);
    if ((size_t)XLENGTH(cs) != n) Rf_error("volumes and concs need one length");
    SCALAR(a, rm_fluidnetwork_tank_lifo_outflow(a, b, n, num(ov), &o, &d));
}
static SEXP w_event_step(SEXP dt, SEXP ev, SEXP has) {
    SCALAR(a, rm_fluidnetwork_event_step(num(dt), num(ev), Rf_asInteger(has), &o, &d));
}
static SEXP w_tank_event_time_lin(SEXP t, SEXP level, SEXP target, SEXP inflow) {
    TANK;
    ARRAY(2, rm_fluidnetwork_tank_event_time_lin(&tk, num(level), num(target), num(inflow), (double (*)[2])&o, &d));
}
static SEXP w_curve_tank_event_time_lin(SEXP m, SEXP level, SEXP target, SEXP inflow) {
    CURVE;
    ARRAY(2, rm_fluidnetwork_curve_tank_event_time_lin(cv, n, num(level), num(target), num(inflow), (double (*)[2])&o, &d));
}
static SEXP w_inp_diameter_factor(SEXP u) { SCALAR(a, rm_fluidnetwork_inp_diameter_factor(Rf_asInteger(u), &o, &d)); }
static SEXP w_inp_length_factor(SEXP u) { SCALAR(a, rm_fluidnetwork_inp_length_factor(Rf_asInteger(u), &o, &d)); }
static SEXP w_inp_times_read(SEXP text) {
    if (TYPEOF(text) != RAWSXP) Rf_error("internal: text must be raw");
    Detail d = {0};
    RmInpTimes t = {0};
    int32_t c = rm_fluidnetwork_inp_times_read(RAW(text), (size_t)XLENGTH(text), &t, &d);
    double v[3] = {t.duration, t.hydraulic_step, t.pattern_step};
    return result(c, &d, reals(v, 3));
}

static SEXP text_of(RmText t) { return Rf_ScalarString(Rf_mkCharLenCE((const char *)t.data, (int)t.len, CE_UTF8)); }
static SEXP w_inp_pump_read(SEXP text, SEXP index) {
    if (TYPEOF(text) != RAWSXP) Rf_error("internal: text must be raw");
    Detail d = {0};
    RmInpPump p;
    memset(&p, 0, sizeof p);
    int32_t c = rm_fluidnetwork_inp_pump_read(RAW(text), (size_t)XLENGTH(text), count(index), &p, &d);
    if (c != RM_FLUIDNETWORK_OK || !p.found) return result(c, &d, R_NilValue);
    const char *names[] = {"id", "node1", "node2", "curve", "power", "speed", ""};
    SEXP v = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(v, 0, text_of(p.id));
    SET_VECTOR_ELT(v, 1, text_of(p.node1));
    SET_VECTOR_ELT(v, 2, text_of(p.node2));
    SET_VECTOR_ELT(v, 3, text_of(p.curve));
    SET_VECTOR_ELT(v, 4, p.has_power ? Rf_ScalarReal(p.power) : R_NilValue);
    SET_VECTOR_ELT(v, 5, Rf_ScalarReal(p.speed));
    SEXP out = result(c, &d, v);
    UNPROTECT(1);
    return out;
}
static SEXP w_inp_valve_read(SEXP text, SEXP index) {
    if (TYPEOF(text) != RAWSXP) Rf_error("internal: text must be raw");
    Detail d = {0};
    RmInpValve p;
    memset(&p, 0, sizeof p);
    int32_t c = rm_fluidnetwork_inp_valve_read(RAW(text), (size_t)XLENGTH(text), count(index), &p, &d);
    if (c != RM_FLUIDNETWORK_OK || !p.found) return result(c, &d, R_NilValue);
    const char *names[] = {"id", "node1", "node2", "diameter", "kind", "setting", "minor_loss", ""};
    SEXP v = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(v, 0, text_of(p.id));
    SET_VECTOR_ELT(v, 1, text_of(p.node1));
    SET_VECTOR_ELT(v, 2, text_of(p.node2));
    SET_VECTOR_ELT(v, 3, Rf_ScalarReal(p.diameter));
    SET_VECTOR_ELT(v, 4, Rf_ScalarInteger(p.kind));
    SET_VECTOR_ELT(v, 5, Rf_ScalarReal(p.setting));
    SET_VECTOR_ELT(v, 6, Rf_ScalarReal(p.minor_loss));
    SEXP out = result(c, &d, v);
    UNPROTECT(1);
    return out;
}
/* Pattern and curve points: the capacity is the length of the text, which bounds the number of points. */
static SEXP w_inp_pattern_read(SEXP text, SEXP id) {
    if (TYPEOF(text) != RAWSXP || TYPEOF(id) != RAWSXP) Rf_error("internal: text must be raw");
    Detail d = {0};
    size_t cap = (size_t)XLENGTH(text) + 1, got = 0;
    double *buf = zeros(cap, sizeof(double));
    int32_t c = rm_fluidnetwork_inp_pattern_read(RAW(text), (size_t)XLENGTH(text), RAW(id), (size_t)XLENGTH(id), buf, cap, &got, &d);
    return result(c, &d, reals(buf, got));
}
static SEXP w_inp_curve_read(SEXP text, SEXP id) {
    if (TYPEOF(text) != RAWSXP || TYPEOF(id) != RAWSXP) Rf_error("internal: text must be raw");
    Detail d = {0};
    size_t cap = (size_t)XLENGTH(text) + 1, got = 0;
    double (*buf)[2] = zeros(cap, sizeof *buf);
    int32_t c = rm_fluidnetwork_inp_curve_read(RAW(text), (size_t)XLENGTH(text), RAW(id), (size_t)XLENGTH(id), buf, cap, &got, &d);
    SEXP m = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(2 * got)));
    for (size_t i = 0; i < got; i++) { REAL(m)[i] = buf[i][0]; REAL(m)[got + i] = buf[i][1]; }
    SEXP out = result(c, &d, m);
    UNPROTECT(1);
    return out;
}
#include "controls_sparse.h"

static SEXP w_version(void) { return Rf_mkString(rm_fluidnetwork_version()); }

#define E(f, n) {"w_" #f, (DL_FUNC)(void (*)(void))&w_##f, n}
static const R_CallMethodDef calls[] = {
    E(emitter_flow, 3), E(pressure_demand, 5), E(reynolds, 3), E(darcy_friction_factor, 2), E(darcy_weisbach_loss, 5),
    E(colebrook_friction_factor, 2), E(churchill_friction_factor, 2), E(haaland_friction_factor, 2),
    E(hazen_williams_resistance, 3), E(hazen_williams_loss, 4), E(manning_loss, 4), E(minor_loss, 3),
    E(work_len, 2), E(flow_unit_factor, 1), E(pipe_loss, 4), E(pump_curve_one_point, 2),
    E(pump_curve_three_points, 1), E(pump_gain, 3), E(pump_flow_at_head, 3), E(tank_area, 1), E(tank_volume, 2),
    E(tank_step, 4), E(tank_fill_time, 3), E(pattern_factor, 3), E(curve_tank_volume, 2), E(curve_tank_level, 2),
    E(curve_tank_fill_time, 3), E(curve_tank_step, 4), E(check_slices, 6), E(ldlt_solve, 2), E(gga_solve, 8),
    E(bulk_decay, 3), E(wall_rate_first_order, 3), E(pipe_travel_time, 3), E(hazen_williams_loss_rhw, 4), E(darcy_weisbach_loss_cw, 5), E(pipe_step_outlet_lag, 5), E(tank_cmix_step, 6), E(node_mix, 2), E(tank_fifo_outflow, 3), E(tank_lifo_outflow, 3), E(event_step, 3), E(tank_event_time_lin, 4), E(curve_tank_event_time_lin, 4), E(inp_diameter_factor, 1), E(inp_length_factor, 1), E(inp_times_read, 1),
    E(inp_pump_read, 2), E(inp_valve_read, 2), E(inp_pattern_read, 2), E(inp_curve_read, 2),
    E(inp_convert_si, 1), E(inp_write, 10), E(controls, 9), E(sparse_pcg_solve, 7),
    E(eps_run, 12), E(eps_run_curve_euler, 14), E(eps_run_curve_trap, 14), E(inp_counts, 1), E(inp_read, 1), E(propagate, 4), E(version, 0), {NULL, NULL, 0}};
void R_init_ricemathfluidnetwork(DllInfo *dll) {
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
