# Perl

## Status

`Math::RiceMath::FluidNetwork` in `perl/` is not on CPAN. It requires Perl 5.20 or newer,
FFI::Platypus 2.00 or newer, and the shared C library built from this repository.
Tests use Test2::V0. The binding version is `$Math::RiceMath::FluidNetwork::VERSION`.

## Why this route

FFI::Platypus calls the existing [C library](c-api.md) without a Perl XS extension.
The binding marshals arguments, results and per-call errors; it contains no hydraulic formulas.
The runtime dependency is FFI::Platypus; all other modules used by the binding are Perl core modules.
SI units and model conventions follow the Rust and C APIs. Results describe heads, flows, losses
and levels; they do not assess network adequacy.

## Setup

From the repository root, with FFI::Platypus and Test2::V0 installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-network-capi
perl -Iperl/lib perl/examples/example.pl
```

`-Iperl/lib` selects the source module. The loader defaults to
`target/release/libricemath_fluid_network_capi.so` relative to the repository; on macOS the
extension is `.dylib`. To choose the shared library explicitly:

```sh
RICEMATH_FLUID_NETWORK_LIB="$PWD/target/release/libricemath_fluid_network_capi.so" perl -Iperl/lib perl/examples/example.pl
```

An explicit missing path raises `Math::RiceMath::FluidNetwork::Error::LibraryNotFound` and
reports both that path and the repository fallback. It does not retry the fallback.
The dist contains the Perl binding, not the native shared library. After installing the dist,
set `RICEMATH_FLUID_NETWORK_LIB` to the shared library's absolute path.

## API

Nothing is exported by default. Request functions with
`use Math::RiceMath::FluidNetwork qw(reynolds emitter_flow);`.
The table lists every name in `@EXPORT_OK`. Unsuffixed calls use native `f64`; `_f32` calls
use native `f32`, with inputs rounded to that precision and results returned as Perl numbers.
Arguments are positional. Numeric slices, pairs and triples use array references; records use
hash references with the C header field names. Pointer lengths and scratch bytes are managed
inside the binding.

| Functions | Arguments, in order | Result |
|---|---|---|
| `emitter_flow`, `emitter_flow_f32` | coefficient, exponent, pressure | `[flow, derivative with respect to pressure]` |
| `pressure_demand`, `pressure_demand_f32` | required, p_min, p_required, pressure, exponent | `[demand, derivative with respect to pressure]` |
| `ldlt_solve`, `ldlt_solve_f32` | a, b | undef; updates matrix a and right-hand side b to the factorization and solution |
| `work_len`, `work_len_f32` | junctions, pipes (counts) | required work length |
| `check_slices`, `check_slices_f32` | net, work, heads, flows | undef; validates model and slice lengths |
| `reynolds`, `reynolds_f32` | q, diameter, viscosity | Reynolds number |
| `darcy_friction_factor`, `darcy_friction_factor_f32` | re, rel_roughness | friction factor |
| `darcy_weisbach_loss`, `darcy_weisbach_loss_f32` | q, length, diameter, roughness, viscosity | `[loss, derivative with respect to q]` |
| `colebrook_friction_factor`, `colebrook_friction_factor_f32` | re, rel_roughness | `[friction factor, derivative with respect to re]` |
| `churchill_friction_factor`, `churchill_friction_factor_f32` | re, rel_roughness | friction factor |
| `haaland_friction_factor`, `haaland_friction_factor_f32` | re, rel_roughness | friction factor |
| `gga_solve`, `gga_solve_f32` | net, loss, options, work, heads, flows | `{iterations, change}`; updates work, heads and flows |
| `hazen_williams_resistance`, `hazen_williams_resistance_f32` | length, diameter, c | resistance |
| `hazen_williams_loss`, `hazen_williams_loss_f32` | q, length, diameter, c | `[loss, derivative with respect to q]` |
| `inp_counts`, `inp_counts_f32` | text | `{junctions, reservoirs, tanks, pipes}` counts |
| `inp_read`, `inp_read_f32` | text, tables | `{units, headloss}`; fills tables |
| `flow_unit_factor`, `flow_unit_factor_f32` | units | cubic metres per second per input unit |
| `manning_loss`, `manning_loss_f32` | q, length, diameter, n | `[loss, derivative with respect to q]` |
| `minor_loss`, `minor_loss_f32` | q, diameter, k | `[loss, derivative with respect to q]` |
| `pipe_loss`, `pipe_loss_f32` | law, pipe, q | `[loss, derivative with respect to q]` |
| `pump_curve_one_point`, `pump_curve_one_point_f32` | flow, head | `[h0, r, c]` pump curve |
| `pump_curve_three_points`, `pump_curve_three_points_f32` | points: three `[flow, head]` pairs | `[h0, r, c]` pump curve |
| `pump_gain`, `pump_gain_f32` | curve: `[h0, r, c]`, speed, q | `[gain, derivative with respect to q]` |
| `pump_flow_at_head`, `pump_flow_at_head_f32` | curve: `[h0, r, c]`, speed, head | `[flow, derivative with respect to head]` |
| `tank_area`, `tank_area_f32` | tank | area |
| `tank_volume`, `tank_volume_f32` | tank, level | volume |
| `tank_step`, `tank_step_f32` | tank, level, inflow, dt | next level |
| `pattern_factor`, `pattern_factor_f32` | factors, step, time | pattern multiplier |
| `curve_tank_volume`, `curve_tank_volume_f32` | curve, level | volume |
| `curve_tank_level`, `curve_tank_level_f32` | curve, volume | level |
| `tank_fill_time`, `tank_fill_time_f32` | tank, level, inflow | time to the limit in the inflow direction |
| `curve_tank_fill_time`, `curve_tank_fill_time_f32` | curve, level, inflow | time to the limit in the inflow direction |
| `curve_tank_step`, `curve_tank_step_f32` | curve, level, inflow, dt | next level |
| `eps_run`, `eps_run_f32` | model, options, buffers, results | undef; updates buffers and results |

A tank has `elevation`, `init_level`, `min_level`, `max_level`, `diameter`.
A curve tank uses an array of `[level, volume]` pairs. A pipe has `start`, `end`, `length`,
`diameter`, `roughness`, `minor_loss`, `open` (0 or 1). A law has `kind` (0 Hazen-Williams,
1 Darcy-Weisbach, 2 Manning) and `viscosity`. Roughness is an input interpreted by that law.

A network is `{junctions => [...], fixed => [...], pipes => [...]}`. Junctions have
`elevation` and `demand`; fixed-head nodes have `head`. Node indices start at zero, with
junctions before fixed-head nodes. Positive pipe flow goes from `start` to `end`.
Options have `tolerance` and `max_iterations`. Allocate work, heads and flows as array
references before calling a solver; `work_len` gives the work capacity. `gga_solve` takes a
Perl callback `sub { my ($pipe_index, $q) = @_; return [$loss, $derivative]; }`.
`ldlt_solve` takes a flat row-major matrix a and vector b.

For `inp_read`, allocate arrays of hash placeholders for `junctions`, `reservoirs`, `tanks`
and `pipes`, and arrays of scalar placeholders for `junction_ids`, `reservoir_ids`,
`tank_ids` and `pipe_ids`, using the counts from `inp_counts`. Parsed IDs are copied Perl strings. The reader keeps
input units; `flow_unit_factor` returns the conversion factor. Unit codes 0 through 9 are
CFS, GPM, MGD, IMGD, AFD, LPS, LPM, MLD, CMH, CMD. Parsed headloss codes are 0, 1, 2
for Hazen-Williams, Darcy-Weisbach, Manning respectively.

The `eps_run` model has `junctions`, `reservoirs`, `tanks`, `pipes`, `law`, `pattern`,
`pattern_step`, `hydraulic_step`, `steps`. Reservoirs have `head`. Buffers hold `work`;
results hold preallocated `heads`, `flows`, `levels` arrays. Heads and flows are flattened
by step (`steps * junction_count`, `steps * pipe_count`); levels include the initial
state (`(steps + 1) * tank_count`). Successful calls update mutable arrays and tables;
failed native calls leave them unchanged.

## Errors

Use `eval` and save `$@` immediately. Native errors derive from
`Math::RiceMath::FluidNetwork::Error`, with subclasses `InvalidInput`, `Singular`,
`NoConvergence`, `NoValue`, `Parse`, `NullPointer`, `Panic`, `UnknownError` in that namespace.
Test a caught object's class with `->isa`, as the example shows.

Accessors are `status` (full C code), `kind`, `kind_name`, `field`, `reason`, `position`
(zero-based argument index, or undef). Numeric `expected`, `found`, `index`,
`expected_value`, `found_value` are defined only when their C detail set bit is present.
String conversion gives the error message. `LibraryNotFound` is also an Error subclass;
its message describes library discovery, without native detail fields.
A callback exception is caught at the FFI boundary and rethrown after C returns.
A wrong argument count raises a Perl exception before the native call.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository. Its Perl steps are:

- `perl -Iperl/lib -c` for every `.pm`, `.t`, `.pl` and `Makefile.PL`.
- `podchecker -warnings -warnings` for modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3, when available.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source, when available.
- A release C library build and Rust fixture reference generation, followed by
  `prove -I perl/lib -r perl/t` with `RICEMATH_FLUID_NETWORK_LIB` and
  `RICEMATH_FLUID_NETWORK_RESULTS` set to their generated paths.

The prove step skips with a reason if FFI::Platypus 2.00 or Test2::V0 is unavailable.
Lint exceptions use exactly `## no critic (Policy::Name) -- reason`, naming one policy
and explaining the exception. No new runtime dependency is needed for the example or these tests.

`perl/t/20-docs.t` compares the script with the Perl block below, runs it and compares
its output line by line with the marked text block. It also checks every export is in the API table.
`perl/t/21-dist.t` copies the manifest files to a temporary directory outside the checkout,
runs `perl Makefile.PL`, `make distcheck`, `make dist`, and checks the tarball exists.
It skips with a reason when `make` is missing and cleans the temporary directory afterward.
No packaging command runs in the source tree.

## Example

Run `perl -Iperl/lib perl/examples/example.pl` after building the shared library.
The numbers are example inputs, not design rules or fixture references.

```perl
package main;
use strict;
use warnings;
use Carp                         qw(croak);
use Math::RiceMath::FluidNetwork qw(
    hazen_williams_loss reynolds emitter_flow pump_curve_one_point pattern_factor
);

my $loss = hazen_williams_loss( 0.05, 100, 0.3, 130 );
printf "hazen_williams_loss: loss %.6f slope %.6f\n", @{$loss};
printf "reynolds: %.6f\n",                            reynolds( 0.05, 0.3, 1e-6 );
my $emitter = emitter_flow( 0.5, 0.5, 20 );
printf "emitter_flow: flow %.6f slope %.6f\n", @{$emitter};
my $pump = pump_curve_one_point( 0.02, 30 );
printf "pump_curve_one_point: h0 %.6f r %.6f c %.6f\n", @{$pump};
printf "pattern_factor: %.6f\n", pattern_factor( [ 0.8, 1.2, 1 ], 3600, 5000 );

my $ok = eval { reynolds( 0.05, 0, 1e-6 ); 1; };
if ( !$ok ) {
    my $error = $@;
    croak $error
        if !ref $error || !$error->isa('Math::RiceMath::FluidNetwork::Error::InvalidInput');
    printf "caught %s: %s: %s\n", $error->kind_name, $error->field, $error->reason;
}
1;
```

<!-- expected output of perl/examples/example.pl -->
```text
hazen_williams_loss: loss 0.178206 slope 6.600220
reynolds: 212206.590789
emitter_flow: flow 2.236068 slope 0.055902
pump_curve_one_point: h0 40.000000 r 25000.000000 c 2.000000
pattern_factor: 1.200000
caught invalid_input: diameter: must be finite and greater than 0
```
