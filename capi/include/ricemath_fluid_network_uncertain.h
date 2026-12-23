/* Optional uncertainty header of the fluid network C library. Include it after, or
 * instead of nothing else: it includes the unchanged plain header itself.
 *
 * Frozen layouts (never change): each type has its own definition guard, the same
 * in every ricemath C library, so headers of several libraries can be included in
 * any order. rm_measured and rm_measured_out hold double fields; the _f32 types hold
 * float fields. An output has an int32_t note after value and std_dev.
 *
 * Note: INSPECT note AFTER EVERY CALL THAT RETURNS A MEASURED OUTPUT. A call with a
 * note still returns status 0.
 *   note 0: nothing to report.
 *   else  : kind + 256 * (input position + 1); kind alone is a seam with no named input.
 *   kind 1: near_limit; kind 2: unavailable (value and std_dev are NaN).
 * rm_fluid_network_note_text(note) returns a static null-terminated text. */
#ifndef RICEMATH_FLUID_NETWORK_UNCERTAIN_H
#define RICEMATH_FLUID_NETWORK_UNCERTAIN_H
#include "ricemath_fluidnetwork.h"
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#define RM_FLUID_NETWORK_NOTE_NONE 0
#define RM_FLUID_NETWORK_NOTE_NEAR_LIMIT 1
#define RM_FLUID_NETWORK_NOTE_UNAVAILABLE 2
/* Returns a static null-terminated text for the note. */
const char *rm_fluid_network_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
