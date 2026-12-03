/* C99 ABI and caller-owned error contract smoke checks. */
#include "ricemath_fluidnetwork.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;

static void check(int pass, const char *name)
{
    ++checks;
    if (!pass) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define SIZE(type, bytes) CHECK(sizeof(type) == (bytes))
#define OFFSET(type, member, bytes) CHECK(offsetof(type, member) == (bytes))

/* Given generated rows, load arguments and reference bounds without copying fixtures. */
static int fixture(const char *file, const char *function, size_t skip,
                   double args[64], double *expected, double *bound)
{
    FILE *stream = fopen(file, "r");
    char line[8192], name[80], values[4096], error[80];
    double scale, factor;
    int found = 0;
    CHECK(stream != NULL);
    if (stream == NULL) { return 0; }
    while (fgets(line, sizeof(line), stream) != NULL) {
        if (sscanf(line, "%79s %4095s %79s %lf %lf %lf", name, values, error,
                   expected, &scale, &factor) == 6 && strcmp(name, function) == 0 &&
            strcmp(error, "-") == 0) {
            const char *cursor = values;
            size_t index = 0;
            do {
                double value = 0;
                if (sscanf(cursor, "%lf", &value) != 1) { break; }
                if (index >= skip && index - skip < 64) { args[index - skip] = value; }
                ++index;
                cursor = strchr(cursor, ',');
                if (cursor != NULL) { ++cursor; }
            } while (cursor != NULL);
            *bound = factor * scale;
            found = 1;
            break;
        }
    }
    CHECK(fclose(stream) == 0);
    CHECK(found);
    return found;
}

static void detail_check(const RmFluidnetworkErrorDetail *detail, int32_t code,
                         const char *field, const char *reason, uint32_t set)
{
    CHECK(detail->code == code);
    CHECK(strcmp(detail->field, field) == 0);
    CHECK(strcmp(detail->reason, reason) == 0);
    CHECK(detail->set == set);
    CHECK(detail->expected == 0 && detail->expected_value == 0 && detail->found_value == 0);
    CHECK(detail->found == 0);
    CHECK(detail->index == 0);
}

static void layouts(void)
{
    SIZE(RmFluidnetworkErrorDetail, 208);
    OFFSET(RmFluidnetworkErrorDetail, code, 0); OFFSET(RmFluidnetworkErrorDetail, set, 4);
    OFFSET(RmFluidnetworkErrorDetail, expected, 8); OFFSET(RmFluidnetworkErrorDetail, found, 16);
    OFFSET(RmFluidnetworkErrorDetail, index, 24); OFFSET(RmFluidnetworkErrorDetail, expected_value, 32);
    OFFSET(RmFluidnetworkErrorDetail, found_value, 40); OFFSET(RmFluidnetworkErrorDetail, field, 48);
    OFFSET(RmFluidnetworkErrorDetail, reason, 80);
    SIZE(RmInpCounts, 4 * sizeof(size_t));
    OFFSET(RmInpCounts, junctions, 0); OFFSET(RmInpCounts, reservoirs, sizeof(size_t));
    OFFSET(RmInpCounts, tanks, 2 * sizeof(size_t)); OFFSET(RmInpCounts, pipes, 3 * sizeof(size_t));
    SIZE(RmInpOptions, 8); OFFSET(RmInpOptions, units, 0); OFFSET(RmInpOptions, headloss, 4);
}

#define CAT_(a, b) a##b
#define CAT(a, b) CAT_(a, b)
#define FN(name, suffix) CAT(rm_fluidnetwork_##name, suffix)
#define LAYOUT_PAIR(type) SIZE(type, 2 * sizeof(size_t)); \
    OFFSET(type, data, 0); OFFSET(type, len, sizeof(size_t))
#define LOAD(name, file, skip) do { \
    if (!fixture(file, #name, skip, args, &expected, &bound)) { return; } \
    for (size_t i = 0; i < 64; ++i) { a[i] = (T)args[i]; } \
} while (0)
#define OK(call, value) do { \
    memset(&detail, 0x5a, sizeof(detail)); \
    CHECK((call) == 0); \
    CHECK(isfinite((double)(value)) && fabs((double)(value) - expected) <= bound * epsilon + tiny); \
    CHECK(memcmp(&detail, &zero, sizeof(detail)) == 0); \
} while (0)
#define ERROR(call, code, field, reason) do { \
    memset(&detail, 0x5a, sizeof(detail)); \
    CHECK((call) == (code)); \
    detail_check(&detail, code, field, reason, 0); \
} while (0)
#define DEFINE_TESTS(T, S, Q, FILE, DATA, EPSILON, TINY) \
static void CAT(curves,Q)(void); \
static void CAT(loss, Q)(size_t index, T q, T *out, void *ctx) \
{ (void)index; (void)ctx; out[0] = q; out[1] = 1; } \
static void CAT(layouts, Q)(void) \
{ \
    const size_t w = sizeof(size_t), t = sizeof(T); \
    LAYOUT_PAIR(CAT(RmSlice, S)); LAYOUT_PAIR(CAT(RmSlice_RmJunction_, Q)); \
    LAYOUT_PAIR(CAT(RmSlice_RmFixedHead_, Q)); LAYOUT_PAIR(CAT(RmSlice_RmTank_, Q)); \
    LAYOUT_PAIR(CAT(RmSlice_RmPipe_, Q)); \
    SIZE(CAT(RmJunction, S), 2*t); OFFSET(CAT(RmJunction, S), elevation, 0); OFFSET(CAT(RmJunction, S), demand, t); \
    SIZE(CAT(RmFixedHead, S), t); OFFSET(CAT(RmFixedHead, S), head, 0); \
    SIZE(CAT(RmTank, S), 5*t); OFFSET(CAT(RmTank, S), elevation, 0); OFFSET(CAT(RmTank, S), init_level, t); \
    OFFSET(CAT(RmTank, S), min_level, 2*t); OFFSET(CAT(RmTank, S), max_level, 3*t); OFFSET(CAT(RmTank, S), diameter, 4*t); \
    SIZE(CAT(RmPipe, S), ((2*w+4*t+4+w-1)/w)*w); \
    OFFSET(CAT(RmPipe, S), start, 0); OFFSET(CAT(RmPipe, S), end, w); OFFSET(CAT(RmPipe, S), length, 2*w); \
    OFFSET(CAT(RmPipe, S), diameter, 2*w+t); OFFSET(CAT(RmPipe, S), roughness, 2*w+2*t); \
    OFFSET(CAT(RmPipe, S), minor_loss, 2*w+3*t); OFFSET(CAT(RmPipe, S), open, 2*w+4*t); \
    SIZE(CAT(RmOptions, S), 2*w); OFFSET(CAT(RmOptions, S), tolerance, 0); OFFSET(CAT(RmOptions, S), max_iterations, w); \
    SIZE(CAT(RmStats, S), 2*w); OFFSET(CAT(RmStats, S), iterations, 0); OFFSET(CAT(RmStats, S), change, w); \
    SIZE(CAT(RmLaw, S), 2*t); OFFSET(CAT(RmLaw, S), kind, 0); OFFSET(CAT(RmLaw, S), viscosity, t); \
    SIZE(CAT(RmNetwork, S), 8*w); OFFSET(CAT(RmNetwork, S), junctions, 0); OFFSET(CAT(RmNetwork, S), fixed, 2*w); \
    OFFSET(CAT(RmNetwork, S), pipes, 4*w); OFFSET(CAT(RmNetwork, S), scratch, 6*w); \
    SIZE(CAT(RmInpTables, S), 18*w); OFFSET(CAT(RmInpTables, S), junction_ids, 0); OFFSET(CAT(RmInpTables, S), junctions, 2*w); \
    OFFSET(CAT(RmInpTables, S), reservoir_ids, 4*w); OFFSET(CAT(RmInpTables, S), reservoirs, 6*w); \
    OFFSET(CAT(RmInpTables, S), tank_ids, 8*w); OFFSET(CAT(RmInpTables, S), tanks, 10*w); \
    OFFSET(CAT(RmInpTables, S), pipe_ids, 12*w); OFFSET(CAT(RmInpTables, S), pipes, 14*w); OFFSET(CAT(RmInpTables, S), scratch, 16*w); \
    SIZE(CAT(RmEpsBuffers, S), 4*w); OFFSET(CAT(RmEpsBuffers, S), work, 0); OFFSET(CAT(RmEpsBuffers, S), scratch, 2*w); \
    SIZE(CAT(RmEpsResults, S), 6*w); OFFSET(CAT(RmEpsResults, S), heads, 0); \
    OFFSET(CAT(RmEpsResults, S), flows, 2*w); OFFSET(CAT(RmEpsResults, S), levels, 4*w); \
    SIZE(CAT(RmEpsModel, S), 11*w+4*t); OFFSET(CAT(RmEpsModel, S), junctions, 0); \
    OFFSET(CAT(RmEpsModel, S), reservoirs, 2*w); OFFSET(CAT(RmEpsModel, S), tanks, 4*w); OFFSET(CAT(RmEpsModel, S), pipes, 6*w); \
    OFFSET(CAT(RmEpsModel, S), law, 8*w); OFFSET(CAT(RmEpsModel, S), pattern, 8*w+2*t); \
    OFFSET(CAT(RmEpsModel, S), pattern_step, 10*w+2*t); OFFSET(CAT(RmEpsModel, S), hydraulic_step, 10*w+3*t); \
    OFFSET(CAT(RmEpsModel, S), steps, 10*w+4*t); \
} \
static void CAT(scalars, Q)(void) \
{ \
    double args[64] = {0}, expected = 0, bound = 0; T a[64] = {0}, out = 99, pair[2] = {99,99}, triple[3] = {99,99,99}; \
    const double epsilon = EPSILON, tiny = TINY; \
    RmFluidnetworkErrorDetail detail, zero = {0}; \
    LOAD(emitter_flow, FILE, 1); OK(FN(emitter_flow, S)(a[0],a[1],a[2],&pair,&detail), pair[0]); \
    LOAD(pressure_demand, FILE, 1); OK(FN(pressure_demand, S)(a[0],a[1],a[2],a[3],a[4],&pair,&detail), pair[0]); \
    LOAD(reynolds, FILE, 0); OK(FN(reynolds, S)(a[0],a[1],a[2],&out,&detail), out); \
    LOAD(darcy_friction_factor, FILE, 0); OK(FN(darcy_friction_factor, S)(a[0],a[1],&out,&detail), out); \
    LOAD(darcy_weisbach_loss, FILE, 1); OK(FN(darcy_weisbach_loss, S)(a[0],a[1],a[2],a[3],a[4],&pair,&detail), pair[0]); \
    LOAD(colebrook_friction_factor, "tests/data/colebrook" DATA ".tsv", 1); OK(FN(colebrook_friction_factor, S)(a[0],a[1],&pair,&detail), pair[0]); \
    LOAD(churchill_friction_factor, "tests/data/friction_explicit" DATA ".tsv", 0); OK(FN(churchill_friction_factor, S)(a[0],a[1],&out,&detail), out); \
    LOAD(haaland_friction_factor, "tests/data/friction_explicit" DATA ".tsv", 0); OK(FN(haaland_friction_factor, S)(a[0],a[1],&out,&detail), out); \
    LOAD(hazen_williams_resistance, FILE, 0); OK(FN(hazen_williams_resistance, S)(a[0],a[1],a[2],&out,&detail), out); \
    LOAD(hazen_williams_loss, FILE, 1); OK(FN(hazen_williams_loss, S)(a[0],a[1],a[2],a[3],&pair,&detail), pair[0]); \
    CHECK(pair[0] == (T)expected); \
    LOAD(manning_loss, FILE, 1); OK(FN(manning_loss, S)(a[0],a[1],a[2],a[3],&pair,&detail), pair[0]); \
    LOAD(minor_loss, FILE, 1); OK(FN(minor_loss, S)(a[0],a[1],a[2],&pair,&detail), pair[0]); \
    LOAD(pump_curve_one_point, FILE, 1); OK(FN(pump_curve_one_point, S)(a[0],a[1],&triple,&detail), triple[0]); \
    LOAD(pump_curve_three_points, FILE, 1); \
    { const T points[3][2] = {{a[0],a[1]},{a[2],a[3]},{a[4],a[5]}}; OK(FN(pump_curve_three_points, S)(&points,&triple,&detail),triple[0]); } \
    LOAD(pump_gain, FILE, 1); \
    { const T curve[3] = {a[0],a[1],a[2]}; OK(FN(pump_gain, S)(&curve,a[3],a[4],&pair,&detail),pair[0]); } \
    LOAD(pump_flow_at_head, "tests/data/pump_inverse" DATA ".tsv", 1); \
    { const T curve[3] = {a[0],a[1],a[2]}; OK(FN(pump_flow_at_head, S)(&curve,a[3],a[4],&pair,&detail),pair[0]); } \
    LOAD(pipe_loss, FILE, 1); \
    { const CAT(RmPipe,S) pipe = {0,1,a[3],a[4],a[5],a[6],1}; const CAT(RmLaw,S) law = {(int32_t)a[0],a[1]}; \
      OK(FN(pipe_loss, S)(law,&pipe,a[2],&pair,&detail),pair[0]); } \
    LOAD(tank_area, FILE, 0); \
    { const CAT(RmTank,S) tank = {a[0],a[1],a[2],a[3],a[4]}; OK(FN(tank_area, S)(&tank,&out,&detail),out); } \
    LOAD(tank_volume, FILE, 0); \
    { const CAT(RmTank,S) tank = {a[0],a[1],a[2],a[3],a[4]}; OK(FN(tank_volume, S)(&tank,a[5],&out,&detail),out); } \
    LOAD(tank_step, FILE, 0); \
    { const CAT(RmTank,S) tank = {a[0],a[1],a[2],a[3],a[4]}; OK(FN(tank_step, S)(&tank,a[5],a[6],a[7],&out,&detail),out); } \
    LOAD(tank_fill_time, "tests/data/tank_time" DATA ".tsv", 0); \
    { const CAT(RmTank,S) tank = {a[0],a[1],a[2],a[3],a[4]}; OK(FN(tank_fill_time, S)(&tank,a[5],a[6],&out,&detail),out); } \
    LOAD(pattern_factor, FILE, 0); \
    { const size_t n = (size_t)a[0]; CHECK(n < 61); if (n >= 61) { return; } \
      OK(FN(pattern_factor, S)(a+1,n,a[n+1],a[n+2],&out,&detail),out); CHECK(out == (T)expected); } \
    LOAD(flow_unit_factor, FILE, 0); OK(FN(flow_unit_factor, S)((int32_t)a[0],&out,&detail),out); \
    CAT(curves,Q)(); \
    out = 99; pair[0] = 99; pair[1] = 99; \
    ERROR(FN(emitter_flow, S)(-1,1,1,&pair,&detail),257,"coefficient","must be finite and not less than 0"); \
    CHECK(pair[0] == 99 && pair[1] == 99); \
    ERROR(FN(reynolds, S)(0,0,1,&out,&detail),513,"diameter","must be finite and greater than 0"); \
    ERROR(FN(hazen_williams_loss, S)(0,-1,1,1,&pair,&detail),513,"length","must be finite and not less than 0"); \
    ERROR(FN(manning_loss, S)(0,1,0,1,&pair,&detail),769,"diameter","must be finite and greater than 0"); \
    ERROR(FN(minor_loss, S)(0,1,-1,&pair,&detail),769,"k","must be finite and not less than 0"); \
    ERROR(FN(pump_curve_one_point, S)(-1,1,&triple,&detail),257,"flow","must be finite and greater than 0"); \
    { const CAT(RmTank,S) tank = {0,0,0,1,0}; ERROR(FN(tank_area, S)(&tank,&out,&detail),257,"diameter","must be finite and greater than 0"); } \
    { const CAT(RmPipe,S) pipe = {0,1,1,1,1,0,1}; const CAT(RmLaw,S) law = {9,0}; \
      ERROR(FN(pipe_loss, S)(law,&pipe,0,&pair,&detail),257,"law","unknown law code"); } \
    ERROR(FN(flow_unit_factor, S)(-1,&out,&detail),257,"units","unknown flow unit code"); \
    ERROR(FN(emitter_flow, S)(-1,1,1,NULL,&detail),1030,"out","the pointer is null"); \
    CHECK(pair[0] == 99 && pair[1] == 99 && out == 99); \
    CHECK(FN(emitter_flow, S)(-1,1,1,&pair,NULL) == 257); \
    CHECK(FN(emitter_flow, S)(1,1,0,&pair,NULL) == 0); CHECK(pair[0] == 0); \
} \
static void CAT(curves,Q)(void) \
{ \
    double args[64] = {0}, expected = 0, bound = 0; T a[64] = {0}, out = 99; \
    const double epsilon = EPSILON, tiny = TINY; RmFluidnetworkErrorDetail detail, zero = {0}; \
    LOAD(curve_tank_volume, "tests/data/tank_curve" DATA ".tsv", 0); \
    { T curve[16][2] = {{0}}; const size_t n = (size_t)a[0]; CHECK(n <= 16); if (n > 16) { return; } \
      for (size_t i = 0; i < n; ++i) { curve[i][0]=a[1+2*i]; curve[i][1]=a[2+2*i]; } \
      OK(FN(curve_tank_volume, S)((const T (*)[2])curve,n,a[1+2*n],&out,&detail),out); } \
    LOAD(curve_tank_level, "tests/data/tank_curve" DATA ".tsv", 0); \
    { T curve[16][2] = {{0}}; const size_t n = (size_t)a[0]; CHECK(n <= 16); if (n > 16) { return; } \
      for (size_t i = 0; i < n; ++i) { curve[i][0]=a[1+2*i]; curve[i][1]=a[2+2*i]; } \
      OK(FN(curve_tank_level, S)((const T (*)[2])curve,n,a[1+2*n],&out,&detail),out); } \
    LOAD(curve_tank_fill_time, "tests/data/tank_time" DATA ".tsv", 0); \
    { T curve[16][2] = {{0}}; const size_t n = (size_t)a[0]; CHECK(n <= 16); if (n > 16) { return; } \
      for (size_t i = 0; i < n; ++i) { curve[i][0]=a[1+2*i]; curve[i][1]=a[2+2*i]; } \
      OK(FN(curve_tank_fill_time, S)((const T (*)[2])curve,n,a[1+2*n],a[2+2*n],&out,&detail),out); } \
    LOAD(curve_tank_step, "tests/data/tank_time" DATA ".tsv", 0); \
    { T curve[16][2] = {{0}}; const size_t n = (size_t)a[0]; CHECK(n <= 16); if (n > 16) { return; } \
      for (size_t i = 0; i < n; ++i) { curve[i][0]=a[1+2*i]; curve[i][1]=a[2+2*i]; } \
      OK(FN(curve_tank_step, S)((const T (*)[2])curve,n,a[1+2*n],a[2+2*n],a[3+2*n],&out,&detail),out); } \
}
