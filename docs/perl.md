# Math::RiceMath::FluidNetwork, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/bl <<cut 1539 chars by kit>>

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. En <<cut 278 chars by kit>>

## Install

Install the prebuilt C library from the [project releases](https://github.com/ricemath/ricemath-fluid-network/releases).
Set `RICEMATH_FLUIDNETWORK_LIB` to its full path, or install the library in a system library directory.

Install the Perl module from CPAN:

```sh
cpanm Math::RiceMath::FluidNetwork
```

See the [CPAN module page](https://metacpan.org/pod/Math::RiceMath::FluidNetwork).
The Perl binding and the native C library are separate installs.

- **Perl version:** Perl 5.20 or later.
- **Needs:** FFI::Platypus 2.00 or later. The tests use Test2::V0.
- **Platforms:** Linux (`.so`), macOS (`.dylib`), and Windows (`.dll`).
- **Import line:** `use Math::RiceMath::FluidNetwork qw(reynolds emitter_flow);`. The module exports nothing by default.

To build from a checkout, install FFI::Platypus and Test2::V0 first. Then run these commands from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-network-capi
perl -Iperl/lib perl/examples/example.pl
```

`-Iperl/lib` selects the source module.
Set `RICEMATH_FLUIDNETWORK_LIB` to the full path of the shared library:

```sh
RICEMATH_FLUIDNETWORK_LIB="$PWD/target/release/libricemath_fluid_network_capi.so" perl -Iperl/lib perl/examples/example.pl
```

The older `RICEMATH_FLUID_NETWORK_LIB` name is also supported.
A missing explicit path raises `Math::RiceMath::FluidNetwork::Error::LibraryNotFound`.
The error gives the expected filename and the prebuilt archive URL.
The loader checks optional Alien::RiceMath next.
It then checks `auto/share/dist/Math-RiceMath-FluidNetwork` under each Perl include directory.
It then checks optional FFI::CheckLib, the platform library path, and standard library directories.
The repository `target/release` directory is the last fallback.
The dist contains the Perl binding. Install the native shared library separately.

## Quick start

The script `perl/examples/example.pl` is one complete program. It gets results, and then it shows an error.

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

## Functions

Each name has a `_f32` form for single precision (the inputs are rounded to `float32`). Arguments are positional. The units are SI: lengths and heads in m, flows in m^3/s and times in s. Numeric lists, pairs and triples are array refs. Reco <<cut 45 chars by kit>>

Words to know:

- **Head:** the energy of the water, written as a height of water in m.
- **Head loss:** the head that the water loses by friction in a pipe or a fitting.
- **Pressure head:** the water pressure, written as a height of water in m.
- **Flow:** the volume of water that passes a point each second, in m^3/s.
- **Junction:** a point where pipes meet and where water can leave the network.
- **Fixed-head node:** a point with a known head, such as a lake or a big tank.
- **Demand:** the flow that leaves the network at a junction.
- **Roughness:** how rough the wall of a pipe is. A rough wall gives more friction.
- **Reynolds number:** a number with no unit. It tells if the flow is smooth or turbulent.
- **Turbulent:** a flow that swirls and mixes. It is not a smooth flow.
- **Viscosity:** how thick a liquid is. Honey has a high viscosity.
- **Minor loss:** the head loss in a bend, a valve or another fitting.
- **Pump curve:** the head that a pump adds at each flow.
- **Pattern:** a list of numbers that repeats and scales the demand over time.
- **Slope:** how fast a result changes when the input changes. Solvers use it to improve their guess.

| Name | What it gives |
|---|---|
| [`hazen_williams_resistance`](#hazen_williams_resistance) | Gives one number that describes how much a pipe resists the flow. |
| [`hazen_williams_loss`](#hazen_williams_loss) | Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. |
| [`reynolds`](#reynolds) | Tells you if the flow in a full pipe is smooth or turbulent. |
| [`darcy_friction_factor`](#darcy_friction_factor) | Tells you how much the pipe wall resists the flow. |
| [`darcy_weisbach_loss`](#darcy_weisbach_loss) | Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. |
| [`manning_loss`](#manning_loss) | Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall. |
| [`minor_loss`](#minor_loss) | Tells you how much head the water loses in a fitting, such as a bend or a valve. |
| [`pipe_loss`](#pipe_loss) | Tells you the total head loss of one pipe, with its fittings, by the law that you choose. |
| [`pump_curve_one_point`](#pump_curve_one_point) | Builds a pump curve from one design point. |
| [`pump_curve_three_points`](#pump_curve_three_points) | Builds a pump curve from three measured points. |
| [`pump_gain`](#pump_gain) | Tells you how much head a pump adds at a given flow and speed. |
| [`emitter_flow`](#emitter_flow) | Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. |
| [`pressure_demand`](#pressure_demand) | Tells you how much water a node can give when the pressure is low. |
| `controls_apply_time` | Checks the simple controls and the rules at a time and changes the open state and settings of links. See docs/expansion/x30-pumps-and-valves-in-the-solv.md. |
| `controls_apply_pressure` | Checks the simple controls and the rules against junction heads and changes links. |
| `controls_apply_rules` | Checks the rules against heads and time and changes links. |
| [`tank_area`](#tank_area) | Tells you the floor area of a round tank. |
| [`tank_volume`](#tank_volume) | Tells you how much water a round tank holds at a given level. |
| [`tank_step`](#tank_step) | Tells you the new water level of a tank after some time at a given inflow. |
| [`pattern_factor`](#pattern_factor) | Tells you the demand multiplier for a time, from a pattern that repeats. |
| [`gga_solve`](#gga_solve) | Finds the head at each junction and the flow in each pipe of a network, for one moment in time. |
| [`eps_run`](#eps_run) | Runs a network through time and gives the heads, flows and tank levels at each step. |
| [`inp_counts`](#inp_counts) | Counts the nodes and pipes in the text of a network file. |
| [`inp_read`](#inp_read) | Reads a network from the text of a network file into your buffers. |
| [`flow_unit_factor`](#flow_unit_factor) | Gives the number that turns a flow in a file unit into m^3/s. |
| [`inp_length_factor`](#inp_length_factor) | Gives the number that turns a length in a file unit into metres. |
| [`inp_diameter_factor`](#inp_diameter_factor) | Gives the number that turns a pipe diameter in a file unit into metres. |
| [`inp_times_read`](#inp_times_read) | Reads the TIMES section of a network file, in seconds. |
| [`inp_pattern_read`](#inp_pattern_read) | Reads the multipliers of one pattern from the text of a network file. |
| [`inp_curve_read`](#inp_curve_read) | Reads the points of one curve from the text of a network file. |
| [`inp_pump_read`](#inp_pump_read) | Reads one pump of the PUMPS section by position. |
| [`inp_valve_read`](#inp_valve_read) | Reads one valve of the VALVES section by position. |
| [`hazen_williams_loss_rhw`](#hazen_williams_loss_rhw) | Tells you the head loss of a pipe with the rounded Hazen-Williams form. |
| [`darcy_weisbach_loss_cw`](#darcy_weisbach_loss_cw) | Tells you the head loss of a pipe with Darcy-Weisbach and Colebrook-White. |
| [`sparse_pcg_solve`](#sparse_pcg_solve) | Solves a sparse symmetric positive definite system with conjugate gradients. |
| [`work_len`](#work_len) | Tells you how many values the work buffer of a network solve must hold. |
| [`check_slices`](#check_slices) | Checks that your buffers have the right sizes for a network solve. |

The module has more functions. Their names are not in the list above:

| Name | Call | What it gives |
|---|---|---|
| `colebrook_friction_factor` | `colebrook_friction_factor(re, rel_roughness)` | Friction factor and its slope, by the Colebrook equation. |
| `churchill_friction_factor` | `churchill_friction_factor(re, rel_roughness)` | Friction factor for any flow, by the Churchill formula. |
| `haaland_friction_factor` | `haaland_friction_factor(re, rel_roughness)` | Friction factor by the Haaland formula, an explicit estimate. |
| `ldlt_solve` | `ldlt_solve(a, b)` | Solves a linear system with a symmetric matrix, in place. |
| `pump_flow_at_head` | `pump_flow_at_head(curve: `[h0, r, c]`, speed, head)` | Flow of a pump at a given head, with its slope. |
| `curve_tank_volume` | `curve_tank_volume(curve, level)` | Volume of a tank that has a level-volume curve. |
| `curve_tank_level` | `curve_tank_level(curve, volume)` | Level of a tank that has a level-volume curve. |
| `tank_fill_time` | `tank_fill_time(tank, level, inflow)` | Time until a tank reaches its limit. |
| `curve_tank_fill_time` | `curve_tank_fill_time(curve, level, inflow)` | Time until a tank with a curve reaches its limit. |
| `curve_tank_step` | `curve_tank_step(curve, level, inflow, dt)` | Next level of a tank with a curve. |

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
`tank_ids` and `pipe_ids`, using the c
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 62938 bytes)
