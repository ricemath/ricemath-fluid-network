/* C99 checks of the _propagate exports: reference rows, correlation, limits, errors, threads. */
#include "ricemath_fluid_network_uncertain.h"
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failed;

static void check(int ok, const char *what)
{
    if (!ok) {
        printf("FAIL: %s\n", what);
        failed = 1;
    }
}

static int close_to(double a, double b, double rel)
{
    double s = fabs(b) > 1e-300 ? fabs(b) : 1.0;
    return fabs(a - b) <= rel * s || a == b;
}

typedef int32_t (*fn64)(const double *, const double *, const double *, double *, double *,
                        int32_t *, double *, RmFluidnetworkErrorDetail *);

/* Parses a comma list of numbers; returns the count. */
static int parse_list(const char *text, double *dst, int cap)
{
    int count = 0;
    char *end = NULL;
    const char *p = text;
    while (*p != '\0' && *p != '\n' && count < cap) {
        dst[count] = strtod(p, &end);
        count++;
        p = end;
        if (*p == ',') {
            p++;
        }
    }
    return count;
}

/* Calls the plain function of a reference row; returns the propagate export or NULL. */
static fn64 plain_call(const char *name, const double *x, double *plain, int *ok)
{
    *ok = 0;
    if (strcmp(name, "hazen_williams_resistance") == 0) {
        *ok = rm_fluidnetwork_hazen_williams_resistance(x[0], x[1], x[2], plain, NULL) == 0;
        return rm_fluidnetwork_hazen_williams_resistance_propagate;
    }
    if (strcmp(name, "hazen_williams_loss") == 0) {
        *ok = rm_fluidnetwork_hazen_williams_loss(x[0], x[1], x[2], x[3], (double(*)[2])plain, NULL) == 0;
        return rm_fluidnetwork_hazen_williams_loss_propagate;
    }
    if (strcmp(name, "manning_loss") == 0) {
        *ok = rm_fluidnetwork_manning_loss(x[0], x[1], x[2], x[3], (double(*)[2])plain, NULL) == 0;
        return rm_fluidnetwork_manning_loss_propagate;
    }
    if (strcmp(name, "emitter_flow") == 0) {
        *ok = rm_fluidnetwork_emitter_flow(x[0], x[1], x[2], (double(*)[2])plain, NULL) == 0;
        return rm_fluidnetwork_emitter_flow_propagate;
    }
    return NULL;
}

/* Replays one row with exact inputs. */
static int replay_row(const char *name, int k, const double *x, int n, const double *want, int m)
{
    const double sd[8] = {0};
    double v[2] = {0};
    double u[2] = {0};
    double g[16] = {0};
    double plain[2] = {0};
    int32_t note[2] = {0};
    int ok = 0;
    int kk;
    fn64 fp = plain_call(name, x, plain, &ok);
    if (fp == NULL) {
        return 0;
    }
    check(ok, "plain call");
    check(k >= 0 && k < 2 && n <= 8 && m <= n, "row shape");
    if (k < 0 || k > 1 || n > 8 || m > n) {
        return 1;
    }
    check(fp(x, sd, NULL, v, u, note, g, NULL) == 0, "propagate status");
    check(v[k] == plain[k] && signbit(v[k]) == signbit(plain[k]), "value bits equal plain");
    check(u[k] == 0.0, "exact inputs give zero std_dev");
    for (kk = 0; kk < m; kk++) {
        int idx = (k * n) + kk;
        if (idx >= 0 && idx < 16) {
            check(close_to(g[idx], want[kk], 1e-9), "gradient agrees with reference");
        }
    }
    return 1;
}

/* Replays the rows of the reference file for the functions that it holds. */
static void replay(const char *path)
{
    FILE *f = fopen(path, "r");
    char line[4096];
    int rows = 0;
    check(f != NULL, "open reference file");
    if (f == NULL) {
        return;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        char *tab1 = line[0] == '#' ? NULL : strchr(line, '\t');
        char *tab2 = tab1 ? strchr(tab1 + 1, '\t') : NULL;
        char *tab3 = tab2 ? strchr(tab2 + 1, '\t') : NULL;
        if (tab3 != NULL) {
            double x[8] = {0};
            double want[8] = {0};
            *tab1 = '\0';
            *tab2 = '\0';
            *tab3 = '\0';
            rows += replay_row(line, (int)strtol(tab1 + 1, NULL, 10), x, parse_list(tab2 + 1, x, 8),
                               want, parse_list(tab3 + 1, want, 8));
        }
    }
    (void)fclose(f);
    check(rows > 0, "replayed rows");
}

static void linked_and_exact(void)
{
    const double x[3] = {0.05, 0.2, 1e-6};
    const double sd[3] = {5e-4, 2e-3, 1e-8};
    const double r[9] = {1, 0.3, -0.2, 0.3, 1, 0.5, -0.2, 0.5, 1};
    const double id[9] = {1, 0, 0, 0, 1, 0, 0, 0, 1};
    const double zero[3] = {0, 0, 0};
    double v = 0.0;
    double u = 0.0;
    double g[3] = {0};
    double v2 = 0.0;
    double u2 = 0.0;
    double g2[3] = {0};
    double u3 = 0.0;
    double var = 0.0;
    int32_t n = 0;
    int32_t n2 = 0;
    int i;
    int j;
    check(rm_fluidnetwork_reynolds_propagate(x, sd, r, &v, &u, &n, g, NULL) == 0, "linked");
    for (i = 0; i < 3; i++) {
        for (j = 0; j < 3; j++) {
            var += g[i] * g[j] * sd[i] * sd[j] * r[i * 3 + j];
        }
    }
    check(close_to(u * u, var, 1e-12), "variance is the double sum");
    check(rm_fluidnetwork_reynolds_propagate(x, sd, id, &v2, &u2, &n2, g2, NULL) == 0, "identity");
    check(rm_fluidnetwork_reynolds_propagate(x, sd, NULL, &v, &u3, &n, g, NULL) == 0, "null corr");
    check(u3 == u2, "NULL corr agrees with identity");
    check(rm_fluidnetwork_reynolds_propagate(x, zero, r, &v, &u, &n, g, NULL) == 0, "exact");
    check(u == 0.0 && g[0] != 0.0 && g[1] != 0.0, "exact inputs: zero std_dev, full gradient");
    check(rm_fluidnetwork_reynolds_propagate(x, sd, r, &v2, &u2, &n2, NULL, NULL) == 0, "null grad");
    check(u2 > 0.0 && n2 == 0, "NULL out_grad leaves other results unchanged");
}

static void near_limit(void)
{
    const double x[3] = {100.0, 0.1, 120.0};
    const double sd[3] = {0.0, 0.06, 0.0};
    double v = 0.0;
    double u = 0.0;
    double g[3] = {0};
    int32_t note = -1;
    check(rm_fluidnetwork_hazen_williams_resistance_propagate(x, sd, NULL, &v, &u, &note, g, NULL) == 0,
          "near limit status");
    check(note == 1 + 256 * 2, "near_limit names input 2");
    check(isfinite(v) && isfinite(u), "complete result");
}

static void errors(void)
{
    const double x[3] = {100.0, 0.1, 120.0};
    double bad[3] = {0.0, -1.0, 0.0};
    double v = 7.0;
    double u = 8.0;
    double g[3] = {9.0, 9.0, 9.0};
    int32_t note = 77;
    RmFluidnetworkErrorDetail d;
    int32_t code;
    memset(&d, 0, sizeof d);
    code = rm_fluidnetwork_hazen_williams_resistance_propagate(x, bad, NULL, &v, &u, &note, g, &d);
    check((code & 255) == 1 && strcmp(d.field, "std_dev") == 0, "negative std_dev named");
    check(v == 7.0 && u == 8.0 && note == 77 && g[0] == 9.0 && g[2] == 9.0, "outputs kept (negative)");
    bad[1] = INFINITY;
    code = rm_fluidnetwork_hazen_williams_resistance_propagate(x, bad, NULL, &v, &u, &note, g, &d);
    check((code & 255) == 1 && strcmp(d.field, "std_dev") == 0, "infinite std_dev named");
    bad[1] = NAN;
    code = rm_fluidnetwork_hazen_williams_resistance_propagate(x, bad, NULL, &v, &u, &note, g, &d);
    check((code & 255) == 1 && strcmp(d.field, "std_dev") == 0, "NaN std_dev named");
    bad[1] = 0.0;
    {
        const double out_of_range[3] = {100.0, -0.1, 120.0};
        code = rm_fluidnetwork_hazen_williams_resistance_propagate(out_of_range, bad, NULL, &v, &u, &note, g, &d);
        check((code & 255) == 1, "out-of-range nominal");
        check(v == 7.0 && u == 8.0 && note == 77 && g[1] == 9.0, "outputs kept (range)");
    }
    code = rm_fluidnetwork_hazen_williams_resistance_propagate(x, bad, NULL, &v, &u, NULL, g, &d);
    check((code & 255) == 6 && strcmp(d.field, "out_note") == 0, "null pointer");
    check(v == 7.0 && u == 8.0 && g[0] == 9.0, "outputs kept (null)");
    {
        /* A jump with no available output: the time reaches the travel time. */
        const double lag[5] = {1.0, 0.5, 1e-5, 100.0, 100.0};
        const double lsd[5] = {0.0, 0.0, 0.0, 0.0, 1.0};
        double lg[5] = {9, 9, 9, 9, 9};
        code = rm_fluidnetwork_pipe_step_outlet_lag_propagate(lag, lsd, NULL, &v, &u, &note, lg, &d);
        check((code & 255) == 4, "jump leaves no output");
        check(v == 7.0 && u == 8.0 && note == 77 && lg[0] == 9.0, "outputs kept (jump)");
    }
}

static void export_table(void)
{
    /* Every export is linked: take the address of each one. */
    void (*const all[])(void) = {
        (void (*)(void))rm_fluidnetwork_reynolds_propagate, (void (*)(void))rm_fluidnetwork_reynolds_propagate_f32,
        (void (*)(void))rm_fluidnetwork_darcy_friction_factor_propagate,
        (void (*)(void))rm_fluidnetwork_colebrook_friction_factor_propagate,
        (void (*)(void))rm_fluidnetwork_churchill_friction_factor_propagate,
        (void (*)(void))rm_fluidnetwork_haaland_friction_factor_propagate,
        (void (*)(void))rm_fluidnetwork_darcy_weisbach_loss_propagate,
        (void (*)(void))rm_fluidnetwork_emitter_flow_propagate,
        (void (*)(void))rm_fluidnetwork_pressure_demand_propagate,
        (void (*)(void))rm_fluidnetwork_hazen_williams_resistance_propagate,
        (void (*)(void))rm_fluidnetwork_hazen_williams_loss_propagate,
        (void (*)(void))rm_fluidnetwork_manning_loss_propagate, (void (*)(void))rm_fluidnetwork_minor_loss_propagate,
        (void (*)(void))rm_fluidnetwork_pump_curve_one_point_propagate,
        (void (*)(void))rm_fluidnetwork_bulk_decay_propagate,
        (void (*)(void))rm_fluidnetwork_wall_rate_first_order_propagate,
        (void (*)(void))rm_fluidnetwork_pipe_travel_time_propagate,
        (void (*)(void))rm_fluidnetwork_pipe_step_outlet_lag_propagate,
        (void (*)(void))rm_fluidnetwork_tank_cmix_step_propagate,
        (void (*)(void))rm_fluidnetwork_hazen_williams_loss_rhw_propagate,
        (void (*)(void))rm_fluidnetwork_darcy_weisbach_loss_cw_propagate,
        (void (*)(void))rm_fluidnetwork_darcy_weisbach_loss_cw_propagate_f32,
        (void (*)(void))rm_fluidnetwork_emitter_flow_propagate_f32,
    };
    size_t i;
    for (i = 0; i < sizeof all / sizeof all[0]; i++) {
        check(all[i] != NULL, "export present");
    }
}

static void f32_form(void)
{
    const float x[3] = {0.05f, 0.2f, 1e-6f};
    const float sd[3] = {5e-4f, 2e-3f, 1e-8f};
    float v = 0.0f;
    float u = 0.0f;
    float g[3] = {0};
    int32_t note = -1;
    check(rm_fluidnetwork_reynolds_propagate_f32(x, sd, NULL, &v, &u, &note, g, NULL) == 0, "f32");
    check(u > 0.0f && note == 0, "f32 result");
}

static double serial_result;

static void *worker(void *arg)
{
    const double x[3] = {0.001, 0.5, 25.0};
    const double sd[3] = {1e-5, 0.01, 1.0};
    double *out = arg;
    double v[2] = {0};
    double u[2] = {0};
    double g[6] = {0};
    int32_t note[2] = {0};
    int i;
    for (i = 0; i < 2000; i++) {
        if (rm_fluidnetwork_emitter_flow_propagate(x, sd, NULL, v, u, note, g, NULL) != 0) {
            *out = -1.0;
            return NULL;
        }
    }
    *out = u[0];
    return NULL;
}

static void concurrent(void)
{
    pthread_t t[4];
    double r[4];
    int i;
    worker(&serial_result);
    for (i = 0; i < 4; i++) {
        check(pthread_create(&t[i], NULL, worker, &r[i]) == 0, "thread start");
    }
    for (i = 0; i < 4; i++) {
        (void)pthread_join(t[i], NULL);
        check(r[i] == serial_result && r[i] > 0.0, "concurrent equals serial");
    }
}

int main(int argc, char **argv)
{
    if (argc > 1) {
        replay(argv[1]);
    }
    export_table();
    linked_and_exact();
    near_limit();
    errors();
    f32_form();
    concurrent();
    if (!failed) {
        printf("propagate ok\n");
    }
    return failed;
}
