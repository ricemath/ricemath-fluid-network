# X32: remaining .inp sections, unit conversion, .inp writer

`src/inp.rs` reads six sections and skips the others. No function in `src/` read patterns, curves, pumps,
valves or times, converted units of a whole network, or wrote a file. No licence or decision forbids them.
All are in `src/inp_sections.rs` (`ricemath_fluid_network::inp_sections`). No source text of a solver was
read; the layout rules are those of `src/inp.rs`. Unit definitions: 1 ft = 0.3048 m, 1 inch = 0.0254 m (exact).

## Sections

- **patterns**: built, `inp_pattern_read<T: Float>(text: &str, id: &str, out: &mut [T]) -> Result<usize, Error>`.
- **curves**: built, `inp_curve_read<T: Float>(text: &str, id: &str, out: &mut [[T; 2]]) -> Result<usize, Error>`.
- **pumps**: built, `inp_pump_read<T: Float>(text: &str, index: usize) -> Result<Option<InpPump<'_, T>>, Error>`.
- **valves**: built, `inp_valve_read<T: Float>(text: &str, index: usize) -> Result<Option<InpValve<'_, T>>, Error>`.
- **times**: built, `inp_times_read<T: Float>(text: &str) -> Result<InpTimes<T>, Error>` (seconds).
- **controls section**: left out; the typed controls are in `src/controls.rs` and have no text form in the spec.

## Unit conversion

- **flow factor**: already present, `flow_unit_factor<T: Float>(units: FlowUnits) -> T`.
- **length factor**: built, `inp_length_factor<T: Float>(units: FlowUnits) -> T`.
- **pipe diameter factor**: built, `inp_diameter_factor<T: Float>(units: FlowUnits) -> T`.
- **whole network to SI**: built, `inp_convert_si<T: Float>(units: FlowUnits, tables: &mut InpTables<'_, '_, T>) -> Result<(), Error>`.
- **roughness (Darcy-Weisbach), pump curves, power, pressure units**: left out; they need a unit table whose source was not read.

## Writer

- **writer of the six core sections**: built, `inp_write<T: Float>(options: InpOptions, tables: &InpTables<'_, '_, T>, out: &mut [u8]) -> Result<usize, Error>`.
- **writer of patterns, curves, pumps, valves, times**: left out; later work.

Tests: `tests/inp_sections.rs`. Reference values are the exact unit definitions above and the text of the
test files. Other language ports read this file.
