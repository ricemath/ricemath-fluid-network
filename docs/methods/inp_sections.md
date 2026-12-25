# Methods: inp_sections

The format subset is written from memory and defined by the module documentation. The EPANET 2.2 user manual was not read.

## inp_pattern_read

Reads the multipliers of the pattern `id` from `[PATTERNS]` into `out` and returns their count. Gap: format not checked against its source.

## inp_curve_read

Reads the (x, y) points of the curve `id` from `[CURVES]` into `out` and returns their count. Gap: same reason.

## inp_pump_read

Reads the pump at zero-based `index` of `[PUMPS]`: its two nodes, the head curve id and the power when given, and the relative speed. `Ok(None)` when there are fewer pumps. Gap: same reason.

## inp_valve_read

Reads the valve at zero-based `index` of `[VALVES]`: nodes, type, size and setting. `Ok(None)` when there are fewer valves. Gap: same reason.

## inp_times_read

Reads `Duration`, `Hydraulic Timestep` and `Pattern Timestep` of `[TIMES]` in seconds. Gap: same reason.

## inp_length_factor

Metres per file length unit: ft for the US flow units, m for the SI flow units. A definition table from the exact foot.

## inp_diameter_factor

Metres per file pipe-diameter unit: inch (0.0254 m) for the US flow units, mm (0.001 m) for the SI flow units. A definition table.

## inp_convert_si

Converts the values of a read network to SI in place: lengths and heads to m (`inp_length_factor`), pipe diameters to m (`inp_diameter_factor`) and flows to m^3/s (`flow_unit_factor`). Each value is multiplied once by its factor. This is a definition of the conversion.

## inp_write

Writes the six core sections (JUNCTIONS, RESERVOIRS, TANKS, PIPES, OPTIONS, END) as text into `out` and returns the bytes written; a buffer that is too small gives an error. Gap: format not checked against its source.
