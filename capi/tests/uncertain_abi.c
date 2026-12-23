/* C99 ABI checks of the optional uncertainty header. */
#include "ricemath_fluid_network_uncertain.h"
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#ifndef RM_MEASURED_DEFINED
#error guard name not defined
#endif

static int failed;

static void check(int ok, const char *what)
{
    if (!ok) {
        printf("FAIL: %s\n", what);
        failed = 1;
    }
}

static void check_text(int32_t note, const char *want)
{
    check(strcmp(rm_fluid_network_note_text(note), want) == 0, want);
}

static void check_layouts(void)
{
    check(sizeof(rm_measured) == 16, "measured size");
    check(offsetof(rm_measured, std_dev) == 8, "measured std_dev");
    check(sizeof(rm_measured_f32) == 8, "f32 size");
    check(offsetof(rm_measured_f32, std_dev) == 4, "f32 std_dev");
    check(offsetof(rm_measured_out, std_dev) == 8, "out std_dev");
    check(offsetof(rm_measured_out, note) == 16, "out note");
    check(sizeof(rm_measured_out) == 24, "out size");
    check(offsetof(rm_measured_out_f32, std_dev) == 4, "out f32 std_dev");
    check(offsetof(rm_measured_out_f32, note) == 8, "out f32 note");
    check(sizeof(rm_measured_out_f32) == 12, "out f32 size");
}

int main(void)
{
    check_layouts();
    check_text(0, "none");
    check_text(1, "near_limit");
    check_text(2, "unavailable");
    check_text(1 + 256 * 3, "near_limit");
    check_text(2 + 256 * 1, "unavailable");
    check_text(3, "unknown");
    if (!failed) {
        printf("uncertain abi ok\n");
    }
    return failed;
}
