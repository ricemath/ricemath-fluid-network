/* C99 ABI checks of the optional uncertainty header. */
#include "ricemath_fluid_network_uncertain.h"
#include "ricemath_fluid_network_uncertain.h"
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#ifndef RM_MEASURED_DEFINED
#error guard name not defined
#endif

static int failed;
#define CHECK(expr) do { if (!(expr)) { printf("FAIL: %s\n", #expr); failed = 1; } } while (0)

int main(void)
{
    CHECK(sizeof(rm_measured) == 16);
    CHECK(offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_f32) == 8);
    CHECK(offsetof(rm_measured_f32, value) == 0 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_out) == 24);
    CHECK(offsetof(rm_measured_out_f32, std_dev) == 4 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(sizeof(rm_measured_out_f32) == 12);
    CHECK(strcmp(rm_fluid_network_note_text(0), "none") == 0);
    CHECK(strcmp(rm_fluid_network_note_text(1), "near_limit") == 0);
    CHECK(strcmp(rm_fluid_network_note_text(2), "unavailable") == 0);
    CHECK(strcmp(rm_fluid_network_note_text(1 + 256 * 3), "near_limit") == 0);
    CHECK(strcmp(rm_fluid_network_note_text(2 + 256 * 1), "unavailable") == 0);
    CHECK(strcmp(rm_fluid_network_note_text(3), "unknown") == 0);
    if (!failed) printf("uncertain abi ok\n");
    return failed;
}
