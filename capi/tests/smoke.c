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

/* Decimal fixture tokens contain only signs, digits, decimal points and exponents. */
static long double digits(const char **cursor)
{
    long double value = 0;
    while (**cursor >= '0' && **cursor <= '9') {
        value = value * 10 + (**cursor - '0');
        ++*cursor;
    }
    return value;
}

static double number(const char *cursor)
{
    const int negative = *cursor == '-';
    if (*cursor == '-' || *cursor == '+') { ++cursor; }
    long double value = digits(&cursor);
    if (*cursor == '.') {
        const char *start = ++cursor;
        const long double fraction = digits(&cursor);
        value += fraction / powl(10, (long double)(cursor - start));
    }
    if (*cursor == 'e' || *cursor == 'E') {
        ++cursor;
        const int minus = *cursor == '-';
        if (*cursor == '-' || *cursor == '+') { ++cursor; }
        const long double exponent = digits(&cursor);
        value *= powl(10, minus ? -exponent : exponent);
    }
    return (double)(negative ? -value : value);
}

/* Given generated rows, load arguments and reference bounds without copying fixtures. */
static int fixture(const char *file, const char *function, size_t skip,
                   double args[64], double *expected, double *bound)
{
    FILE *stream = fopen(file, "r");
    char line[8192];
    int found = 0;
    CHECK(stream != NULL);
    if (stream == NULL) { return 0; }
    while (fgets(line, sizeof(line), stream) != NULL) {
        const size_t length = strlen(function);
        if (strncmp(line, function, length) != 0 || line[length] != '\t') { continue; }
        const char *result = strstr(line, "\t-\t");
        if (result == NULL) { continue; }
        const char *scale = strchr(result + 3, '\t');
        if (scale == NULL) { break; }
        const char *factor = strchr(scale + 1, '\t');
        if (factor == NULL) { break; }
        *expected = number(result + 3);
        *bound = number(scale + 1) * number(factor + 1);
        const char *cursor = line + length + 1;
        for (size_t index = 0; index < 64 + skip; ++index) {
            if (index >= skip) { args[index - skip] = number(cursor); }
            const char *comma = strchr(cursor, ',');
            if (comma == NULL || comma >= result) { break; }
            cursor = comma + 1;
        }
        found = 1;
        break;
    }
    CHECK(fclose(stream) == 0);
    CHECK(found);
    return found;
}

/* Given a generated input file, read its bytes into a caller buffer; returns the length read. */
static size_t read_file(const char *file, uint8_t *buffer, size_t capacity)
{
    size_t length = 0;
    FILE *stream = fopen(file, "r");
    CHECK(stream != NULL);
    if (stream == NULL) { return 0; }
    length = fread(buffer, 1, capacity, stream);
    const int read_failed = ferror(stream);
    const int close_failed = fclose(stream);
    CHECK(read_failed == 0);
    CHECK(close_failed == 0);
    return length;
}

static void detail_check(const RmFluidnetworkErrorDetail *detail, int32_t code,
                         const char *field, const char *reason, uint32_t set)
{
    CHECK(detail->code == code);
    CHECK(strcmp(detail->field, field) == 0);
    check(strcmp(detail->reason, reason) == 0, reason);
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

static void close_check(double value, double expected, double bound)
{
    CHECK(isfinite(value) && fabs(value - expected) <= bound);
}

#define CAT_(a, b) a##b
#define CAT(a, b) CAT_(a, b)
#define FN(name, suffix) CAT(rm_fluidnetwork_##name, suffix)
#define LAYOUT_PAIR(type) SIZE(type, 2 * sizeof(size_t)); \
    OFFSET(type, data, 0); OFFSET(type, len, sizeof(size_t))
#define LOAD(T, Q, name, file, skip) CAT(load,Q)(file, #name, skip, a, &expected, &bound)
#define OK(call, value) do { \
    memset(&detail, 0x5a, sizeof(detail)); \
    CHECK((call) == 0); \
    close_check((double)(value),expected,bound * epsilon + tiny); \
    detail_check(&detail,0,"","",0); \
} while (0)
#define ERROR(call, code, field, reason) do { \
    memset(&detail, 0x5a, sizeof(detail)); \
    CHECK((call) == (code)); \
    detail_check(&detail, code, field, reason, 0); \
} while (0)
static void lossf64(size_t index, double q, double out[2], void *ctx)
{
    (void)index;
    out[0] = q; out[1] = 1;
    if (ctx != NULL) { ++*(int *)ctx; out[0] = NAN; }
}

static void lossf32(size_t index, float q, float out[2], void *ctx)
{
    (void)index;
    out[0] = q; out[1] = 1;
    if (ctx != NULL) { ++*(int *)ctx; out[0] = (float)NAN; }
}

#define DEFINE_TESTS(T, S, Q, FIXTURE, DATA, EPSILON, TINY) \
static void CAT(load,Q)(const char *file, const char *name, size_t skip, T a[64], double *expected, double *bound) \
{ \
    double args[64] = {0}; \
    if (!fixture(file,name,skip,args,expected,bound)) { return; } \
    for (size_t i = 0; i < 64; ++i) { a[i] = (T)args[i]; } \
} \
static void CAT(curves,Q)(void); \
static void CAT(layouts, Q)(void) \
{ \
    const size_t w = sizeof(size_t); const size_t t = sizeof(T); \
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
    double expected = 0; double bound = 0; T a[64] = {0}; T out = 99; T pair[2] = {99,99}; \
    const double epsilon = (EPSILON); const double tiny = (TINY); \
    RmFluidnetworkErrorDetail detail; \
    LOAD(T, Q, emitter_flow, FIXTURE, 1); OK(FN(emitter_flow, S)(a[0],a[1],a[2],&pair,&detail), pair[0]); \
    LOAD(T, Q, pressure_demand, FIXTURE, 1); OK(FN(pressure_demand, S)(a[0],a[1],a[2],a[3],a[4],&pair,&detail), pair[0]); \
    LOAD(T, Q, reynolds, FIXTURE, 0); OK(FN(reynolds, S)(a[0],a[1],a[2],&out,&detail), out); \
    LOAD(T, Q, darcy_friction_factor, FIXTURE, 0); OK(FN(darcy_friction_factor, S)(a[0],a[1],&out,&detail), out); \
    LOAD(T, Q, darcy_weisbach_loss, FIXTURE, 1); OK(FN(darcy_weisbach_loss, S)(a[0],a[1],a[2],a[3],a[4],&pair,&detail), pair[0]); \
    LOAD(T, Q, colebrook_friction_factor, "tests/data/colebrook" DATA ".tsv", 1); OK(FN(colebrook_friction_factor, S)(a[0],a[1],&pair,&detail), pair[0]); \
    LOAD(T, Q, churchill_friction_factor, "tests/data/friction_explicit" DATA ".tsv", 0); OK(FN(churchill_friction_factor, S)(a[0],a[1],&out,&detail), out); \
    LOAD(T, Q, haaland_friction_factor, "tests/data/friction_explicit" DATA ".tsv", 0); OK(FN(haaland_friction_factor, S)(a[0],a[1],&out,&detail), out); \
    LOAD(T, Q, hazen_williams_resistance, FIXTURE, 0); OK(FN(hazen_williams_resistance, S)(a[0],a[1],a[2],&out,&detail), out); \
    LOAD(T, Q, hazen_williams_loss, FIXTURE, 1); OK(FN(hazen_williams_loss, S)(a[0],a[1],a[2],a[3],&pair,&detail), pair[0]); \
    CHECK(pair[0] == (T)expected); \
    LOAD(T, Q, manning_loss, FIXTURE, 1); OK(FN(manning_loss, S)(a[0],a[1],a[2],a[3],&pair,&detail), pair[0]); \
    LOAD(T, Q, minor_loss, FIXTURE, 1); OK(FN(minor_loss, S)(a[0],a[1],a[2],&pair,&detail), pair[0]); \
} \
static void CAT(pumps,Q)(void) \
{ \
    double expected = 0; double bound = 0; T a[64] = {0}; T out = 99; T pair[2] = {99,99}; T triple[3] = {99,99,99}; \
    const double epsilon = (EPSILON); const double tiny = (TINY); RmFluidnetworkErrorDetail detail; \
    LOAD(T, Q, pump_curve_one_point, FIXTURE, 1); OK(FN(pump_curve_one_point, S)(a[0],a[1],&triple,&detail), triple[0]); \
    LOAD(T, Q, pump_curve_three_points, FIXTURE, 1); \
    { const T points[3][2] = {{a[0],a[1]},{a[2],a[3]},{a[4],a[5]}}; OK(FN(pump_curve_three_points, S)(&points,&triple,&detail),triple[0]); } \
    LOAD(T, Q, pump_gain, FIXTURE, 1); \
    { const T curve[3] = {a[0],a[1],a[2]}; OK(FN(pump_gain, S)(&curve,a[3],a[4],&pair,&detail),pair[0]); } \
    LOAD(T, Q, pump_flow_at_head, "tests/data/pump_inverse" DATA ".tsv", 1); \
    { const T curve[3] = {a[0],a[1],a[2]}; OK(FN(pump_flow_at_head, S)(&curve,a[3],a[4],&pair,&detail),pair[0]); } \
    LOAD(T, Q, pipe_loss, FIXTURE, 1); \
    { const CAT(RmPipe,S) pipe = {0,1,a[3],a[4],a[5],a[6],1}; const CAT(RmLaw,S) law = {(int32_t)a[0],a[1]}; \
      OK(FN(pipe_loss, S)(law,&pipe,a[2],&pair,&detail),pair[0]); } \
    LOAD(T, Q, tank_area, FIXTURE, 0); \
    { const CAT(RmTank,S) tank = {a[0],a[1],a[2],a[3],a[4]}; OK(FN(tank_area, S)(&tank,&out,&detail),out); } \
    LOAD(T, Q, tank_volume, FIXTURE, 0); \
    { const CAT(RmTank,S) tank = {a[0],a[1],a[2],a[3],a[4]}; OK(FN(tank_volume, S)(&tank,a[5],&out,&detail),out); } \
    LOAD(T, Q, tank_step, FIXTURE, 0); \
    { const CAT(RmTank,S) tank = {a[0],a[1],a[2],a[3],a[4]}; OK(FN(tank_step, S)(&tank,a[5],a[6],a[7],&out,&detail),out); } \
    LOAD(T, Q, tank_fill_time, "tests/data/tank_time" DATA ".tsv", 0); \
    { const CAT(RmTank,S) tank = {a[0],a[1],a[2],a[3],a[4]}; OK(FN(tank_fill_time, S)(&tank,a[5],a[6],&out,&detail),out); } \
    LOAD(T, Q, pattern_factor, FIXTURE, 0); \
    { const size_t n = (size_t)a[0]; CHECK(n < 61); if (n >= 61) { return; } \
      OK(FN(pattern_factor, S)(a+1,n,a[n+1],a[n+2],&out,&detail),out); CHECK(out == (T)expected); } \
    LOAD(T, Q, flow_unit_factor, FIXTURE, 0); OK(FN(flow_unit_factor, S)((int32_t)a[0],&out,&detail),out); \
    CAT(curves,Q)(); \
} \
static void CAT(errors,Q)(void) \
{ \
    T out = 99; T pair[2] = {99,99}; T triple[3] = {99,99,99}; RmFluidnetworkErrorDetail detail; \
    ERROR(FN(emitter_flow, S)(-1,1,1,&pair,&detail),257,"coefficient","must be finite and not less than 0"); \
    CHECK(pair[0] == 99 && pair[1] == 99); \
    ERROR(FN(reynolds, S)(0,0,1,&out,&detail),513,"diameter","must be finite and greater than 0"); \
    ERROR(FN(hazen_williams_loss, S)(0,-1,1,1,&pair,&detail),513,"length","must be finite and greater than 0"); \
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
    double expected = 0; double bound = 0; T a[64] = {0}; T out = 99; \
    const double epsilon = (EPSILON); const double tiny = (TINY); RmFluidnetworkErrorDetail detail; \
    LOAD(T, Q, curve_tank_volume, "tests/data/tank_curve" DATA ".tsv", 0); \
    { T curve[16][2] = {{0}}; const size_t n = (size_t)a[0]; CHECK(n <= 16); if (n > 16) { return; } \
      for (size_t i = 0; i < n; ++i) { curve[i][0]=a[1+2*i]; curve[i][1]=a[2+2*i]; } \
      OK(FN(curve_tank_volume, S)((const T (*)[2])curve,n,a[1+2*n],&out,&detail),out); } \
    LOAD(T, Q, curve_tank_level, "tests/data/tank_curve" DATA ".tsv", 0); \
    { T curve[16][2] = {{0}}; const size_t n = (size_t)a[0]; CHECK(n <= 16); if (n > 16) { return; } \
      for (size_t i = 0; i < n; ++i) { curve[i][0]=a[1+2*i]; curve[i][1]=a[2+2*i]; } \
      OK(FN(curve_tank_level, S)((const T (*)[2])curve,n,a[1+2*n],&out,&detail),out); } \
    LOAD(T, Q, curve_tank_fill_time, "tests/data/tank_time" DATA ".tsv", 0); \
    { T curve[16][2] = {{0}}; const size_t n = (size_t)a[0]; CHECK(n <= 16); if (n > 16) { return; } \
      for (size_t i = 0; i < n; ++i) { curve[i][0]=a[1+2*i]; curve[i][1]=a[2+2*i]; } \
      OK(FN(curve_tank_fill_time, S)((const T (*)[2])curve,n,a[1+2*n],a[2+2*n],&out,&detail),out); } \
    LOAD(T, Q, curve_tank_step, "tests/data/tank_time" DATA ".tsv", 0); \
    { T curve[16][2] = {{0}}; const size_t n = (size_t)a[0]; CHECK(n <= 16); if (n > 16) { return; } \
      for (size_t i = 0; i < n; ++i) { curve[i][0]=a[1+2*i]; curve[i][1]=a[2+2*i]; } \
      OK(FN(curve_tank_step, S)((const T (*)[2])curve,n,a[1+2*n],a[2+2*n],a[3+2*n],&out,&detail),out); } \
} \
static void CAT(network,Q)(void) \
{ \
    RmFluidnetworkErrorDetail detail; uint8_t bytes[8192] = {0}; \
    const RmSlice_u8 scratch = {bytes,sizeof(bytes)}; \
    CAT(RmJunction,S) j[1] = {{0,0}}; CAT(RmFixedHead,S) f[1] = {{0}}; \
    CAT(RmTank,S) tanks[1] = {{0,0,0,1,1}}; CAT(RmPipe,S) p[1] = {{0,1,1,1,1,0,1}}; \
    RmText ji[1] = {{0}}; RmText ri[1] = {{0}}; RmText ti[1] = {{0}}; RmText pi[1] = {{0}}; \
    CAT(RmInpTables,S) tables = {{ji,1},{j,1},{ri,1},{f,1},{ti,0},{tanks,0},{pi,1},{p,1},scratch}; \
    CAT(RmNetwork,S) net = {{j,1},{f,1},{p,1},scratch}; \
    RmInpCounts counts = {0}; RmInpOptions parsed = {-1,-1}; uint8_t text[4096]; size_t len; \
    len = read_file("tests/fixtures/net_2.inp",text,sizeof(text)); \
    CHECK(FN(inp_counts,S)(text,len,&counts,&detail) == 0); \
    CHECK(counts.junctions == 1 && counts.reservoirs == 1 && counts.tanks == 0 && counts.pipes == 1); \
    CHECK(FN(inp_read,S)(text,len,tables,&parsed,&detail) == 0); CHECK(parsed.units == 1 && parsed.headloss == 2); \
    CHECK(ji[0].len == 1 && ri[0].len == 1 && pi[0].len == 2); \
    { const uint8_t invalid[] = {255}; \
      ERROR(FN(inp_counts,S)(invalid,1,&counts,&detail),257,"text","must be UTF-8"); } \
    { size_t length = 99; CHECK(FN(work_len,S)(1,1,&length,&detail) == 0); CHECK(length == 4); \
      ERROR(FN(work_len,S)(SIZE_MAX,1,&length,&detail),257,"junctions","work length overflows"); CHECK(length == 4); } \
    { T matrix[1] = {1}; T rhs[1] = {f[0].head}; \
      CHECK(FN(ldlt_solve,S)(matrix,1,rhs,1,scratch,&detail) == 0); CHECK(rhs[0] == f[0].head); \
      matrix[0] = -1; CHECK(FN(ldlt_solve,S)(matrix,1,rhs,1,scratch,&detail) == 2); \
      CHECK(matrix[0] == -1 && rhs[0] == f[0].head); \
      detail_check(&detail,2,"junction","junction has no path to a fixed-head node",RM_FLUIDNETWORK_DETAIL_INDEX); } \
    { T work[4] = {0}; T heads[1] = {99}; T flows[1] = {99}; \
      const CAT(RmOptions,S) options = {(T)0.0001,100}; CAT(RmStats,S) stats = {0,99}; \
      CHECK(FN(check_slices,S)(net,work,4,heads,1,flows,1,&detail) == 0); \
      ERROR(FN(check_slices,S)(net,work,0,heads,1,flows,1,&detail),513,"work","must hold at least work_len values"); \
      CHECK(FN(gga_solve,S)(net,CAT(loss,Q),NULL,options,work,4,heads,1,flows,1,&stats,&detail) == 0); \
      CHECK(fabs((double)(heads[0] - (f[0].head-j[0].demand))) <= 0.001); \
      CHECK(fabs((double)(flows[0] - (p[0].start == 0 ? -j[0].demand : j[0].demand))) <= 4 * (EPSILON) * fabs((double)f[0].head)); CHECK(stats.iterations > 0 && stats.change >= 0); \
      { int bad_calls = 0; const T before_head = heads[0]; const T before_flow = flows[0]; \
        ERROR(FN(gga_solve,S)(net,CAT(loss,Q),&bad_calls,options,work,4,heads,1,flows,1,&stats,&detail),513,"loss","callback values must be finite"); \
        CHECK(heads[0] == before_head && flows[0] == before_flow); CHECK(bad_calls > 0); } \
      ERROR(FN(gga_solve,S)(net,NULL,NULL,options,work,4,heads,1,flows,1,&stats,&detail),518,"loss","the pointer is null"); \
      CHECK(FN(gga_solve,S)(net,CAT(loss,Q),NULL,options,work,4,heads,1,flows,1,NULL,NULL) == 2822); \
      { T pattern[1] = {1}; T levels[1] = {99}; CAT(RmLaw,S) law = {0,1}; \
        CAT(RmEpsModel,S) model = {{j,1},{f,1},{tanks,0},{p,1},law,{pattern,1},1,1,1}; \
        const CAT(RmEpsBuffers,S) buffers = {{work,4},scratch}; \
        const CAT(RmEpsResults,S) results = {{heads,1},{flows,1},{levels,0}}; \
        CHECK(FN(eps_run,S)(model,options,buffers,results,&detail) == 0); CHECK(isfinite((double)heads[0])); \
        CHECK(fabs((double)(flows[0] - (p[0].start == 0 ? -j[0].demand : j[0].demand))) <= 4 * (EPSILON) * fabs((double)f[0].head)); \
        model.law.kind = 9; \
        ERROR(FN(eps_run,S)(model,options,buffers,results,&detail),1,"law","unknown law code"); } \
      CHECK(detail.code == 1); } \
}

DEFINE_TESTS(double, , f64, "tests/fixtures/values.tsv", "", 0x1p-52, 0x1p-1022)
DEFINE_TESTS(float, _f32, f32, "tests/fixtures/values_f32.tsv", "_f32", 0x1p-23, 0x1p-126)

int main(void)
{
    layouts();
    LAYOUT_PAIR(RmText); LAYOUT_PAIR(RmSlice_u8); LAYOUT_PAIR(RmSlice_RmText);
    layoutsf64(); layoutsf32();
    scalarsf64(); scalarsf32(); pumpsf64(); pumpsf32(); errorsf64(); errorsf32(); networkf64(); networkf32();
    CHECK(rm_fluidnetwork_error_kind(1030) == RM_FLUIDNETWORK_NULL_POINTER);
    CHECK(strcmp(rm_fluidnetwork_error_kind_name(1030), "null_pointer") == 0);
    CHECK(strcmp(rm_fluidnetwork_error_kind_name(255), "unknown") == 0);
    /* ABI-only kinds: decoding of codes 7 and 8 is checked here. No C call in this file reaches the
       panic path (a caught internal panic) or the unknown-error path (a core error variant the
       binding does not know); a kind-name check does not trigger either path. */
    CHECK(rm_fluidnetwork_error_kind(7) == RM_FLUIDNETWORK_PANIC);
    CHECK(strcmp(rm_fluidnetwork_error_kind_name(7), "panic") == 0);
    CHECK(rm_fluidnetwork_error_kind(8) == RM_FLUIDNETWORK_UNKNOWN_ERROR);
    CHECK(strcmp(rm_fluidnetwork_error_kind_name(8), "unknown") == 0);
    CHECK(rm_fluidnetwork_error_kind(1024 + 7) == RM_FLUIDNETWORK_PANIC);
    CHECK(strcmp(rm_fluidnetwork_error_kind_name(1024 + 8), "unknown") == 0);
    CHECK(strlen(rm_fluidnetwork_version()) > 0);
    printf("%u checks\n", checks);
    return failed;
}
