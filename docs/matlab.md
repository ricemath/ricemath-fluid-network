# MATLAB and Octave

## Status

The `ricemath.fluidnetwork` functions are not published. They call the Rust core through
one MEX gateway and the static C library. The wrapper contains no hydraulic formulas.
The Octave binary package requires Octave 8 or newer and a compatible host architecture
and MEX ABI; rebuild it for a different host. All dimensional inputs use SI units.
Pressure arguments are heads in metres of water. Inputs in the example are synthetic
numbers; results describe mechanics and do not assess network adequacy.

## Build with Octave

From the repository root, use the same static library and gateway commands as the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-network-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidnetwork_mex.mex
```

In Octave, still from the repository root:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
eval(fileread('matlab/examples/example.m'));
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_fluidnetwork_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidnetwork');
```

For normal package use, start a fresh Octave session and use `pkg load ricemath-fluidnetwork`.
The builder requires Python 3 to run `tools/matlab/gen_mex.py --list` for the package index.
It writes the tarball only under `out_dir`, which must be outside the repository.
Staging is temporary and removed on return or error. The archive contains the wrappers,
helpers, compiled MEX, DESCRIPTION, INDEX, both original licence files and COPYING.
There is no install-time compiler step. `pkg uninstall -local ricemath-fluidnetwork`
removes an installed package.

## Build with MATLAB

Build the static library with the cargo command above, then use a supported MATLAB C
compiler. On a Unix host, the gateway command is:

```matlab
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_fluid_network_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_fluidnetwork_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Select the host's static library name and system linker flags on other platforms.
The gate does not run MATLAB: no MATLAB licence is available. MATLAB `checkcode` is an
owner step (D54). Octave's `pkg` commands and `build_pkg` are for Octave only.

## API

The table lists every function in `tools/matlab/gen_mex.py --list`.
Calls use the full namespace shown. For numerical C exports, each listed name also has
an `_f32` twin. MATLAB names have no precision suffix: double inputs select the double
export; any single input (including a numeric field of a scalar struct for slice calls)
selects the single export and single numeric results. The version returns text.

Scalar wrappers accept real, full numeric arrays and broadcast compatible shapes.
A scalar result retains the broadcast input shape. Multiple result entries occupy the
last dimension (a scalar call gives a row). Slice calls use vectors or matrices with
one record per row and return column vectors, or the named struct fields below.
Pointers, lengths, scratch storage and error detail pointers from the C ABI are handled
by the gateway. Inputs are copied; caller arrays are not modified.

| C export | MATLAB call | Arguments in order | Result / fields |
|---|---|---|---|
| `rm_fluidnetwork_version` | `ricemath.fluidnetwork.version()` | none | version text |
| `rm_fluidnetwork_emitter_flow` | `ricemath.fluidnetwork.emitter_flow(coefficient, exponent, pressure)` | coefficient, exponent, pressure | [flow, dflow/dpressure] |
| `rm_fluidnetwork_pressure_demand` | `ricemath.fluidnetwork.pressure_demand(required, p_min, p_required, pressure, exponent)` | required, p_min, p_required, pressure, exponent | [flow, dflow/dpressure] |
| `rm_fluidnetwork_reynolds` | `ricemath.fluidnetwork.reynolds(q, diameter, viscosity)` | q, diameter, viscosity | Re |
| `rm_fluidnetwork_darcy_friction_factor` | `ricemath.fluidnetwork.darcy_friction_factor(re, rel_roughness)` | re, rel_roughness | friction factor |
| `rm_fluidnetwork_darcy_weisbach_loss` | `ricemath.fluidnetwork.darcy_weisbach_loss(q, length, diameter, roughness, viscosity)` | q, length, diameter, roughness, viscosity | [head loss, dhead/dq] |
| `rm_fluidnetwork_colebrook_friction_factor` | `ricemath.fluidnetwork.colebrook_friction_factor(re, rel_roughness)` | re, rel_roughness | [friction factor, df/dRe] |
| `rm_fluidnetwork_churchill_friction_factor` | `ricemath.fluidnetwork.churchill_friction_factor(re, rel_roughness)` | re, rel_roughness | friction factor |
| `rm_fluidnetwork_haaland_friction_factor` | `ricemath.fluidnetwork.haaland_friction_factor(re, rel_roughness)` | re, rel_roughness | friction factor |
| `rm_fluidnetwork_hazen_williams_resistance` | `ricemath.fluidnetwork.hazen_williams_resistance(length, diameter, c)` | length, diameter, c | resistance |
| `rm_fluidnetwork_hazen_williams_loss` | `ricemath.fluidnetwork.hazen_williams_loss(q, length, diameter, c)` | q, length, diameter, c | [head loss, dhead/dq] |
| `rm_fluidnetwork_work_len` | `ricemath.fluidnetwork.work_len(junctions, pipes)` | junctions, pipes | work element count |
| `rm_fluidnetwork_flow_unit_factor` | `ricemath.fluidnetwork.flow_unit_factor(units)` | units | m³/s per flow unit |
| `rm_fluidnetwork_manning_loss` | `ricemath.fluidnetwork.manning_loss(q, length, diameter, n)` | q, length, diameter, n | [head loss, dhead/dq] |
| `rm_fluidnetwork_minor_loss` | `ricemath.fluidnetwork.minor_loss(q, diameter, k)` | q, diameter, k | [head loss, dhead/dq] |
| `rm_fluidnetwork_pipe_loss` | `ricemath.fluidnetwork.pipe_loss(law, pipe, q)` | law, pipe, q | [head loss, dhead/dq] |
| `rm_fluidnetwork_pump_curve_one_point` | `ricemath.fluidnetwork.pump_curve_one_point(flow, head)` | flow, head | [h0, r, c] |
| `rm_fluidnetwork_pump_curve_three_points` | `ricemath.fluidnetwork.pump_curve_three_points(points)` | points | [h0, r, c] |
| `rm_fluidnetwork_pump_gain` | `ricemath.fluidnetwork.pump_gain(curve, speed, q)` | curve, speed, q | [head gain, dhead/dq] |
| `rm_fluidnetwork_pump_flow_at_head` | `ricemath.fluidnetwork.pump_flow_at_head(curve, speed, head)` | curve, speed, head | [flow, dflow/dhead] |
| `rm_fluidnetwork_tank_area` | `ricemath.fluidnetwork.tank_area(tank)` | tank | area |
| `rm_fluidnetwork_tank_volume` | `ricemath.fluidnetwork.tank_volume(tank, level)` | tank, level | volume |
| `rm_fluidnetwork_tank_step` | `ricemath.fluidnetwork.tank_step(tank, level, inflow, dt)` | tank, level, inflow, dt | new level |
| `rm_fluidnetwork_tank_fill_time` | `ricemath.fluidnetwork.tank_fill_time(tank, level, inflow)` | tank, level, inflow | seconds to boundary level |
| `rm_fluidnetwork_ldlt_solve` | `ricemath.fluidnetwork.ldlt_solve(a, b)` | a, b | struct: a, b (factorization and solution) |
| `rm_fluidnetwork_pattern_factor` | `ricemath.fluidnetwork.pattern_factor(factors, step, time)` | factors, step, time | factor |
| `rm_fluidnetwork_check_slices` | `ricemath.fluidnetwork.check_slices(net, work, heads, flows)` | net, work, heads, flows | [] on success |
| `rm_fluidnetwork_gga_solve` | `ricemath.fluidnetwork.gga_solve(net, loss, options)` | net, loss, options | struct: heads, flows, iterations, change |
| `rm_fluidnetwork_curve_tank_volume` | `ricemath.fluidnetwork.curve_tank_volume(curve, level)` | curve, level | volume |
| `rm_fluidnetwork_curve_tank_level` | `ricemath.fluidnetwork.curve_tank_level(curve, volume)` | curve, volume | level |
| `rm_fluidnetwork_curve_tank_fill_time` | `ricemath.fluidnetwork.curve_tank_fill_time(curve, level, inflow)` | curve, level, inflow | seconds to boundary level |
| `rm_fluidnetwork_curve_tank_step` | `ricemath.fluidnetwork.curve_tank_step(curve, level, inflow, dt)` | curve, level, inflow, dt | new level |

Tank scalar wrappers take a scalar struct `tank` with fields `elevation`, `init_level`,
`min_level`, `max_level`, and `diameter`. `pipe_loss` takes a scalar struct `law` with
fields `kind`, `viscosity`, a scalar struct `pipe` with fields `start`, `end`, `length`,
`diameter`, `roughness`, `minor_loss`, `open`, and a flow `q`. Kind is 0 (Hazen-Williams),
1 (Darcy-Weisbach), or 2 (Manning); open is numeric 0 or 1. `pump_gain` and
`pump_flow_at_head` take a three-element vector `curve = [h0, r, c]`. The `points`
argument of `pump_curve_three_points` is a 3-by-2 matrix with [flow, head] rows.
Flow-unit codes are 0 CFS, 1 GPM, 2 MGD, 3 IMGD, 4 AFD, 5 LPS, 6 LPM, 7 MLD,
8 CMH, 9 CMD. For `curve_tank_*`, `curve` is an N-by-2 matrix [level, volume];
`factors` is a vector.

`net` is a scalar struct: `junctions` is N-by-2 [elevation, demand], `fixed` is a
vector of heads, `pipes` is N-by-7 [start, end, length, diameter, roughness, minor loss,
open]. Node indices are zero based, junctions first and then fixed-head nodes.
`options` has scalar fields `tolerance` and `max_iterations`. `loss` is a function
handle `[h, slope] = loss(pipe_index, q)` with a zero-based pipe index; both outputs
must be real scalars. Callback errors retain their original identifier.
`ldlt_solve` takes a flattened row-major coefficient buffer `a` and vector `b`;
the lower triangle is used. The result contains their updated copies.

`eps_run`, `inp_counts`, `inp_read`, `error_kind`, and `error_kind_name` are not
exposed as namespace functions. The first three are listed by the generator's
`--list-skipped`; error helpers are used inside the gateway. See the
[C API](c-api.md) for the complete C surface.

With one output, `result = ricemath.fluidnetwork.reynolds(q, diameter, viscosity)`
throws on failure. The identifier is `ricemath:fluidnetwork:<kind_name>`: kinds include
`invalid_input`, `singular`, `no_convergence`, `no_value`, `parse`, `null_pointer`,
`panic`, and `unknown_error`. Wrapper validation also throws `invalid_input`;
invalid callback results throw `ricemath:fluidnetwork:callback`.

With two outputs, `[result, err] = ricemath.fluidnetwork.reynolds(q, diameter, viscosity)`
returns `err = []` on success, or `result = []` on a C failure. `err` contains
`status` (the full encoded C code), `kind_name`, `field`, `reason`, `set`, `position`
(the zero-based argument position, or -1), and `message`. Detail fields `expected`,
`found`, `index`, `expected_value`, and `found_value` appear only when their respective
bits 0 through 4 in `set` are present. Wrapper shape/type checks and callback errors
still throw in either output form. Batched C failure discards the whole result.

## Bits

Double and single calls preserve the Rust core's corresponding numeric bits; single
selects native f32 computation, rather than rounding a double computation afterward.
The gate replays native result bits, C error codes, messages and the set detail fields.
Use `num2hex(result)` to inspect floating-point bit patterns. Formatted decimal example
output uses `%.12g`; it is a display check, not a bit-preserving serialization.
The MEX gateway copies values and calls the C library; transcendental operations run
through the core's `libm` path. Numeric metadata in results is represented in the
selected numeric type. Error detail numbers are represented as doubles.

## Lint and tests

`tools/gate.sh` runs the generated check (`python3 -I tools/matlab/gen_mex.py --check`),
miss_hit `mh_style`, `mh_lint`, and `mh_metric --ci`, gateway C compiler/lint checks,
the MEX build, and every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`.
C lint includes gcc, clang-tidy and cppcheck when available. The native fixture replay
is produced by the wasm crate's `fixture_results` example; Octave compares core bits
and error forms. The document test checks the exact script and each output line and
requires every listed function to be documented. The package test builds and installs
under a temporary prefix and list file, loads the installed wrappers in a fresh
interpreter, calls the library, uninstalls, and removes the temporary folders.

MATLAB lint exceptions use only `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`. Generated files must be regenerated, not edited.
The gate prints SKIPPED when an optional tool is absent.

## Example

The script is [matlab/examples/example.m](../matlab/examples/example.m).

```matlab
% Hydraulic calculations with synthetic inputs in SI units.
% Copyright (c) 2026 Kevin J. Rice
loss = ricemath.fluidnetwork.hazen_williams_loss(0.1, 100, 0.2, 130);
fprintf('head loss: %.12g m; slope: %.12g\n', loss(1), loss(2));
re = ricemath.fluidnetwork.reynolds(single(0.05), single(0.2), single(1e-6));
fprintf('Re (single): %.12g\n', re);
emitter = ricemath.fluidnetwork.emitter_flow(0.5, 0.5, 20);
fprintf('emitter flow: %.12g m^3/s\n', emitter(1));
pump = ricemath.fluidnetwork.pump_curve_one_point(0.05, 50);
fprintf('pump curve: %.12g %.12g %.12g\n', pump);
factor = ricemath.fluidnetwork.pattern_factor([1, 2, 0.5], 3600, 3600);
fprintf('pattern factor: %.12g\n', factor);
[unused, err] = ricemath.fluidnetwork.reynolds(1, -1, 1);
fprintf('failed call: %.12g %s (%s)\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
head loss: 4.63462693754 m; slope: 85.8264247692
Re (single): 318309.875
emitter flow: 2.2360679775 m^3/s
pump curve: 66.6666666667 6666.66666667 2
pattern factor: 2
failed call: 513 invalid_input (diameter)
```
