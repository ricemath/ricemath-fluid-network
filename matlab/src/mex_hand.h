/* Hand-written adapters for text and table functions; included once per precision.
 * Define HT (double or float) and SUF (empty or _f32) before the include. */
#define CAT_(a, b) a##b
#define CAT2_(a, b) CAT_(a, b)
#define S(name) CAT2_(name, SUF)
/* Widen a value without a cast that is redundant for the double pass. */
static double S(to_wide)(HT value) { return S(widen_value)(value); }
static HT S(from_wide)(double value) { return S(narrow_value)(value); }
static HT *S(take_matrix)(const mxArray *arg, size_t width, size_t *count) {
    *count = vector_count(arg, width);
    HT *values = mxCalloc(*count * width + 1, sizeof(HT));
    for (size_t k = 0; k < *count * width; ++k) {
        values[k] = S(from_wide)(read_number(arg, width == 1 ? k : k / width + (k % width) * *count));
    }
    return values;
}
static mxArray *S(put_matrix)(const HT *values, size_t count, size_t width) {
    mxArray *out = mxCreateDoubleMatrix((mwSize)count, (mwSize)width, mxREAL);
    for (size_t k = 0; k < count * width; ++k) {
        ((double *)mxGetData(out))[k / width + (k % width) * count] = S(to_wide)(values[k]);
    }
    return out;
}
static mxArray *S(controls_result)(size_t changed, const char *field, const HT *links,
                                   size_t count) {
    const char *names[] = {"changed", field};
    mxArray *out = mxCreateStructMatrix(1, 1, 2, names);
    mxSetField(out, 0, "changed", mxCreateDoubleScalar((double)changed));
    mxSetField(out, 0, field, S(put_matrix)(links, count, 2));
    return out;
}
typedef struct { HT *elevations; HT *fixed; HT *simple; HT *rules;
                 size_t n_elevations; size_t n_fixed; size_t n_simple; size_t n_rules; } S(Set);
static S(Set) S(take_set)(const mxArray **args) {
    S(Set) set = {0};
    set.elevations = S(take_matrix)(args[0], 1, &set.n_elevations);
    set.fixed = S(take_matrix)(args[1], 1, &set.n_fixed);
    set.simple = S(take_matrix)(args[2], 1, &set.n_simple);
    set.rules = S(take_matrix)(args[3], 1, &set.n_rules);
    return set;
}
static size_t S(set_size)(const S(Set) *set, size_t links) {
    return set->n_elevations + set->n_fixed + set->n_simple + set->n_rules + 2 * links;
}
static void S(free_set)(S(Set) *set) {
    mxFree(set->elevations); mxFree(set->fixed); mxFree(set->simple); mxFree(set->rules);
}
static int32_t S(adapt_controls_apply_time)(const mxArray **args, mxArray **result,
                                            RmFluidnetworkErrorDetail *detail) {
    S(Set) set = S(take_set)(args);
    const int32_t has_previous = mxGetNumberOfElements(args[4]) != 0;
    const HT previous = has_previous ? S(from_wide)(scalar_number(args[4])) : (HT)0;
    const HT time = S(from_wide)(scalar_number(args[5]));
    size_t n_links = 0;
    HT *links = S(take_matrix)(args[6], 2, &n_links);
    const size_t bytes = scratch_bytes(S(set_size)(&set, n_links)) + 1024;
    RmSlice_u8 scratch = {mxCalloc(bytes, 1), bytes};
    size_t changed = 0;
    const int32_t status = S(rm_fluidnetwork_controls_apply_time)(
        set.elevations, set.n_elevations, set.fixed, set.n_fixed, set.simple, set.n_simple,
        set.rules, set.n_rules, previous, has_previous, time, links, n_links, scratch, &changed,
        detail);
    *result = S(controls_result)(changed, "links", links, n_links);
    mxFree(scratch.data); mxFree(links); S(free_set)(&set);
    return status;
}
static int32_t S(adapt_controls_apply_pressure)(const mxArray **args, mxArray **result,
                                                RmFluidnetworkErrorDetail *detail) {
    S(Set) set = S(take_set)(args);
    size_t n_heads = 0;
    HT *heads = S(take_matrix)(args[4], 1, &n_heads);
    size_t n_links = 0;
    HT *links = S(take_matrix)(args[5], 2, &n_links);
    const size_t bytes = scratch_bytes(S(set_size)(&set, n_links)) + 1024;
    RmSlice_u8 scratch = {mxCalloc(bytes, 1), bytes};
    size_t changed = 0;
    const int32_t status = S(rm_fluidnetwork_controls_apply_pressure)(
        set.elevations, set.n_elevations, set.fixed, set.n_fixed, set.simple, set.n_simple,
        set.rules, set.n_rules, heads, n_heads, links, n_links, scratch, &changed, detail);
    *result = S(controls_result)(changed, "links", links, n_links);
    mxFree(scratch.data); mxFree(links); mxFree(heads); S(free_set)(&set);
    return status;
}
static int32_t S(adapt_controls_apply_rules)(const mxArray **args, mxArray **result,
                                             RmFluidnetworkErrorDetail *detail) {
    S(Set) set = S(take_set)(args);
    size_t n_heads = 0;
    HT *heads = S(take_matrix)(args[4], 1, &n_heads);
    const HT time = S(from_wide)(scalar_number(args[5]));
    size_t n_links = 0;
    HT *links = S(take_matrix)(args[6], 2, &n_links);
    HT *next = mxCalloc(2 * n_links + 1, sizeof(HT));
    const size_t bytes = scratch_bytes(S(set_size)(&set, 2 * n_links)) + 1024;
    RmSlice_u8 scratch = {mxCalloc(bytes, 1), bytes};
    size_t changed = 0;
    const int32_t status = S(rm_fluidnetwork_controls_apply_rules)(
        set.elevations, set.n_elevations, set.fixed, set.n_fixed, set.simple, set.n_simple,
        set.rules, set.n_rules, heads, n_heads, time, links, next, n_links, scratch, &changed,
        detail);
    *result = S(controls_result)(changed, "next", next, n_links);
    mxFree(scratch.data); mxFree(next); mxFree(links); mxFree(heads); S(free_set)(&set);
    return status;
}
static int32_t S(adapt_inp_times_read)(const mxArray **args, mxArray **result,
                                       RmFluidnetworkErrorDetail *detail) {
    size_t length = 0;
    char *text = text_copy(args[0], &length);
    S(RmInpTimes) out = {0};
    const int32_t status = S(rm_fluidnetwork_inp_times_read)((const uint8_t *)text, length, &out,
                                                             detail);
    const char *names[] = {"duration", "hydraulic_step", "pattern_step"};
    *result = mxCreateStructMatrix(1, 1, 3, names);
    mxSetField(*result, 0, "duration", mxCreateDoubleScalar(S(to_wide)(out.duration)));
    mxSetField(*result, 0, "hydraulic_step", mxCreateDoubleScalar(S(to_wide)(out.hydraulic_step)));
    mxSetField(*result, 0, "pattern_step", mxCreateDoubleScalar(S(to_wide)(out.pattern_step)));
    mxFree(text);
    return status;
}
static int32_t S(adapt_inp_pattern_read)(const mxArray **args, mxArray **result,
                                         RmFluidnetworkErrorDetail *detail) {
    size_t length = 0;
    size_t id_length = 0;
    char *text = text_copy(args[0], &length);
    char *id = text_copy(args[1], &id_length);
    HT *values = mxCalloc(length + 1, sizeof(HT));
    size_t count = 0;
    const int32_t status = S(rm_fluidnetwork_inp_pattern_read)(
        (const uint8_t *)text, length, (const uint8_t *)id, id_length, values, length + 1, &count,
        detail);
    *result = S(put_matrix)(values, status == 0 ? count : 0, 1);
    mxFree(values); mxFree(id); mxFree(text);
    return status;
}
static int32_t S(adapt_inp_curve_read)(const mxArray **args, mxArray **result,
                                       RmFluidnetworkErrorDetail *detail) {
    size_t length = 0;
    size_t id_length = 0;
    char *text = text_copy(args[0], &length);
    char *id = text_copy(args[1], &id_length);
    HT (*pairs)[2] = mxCalloc(length + 1, sizeof(*pairs));
    size_t count = 0;
    const int32_t status = S(rm_fluidnetwork_inp_curve_read)(
        (const uint8_t *)text, length, (const uint8_t *)id, id_length, pairs, length + 1, &count,
        detail);
    *result = S(put_matrix)(&pairs[0][0], status == 0 ? count : 0, 2);
    mxFree(pairs); mxFree(id); mxFree(text);
    return status;
}
static int32_t S(adapt_inp_pump_read)(const mxArray **args, mxArray **result,
                                      RmFluidnetworkErrorDetail *detail) {
    size_t length = 0;
    char *text = text_copy(args[0], &length);
    const size_t index = read_size_t(scalar_number(args[1]));
    S(RmInpPump) out = {0};
    const int32_t status = S(rm_fluidnetwork_inp_pump_read)((const uint8_t *)text, length, index,
                                                            &out, detail);
    const char *names[] = {"found", "id", "node1", "node2", "curve", "has_power", "power",
                           "speed"};
    *result = mxCreateStructMatrix(1, 1, 8, names);
    mxSetField(*result, 0, "found", mxCreateDoubleScalar((double)out.found));
    mxSetField(*result, 0, "id", text_value(out.id));
    mxSetField(*result, 0, "node1", text_value(out.node1));
    mxSetField(*result, 0, "node2", text_value(out.node2));
    mxSetField(*result, 0, "curve", text_value(out.curve));
    mxSetField(*result, 0, "has_power", mxCreateDoubleScalar((double)out.has_power));
    mxSetField(*result, 0, "power", mxCreateDoubleScalar(S(to_wide)(out.power)));
    mxSetField(*result, 0, "speed", mxCreateDoubleScalar(S(to_wide)(out.speed)));
    mxFree(text);
    return status;
}
static int32_t S(adapt_inp_valve_read)(const mxArray **args, mxArray **result,
                                       RmFluidnetworkErrorDetail *detail) {
    size_t length = 0;
    char *text = text_copy(args[0], &length);
    const size_t index = read_size_t(scalar_number(args[1]));
    S(RmInpValve) out = {0};
    const int32_t status = S(rm_fluidnetwork_inp_valve_read)((const uint8_t *)text, length, index,
                                                             &out, detail);
    const char *names[] = {"found", "id", "node1", "node2", "diameter", "kind", "setting",
                           "minor_loss"};
    *result = mxCreateStructMatrix(1, 1, 8, names);
    mxSetField(*result, 0, "found", mxCreateDoubleScalar((double)out.found));
    mxSetField(*result, 0, "id", text_value(out.id));
    mxSetField(*result, 0, "node1", text_value(out.node1));
    mxSetField(*result, 0, "node2", text_value(out.node2));
    mxSetField(*result, 0, "diameter", mxCreateDoubleScalar(S(to_wide)(out.diameter)));
    mxSetField(*result, 0, "kind", mxCreateDoubleScalar((double)out.kind));
    mxSetField(*result, 0, "setting", mxCreateDoubleScalar(S(to_wide)(out.setting)));
    mxSetField(*result, 0, "minor_loss", mxCreateDoubleScalar(S(to_wide)(out.minor_loss)));
    mxFree(text);
    return status;
}
/* Tables are matrices: junctions N-by-2, reservoirs N-by-1, tanks N-by-5, pipes N-by-7. */
static int32_t S(adapt_inp_convert_si)(const mxArray **args, mxArray **result,
                                       RmFluidnetworkErrorDetail *detail) {
    const int32_t units = read_int32_t(scalar_number(args[0]));
    const mxArray *tables = args[1];
    size_t n_j = 0, n_r = 0, n_t = 0, n_p = 0;
    HT *vj = S(take_matrix)(member_array(tables, "junctions"), 2, &n_j);
    HT *vr = S(take_matrix)(member_array(tables, "reservoirs"), 1, &n_r);
    HT *vt = S(take_matrix)(member_array(tables, "tanks"), 5, &n_t);
    HT *vp = S(take_matrix)(member_array(tables, "pipes"), 7, &n_p);
    S(RmJunction) *junctions = mxCalloc(n_j + 1, sizeof(*junctions));
    S(RmFixedHead) *reservoirs = mxCalloc(n_r + 1, sizeof(*reservoirs));
    S(RmTank) *tanks = mxCalloc(n_t + 1, sizeof(*tanks));
    S(RmPipe) *pipes = mxCalloc(n_p + 1, sizeof(*pipes));
    for (size_t k = 0; k < n_j; ++k) {
        junctions[k].elevation = vj[2 * k]; junctions[k].demand = vj[2 * k + 1];
    }
    for (size_t k = 0; k < n_r; ++k) { reservoirs[k].head = vr[k]; }
    for (size_t k = 0; k < n_t; ++k) {
        tanks[k].elevation = vt[5 * k]; tanks[k].init_level = vt[5 * k + 1];
        tanks[k].min_level = vt[5 * k + 2]; tanks[k].max_level = vt[5 * k + 3];
        tanks[k].diameter = vt[5 * k + 4];
    }
    for (size_t k = 0; k < n_p; ++k) {
        pipes[k].start = read_size_t(S(to_wide)(vp[7 * k])); pipes[k].end = read_size_t(S(to_wide)(vp[7 * k + 1]));
        pipes[k].length = vp[7 * k + 2]; pipes[k].diameter = vp[7 * k + 3];
        pipes[k].roughness = vp[7 * k + 4]; pipes[k].minor_loss = vp[7 * k + 5];
        pipes[k].open = read_int32_t(S(to_wide)(vp[7 * k + 6]));
    }
    RmText *no_ids = mxCalloc(1, sizeof(*no_ids));
    const size_t bytes = scratch_bytes(n_j + n_r + n_t + n_p) * 4 + 1024;
    RmSlice_u8 scratch = {mxCalloc(bytes, 1), bytes};
    S(RmInpTables) set = {{no_ids, 0}, {junctions, n_j}, {no_ids, 0}, {reservoirs, n_r},
                          {no_ids, 0}, {tanks, n_t}, {no_ids, 0}, {pipes, n_p}, scratch};
    const int32_t status = S(rm_fluidnetwork_inp_convert_si)(units, set, detail);
    for (size_t k = 0; k < n_j; ++k) {
        vj[2 * k] = junctions[k].elevation; vj[2 * k + 1] = junctions[k].demand;
    }
    for (size_t k = 0; k < n_r; ++k) { vr[k] = reservoirs[k].head; }
    for (size_t k = 0; k < n_t; ++k) {
        vt[5 * k] = tanks[k].elevation; vt[5 * k + 1] = tanks[k].init_level;
        vt[5 * k + 2] = tanks[k].min_level; vt[5 * k + 3] = tanks[k].max_level;
        vt[5 * k + 4] = tanks[k].diameter;
    }
    for (size_t k = 0; k < n_p; ++k) {
        vp[7 * k + 2] = pipes[k].length; vp[7 * k + 3] = pipes[k].diameter;
    }
    const char *names[] = {"junctions", "reservoirs", "tanks", "pipes"};
    *result = mxCreateStructMatrix(1, 1, 4, names);
    mxSetField(*result, 0, "junctions", S(put_matrix)(vj, n_j, 2));
    mxSetField(*result, 0, "reservoirs", S(put_matrix)(vr, n_r, 1));
    mxSetField(*result, 0, "tanks", S(put_matrix)(vt, n_t, 5));
    mxSetField(*result, 0, "pipes", S(put_matrix)(vp, n_p, 7));
    mxFree(scratch.data); mxFree(no_ids); mxFree(pipes); mxFree(tanks); mxFree(reservoirs);
    mxFree(junctions); mxFree(vp); mxFree(vt); mxFree(vr); mxFree(vj);
    return status;
}
#undef S
#undef CAT2_
#undef CAT_
