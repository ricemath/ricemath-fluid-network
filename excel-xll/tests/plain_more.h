/* Included only by harness.c. Each added function is called through the XLL and compared bit
 * for bit with the same call of the C library; one invalid input for each gives a worksheet error. */
#ifndef FLUIDNETWORK_XLL_TEST_PLAIN_MORE_H
#define FLUIDNETWORK_XLL_TEST_PLAIN_MORE_H
typedef XLOPER12 *(WINAPI *FnDDD)(double, double, double);
typedef XLOPER12 *(WINAPI *FnD)(double);
typedef XLOPER12 *(WINAPI *FnQQ)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *FnQQD)(XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *FnQD)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *FnQ)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *FnCT)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double);
typedef XLOPER12 *(WINAPI *FnCP)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *FnCR)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
static void pm_check_at(int line, int ok) { if (!ok) { (void)fprintf(stderr, "plain_more line %d\n", line); } check(ok); }
#define PM_CHECK(x) pm_check_at(__LINE__, (x) ? 1 : 0)
#define PM_LOAD(type, dll, name) pm_load_##type(dll, name)
#define PM_LOADER(type) static type pm_load_##type(HMODULE dll, const char *name) { type f = NULL; load(dll, name, (void *)&f, sizeof f); return f; }
PM_LOADER(FnDDD) PM_LOADER(FnD) PM_LOADER(FnQQ) PM_LOADER(FnQQD) PM_LOADER(FnQD) PM_LOADER(FnQ) PM_LOADER(FnCT) PM_LOADER(FnCP) PM_LOADER(FnCR)
static XLOPER12 pm_range(const double *a, size_t n, XLOPER12 *cells) {
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.val.num = a[i], .xltype = xltypeNum}; }
    return (XLOPER12){.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti};
}
static XLOPER12 pm_text(const char *s, XCHAR *buf) {
    size_t n = strlen(s); buf[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buf[i + 1] = (XCHAR)(unsigned char)s[i]; }
    return (XLOPER12){.val.str = buf, .xltype = xltypeStr};
}
static void pm_same_at(int line, const XLOPER12 *v, const double *expected, size_t n) {
    int before = failures;
    if (n == 1 && v != NULL && v->xltype == xltypeNum) {
        uint64_t x = 0; uint64_t y = 0; memcpy(&x, &v->val.num, 8); memcpy(&y, expected, 8); PM_CHECK(x == y);
    } else { bits(v, expected, n); }
    if (failures != before) { (void)fprintf(stderr, "plain_more value mismatch at line %d\n", line); }
}
#define pm_same(v, e, n) pm_same_at(__LINE__, v, e, n)
static int pm_is_err(const XLOPER12 *x) { return x != NULL && x->xltype == xltypeErr; }
#define pm_fails(x) PM_CHECK(pm_is_err(x))
static void pm_quality(HMODULE dll) {
    FnDDD step = PM_LOAD(FnDDD, dll, "xll_event_step"); FnQQ mix = PM_LOAD(FnQQ, dll, "xll_node_mix"); FnQQD fifo = PM_LOAD(FnQQD, dll, "xll_tank_fifo_outflow"); FnQQD lifo = PM_LOAD(FnQQD, dll, "xll_tank_lifo_outflow");
    
    if (step == NULL || mix == NULL || fifo == NULL || lifo == NULL) { return; }
    double v = 0; const double flows[] = {1, 2, 3}; const double concs[] = {10, 20, 30}; const double volumes[] = {5, 5, 4}; const double short_list[] = {10, 20};
    XLOPER12 c1[3]; XLOPER12 c2[3]; XLOPER12 c3[3]; XLOPER12 c4[2];
    XLOPER12 f = pm_range(flows, 3, c1); XLOPER12 c = pm_range(concs, 3, c2); XLOPER12 vol = pm_range(volumes, 3, c3); XLOPER12 shorter = pm_range(short_list, 2, c4);
    PM_CHECK(rm_fluidnetwork_event_step(10, 4, 1, &v, NULL) == 0); pm_same(step(10.0, 4.0, 1.0), &v, 1);
    PM_CHECK(rm_fluidnetwork_event_step(10, 4, 0, &v, NULL) == 0); pm_same(step(10.0, 4.0, 0.0), &v, 1);
    pm_fails(step(10.0, 4.0, 2.0)); pm_fails(step(-1.0, 4.0, 1.0));
    PM_CHECK(rm_fluidnetwork_node_mix(flows, concs, 3, &v, NULL) == 0); pm_same(mix(&f, &c), &v, 1); pm_fails(mix(&f, &shorter));
    PM_CHECK(rm_fluidnetwork_tank_fifo_outflow(volumes, concs, 3, 7, &v, NULL) == 0); pm_same(fifo(&vol, &c, 7.0), &v, 1); pm_fails(fifo(&vol, &shorter, 7.0)); pm_fails(fifo(&vol, &c, -1.0));
    PM_CHECK(rm_fluidnetwork_tank_lifo_outflow(volumes, concs, 3, 7, &v, NULL) == 0); pm_same(lifo(&vol, &c, 7.0), &v, 1); pm_fails(lifo(&vol, &shorter, 7.0)); pm_fails(lifo(&vol, &c, -1.0));
}
static void pm_factors(HMODULE dll) {
    FnD length = PM_LOAD(FnD, dll, "xll_inp_length_factor"); FnD diameter = PM_LOAD(FnD, dll, "xll_inp_diameter_factor"); double v = 0;
    if (length == NULL || diameter == NULL) { return; }
    for (int u = 0; u < 10; ++u) {
        PM_CHECK(rm_fluidnetwork_inp_length_factor(u, &v, NULL) == 0); pm_same(length((double)u), &v, 1);
        PM_CHECK(rm_fluidnetwork_inp_diameter_factor(u, &v, NULL) == 0); pm_same(diameter((double)u), &v, 1);
    }
    pm_fails(length(10.0)); pm_fails(diameter(-1.0));
}
static const char pm_inp[] = "[TIMES]\nDuration 24:00\nHydraulic Timestep 1:00\nPattern Timestep 2:00\n\n[PATTERNS]\nP1 1.0 0.5 2.0\n\n[PUMPS]\nPU1 N1 N2 HEAD C1\n\n[VALVES]\nV1 N2 N3 300 PRV 40 0\n";
static void pm_pump_valve(HMODULE dll, XLOPER12 *t, const uint8_t *text, size_t len);
static void pm_read(HMODULE dll) {
    FnQ times = PM_LOAD(FnQ, dll, "xll_inp_times_read"); FnQQ pattern = PM_LOAD(FnQQ, dll, "xll_inp_pattern_read"); 
    if (times == NULL || pattern == NULL) { return; }
    const uint8_t *text = (const uint8_t *)pm_inp; size_t len = strlen(pm_inp);
    XCHAR *wide = malloc((len + 1) * sizeof *wide); XCHAR id_buf[8]; XCHAR bad_buf[8]; if (wide == NULL) { PM_CHECK(0); return; }
    XLOPER12 t = pm_text(pm_inp, wide); XLOPER12 id = pm_text("P1", id_buf); XLOPER12 missing = pm_text("ZZ", bad_buf);
    RmInpTimes rt = {0}; PM_CHECK(rm_fluidnetwork_inp_times_read(text, len, &rt, NULL) == 0);
    const double times_expected[] = {rt.duration, rt.hydraulic_step, rt.pattern_step}; pm_same(times(&t), times_expected, 3);
    double mult[16]; size_t count = 0; PM_CHECK(rm_fluidnetwork_inp_pattern_read(text, len, (const uint8_t *)"P1", 2, mult, 16, &count, NULL) == 0 && count == 3);
    pm_same(pattern(&t, &id), mult, count); PM_CHECK(rm_fluidnetwork_inp_pattern_read(text, len, (const uint8_t *)"ZZ", 2, mult, 16, &count, NULL) == 0 && count == 0);
    { const XLOPER12 *none = pattern(&t, &missing); PM_CHECK(none != NULL && none->xltype == xltypeNum && none->val.num == 0); }
    { XLOPER12 hole = {.xltype = xltypeErr}; XLOPER12 bad = {.val.array = {&hole, 1, 1}, .xltype = xltypeMulti}; pm_fails(pattern(&t, &bad)); }
    pm_pump_valve(dll, &t, text, len);
    free(wide);
}
static void pm_pump_valve(HMODULE dll, XLOPER12 *t, const uint8_t *text, size_t len) {
    FnQD pump = PM_LOAD(FnQD, dll, "xll_inp_pump_read"); FnQD valve = PM_LOAD(FnQD, dll, "xll_inp_valve_read");
    if (pump == NULL || valve == NULL) { return; }
    RmInpPump rp = {0}; PM_CHECK(rm_fluidnetwork_inp_pump_read(text, len, 0, &rp, NULL) == 0 && rp.found == 1);
    const double pe[] = {1, (double)(rp.id.data - text), (double)rp.id.len, (double)(rp.node1.data - text), (double)rp.node1.len, (double)(rp.node2.data - text), (double)rp.node2.len,
                   (double)(rp.curve.data - text), (double)rp.curve.len, (double)rp.has_power, rp.power, rp.speed};
    pm_same(pump(t, 0.0), pe, 12); pm_fails(pump(t, -1.0));
    RmInpValve rv = {0}; PM_CHECK(rm_fluidnetwork_inp_valve_read(text, len, 0, &rv, NULL) == 0 && rv.found == 1);
    const double ve[] = {1, (double)(rv.id.data - text), (double)rv.id.len, (double)(rv.node1.data - text), (double)rv.node1.len, (double)(rv.node2.data - text), (double)rv.node2.len,
                   rv.diameter, (double)rv.kind, rv.setting, rv.minor_loss};
    pm_same(valve(t, 0.0), ve, 11); pm_fails(valve(t, 0.5));
}
static void pm_tables(HMODULE dll) {
    FnQD convert = PM_LOAD(FnQD, dll, "xll_inp_convert_si"); FnQQ write = PM_LOAD(FnQQ, dll, "xll_inp_write");
    if (convert == NULL || write == NULL) { return; }
    /* One junction, one reservoir, one tank, one pipe; the ids are the letters of "ABCD". */
    const double bare[] = {1, 1, 1, 1, 10, 5, 20, 1, 5, 12, 6, 4, 0, 1, 100, 0.3, 120, 0, 1};
    const double with_ids[] = {1, 1, 1, 1, 0, 1, 10, 5, 1, 1, 20, 2, 1, 1, 5, 12, 6, 4, 3, 1, 0, 1, 100, 0.3, 120, 0, 1, 0, 0};
    RmText ids[4] = {{(const uint8_t *)"A", 1}, {(const uint8_t *)"B", 1}, {(const uint8_t *)"C", 1}, {(const uint8_t *)"D", 1}};
    RmJunction j[1] = {{10, 5}}; RmFixedHead fx[1] = {{20}}; RmTank tk[1] = {{1, 5, 12, 6, 4}}; RmPipe pp[1] = {{0, 1, 100, 0.3, 120, 0, 1}}; uint8_t scratch[4096];
    RmInpTables t = {{&ids[0], 1}, {j, 1}, {&ids[1], 1}, {fx, 1}, {&ids[2], 1}, {tk, 1}, {&ids[3], 1}, {pp, 1}, {scratch, sizeof scratch}};
    XLOPER12 cells[40]; XLOPER12 r = pm_range(bare, 19, cells); XLOPER12 cells_w[40]; XLOPER12 rw = pm_range(with_ids, 29, cells_w);
    uint8_t text[4096]; size_t written = 0; double expected_text[4096] = {0};
    PM_CHECK(rm_fluidnetwork_inp_write((RmInpOptions){0, 0}, t, text, sizeof text, &written, NULL) == 0);
    for (size_t i = 0; i < written; ++i) { expected_text[i] = text[i]; }
    XCHAR ids_buf[8]; XLOPER12 id_text = pm_text("ABCD", ids_buf);
    pm_same(write(&id_text, &rw), expected_text, written); pm_fails(write(&id_text, &r)); pm_fails(write(&r, &rw));
    PM_CHECK(rm_fluidnetwork_inp_convert_si(0, t, NULL) == 0);
    const double expected[19] = {1, 1, 1, 1, j[0].elevation, j[0].demand, fx[0].head, tk[0].elevation, tk[0].init_level, tk[0].min_level, tk[0].max_level, tk[0].diameter,
                           (double)pp[0].start, (double)pp[0].end, pp[0].length, pp[0].diameter, pp[0].roughness, pp[0].minor_loss, (double)pp[0].open};
    pm_same(convert(&r, 0.0), expected, 19); pm_fails(convert(&r, 10.0)); pm_fails(convert(&r, -1.0));
}
static void pm_controls(HMODULE dll) {
    FnCT at_time = PM_LOAD(FnCT, dll, "xll_controls_apply_time"); FnCP at_pressure = PM_LOAD(FnCP, dll, "xll_controls_apply_pressure"); FnCR at_rules = PM_LOAD(FnCR, dll, "xll_controls_apply_rules");
    if (at_time == NULL || at_pressure == NULL || at_rules == NULL) { return; }
    /* Two junctions, one fixed head, one link; one simple control closes link 0 at time 100; no rules. */
    const double elev[] = {0, 0}; const double fixed[] = {50}; const double simple[] = {0, 1, 0, 2, 0, 0, 100}; const double rules[] = {0}; const double heads[] = {30, 20};
    double links[] = {1, 1}; uint8_t scratch[8192]; size_t changed = 0;
    XLOPER12 ce[2]; XLOPER12 cf[1]; XLOPER12 cs[7]; XLOPER12 cr[1]; XLOPER12 ch[2]; XLOPER12 cl[2];
    XLOPER12 e = pm_range(elev, 2, ce); XLOPER12 f = pm_range(fixed, 1, cf); XLOPER12 s = pm_range(simple, 7, cs); XLOPER12 r = pm_range(rules, 1, cr); XLOPER12 h = pm_range(heads, 2, ch); XLOPER12 l = pm_range(links, 2, cl);
    double after[3] = {0, 1, 1}; memcpy(after + 1, links, sizeof links);
    PM_CHECK(rm_fluidnetwork_controls_apply_time(elev, 2, fixed, 1, simple, 7, rules, 1, 0, 0, 100, after + 1, 1, (RmSlice_u8){scratch, sizeof scratch}, &changed, NULL) == 0); after[0] = (double)changed;
    pm_same(at_time(&e, &f, &s, &r, &l, 0.0, 0.0, 100.0), after, 3); pm_fails(at_time(&e, &f, &s, &r, &l, 0.0, 2.0, 100.0));
    memcpy(after + 1, links, sizeof links);
    PM_CHECK(rm_fluidnetwork_controls_apply_pressure(elev, 2, fixed, 1, simple, 7, rules, 1, heads, 2, after + 1, 1, (RmSlice_u8){scratch, sizeof scratch}, &changed, NULL) == 0); after[0] = (double)changed;
    pm_same(at_pressure(&e, &f, &s, &r, &h, &l), after, 3); pm_fails(at_pressure(&e, &f, &s, &r, &h, &f));
    double next[2] = {links[0], links[1]}; PM_CHECK(rm_fluidnetwork_controls_apply_rules(elev, 2, fixed, 1, simple, 7, rules, 1, heads, 2, 100, links, next, 1, (RmSlice_u8){scratch, sizeof scratch}, &changed, NULL) == 0);
    const double rule_out[3] = {(double)changed, next[0], next[1]}; pm_same(at_rules(&e, &f, &s, &r, &h, &l, 100.0), rule_out, 3); pm_fails(at_rules(&e, &f, &s, &r, &h, &f, 100.0));
}
typedef XLOPER12 *(WINAPI *FnQDDD)(XLOPER12 *, double, double, double);
PM_LOADER(FnQDDD)
static void pm_events(HMODULE dll) {
    FnQDDD tank_event = PM_LOAD(FnQDDD, dll, "xll_tank_event_time_lin"); FnQDDD curve_event = PM_LOAD(FnQDDD, dll, "xll_curve_tank_event_time_lin");
    FnQQ curve_read = PM_LOAD(FnQQ, dll, "xll_inp_curve_read");
    if (tank_event == NULL || curve_event == NULL || curve_read == NULL) { return; }
    const double tank[] = {0, 2, 1, 5, 10}; const RmTank tank_c = {0, 2, 1, 5, 10}; double curve[] = {0, 0, 2, 100, 4, 250}; double out[2]; double *curve_ptr = curve;
    XLOPER12 ct[5]; XLOPER12 cc[6]; XLOPER12 t = pm_range(tank, 5, ct); XLOPER12 c = pm_range(curve, 6, cc); XLOPER12 short_tank = pm_range(tank, 4, ct);
    PM_CHECK(rm_fluidnetwork_tank_event_time_lin(&tank_c, 2, 4, 0.01, &out, NULL) == 0); pm_same(tank_event(&t, 2.0, 4.0, 0.01), out, 2);
    pm_fails(tank_event(&short_tank, 2.0, 4.0, 0.01)); pm_fails(tank_event(&t, 2.0, 4.0, HUGE_VAL));
    PM_CHECK(rm_fluidnetwork_curve_tank_event_time_lin((const double (*)[2])curve_ptr, 3, 1, 3, 0.5, &out, NULL) == 0); pm_same(curve_event(&c, 1.0, 3.0, 0.5), out, 2);
    pm_fails(curve_event(&short_tank, 1.0, 3.0, 0.5)); pm_fails(curve_event(&c, 1.0, 3.0, HUGE_VAL));
    static const char inp[] = "[CURVES]\nC1 0 0\nC1 10 20\n"; XCHAR wide[64]; XCHAR id_buf[8]; XLOPER12 text = pm_text(inp, wide); XLOPER12 id = pm_text("C1", id_buf);
    double pairs[8][2]; size_t count = 0; PM_CHECK(rm_fluidnetwork_inp_curve_read((const uint8_t *)inp, strlen(inp), (const uint8_t *)"C1", 2, pairs, 8, &count, NULL) == 0 && count == 2);
    pm_same(curve_read(&text, &id), &pairs[0][0], 2 * count); XLOPER12 hole = {.xltype = xltypeErr}; XLOPER12 bad = {.val.array = {&hole, 1, 1}, .xltype = xltypeMulti}; pm_fails(curve_read(&text, &bad));
}
static void plain_more(HMODULE dll) { pm_events(dll); pm_quality(dll); pm_factors(dll); pm_read(dll); pm_tables(dll); pm_controls(dll); }
#endif
