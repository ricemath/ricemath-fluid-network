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
/* Pump gain and slope with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
int32_t rm_fluidnetwork_pump_gain_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_pump_gain_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
/* Pump flow at a head and slope with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
int32_t rm_fluidnetwork_pump_flow_at_head_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_pump_flow_at_head_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);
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
/* Measured calls. Each real input of the plain call is a measured pair (value, std_dev), in plain
 * order; error detail stays last. The output is one rm_measured_out, or a result structure with one
 * rm_measured_out for each plain output, in plain output order. The output changes only when the
 * return is 0. A call that returns 0 may still carry a note: INSPECT note. */
typedef struct { rm_measured_out first, second; } rm_fluid_network_result2;
typedef struct { rm_measured_out first, second, third; } rm_fluid_network_result3;
typedef struct { rm_measured_out_f32 first, second; } rm_fluid_network_result2_f32;
typedef struct { rm_measured_out_f32 first, second, third; } rm_fluid_network_result3_f32;
/* Reynolds number with measured inputs. Inputs: 3; outputs: 1. */
int32_t rm_fluid_network_reynolds_u(rm_measured q, rm_measured diameter, rm_measured viscosity, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_reynolds_f32_u(rm_measured_f32 q, rm_measured_f32 diameter, rm_measured_f32 viscosity, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Darcy friction factor with measured inputs. Inputs: 2; outputs: 1. */
int32_t rm_fluid_network_darcy_friction_factor_u(rm_measured re, rm_measured rel_roughness, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_darcy_friction_factor_f32_u(rm_measured_f32 re, rm_measured_f32 rel_roughness, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Colebrook factor and derivative with measured inputs. Inputs: 2; outputs: 2. */
int32_t rm_fluid_network_colebrook_friction_factor_u(rm_measured re, rm_measured rel_roughness, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_colebrook_friction_factor_f32_u(rm_measured_f32 re, rm_measured_f32 rel_roughness, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Churchill friction factor with measured inputs. Inputs: 2; outputs: 1. */
int32_t rm_fluid_network_churchill_friction_factor_u(rm_measured re, rm_measured rel_roughness, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_churchill_friction_factor_f32_u(rm_measured_f32 re, rm_measured_f32 rel_roughness, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Haaland friction factor with measured inputs. Inputs: 2; outputs: 1. */
int32_t rm_fluid_network_haaland_friction_factor_u(rm_measured re, rm_measured rel_roughness, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_haaland_friction_factor_f32_u(rm_measured_f32 re, rm_measured_f32 rel_roughness, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Darcy-Weisbach loss and derivative with measured inputs. Inputs: 5; outputs: 2. */
int32_t rm_fluid_network_darcy_weisbach_loss_u(rm_measured q, rm_measured length, rm_measured diameter, rm_measured roughness, rm_measured viscosity, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_darcy_weisbach_loss_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 roughness, rm_measured_f32 viscosity, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Emitter flow and derivative with measured inputs. Inputs: 3; outputs: 2. */
int32_t rm_fluid_network_emitter_flow_u(rm_measured coefficient, rm_measured exponent, rm_measured pressure, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_emitter_flow_f32_u(rm_measured_f32 coefficient, rm_measured_f32 exponent, rm_measured_f32 pressure, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Pressure demand and derivative with measured inputs. Inputs: 5; outputs: 2. */
int32_t rm_fluid_network_pressure_demand_u(rm_measured required, rm_measured p_min, rm_measured p_required, rm_measured pressure, rm_measured exponent, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_pressure_demand_f32_u(rm_measured_f32 required, rm_measured_f32 p_min, rm_measured_f32 p_required, rm_measured_f32 pressure, rm_measured_f32 exponent, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Hazen-Williams resistance with measured inputs. Inputs: 3; outputs: 1. */
int32_t rm_fluid_network_hazen_williams_resistance_u(rm_measured length, rm_measured diameter, rm_measured c, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_hazen_williams_resistance_f32_u(rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 c, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Hazen-Williams loss and derivative with measured inputs. Inputs: 4; outputs: 2. */
int32_t rm_fluid_network_hazen_williams_loss_u(rm_measured q, rm_measured length, rm_measured diameter, rm_measured c, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_hazen_williams_loss_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 c, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Manning loss and derivative with measured inputs. Inputs: 4; outputs: 2. */
int32_t rm_fluid_network_manning_loss_u(rm_measured q, rm_measured length, rm_measured diameter, rm_measured n, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_manning_loss_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 n, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Minor loss and derivative with measured inputs. Inputs: 3; outputs: 2. */
int32_t rm_fluid_network_minor_loss_u(rm_measured q, rm_measured diameter, rm_measured k, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_minor_loss_f32_u(rm_measured_f32 q, rm_measured_f32 diameter, rm_measured_f32 k, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* One-point pump curve with measured inputs. Inputs: 2; outputs: 3. */
int32_t rm_fluid_network_pump_curve_one_point_u(rm_measured flow, rm_measured head, rm_fluid_network_result3 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_pump_curve_one_point_f32_u(rm_measured_f32 flow, rm_measured_f32 head, rm_fluid_network_result3_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Pump gain and slope with measured inputs. Inputs: 5; outputs: 2. */
int32_t rm_fluid_network_pump_gain_u(rm_measured h0, rm_measured r, rm_measured c, rm_measured speed, rm_measured q, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_pump_gain_f32_u(rm_measured_f32 h0, rm_measured_f32 r, rm_measured_f32 c, rm_measured_f32 speed, rm_measured_f32 q, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Pump flow at a head and slope with measured inputs. Inputs: 5; outputs: 2. */
int32_t rm_fluid_network_pump_flow_at_head_u(rm_measured h0, rm_measured r, rm_measured c, rm_measured speed, rm_measured head, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_pump_flow_at_head_f32_u(rm_measured_f32 h0, rm_measured_f32 r, rm_measured_f32 c, rm_measured_f32 speed, rm_measured_f32 head, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Bulk decay with measured inputs. Inputs: 3; outputs: 1. */
int32_t rm_fluid_network_bulk_decay_u(rm_measured c0, rm_measured k, rm_measured time, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_bulk_decay_f32_u(rm_measured_f32 c0, rm_measured_f32 k, rm_measured_f32 time, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* First-order wall rate with measured inputs. Inputs: 3; outputs: 1. */
int32_t rm_fluid_network_wall_rate_first_order_u(rm_measured kw, rm_measured kf, rm_measured radius, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_wall_rate_first_order_f32_u(rm_measured_f32 kw, rm_measured_f32 kf, rm_measured_f32 radius, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Pipe travel time with measured inputs. Inputs: 3; outputs: 1. */
int32_t rm_fluid_network_pipe_travel_time_u(rm_measured length, rm_measured diameter, rm_measured flow, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_pipe_travel_time_f32_u(rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 flow, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Pipe outlet concentration with measured inputs. Inputs: 5; outputs: 1. */
int32_t rm_fluid_network_pipe_step_outlet_lag_u(rm_measured c_old, rm_measured c_new, rm_measured k, rm_measured travel_time, rm_measured time, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_pipe_step_outlet_lag_f32_u(rm_measured_f32 c_old, rm_measured_f32 c_new, rm_measured_f32 k, rm_measured_f32 travel_time, rm_measured_f32 time, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Complete-mix tank step with measured inputs. Inputs: 6; outputs: 1. */
int32_t rm_fluid_network_tank_cmix_step_u(rm_measured volume, rm_measured conc, rm_measured c_in, rm_measured inflow, rm_measured outflow, rm_measured dt, rm_measured_out *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_tank_cmix_step_f32_u(rm_measured_f32 volume, rm_measured_f32 conc, rm_measured_f32 c_in, rm_measured_f32 inflow, rm_measured_f32 outflow, rm_measured_f32 dt, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Hazen-Williams loss, RHW variant with measured inputs. Inputs: 4; outputs: 2. */
int32_t rm_fluid_network_hazen_williams_loss_rhw_u(rm_measured q, rm_measured length, rm_measured diameter, rm_measured c, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_hazen_williams_loss_rhw_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 c, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
/* Darcy-Weisbach loss, Colebrook variant with measured inputs. Inputs: 5; outputs: 2. */
int32_t rm_fluid_network_darcy_weisbach_loss_cw_u(rm_measured q, rm_measured length, rm_measured diameter, rm_measured roughness, rm_measured viscosity, rm_fluid_network_result2 *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluid_network_darcy_weisbach_loss_cw_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 roughness, rm_measured_f32 viscosity, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
#ifdef __cplusplus
}
#endif
#endif
