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
