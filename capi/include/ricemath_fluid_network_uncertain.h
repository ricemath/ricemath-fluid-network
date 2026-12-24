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
 * The note text function returns a static null-terminated text. */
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
/* Correlated propagation. value and std_dev hold the real inputs in plain-call order;
 * corr is NULL (independent) or a row-major n*n correlation matrix; out_value, out_std_dev and
 * out_note hold one element for each output; out_grad is NULL or row-major, one row for each
 * output and one column for each input. Outputs change only when the return is 0. */
/* Reynolds number with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
int32_t rm_fluidnetwork_reynolds_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_reynolds_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Darcy friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2. */
int32_t rm_fluidnetwork_darcy_friction_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_darcy_friction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Colebrook factor and derivative with propagated uncertainty (two outputs). Inputs: 2; outputs: 2; out_grad has 2 row(s) of 2. */
int32_t rm_fluidnetwork_colebrook_friction_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_colebrook_friction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Churchill friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2. */
int32_t rm_fluidnetwork_churchill_friction_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_churchill_friction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Haaland friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2. */
int32_t rm_fluidnetwork_haaland_friction_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_haaland_friction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Darcy-Weisbach loss and derivative with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
int32_t rm_fluidnetwork_darcy_weisbach_loss_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_darcy_weisbach_loss_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Emitter flow and derivative with propagated uncertainty (two outputs). Inputs: 3; outputs: 2; out_grad has 2 row(s) of 3. */
int32_t rm_fluidnetwork_emitter_flow_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_emitter_flow_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Pressure demand and derivative with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
int32_t rm_fluidnetwork_pressure_demand_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_pressure_demand_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Hazen-Williams resistance with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
int32_t rm_fluidnetwork_hazen_williams_resistance_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_hazen_williams_resistance_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Hazen-Williams loss and derivative with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4. */
int32_t rm_fluidnetwork_hazen_williams_loss_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_hazen_williams_loss_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Manning loss and derivative with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4. */
int32_t rm_fluidnetwork_manning_loss_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_manning_loss_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Minor loss and derivative with propagated uncertainty (two outputs). Inputs: 3; outputs: 2; out_grad has 2 row(s) of 3. */
int32_t rm_fluidnetwork_minor_loss_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_minor_loss_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* One-point pump curve with propagated uncertainty (three outputs). Inputs: 2; outputs: 3; out_grad has 3 row(s) of 2. */
int32_t rm_fluidnetwork_pump_curve_one_point_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_pump_curve_one_point_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Bulk decay with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
int32_t rm_fluidnetwork_bulk_decay_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_bulk_decay_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* First-order wall rate with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
int32_t rm_fluidnetwork_wall_rate_first_order_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_wall_rate_first_order_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Pipe travel time with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
int32_t rm_fluidnetwork_pipe_travel_time_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_pipe_travel_time_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Pipe outlet concentration with propagated uncertainty. Inputs: 5; outputs: 1; out_grad has 1 row(s) of 5. */
int32_t rm_fluidnetwork_pipe_step_outlet_lag_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_pipe_step_outlet_lag_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Complete-mix tank step with propagated uncertainty. Inputs: 6; outputs: 1; out_grad has 1 row(s) of 6. */
int32_t rm_fluidnetwork_tank_cmix_step_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_tank_cmix_step_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Hazen-Williams loss, RHW variant, with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4. */
int32_t rm_fluidnetwork_hazen_williams_loss_rhw_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_hazen_williams_loss_rhw_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Darcy-Weisbach loss, Colebrook variant, with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
int32_t rm_fluidnetwork_darcy_weisbach_loss_cw_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_darcy_weisbach_loss_cw_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
#ifdef __cplusplus
}
#endif
#endif
