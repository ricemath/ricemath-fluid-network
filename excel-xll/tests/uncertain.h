/* Included only by harness.c: the _U functions against the reference table
 * (tests/data/uncertain_reference.tsv) and the C library, through the exported XLL entry points. */
#ifndef FLUIDNETWORK_XLL_TEST_UNCERTAIN_H
#define FLUIDNETWORK_XLL_TEST_UNCERTAIN_H
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_fluid_network_uncertain.h"
typedef XLOPER12 *(WINAPI *UFn3)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *UFn4)(double, double, double, double, double, double, double, double);
static int same_bits(double a, double b) { uint64_t p = 0; uint64_t q = 0; memcpy(&p, &a, sizeof p); memcpy(&q, &b, sizeof q); return p == q; }
static XLOPER12 *call_u(void *fn, size_t n, const double *x, const double *u) {
    if (n == 3) { UFn3 p = NULL; memcpy((void *)&p, (const void *)&fn, sizeof fn); return p == NULL ? NULL : p(x[0], x[1], x[2], u[0], u[1], u[2]); }
    UFn4 p = NULL; memcpy((void *)&p, (const void *)&fn, sizeof fn);
    return p == NULL || n != 4 ? NULL : p(x[0], x[1], x[2], x[3], u[0], u[1], u[2], u[3]);
}
static size_t parse_list(const char *s, double *out, size_t capacity) {
    size_t n = 0; const char *next = s;
    while (*next != '\0' && n < capacity) {
        char *end = NULL; out[n++] = strtod(next, &end);
        if (end == next) { return 0; } next = *end == ',' ? end + 1 : end;
    }
    return n;
}
/* One row of the table: value bits equal the plain call, std_dev equals the root sum of squares. */
static void u_row(HMODULE dll, const char *name, size_t output, const double *x, size_t n, const double *g) {
    char symbol[96]; (void)snprintf(symbol, sizeof symbol, "xll_%s_u", name);
    FARPROC proc = GetProcAddress(dll, symbol); void *fn = NULL;
    check(proc != NULL); if (proc == NULL) { return; } memcpy((void *)&fn, (const void *)&proc, sizeof fn);
    double u[4] = {0}; double variance = 0;
    for (size_t i = 0; i < n; ++i) { u[i] = 0.01 * fabs(x[i]); variance += g[i] * g[i] * u[i] * u[i]; }
    const XLOPER12 *r = call_u(fn, n, x, u);
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.columns == 3 && (size_t)r->val.array.rows > output);
    if (r == NULL || r->xltype != xltypeMulti || (size_t)r->val.array.rows <= output) { return; }
    const XLOPER12 *cells = r->val.array.lparray + 3 * output;
    check(cells[0].xltype == xltypeNum && cells[1].xltype == xltypeNum && (cells[2].xltype & 0xfffU) == xltypeStr);
    double plain[2] = {0}; double plain_one = 0; int32_t code = 1;
    if (strcmp(name, "emitter_flow") == 0) { code = rm_fluidnetwork_emitter_flow(x[0], x[1], x[2], &plain, NULL); }
    else if (strcmp(name, "hazen_williams_loss") == 0) { code = rm_fluidnetwork_hazen_williams_loss(x[0], x[1], x[2], x[3], &plain, NULL); }
    else if (strcmp(name, "manning_loss") == 0) { code = rm_fluidnetwork_manning_loss(x[0], x[1], x[2], x[3], &plain, NULL); }
    else if (strcmp(name, "hazen_williams_resistance") == 0) { code = rm_fluidnetwork_hazen_williams_resistance(x[0], x[1], x[2], &plain_one, NULL); plain[0] = plain_one; }
    check(code == 0); check(same_bits(cells[0].val.num, plain[output]));
    check(fabs(cells[1].val.num - sqrt(variance)) <= 1e-9 * sqrt(variance));
}
static int u_table(HMODULE dll, const char *path) {
    FILE *f = fopen(path, "r"); if (f == NULL) { return 1; }
    char line[1024]; size_t rows = 0;
    while (fgets(line, sizeof line, f) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        const char *name = strtok(line, "\t"); const char *out = strtok(NULL, "\t"); const char *xs = strtok(NULL, "\t"); const char *ds = strtok(NULL, "\t\n");
        double x[4] = {0}; double g[4] = {0};
        if (name == NULL || out == NULL || xs == NULL || ds == NULL) { check(0); continue; }
        size_t n = parse_list(xs, x, 4); check(n >= 3 && parse_list(ds, g, 4) == n);
        if (n >= 3) { u_row(dll, name, (size_t)strtoul(out, NULL, 10), x, n, g); ++rows; }
    }
    (void)fclose(f); check(rows >= 60); return 0;
}
/* Empty (zero) deviations, a bad deviation, a limited limit and a jump. */
static void u_edges(HMODULE dll) {
    XLOPER12 *(WINAPI *reynolds)(double, double, double, double, double, double) = NULL;
    XLOPER12 *(WINAPI *emitter)(double, double, double, double, double, double) = NULL;
    load(dll, "xll_reynolds_u", (void *)&reynolds, sizeof reynolds); load(dll, "xll_emitter_flow_u", (void *)&emitter, sizeof emitter);
    check(reynolds != NULL && emitter != NULL); if (reynolds == NULL || emitter == NULL) { return; }
    const XLOPER12 *exact = reynolds(0.1, 0.2, 1e-6, 0, 0, 0);
    check(exact != NULL && exact->xltype == xltypeMulti && exact->val.array.rows == 1 && exact->val.array.columns == 3);
    if (exact != NULL && exact->xltype == xltypeMulti) { check(exact->val.array.lparray[1].val.num == 0 && exact->val.array.lparray[2].val.str[0] == 0); }
    error_is(reynolds(0.1, 0.2, 1e-6, -1, 0, 0), xlerrNum);
    error_is(reynolds(0.1, -0.2, 1e-6, 0, 0, 0), xlerrNum);
    const XLOPER12 *limited = emitter(0.1, 0.5, 0.1, 0, 0, 1);
    check(limited != NULL && limited->xltype == xltypeMulti && limited->val.array.rows == 2);
    if (limited != NULL && limited->xltype == xltypeMulti && limited->val.array.rows == 2) {
        const XLOPER12 *c = limited->val.array.lparray;
        check(c[0].xltype == xltypeNum && (c[2].xltype & 0xfffU) == xltypeStr && c[2].val.str[0] > 0);
        check(c[3].xltype == xltypeErr && c[3].val.err == xlerrNA && c[4].xltype == xltypeErr && c[4].val.err == xlerrNA);
        check((c[5].xltype & 0xfffU) == xltypeStr && c[5].val.str[0] > 0);
    }
}
/* The three _U forms added for bulk_decay, pipe_travel_time and pipe_step_outlet_lag: value bits equal the plain
 * call, std_dev equals the root sum of squares with the gradient of the C propagate call, a bad input is #NUM!. */
typedef XLOPER12 *(WINAPI *UFn5)(double, double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *UFn6)(double, double, double, double, double, double, double, double, double, double, double, double);
static XLOPER12 *call_u_wide(void *fn, size_t n, const double *x, const double *u) {
    if (n == 5) { UFn5 p = NULL; memcpy((void *)&p, (const void *)&fn, sizeof fn); return p == NULL ? NULL : p(x[0], x[1], x[2], x[3], x[4], u[0], u[1], u[2], u[3], u[4]); }
    UFn6 p = NULL; memcpy((void *)&p, (const void *)&fn, sizeof fn);
    return p == NULL || n != 6 ? NULL : p(x[0], x[1], x[2], x[3], x[4], x[5], u[0], u[1], u[2], u[3], u[4], u[5]);
}
static int32_t propagate_named(const char *name, const double *both, size_t n, double *v, double *s, int32_t *note, double *grad) {
    const double *sd = both + n;
    if (strcmp(name, "bulk_decay") == 0) { return rm_fluidnetwork_bulk_decay_propagate(both, sd, NULL, v, s, note, grad, NULL); }
    if (strcmp(name, "wall_rate_first_order") == 0) { return rm_fluidnetwork_wall_rate_first_order_propagate(both, sd, NULL, v, s, note, grad, NULL); }
    if (strcmp(name, "tank_cmix_step") == 0) { return rm_fluidnetwork_tank_cmix_step_propagate(both, sd, NULL, v, s, note, grad, NULL); }
    if (strcmp(name, "pipe_travel_time") == 0) { return rm_fluidnetwork_pipe_travel_time_propagate(both, sd, NULL, v, s, note, grad, NULL); }
    return rm_fluidnetwork_pipe_step_outlet_lag_propagate(both, sd, NULL, v, s, note, grad, NULL);
}
static void u_new_one(HMODULE dll, const char *name, const double *x, size_t n, double plain) {
    char symbol[96]; (void)snprintf(symbol, sizeof symbol, "xll_%s_u", name);
    FARPROC proc = GetProcAddress(dll, symbol); void *fn = NULL;
    check(proc != NULL); if (proc == NULL) { return; } memcpy((void *)&fn, (const void *)&proc, sizeof fn);
    double u[6] = {0}; for (size_t i = 0; i < n; ++i) { u[i] = 0.01 * fabs(x[i]); }
    const XLOPER12 *r = n == 3 ? call_u(fn, n, x, u) : call_u_wide(fn, n, x, u);
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.rows == 1 && r->val.array.columns == 3);
    if (r == NULL || r->xltype != xltypeMulti) { return; }
    const XLOPER12 *c = r->val.array.lparray;
    double both[12] = {0}; double out_v = 0; double out_s = 0; int32_t note = 0; double grad[6] = {0};
    for (size_t i = 0; i < n; ++i) { both[i] = x[i]; both[n + i] = u[i]; }
    int32_t code = propagate_named(name, both, n, &out_v, &out_s, &note, grad);
    double variance = 0; for (size_t i = 0; i < n; ++i) { variance += grad[i] * grad[i] * u[i] * u[i]; }
    check(code == 0 && variance > 0);
    check(c[0].xltype == xltypeNum && same_bits(c[0].val.num, plain) && same_bits(c[0].val.num, out_v));
    check(c[1].xltype == xltypeNum && fabs(c[1].val.num - sqrt(variance)) <= 1e-9 * sqrt(variance));
}
/* The two pump _U forms (two outputs each): the first row has the bits of the plain call and a std_dev equal to the
 * root sum of squares with the gradient of the C propagate call. */
static void u_pump_one(HMODULE dll, const char *name, const double *x, const double *plain) {
    char symbol[96]; (void)snprintf(symbol, sizeof symbol, "xll_%s_u", name);
    FARPROC proc = GetProcAddress(dll, symbol); void *fn = NULL;
    check(proc != NULL); if (proc == NULL) { return; } memcpy((void *)&fn, (const void *)&proc, sizeof fn);
    double u[5] = {0}; for (size_t i = 0; i < 5; ++i) { u[i] = 0.01 * fabs(x[i]); }
    const XLOPER12 *r = call_u_wide(fn, 5, x, u);
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.rows == 2 && r->val.array.columns == 3);
    if (r == NULL || r->xltype != xltypeMulti) { return; }
    const XLOPER12 *c = r->val.array.lparray;
    double both[10] = {0}; double out_v[2] = {0}; double out_s[2] = {0}; int32_t note[2] = {0}; double grad[10] = {0};
    for (size_t i = 0; i < 5; ++i) { both[i] = x[i]; both[5 + i] = u[i]; }
    int32_t code = strcmp(name, "pump_gain") == 0
        ? rm_fluidnetwork_pump_gain_propagate(both, both + 5, NULL, out_v, out_s, note, grad, NULL)
        : rm_fluidnetwork_pump_flow_at_head_propagate(both, both + 5, NULL, out_v, out_s, note, grad, NULL);
    check(code == 0);
    for (size_t row = 0; row < 2; ++row) {
        double variance = 0; for (size_t i = 0; i < 5; ++i) { variance += grad[row * 5 + i] * grad[row * 5 + i] * u[i] * u[i]; }
        check(c[row * 3].xltype == xltypeNum && same_bits(c[row * 3].val.num, plain[row]) && same_bits(c[row * 3].val.num, out_v[row]));
        check(c[row * 3 + 1].xltype == xltypeNum && fabs(c[row * 3 + 1].val.num - sqrt(variance)) <= 1e-9 * sqrt(variance));
    }
}
static void u_pump(HMODULE dll) {
    const double curve[3] = {30, 2000, 2};
    double plain[2] = {0}; double table[1][3] = {{30, 2000, 2}};
    const double gain[5] = {curve[0], curve[1], curve[2], 1.0, 0.05};
    check(rm_fluidnetwork_pump_gain(table, gain[3], gain[4], &plain, NULL) == 0); u_pump_one(dll, "pump_gain", gain, plain);
    const double flow[5] = {curve[0], curve[1], curve[2], 1.0, 20};
    check(rm_fluidnetwork_pump_flow_at_head(table, flow[3], flow[4], &plain, NULL) == 0); u_pump_one(dll, "pump_flow_at_head", flow, plain);
}
static void u_new(HMODULE dll) {
    u_pump(dll);
    double plain = 0;
    const double bd[3] = {2.5, 0.0002, 3600};
    check(rm_fluidnetwork_bulk_decay(bd[0], bd[1], bd[2], &plain, NULL) == 0); u_new_one(dll, "bulk_decay", bd, 3, plain);
    const double tt[3] = {120, 0.3, 0.05};
    check(rm_fluidnetwork_pipe_travel_time(tt[0], tt[1], tt[2], &plain, NULL) == 0); u_new_one(dll, "pipe_travel_time", tt, 3, plain);
    const double lag[5] = {1.0, 2.0, 0.0002, 600, 900};
    check(rm_fluidnetwork_pipe_step_outlet_lag(lag[0], lag[1], lag[2], lag[3], lag[4], &plain, NULL) == 0); u_new_one(dll, "pipe_step_outlet_lag", lag, 5, plain);
    const double wr[3] = {1.0e-5, 2.0e-6, 0.05};
    check(rm_fluidnetwork_wall_rate_first_order(wr[0], wr[1], wr[2], &plain, NULL) == 0); u_new_one(dll, "wall_rate_first_order", wr, 3, plain);
    const double tk[6] = {50, 1.0, 2.0, 0.02, 0.01, 60};
    check(rm_fluidnetwork_tank_cmix_step(tk[0], tk[1], tk[2], tk[3], tk[4], tk[5], &plain, NULL) == 0); u_new_one(dll, "tank_cmix_step", tk, 6, plain);
    XLOPER12 *(WINAPI *wall)(double, double, double, double, double, double) = NULL;
    load(dll, "xll_wall_rate_first_order_u", (void *)&wall, sizeof wall);
    check(wall != NULL); if (wall != NULL) { error_is(wall(1.0e-5, 0, 0.05, 0, 0, 0), xlerrNum); error_is(wall(1.0e-5, 2.0e-6, -0.05, 0, 0, 0), xlerrNum); }
    XLOPER12 *(WINAPI *travel)(double, double, double, double, double, double) = NULL;
    load(dll, "xll_pipe_travel_time_u", (void *)&travel, sizeof travel);
    check(travel != NULL); if (travel != NULL) { error_is(travel(120, 0.3, 0, 0, 0, 0), xlerrNum); error_is(travel(120, -0.3, 0.05, 0, 0, 0), xlerrNum); }
}
#endif
