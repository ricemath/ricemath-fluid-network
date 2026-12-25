Start: read AGENTS.md, survey ada/ excel/ r/ for 42 missing functions; work language by language.
R: added wrappers for 16 scalar/array funcs + 7 uncertain forms in wrap.c, other.R, NAMESPACE. Next: R tests, build, then inp complex funcs, Ada, Excel
R: tests written r/tests/testthat/test-quality.R; building capi (/tmp/capi_build.log)
R: all but controls_* done (exceptions OPEN in coverage test). Next: CHANGELOG/docs, then Ada pump_gain/flow_at_head uncertain + inp, Excel
- Excel: 15 functions added over the wasm package (node_mix, tank_fifo/lifo_outflow, event_step, inp pump/valve/pattern/write, quality functions, event times); x31.test.ts; docs/excel.md rows. Open: controls_*, pump_gain_u, pump_flow_at_head_u, inp_convert_si, inp_curve_read. Ada not started.
