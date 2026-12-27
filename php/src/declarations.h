/* DO NOT EDIT: written by tools/gen_php.py from the C headers. */
typedef struct { double *data; size_t len; } RmSlice;
typedef struct { float *data; size_t len; } RmSlice_f32;
typedef struct { double elevation; double demand; } RmJunction;
typedef struct { float elevation; float demand; } RmJunction_f32;
typedef struct { double head; } RmFixedHead;
typedef struct { float head; } RmFixedHead_f32;
typedef struct { double elevation; double init_level; double min_level; double max_level; double diameter; } RmTank;
typedef struct { float elevation; float init_level; float min_level; float max_level; float diameter; } RmTank_f32;
typedef struct { size_t start; size_t end; double length; double diameter; double roughness; double minor_loss; int32_t open; } RmPipe;
typedef struct { size_t start; size_t end; float length; float diameter; float roughness; float minor_loss; int32_t open; } RmPipe_f32;
typedef struct { double tolerance; size_t max_iterations; } RmOptions;
typedef struct { float tolerance; size_t max_iterations; } RmOptions_f32;
typedef struct { size_t iterations; double change; } RmStats;
typedef struct { size_t iterations; float change; } RmStats_f32;
typedef struct { size_t junctions; size_t reservoirs; size_t tanks; size_t pipes; } RmInpCounts;
typedef struct { int32_t units; int32_t headloss; } RmInpOptions;
typedef struct { const uint8_t *data; size_t len; } RmText;
typedef struct { int32_t found; RmText id; RmText node1; RmText node2; RmText curve; int32_t has_power; double power; double speed; } RmInpPump;
typedef struct { int32_t found; RmText id; RmText node1; RmText node2; RmText curve; int32_t has_power; float power; float speed; } RmInpPump_f32;
typedef struct { int32_t found; RmText id; RmText node1; RmText node2; double diameter; int32_t kind; double setting; double minor_loss; } RmInpValve;
typedef struct { int32_t found; RmText id; RmText node1; RmText node2; float diameter; int32_t kind; float setting; float minor_loss; } RmInpValve_f32;
typedef struct { double duration; double hydraulic_step; double pattern_step; } RmInpTimes;
typedef struct { float duration; float hydraulic_step; float pattern_step; } RmInpTimes_f32;
typedef struct { int32_t kind; double viscosity; } RmLaw;
typedef struct { int32_t kind; float viscosity; } RmLaw_f32;
typedef struct { RmJunction *data; size_t len; } RmSlice_RmJunction_f64;
typedef struct { RmFixedHead *data; size_t len; } RmSlice_RmFixedHead_f64;
typedef struct { RmTank *data; size_t len; } RmSlice_RmTank_f64;
typedef struct { RmPipe *data; size_t len; } RmSlice_RmPipe_f64;
typedef struct { RmSlice_RmJunction_f64 junctions; RmSlice_RmFixedHead_f64 reservoirs; RmSlice_RmTank_f64 tanks; RmSlice_RmPipe_f64 pipes; RmLaw law; RmSlice pattern; double pattern_step; double hydraulic_step; size_t steps; } RmEpsModel;
typedef struct { RmJunction_f32 *data; size_t len; } RmSlice_RmJunction_f32;
typedef struct { RmFixedHead_f32 *data; size_t len; } RmSlice_RmFixedHead_f32;
typedef struct { RmTank_f32 *data; size_t len; } RmSlice_RmTank_f32;
typedef struct { RmPipe_f32 *data; size_t len; } RmSlice_RmPipe_f32;
typedef struct { RmSlice_RmJunction_f32 junctions; RmSlice_RmFixedHead_f32 reservoirs; RmSlice_RmTank_f32 tanks; RmSlice_RmPipe_f32 pipes; RmLaw_f32 law; RmSlice_f32 pattern; float pattern_step; float hydraulic_step; size_t steps; } RmEpsModel_f32;
typedef struct { uint8_t *data; size_t len; } RmSlice_u8;
typedef struct { RmSlice work; RmSlice_u8 scratch; } RmEpsBuffers;
typedef struct { RmSlice_f32 work; RmSlice_u8 scratch; } RmEpsBuffers_f32;
typedef struct { RmSlice heads; RmSlice flows; RmSlice levels; } RmEpsResults;
typedef struct { RmSlice_f32 heads; RmSlice_f32 flows; RmSlice_f32 levels; } RmEpsResults_f32;
typedef struct { size_t *data; size_t len; } RmSlice_usize;
typedef struct { RmSlice_usize counts; RmSlice values; } RmEpsCurves;
typedef struct { RmSlice_usize counts; RmSlice_f32 values; } RmEpsCurves_f32;
typedef struct { RmSlice_RmJunction_f64 junctions; RmSlice_RmFixedHead_f64 fixed; RmSlice_RmPipe_f64 pipes; RmSlice_u8 scratch; } RmNetwork;
typedef struct { RmSlice_RmJunction_f32 junctions; RmSlice_RmFixedHead_f32 fixed; RmSlice_RmPipe_f32 pipes; RmSlice_u8 scratch; } RmNetwork_f32;
typedef struct { RmText *data; size_t len; } RmSlice_RmText;
typedef struct { RmSlice_RmText junction_ids; RmSlice_RmJunction_f64 junctions; RmSlice_RmText reservoir_ids; RmSlice_RmFixedHead_f64 reservoirs; RmSlice_RmText tank_ids; RmSlice_RmTank_f64 tanks; RmSlice_RmText pipe_ids; RmSlice_RmPipe_f64 pipes; RmSlice_u8 scratch; } RmInpTables;
typedef struct { RmSlice_RmText junction_ids; RmSlice_RmJunction_f32 junctions; RmSlice_RmText reservoir_ids; RmSlice_RmFixedHead_f32 reservoirs; RmSlice_RmText tank_ids; RmSlice_RmTank_f32 tanks; RmSlice_RmText pipe_ids; RmSlice_RmPipe_f32 pipes; RmSlice_u8 scratch; } RmInpTables_f32;
typedef struct { int32_t code; uint32_t set; uint64_t expected; uint64_t found; uint64_t index; double expected_value; double found_value; char field[32]; char reason[128]; } RmFluidnetworkErrorDetail;
typedef struct { double value, std_dev; } rm_measured;
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
typedef struct { float value, std_dev; } rm_measured_f32;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
typedef struct { rm_measured_out first, second; } rm_fluid_network_result2;
typedef struct { rm_measured_out first, second, third; } rm_fluid_network_result3;
typedef struct { rm_measured_out_f32 first, second; } rm_fluid_network_result2_f32;
typedef struct { rm_measured_out_f32 first, second, third; } rm_fluid_network_result3_f32;

int32_t rm_fluidnetwork_emitter_flow_f32(float coefficient, float exponent, float pressure, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pressure_demand_f32(float required, float p_min, float p_required, float pressure, float exponent, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_reynolds_f32(float q, float diameter, float viscosity, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_darcy_friction_factor_f32(float re, float rel_roughness, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_darcy_weisbach_loss_f32(float q, float length, float diameter, float roughness, float viscosity, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_colebrook_friction_factor_f32(float re, float rel_roughness, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_churchill_friction_factor_f32(float re, float rel_roughness, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_haaland_friction_factor_f32(float re, float rel_roughness, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_hazen_williams_resistance_f32(float length, float diameter, float c, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_hazen_williams_loss_f32(float q, float length, float diameter, float c, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_work_len_f32(size_t junctions, size_t pipes, size_t *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_check_slices_f32(RmNetwork_f32 net, const float *work, size_t work_len, const float *heads, size_t heads_len, const float *flows, size_t flows_len, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_ldlt_solve_f32(float *a, size_t a_len, float *b, size_t b_len, RmSlice_u8 scratch, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_gga_solve_f32(RmNetwork_f32 net, void (*loss)(size_t, float, float *, void *), void *ctx, RmOptions_f32 options, float *work, size_t work_len, float *heads, size_t heads_len, float *flows, size_t flows_len, RmStats_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_counts_f32(const uint8_t *text, size_t text_len, RmInpCounts *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_read_f32(const uint8_t *text, size_t text_len, RmInpTables_f32 tables, RmInpOptions *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_flow_unit_factor_f32(int32_t units, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_manning_loss_f32(float q, float length, float diameter, float n, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_minor_loss_f32(float q, float diameter, float k, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pipe_loss_f32(RmLaw_f32 law, const RmPipe_f32 *pipe, float q, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pump_curve_one_point_f32(float flow, float head, float (*out)[3], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pump_curve_three_points_f32(const float (*points)[3][2], float (*out)[3], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pump_gain_f32(const float (*curve)[3], float speed, float q, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pump_flow_at_head_f32(const float (*curve)[3], float speed, float head, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_tank_area_f32(const RmTank_f32 *tank, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_tank_volume_f32(const RmTank_f32 *tank, float level, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_tank_step_f32(const RmTank_f32 *tank, float level, float inflow, float dt, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pattern_factor_f32(const float *factors, size_t factors_len, float step, float time, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_curve_tank_volume_f32(const float (*curve)[2], size_t curve_len, float level, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_curve_tank_level_f32(const float (*curve)[2], size_t curve_len, float volume, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_tank_fill_time_f32(const RmTank_f32 *tank, float level, float inflow, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_curve_tank_fill_time_f32(const float (*curve)[2], size_t curve_len, float level, float inflow, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_curve_tank_step_f32(const float (*curve)[2], size_t curve_len, float level, float inflow, float dt, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_eps_run_f32(RmEpsModel_f32 model, RmOptions_f32 options, RmEpsBuffers_f32 buffers, RmEpsResults_f32 results, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_eps_run_curve_euler_f32(RmEpsModel_f32 model, RmEpsCurves_f32 curves, RmOptions_f32 options, RmEpsBuffers_f32 buffers, RmEpsResults_f32 results, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_eps_run_curve_trap_f32(RmEpsModel_f32 model, RmEpsCurves_f32 curves, RmOptions_f32 options, RmEpsBuffers_f32 buffers, RmEpsResults_f32 results, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_controls_apply_time_f32(const float *elevations, size_t elevations_len, const float *fixed, size_t fixed_len, const float *simple, size_t simple_len, const float *rules, size_t rules_len, float previous, int32_t has_previous, float time, float *links, size_t links_len, RmSlice_u8 scratch, size_t *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_controls_apply_pressure_f32(const float *elevations, size_t elevations_len, const float *fixed, size_t fixed_len, const float *simple, size_t simple_len, const float *rules, size_t rules_len, const float *heads, size_t heads_len, float *links, size_t links_len, RmSlice_u8 scratch, size_t *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_controls_apply_rules_f32(const float *elevations, size_t elevations_len, const float *fixed, size_t fixed_len, const float *simple, size_t simple_len, const float *rules, size_t rules_len, const float *heads, size_t heads_len, float time, const float *links, float *next, size_t links_len, RmSlice_u8 scratch, size_t *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_bulk_decay_f32(float c0, float k, float time, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_wall_rate_first_order_f32(float kw, float kf, float radius, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_node_mix_f32(const float *flows, const float *concs, size_t len, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pipe_travel_time_f32(float length, float diameter, float flow, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pipe_step_outlet_lag_f32(float c_old, float c_new, float k, float travel_time, float time, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_tank_cmix_step_f32(float volume, float conc, float c_in, float inflow, float outflow, float dt, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_tank_fifo_outflow_f32(const float *volumes, const float *concs, size_t len, float out_volume, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_tank_lifo_outflow_f32(const float *volumes, const float *concs, size_t len, float out_volume, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_tank_event_time_lin_f32(const RmTank_f32 *tank, float level, float target, float inflow, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_curve_tank_event_time_lin_f32(const float (*curve)[2], size_t curve_len, float level, float target, float inflow, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_event_step_f32(float dt, float event, int32_t has_event, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_pattern_read_f32(const uint8_t *text, size_t text_len, const uint8_t *id, size_t id_len, float *out, size_t out_len, size_t *count, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_curve_read_f32(const uint8_t *text, size_t text_len, const uint8_t *id, size_t id_len, float (*out)[2], size_t out_len, size_t *count, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_pump_read_f32(const uint8_t *text, size_t text_len, size_t index, RmInpPump_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_valve_read_f32(const uint8_t *text, size_t text_len, size_t index, RmInpValve_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_times_read_f32(const uint8_t *text, size_t text_len, RmInpTimes_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_length_factor_f32(int32_t units, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_diameter_factor_f32(int32_t units, float *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_convert_si_f32(int32_t units, RmInpTables_f32 tables, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_inp_write_f32(RmInpOptions options, RmInpTables_f32 tables, uint8_t *out, size_t out_len, size_t *written, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_hazen_williams_loss_rhw_f32(float q, float length, float diameter, float c, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_darcy_weisbach_loss_cw_f32(float q, float length, float diameter, float roughness, float viscosity, float (*out)[2], RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_sparse_pcg_solve_f32(const size_t *row_ptr, size_t row_ptr_len, const size_t *col, const float *val, size_t nnz, const float *b, size_t n, float *x, float *work, size_t work_len, float tol, size_t max_iter, size_t *out, RmFluidnetworkErrorDetail *detail);
int32_t rm_fluidnetwork_error_kind(int32_t code);
const char *rm_fluidnetwork_error_kind_name(int32_t code);
const char *rm_fluidnetwork_version(void);


int32_t rm_fluidnetwork_reynolds_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_darcy_friction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_colebrook_friction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_churchill_friction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_haaland_friction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_darcy_weisbach_loss_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_emitter_flow_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pressure_demand_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_hazen_williams_resistance_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_hazen_williams_loss_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_manning_loss_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_minor_loss_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pump_curve_one_point_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pump_gain_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pump_flow_at_head_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_bulk_decay_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_wall_rate_first_order_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pipe_travel_time_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_pipe_step_outlet_lag_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_tank_cmix_step_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_hazen_williams_loss_rhw_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluidnetwork_darcy_weisbach_loss_cw_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_reynolds_f32_u(rm_measured_f32 q, rm_measured_f32 diameter, rm_measured_f32 viscosity, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_darcy_friction_factor_f32_u(rm_measured_f32 re, rm_measured_f32 rel_roughness, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_colebrook_friction_factor_f32_u(rm_measured_f32 re, rm_measured_f32 rel_roughness, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_churchill_friction_factor_f32_u(rm_measured_f32 re, rm_measured_f32 rel_roughness, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_haaland_friction_factor_f32_u(rm_measured_f32 re, rm_measured_f32 rel_roughness, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_darcy_weisbach_loss_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 roughness, rm_measured_f32 viscosity, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_emitter_flow_f32_u(rm_measured_f32 coefficient, rm_measured_f32 exponent, rm_measured_f32 pressure, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_pressure_demand_f32_u(rm_measured_f32 required, rm_measured_f32 p_min, rm_measured_f32 p_required, rm_measured_f32 pressure, rm_measured_f32 exponent, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_hazen_williams_resistance_f32_u(rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 c, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_hazen_williams_loss_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 c, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_manning_loss_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 n, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_minor_loss_f32_u(rm_measured_f32 q, rm_measured_f32 diameter, rm_measured_f32 k, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_pump_curve_one_point_f32_u(rm_measured_f32 flow, rm_measured_f32 head, rm_fluid_network_result3_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_pump_gain_f32_u(rm_measured_f32 h0, rm_measured_f32 r, rm_measured_f32 c, rm_measured_f32 speed, rm_measured_f32 q, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_pump_flow_at_head_f32_u(rm_measured_f32 h0, rm_measured_f32 r, rm_measured_f32 c, rm_measured_f32 speed, rm_measured_f32 head, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_bulk_decay_f32_u(rm_measured_f32 c0, rm_measured_f32 k, rm_measured_f32 time, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_wall_rate_first_order_f32_u(rm_measured_f32 kw, rm_measured_f32 kf, rm_measured_f32 radius, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_pipe_travel_time_f32_u(rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 flow, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_pipe_step_outlet_lag_f32_u(rm_measured_f32 c_old, rm_measured_f32 c_new, rm_measured_f32 k, rm_measured_f32 travel_time, rm_measured_f32 time, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_tank_cmix_step_f32_u(rm_measured_f32 volume, rm_measured_f32 conc, rm_measured_f32 c_in, rm_measured_f32 inflow, rm_measured_f32 outflow, rm_measured_f32 dt, rm_measured_out_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_hazen_williams_loss_rhw_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 c, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);

int32_t rm_fluid_network_darcy_weisbach_loss_cw_f32_u(rm_measured_f32 q, rm_measured_f32 length, rm_measured_f32 diameter, rm_measured_f32 roughness, rm_measured_f32 viscosity, rm_fluid_network_result2_f32 *out, RmFluidnetworkErrorDetail *detail);
