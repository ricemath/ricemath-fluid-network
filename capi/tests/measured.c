/* C99 checks of the measured _u and _f32_u calls: reference rows, warnings, errors, threads. */
#include "ricemath_fluid_network_uncertain.h"
#include <math.h>
#include <pthread.h>
#include <stdint.h>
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

static int same_bits(double a, double b)
{
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same_bits_f(float a, float b)
{
    uint32_t x = 0;
    uint32_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static void set_sentinel(rm_measured_out *o)
{
    o->value = 7.5;
    o->std_dev = 8.5;
    o->note = 99;
}

static int is_sentinel(const rm_measured_out *o)
{
    return o->value == 7.5 && o->std_dev == 8.5 && o->note == 99;
}

static int close_to(double a, double b, double rel)
{
    double s = fabs(b) > 1e-300 ? fabs(b) : 1.0;
    return fabs(a - b) <= rel * s || a == b;
}

static rm_measured m(double v, double s)
{
    rm_measured r;
    r.value = v;
    r.std_dev = s;
    return r;
}

static rm_measured_f32 mf(float v, float s)
{
    rm_measured_f32 r;
    r.value = v;
    r.std_dev = s;
    return r;
}

static int code_is(int32_t code, int32_t kind)
{
    return (code % 256) == kind;
}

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

static void set_deviations(double *sd, const double *x, int n)
{
    int i;
    for (i = 1; i < n; i++) {
        sd[i] = 0.01 * fabs(x[i]);
    }
}

static void check_gradient(const double *pg, int k, int n, const double *want, int wn)
{
    int i;
    for (i = 0; i < wn && i < n; i++) {
        int idx = (k * n) + i;
        if (idx >= 0 && idx < 10) {
            check(close_to(pg[idx], want[i], 1e-9), "gradient agrees with reference");
        }
    }
}

/* Replays one reference row through the plain call, the measured call and the propagation call. */
static int replay_row(const char *name, int k, const double *x, int n, const double *want, int wn)
{
    double sd[5] = {0};
    double plain[2] = {0};
    float plainf[2] = {0};
    double pv[2] = {0};
    double pu[2] = {0};
    double pg[10] = {0};
    int32_t pn[2] = {0};
    rm_fluid_network_result2 out;
    rm_fluid_network_result2_f32 outf;
    int32_t st = -1;
    int32_t sp = -1;
    int kk;
    if (k < 0 || k > 1 || n > 5 || n < 3) {
        return 0;
    }
    /* the first input is exact; the others carry one percent deviations */
    set_deviations(sd, x, n);
    if (strcmp(name, "emitter_flow") == 0 && n == 3) {
        check(rm_fluidnetwork_emitter_flow(x[0], x[1], x[2], (double(*)[2])plain, NULL) == 0, "plain emitter");
        st = rm_fluid_network_emitter_flow_u(m(x[0], sd[0]), m(x[1], sd[1]), m(x[2], sd[2]), &out, NULL);
        sp = rm_fluidnetwork_emitter_flow_propagate(x, sd, NULL, pv, pu, pn, pg, NULL);
        check(rm_fluidnetwork_emitter_flow_f32((float)x[0], (float)x[1], (float)x[2], (float(*)[2])plainf, NULL) == 0, "plain f32");
        check(rm_fluid_network_emitter_flow_f32_u(mf((float)x[0], 0.0f), mf((float)x[1], 0.0f), mf((float)x[2], 0.0f), &outf, NULL) == 0, "f32 status");
    } else if (strcmp(name, "hazen_williams_loss") == 0 && n == 4) {
        check(rm_fluidnetwork_hazen_williams_loss(x[0], x[1], x[2], x[3], (double(*)[2])plain, NULL) == 0, "plain hw");
        st = rm_fluid_network_hazen_williams_loss_u(m(x[0], sd[0]), m(x[1], sd[1]), m(x[2], sd[2]), m(x[3], sd[3]), &out, NULL);
        sp = rm_fluidnetwork_hazen_williams_loss_propagate(x, sd, NULL, pv, pu, pn, pg, NULL);
        check(rm_fluidnetwork_hazen_williams_loss_f32((float)x[0], (float)x[1], (float)x[2], (float)x[3], (float(*)[2])plainf, NULL) == 0, "plain f32");
        check(rm_fluid_network_hazen_williams_loss_f32_u(mf((float)x[0], 0.0f), mf((float)x[1], 0.0f), mf((float)x[2], 0.0f), mf((float)x[3], 0.0f), &outf, NULL) == 0, "f32 status");
    } else if (strcmp(name, "manning_loss") == 0 && n == 4) {
        check(rm_fluidnetwork_manning_loss(x[0], x[1], x[2], x[3], (double(*)[2])plain, NULL) == 0, "plain manning");
        st = rm_fluid_network_manning_loss_u(m(x[0], sd[0]), m(x[1], sd[1]), m(x[2], sd[2]), m(x[3], sd[3]), &out, NULL);
        sp = rm_fluidnetwork_manning_loss_propagate(x, sd, NULL, pv, pu, pn, pg, NULL);
        check(rm_fluidnetwork_manning_loss_f32((float)x[0], (float)x[1], (float)x[2], (float)x[3], (float(*)[2])plainf, NULL) == 0, "plain f32");
        check(rm_fluid_network_manning_loss_f32_u(mf((float)x[0], 0.0f), mf((float)x[1], 0.0f), mf((float)x[2], 0.0f), mf((float)x[3], 0.0f), &outf, NULL) == 0, "f32 status");
    } else {
        return 0;
    }
    check(st == 0 && sp == 0, "measured and propagate status");
    check(same_bits(out.first.value, plain[0]) && same_bits(out.second.value, plain[1]), "value bits equal plain");
    check(same_bits(out.first.std_dev, pu[0]) && same_bits(out.second.std_dev, pu[1]), "std_dev equals propagate");
    check(out.first.note == pn[0] && out.second.note == pn[1], "note equals propagate");
    check_gradient(pg, k, n, want, wn);
    check(same_bits_f(outf.first.value, plainf[0]) && same_bits_f(outf.second.value, plainf[1]), "f32 value bits equal plain");
    check(outf.first.std_dev == 0.0f && outf.first.note == 0, "f32 exact inputs give zero std_dev");
    return 1;
}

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

/* One-output call: exact inputs give the plain bits and zero std_dev, in both precisions. */
static void exact_one_output(void)
{
    double plain = 0.0;
    float plainf = 0.0f;
    rm_measured_out o;
    rm_measured_out_f32 of;
    check(rm_fluidnetwork_reynolds(0.05, 0.2, 1e-6, &plain, NULL) == 0, "plain reynolds");
    check(rm_fluid_network_reynolds_u(m(0.05, 0), m(0.2, 0), m(1e-6, 0), &o, NULL) == 0, "measured reynolds");
    check(same_bits(o.value, plain) && o.std_dev == 0.0 && o.note == 0, "reynolds exact");
    check(rm_fluidnetwork_reynolds_f32(0.05f, 0.2f, 1e-6f, &plainf, NULL) == 0, "plain reynolds f32");
    check(rm_fluid_network_reynolds_f32_u(mf(0.05f, 0), mf(0.2f, 0), mf(1e-6f, 0), &of, NULL) == 0, "measured reynolds f32");
    check(same_bits_f(of.value, plainf) && of.std_dev == 0.0f && of.note == 0, "reynolds f32 exact");
    check(rm_fluid_network_reynolds_u(m(0.05, 0.0005), m(0.2, 0.002), m(1e-6, 1e-8), &o, NULL) == 0, "reynolds with deviations");
    check(o.std_dev > 0.0 && same_bits(o.value, plain), "deviation positive, nominal unchanged");
}

/* Warnings and partial jumps: status 0, notes, NaN only on the affected output. */
static void warnings(void)
{
    rm_fluid_network_result2 r;
    rm_fluid_network_result2_f32 rf;
    check(rm_fluid_network_manning_loss_u(m(0.07, 0), m(120, 0), m(0.35, 0.2), m(0.013, 0), &r, NULL) == 0, "near limit status");
    check((r.first.note % 256) == RM_FLUID_NETWORK_NOTE_NEAR_LIMIT && r.first.note / 256 == 3, "near_limit names diameter");
    check(strcmp(rm_fluid_network_note_text(r.first.note), "near_limit") == 0, "note text");
    check(rm_fluid_network_hazen_williams_loss_u(m(0.0, 0.01), m(10, 0), m(0.1, 0), m(100, 0), &r, NULL) == 0, "partial jump status");
    check((r.first.note % 256) == RM_FLUID_NETWORK_NOTE_NEAR_LIMIT && !isnan(r.first.value) && !isnan(r.first.std_dev), "first output stays available");
    check((r.second.note % 256) == RM_FLUID_NETWORK_NOTE_UNAVAILABLE && isnan(r.second.value) && isnan(r.second.std_dev), "second output unavailable");
    check(rm_fluid_network_emitter_flow_f32_u(mf(0.002f, 0), mf(1.0f, 0), mf(0.5f, 1.0f), &rf, NULL) == 0, "emitter corner f32");
    check((rf.first.note % 256) == RM_FLUID_NETWORK_NOTE_NEAR_LIMIT && (rf.second.note % 256) == RM_FLUID_NETWORK_NOTE_UNAVAILABLE && isnan(rf.second.value), "emitter f32 notes");
}

/* Errors: the cause is named and the output memory is unchanged. */
static void errors(void)
{
    rm_measured_out o;
    rm_measured_out_f32 of;
    rm_fluid_network_result2 r;
    RmFluidnetworkErrorDetail d;
    double bad[3];
    int i;
    bad[0] = -1.0;
    bad[1] = INFINITY;
    bad[2] = NAN;
    set_sentinel(&o);
    for (i = 0; i < 3; i++) {
        memset(&d, 0, sizeof d);
        check(code_is(rm_fluid_network_reynolds_u(m(0.05, bad[i]), m(0.2, 0), m(1e-6, 0), &o, &d), RM_FLUIDNETWORK_INVALID_INPUT), "bad std_dev status");
        check(strcmp(d.field, "std_dev") == 0, "bad std_dev named");
        check(is_sentinel(&o), "output unchanged after bad std_dev");
    }
    memset(&d, 0, sizeof d);
    check(code_is(rm_fluid_network_reynolds_u(m(0.05, 0), m(-0.2, 0), m(1e-6, 0), &o, &d), RM_FLUIDNETWORK_INVALID_INPUT), "invalid nominal status");
    check(strcmp(d.field, "diameter") == 0 && d.code / 256 == 2, "invalid nominal named with its position");
    check(is_sentinel(&o), "output unchanged after invalid nominal");
    memset(&d, 0, sizeof d);
    check(code_is(rm_fluid_network_reynolds_f32_u(mf(0.05f, 0), mf(0.2f, 0), mf(1e-6f, -1.0f), &of, &d), RM_FLUIDNETWORK_INVALID_INPUT), "f32 bad std_dev");
    check(strcmp(d.field, "std_dev") == 0, "f32 std_dev named");
    memset(&d, 0, sizeof d);
    check(code_is(rm_fluid_network_reynolds_u(m(0.05, 0), m(0.2, 0), m(1e-6, 0), NULL, &d), RM_FLUIDNETWORK_NULL_POINTER), "NULL out status");
    check(strcmp(d.field, "out") == 0, "NULL out named");
    check(code_is(rm_fluid_network_reynolds_u(m(0.05, 0), m(0.2, 0), m(1e-6, 0), NULL, NULL), RM_FLUIDNETWORK_NULL_POINTER), "NULL out and NULL detail");
    set_sentinel(&r.first);
    set_sentinel(&r.second);
    memset(&d, 0, sizeof d);
    /* a jump of the only output leaves no available output */
    check(code_is(rm_fluid_network_pipe_step_outlet_lag_u(m(1, 0), m(0.5, 0), m(1e-5, 0), m(100, 0), m(100, 1), &o, &d), RM_FLUIDNETWORK_NO_VALUE), "jump of only output");
    check(is_sentinel(&o), "output unchanged after jump");
    check(code_is(rm_fluid_network_manning_loss_u(m(0.07, 0), m(120, 0), m(0.35, 0), m(-0.013, 0), &r, &d), RM_FLUIDNETWORK_INVALID_INPUT), "manning invalid n");
    check(is_sentinel(&r.first) && is_sentinel(&r.second), "result unchanged after error");
}

/* Calls with known outcomes, to compare each thread with the serial baseline. */
typedef struct {
    double value[4];
    double std_dev[4];
    int32_t note[4];
    int32_t status[4];
    char field[32];
} Baseline;

static void run_cases(Baseline *b)
{
    rm_measured_out o;
    rm_fluid_network_result2 r;
    RmFluidnetworkErrorDetail d;
    memset(&d, 0, sizeof d);
    b->status[0] = rm_fluid_network_reynolds_u(m(0.05, 5e-4), m(0.2, 2e-3), m(1e-6, 1e-8), &o, &d);
    b->value[0] = o.value;
    b->std_dev[0] = o.std_dev;
    b->note[0] = o.note;
    b->status[1] = rm_fluid_network_manning_loss_u(m(0.07, 0), m(120, 0), m(0.35, 0.2), m(0.013, 0), &r, &d);
    b->value[1] = r.first.value;
    b->std_dev[1] = r.first.std_dev;
    b->note[1] = r.first.note;
    b->status[2] = rm_fluid_network_hazen_williams_loss_u(m(0.0, 0.01), m(10, 0), m(0.1, 0), m(100, 0), &r, &d);
    b->value[2] = r.second.value;
    b->std_dev[2] = r.second.std_dev;
    b->note[2] = r.second.note;
    memset(&d, 0, sizeof d);
    b->status[3] = rm_fluid_network_reynolds_u(m(0.05, -1), m(0.2, 0), m(1e-6, 0), &o, &d);
    memcpy(b->field, d.field, sizeof b->field);
}

static int same_number(double a, double b)
{
    return same_bits(a, b) || (isnan(a) && isnan(b));
}

static int same_baseline(const Baseline *a, const Baseline *b)
{
    int i;
    for (i = 0; i < 4; i++) {
        if (a->status[i] != b->status[i] || a->note[i] != b->note[i]) {
            return 0;
        }
        if (i < 3 && (!same_number(a->value[i], b->value[i]) || !same_number(a->std_dev[i], b->std_dev[i]))) {
            return 0;
        }
    }
    return memcmp(a->field, b->field, sizeof a->field) == 0;
}

static Baseline serial;

static void *worker(void *arg)
{
    int *ok = (int *)arg;
    int i;
    *ok = 1;
    for (i = 0; i < 2000; i++) {
        Baseline b;
        memset(&b, 0, sizeof b);
        run_cases(&b);
        if (!same_baseline(&b, &serial)) {
            *ok = 0;
        }
    }
    return NULL;
}

static void threads(void)
{
    pthread_t t[4];
    int ok[4] = {0, 0, 0, 0};
    int i;
    memset(&serial, 0, sizeof serial);
    run_cases(&serial);
    check(serial.status[0] == 0 && serial.status[3] != 0 && strcmp(serial.field, "std_dev") == 0, "serial baseline");
    for (i = 0; i < 4; i++) {
        check(pthread_create(&t[i], NULL, worker, &ok[i]) == 0, "thread start");
    }
    for (i = 0; i < 4; i++) {
        (void)pthread_join(t[i], NULL);
        check(ok[i] == 1, "thread equals serial baseline");
    }
}

int main(int argc, char **argv)
{
    exact_one_output();
    warnings();
    errors();
    threads();
    if (argc > 1) {
        replay(argv[1]);
    }
    if (!failed) {
        printf("measured ok\n");
    }
    return failed;
}
