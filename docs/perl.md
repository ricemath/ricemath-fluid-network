# Math::RiceMath::FluidNetwork, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. For example, you give it a pipe that is 100 m long and 0.2 m wide, and a flow of 0.05 m^3/s. It tells you how much pressure the water loses in that pipe.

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

## Measured inputs

Start with the plain call. It gives one number.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(reynolds);

printf "re=%.6f\n", reynolds( 0.1, 0.2, 1e-6 );
```

```text
re=636619.772368
```

A measured input is a hash reference with `value` and `std_dev`, in the unit of the argument. You can use it in any argument position and mix it with plain numbers. The call below is the same call as above, with a measured flow and a measured diameter. The plain call does not change. Plain numbers are exact. The measured inputs are independent of each other.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(reynolds);

my $plain    = reynolds( 0.1, 0.2, 1e-6 );
my $measured = reynolds( { value => 0.1, std_dev => 0.002 }, { value => 0.2, std_dev => 0.001 }, 1e-6 );
printf "plain    %.6f\n", $plain;
printf "measured %.6f std_dev %.6f\n", $measured->{value}, $measured->{std_dev};
printf "gradient %.6e %.6e %.6e\n", @{ $measured->{gradient} };
```

```text
plain    636619.772368
measured 636619.772368 std_dev 13124.252824
gradient 6.366198e+06 -3.183099e+06 -6.366198e+11
```

The result is a hash reference with `value`, `std_dev` and `gradient`. The gradient has one entry for each argument, in call order. The value is the plain result. A function with two or three results gives an array reference of such hashes, in the plain order. In list context it also gives a hash reference of reasons, keyed by the zero-based result number, for each result that is `undef` because it is not available. A call with all plain numbers returns the plain result.

When the inputs are not independent, use the gradient `g`, the deviations `u` and the correlations `r`. The variance is the sum over `i` and `j` of `g[i] * g[j] * u[i] * u[j] * r[i][j]`. This example uses a correlation of 0.5 between the flow and the diameter.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(reynolds);

my $r = reynolds( { value => 0.1, std_dev => 0.002 }, { value => 0.2, std_dev => 0.001 }, 1e-6 );
my @u = ( 0.002, 0.001, 0 );
my @c = ( [ 1, 0.5, 0 ], [ 0.5, 1, 0 ], [ 0, 0, 1 ] );
my ( $independent, $correlated ) = ( 0, 0 );
for my $i ( 0 .. 2 ) {
    $independent += ( $r->{gradient}[$i] * $u[$i] )**2;
    for my $j ( 0 .. 2 ) {
        $correlated += $r->{gradient}[$i] * $r->{gradient}[$j] * $u[$i] * $u[$j] * $c[$i][$j];
    }
}
printf "independent %.6f correlated %.6f\n", sqrt $independent, sqrt $correlated;
```

```text
independent 13124.252824 correlated 11476.826161
```

Errors and warnings:

- A negative, infinite or not-a-number `std_dev` gives `InvalidInput` with the field `std_dev`. An invalid value gives the same error as the plain call.
- An uncertain-number object of another library gives `InvalidInput` with the reason `correlation loss`. Pass `{ value => ..., std_dev => ... }` and use the gradient.
- When the interval of two standard deviations leaves the range of an input, or comes near a corner, the call still returns the result and `carp` prints `near_limit: <input name>`.
- When a result changes by a step across a seam inside the interval, that result is `undef` and the reason names the input. When no result is left, the call raises `NoValue`.

All functions of this page that take real numbers and have a core uncertainty form accept measured inputs: `emitter_flow`, `pressure_demand`, `reynolds`, `darcy_friction_factor`, `colebrook_friction_factor`, `churchill_friction_factor`, `haaland_friction_factor`, `darcy_weisbach_loss`, `darcy_weisbach_loss_cw`, `hazen_williams_resistance`, `hazen_williams_loss`, `hazen_williams_loss_rhw`, `manning_loss`, `minor_loss` and `pump_curve_one_point`, each also in the `_f32` form. `perl/t/30-measured.t` checks them against `tests/data/uncertain_reference.tsv`.

The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a worked example, warnings, unavailable outputs and linked inputs.

## Functions

Each name has a `_f32` form for single precision (the inputs are rounded to `float32`). Arguments are positional. The units are SI: lengths and heads in m, flows in m^3/s and times in s. Numeric lists, pairs and triples are array refs. Records are hash refs with the field names below.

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
| `bulk_decay` | Gives the concentration after a first-order decay in the bulk water, in mg/L. |
| `wall_rate_first_order` | Gives the first-order wall reaction rate with mass transfer, in 1/s. |
| `node_mix` | Gives the flow-weighted concentration at a node. |
| `pipe_travel_time` | Gives the time that water needs to pass along a pipe, in s. |
| `pipe_step_outlet_lag` | Gives the concentration at a pipe outlet after a step change at the inlet, with the LAG method. |
| `tank_cmix_step` | Gives the concentration in a complete-mix tank after one step. |
| `tank_fifo_outflow` | Gives the concentration of the water that leaves a FIFO tank. |
| `tank_lifo_outflow` | Gives the concentration of the water that leaves a LIFO tank. |
| `tank_event_time_lin` | Gives the time in a step at which a round tank reaches a level. |
| `curve_tank_event_time_lin` | Gives the time in a step at which a tank with a level-volume curve reaches a level. |
| `event_step` | Gives a step that ends at an event. |
| `controls_apply_time` | Checks the simple controls and the rules at a time and changes the open state and settings of links. See docs/expansion/x30-pumps-and-valves-in-the-solv.md. |
| `controls_apply_pressure` | Checks the simple controls and the rules against junction heads and changes links. |
| `controls_apply_rules` | Checks the rules against heads and time and changes links. |
| [`tank_area`](#tank_area) | Tells you the floor area of a round tank. |
| [`tank_volume`](#tank_volume) | Tells you how much water a round tank holds at a given level. |
| [`tank_step`](#tank_step) | Tells you the new water level of a tank after some time at a given inflow. |
| [`pattern_factor`](#pattern_factor) | Tells you the demand multiplier for a time, from a pattern that repeats. |
| [`gga_solve`](#gga_solve) | Finds the head at each junction and the flow in each pipe of a network, for one moment in time. |
| [`eps_run`](#eps_run) | Runs a network through time and gives the heads, flows and tank levels at each step. |
| [`eps_run_curve_euler`](#eps_run_curve_euler) | Runs a network through time like `eps_run`, with tank volume curves and the explicit Euler level step. |
| [`eps_run_curve_trap`](#eps_run_curve_trap) | Runs a network through time like `eps_run`, with tank volume curves and the trapezoidal level step. |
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
`tank_ids` and `pipe_ids`, using the counts from `inp_counts`. Parsed IDs are copied Perl
strings. The reader keeps input units; `flow_unit_factor` returns the conversion factor. Unit codes 0 through 9 are
CFS, GPM, MGD, IMGD, AFD, LPS, LPM, MLD, CMH, CMD. Parsed headloss codes are 0, 1, 2
for Hazen-Williams, Darcy-Weisbach, Manning respectively.

The `eps_run` model has `junctions`, `reservoirs`, `tanks`, `pipes`, `law`, `pattern`,
`pattern_step`, `hydraulic_step`, `steps`. Reservoirs have `head`. Buffers hold `work`;
results hold preallocated `heads`, `flows`, `levels` arrays. Heads and flows are flattened
by step (`steps * junction_count`, `steps * pipe_count`); levels include the initial
state (`(steps + 1) * tank_count`). Successful calls update mutable arrays and tables;
failed native calls leave them unchanged.


### `hazen_williams_resistance`

- **In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

- **Call:** `Math::RiceMath::FluidNetwork::hazen_williams_resistance($length, $diameter, $c)`, or `hazen_williams_resistance` after `use Math::RiceMath::FluidNetwork qw(hazen_williams_resistance);`. For single precision, call `hazen_williams_resistance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | m | pipe length in m | Finite and more than 0. |
| `diameter` | number | m | inside diameter in m | Finite and more than 0. |
| `c` | number | none | Hazen-Williams roughness number, no unit | Finite and more than 0. |

- **Result:** type `resistance`. The resistance `r`, so that the loss is `r` times the flow to a power.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe). To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** One formula with the Hazen-Williams constant and the pipe size.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(hazen_williams_resistance);

printf "resistance=%.6f\n", hazen_williams_resistance(100, 0.3, 130);
```

```text
resistance=45.733768
```

### `hazen_williams_loss`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

- **Call:** `Math::RiceMath::FluidNetwork::hazen_williams_loss($q, $length, $diameter, $c)`, or `hazen_williams_loss` after `use Math::RiceMath::FluidNetwork qw(hazen_williams_loss);`. For single precision, call `hazen_williams_loss_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | m^3/s | flow in m^3/s | Finite. A negative value means the water flows the other way. |
| `length` | number | m | pipe length in m | Finite and more than 0. |
| `diameter` | number | m | inside diameter in m | Finite and more than 0. Do not give mm. |
| `c` | number | none | Hazen-Williams roughness number, no unit | Finite and more than 0. |

- **Result:** type ``[loss, derivative with respect to q]``. A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0).
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The Hazen-Williams power law of the flow, with its exact slope.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(hazen_williams_loss);

my $r = hazen_williams_loss(0.05, 100, 0.3, 130);
printf "loss=%.6f slope=%.6f\n", @{$r};
```

```text
loss=0.178206 slope=6.600220
```

### `reynolds`

- **In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

- **Call:** `Math::RiceMath::FluidNetwork::reynolds($q, $diameter, $viscosity)`, or `reynolds` after `use Math::RiceMath::FluidNetwork qw(reynolds);`. For single precision, call `reynolds_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | m^3/s | flow in m^3/s | Finite. The sign is ignored. |
| `diameter` | number | m | inside diameter in m | Finite and more than 0. |
| `viscosity` | number | m^2/s | kinematic viscosity of the water in m^2/s | Finite and more than 0. Do not give dynamic viscosity. |

- **Result:** type `Reynolds number`. The Reynolds number, no unit.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** Flow speed times diameter, divided by the viscosity.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(reynolds);

printf "re=%.6f\n", reynolds(0.05, 0.3, 1e-6);
```

```text
re=212206.590789
```

### `darcy_friction_factor`

- **In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

- **Call:** `Math::RiceMath::FluidNetwork::darcy_friction_factor($re, $rel_roughness)`, or `darcy_friction_factor` after `use Math::RiceMath::FluidNetwork qw(darcy_friction_factor);`. For single precision, call `darcy_friction_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, no unit | Finite and more than 0. |
| `rel_roughness` | number | none | wall roughness divided by diameter, no unit | Finite and 0 or more. Do not give the roughness in m. |

- **Result:** type `friction factor`. The Darcy friction factor, no unit.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(darcy_friction_factor);

printf "f=%.6f\n", darcy_friction_factor(200000, 0.0005);
```

```text
f=0.018933
```

### `darcy_weisbach_loss`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

- **Call:** `Math::RiceMath::FluidNetwork::darcy_weisbach_loss($q, $length, $diameter, $roughness, $viscosity)`, or `darcy_weisbach_loss` after `use Math::RiceMath::FluidNetwork qw(darcy_weisbach_loss);`. For single precision, call `darcy_weisbach_loss_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | m^3/s | flow in m^3/s | Finite. |
| `length` | number | m | pipe length in m | Finite and more than 0. |
| `diameter` | number | m | inside diameter in m | Finite and more than 0. |
| `roughness` | number | m | wall roughness in m | Finite and 0 or more. Do not give mm or a relative value. |
| `viscosity` | number | m^2/s | kinematic viscosity in m^2/s | Finite and more than 0. |

- **Result:** type ``[loss, derivative with respect to q]``. A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(darcy_weisbach_loss);

my $r = darcy_weisbach_loss(0.05, 100, 0.3, 0.00015, 1e-6);
printf "loss=%.6f slope=%.6f\n", @{$r};
```

```text
loss=0.160160 slope=6.127628
```

### `manning_loss`

- **In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

- **Call:** `Math::RiceMath::FluidNetwork::manning_loss($q, $length, $diameter, $n)`, or `manning_loss` after `use Math::RiceMath::FluidNetwork qw(manning_loss);`. For single precision, call `manning_loss_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | m^3/s | flow in m^3/s | Finite. |
| `length` | number | m | pipe length in m | Finite and more than 0. |
| `diameter` | number | m | inside diameter in m | Finite and more than 0. |
| `n` | number | s | Manning roughness in s/m^(1/3) | Finite and more than 0. Do not give a Hazen-Williams C. |

- **Result:** type ``[loss, derivative with respect to q]``. A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The Manning formula for a pipe that is full.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(manning_loss);

my $r = manning_loss(0.05, 100, 0.3, 0.013);
printf "loss=%.6f slope=%.6f\n", @{$r};
```

```text
loss=0.267350 slope=10.694001
```

### `minor_loss`

- **In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

- **Call:** `Math::RiceMath::FluidNetwork::minor_loss($q, $diameter, $k)`, or `minor_loss` after `use Math::RiceMath::FluidNetwork qw(minor_loss);`. For single precision, call `minor_loss_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | m^3/s | flow in m^3/s | Finite. |
| `diameter` | number | m | inside diameter in m | Finite and more than 0. |
| `k` | number | none | loss coefficient of the fitting, no unit | Finite and 0 or more. It is not a length. |

- **Result:** type ``[loss, derivative with respect to q]``. A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The loss is `k` times the velocity head of the flow.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(minor_loss);

my $r = minor_loss(0.05, 0.3, 2.5);
printf "loss=%.6f slope=%.6f\n", @{$r};
```

```text
loss=0.063777 slope=2.551083
```

### `pipe_loss`

- **In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

- **Call:** `Math::RiceMath::FluidNetwork::pipe_loss($law, $pipe, $q)`, or `pipe_loss` after `use Math::RiceMath::FluidNetwork qw(pipe_loss);`. For single precision, call `pipe_loss_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | hash ref | see fields | the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning | none stated |
| `pipe` | hash ref | see fields | the pipe data | `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says. |
| `q` | number | m^3/s | flow in m^3/s | Finite. |

- **Result:** type ``[loss, derivative with respect to q]``. A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: The viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(pipe_loss);

my $pipe = { start => 1, end => 0, length => 100, diameter => 0.3, roughness => 130, minor_loss => 0, open => 1 };
my $law = { kind => 0, viscosity => 0 };
my $r = pipe_loss($law, $pipe, 0.05);
printf "loss=%.6f slope=%.6f\n", @{$r};
```

```text
loss=0.178206 slope=6.600220
```

### `pump_curve_one_point`

- **In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

- **Call:** `Math::RiceMath::FluidNetwork::pump_curve_one_point($flow, $head)`, or `pump_curve_one_point` after `use Math::RiceMath::FluidNetwork qw(pump_curve_one_point);`. For single precision, call `pump_curve_one_point_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | number | m^3/s | design flow in m^3/s | Finite and more than 0. |
| `head` | number | m | design head in m | Finite and more than 0. |

- **Result:** type ``[h0, r, c]` pump curve`. The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2).
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(pump_curve_one_point);

my $r = pump_curve_one_point(0.02, 30);
printf "h0=%.6f r=%.6f c=%.6f\n", @{$r};
```

```text
h0=40.000000 r=25000.000000 c=2.000000
```

### `pump_curve_three_points`

- **In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

- **Call:** `Math::RiceMath::FluidNetwork::pump_curve_three_points($points)`, or `pump_curve_three_points` after `use Math::RiceMath::FluidNetwork qw(pump_curve_three_points);`. For single precision, call `pump_curve_three_points_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref | see fields | three pairs `[flow, head]` | Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0). |

- **Result:** type ``[h0, r, c]` pump curve`. The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(pump_curve_three_points);

my $r = pump_curve_three_points([ [ 0, 40 ], [ 0.02, 30 ], [ 0.04, 12 ] ]);
printf "h0=%.6f r=%.6f c=%.6f\n", @{$r};
```

```text
h0=40.000000 r=3339.609002 c=1.485427
```

### `pump_gain`

- **In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

- **Call:** `Math::RiceMath::FluidNetwork::pump_gain($curve)`, or `pump_gain` after `use Math::RiceMath::FluidNetwork qw(pump_gain);`. For single precision, call `pump_gain_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | array ref | see fields | `[h0, r, c]` from a curve function | All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0. |
| `speed` | number | none | speed as a ratio of the full speed (1 is full speed), no unit | Finite and more than 0. Do not give rpm. |
| `q` | number | m^3/s | flow in m^3/s | Finite and 0 or more. |

- **Result:** type ``[gain, derivative with respect to q]``. A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0).
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1). To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The curve at full speed, scaled with the pump affinity laws.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(pump_gain);

my $r = pump_gain([ 40, 25000, 2 ], 1, 0.02);
printf "gain=%.6f slope=%.6f\n", @{$r};
```

```text
gain=30.000000 slope=-1000.000000
```

### `emitter_flow`

- **In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

- **Call:** `Math::RiceMath::FluidNetwork::emitter_flow($coefficient, $exponent, $pressure)`, or `emitter_flow` after `use Math::RiceMath::FluidNetwork qw(emitter_flow);`. For single precision, call `emitter_flow_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coefficient` | number | m^3/s | flow in m^3/s at 1 m of pressure head | Finite and 0 or more. |
| `exponent` | number | none | power of the pressure, no unit | Finite and more than 0. |
| `pressure` | number | m | pressure head in m | Finite. Do not give Pa. |

- **Result:** type ``[flow, derivative with respect to pressure]``. A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** A power law of the pressure head.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(emitter_flow);

my $r = emitter_flow(0.5, 0.5, 20);
printf "flow=%.6f slope=%.6f\n", @{$r};
```

```text
flow=2.236068 slope=0.055902
```

### `pressure_demand`

- **In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

- **Call:** `Math::RiceMath::FluidNetwork::pressure_demand($required, $p_min, $p_required, $pressure, $exponent)`, or `pressure_demand` after `use Math::RiceMath::FluidNetwork qw(pressure_demand);`. For single precision, call `pressure_demand_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `required` | number | m^3/s | full demand in m^3/s | Finite and 0 or more. |
| `p_min` | number | m | pressure head in m at or below which the flow is 0 | Finite. |
| `p_required` | number | m | pressure head in m at or above which the flow is the full demand | Finite and more than `p_min`. |
| `pressure` | number | m | the pressure head in m | Finite. It is the fourth argument. |
| `exponent` | number | none | power for the range between the two limits, no unit | Finite and more than 0. |

- **Result:** type ``[demand, derivative with respect to pressure]``. A pair `[q, dq/dp]`: the flow in m^3/s and its slope.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(pressure_demand);

my $r = pressure_demand(0.01, 0, 20, 10, 0.5);
printf "demand=%.6f slope=%.6f\n", @{$r};
```

```text
demand=0.007071 slope=0.000354
```

### `tank_area`

- **In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

- **Call:** `Math::RiceMath::FluidNetwork::tank_area($tank)`, or `tank_area` after `use Math::RiceMath::FluidNetwork qw(tank_area);`. For single precision, call `tank_area_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | hash ref | see fields | the tank data | Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0. |

- **Result:** type `area`. The area in m^2.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: A field of the tank is out of range. It also fails when the area is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** Pi times the diameter squared, divided by 4.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(tank_area);

my $tank = { elevation => 10, init_level => 2, min_level => 0.5, max_level => 5, diameter => 6 };
printf "area=%.6f\n", tank_area($tank);
```

```text
area=28.274334
```

### `tank_volume`

- **In plain words:** Tells you how much water a round tank holds at a given level.

- **Call:** `Math::RiceMath::FluidNetwork::tank_volume($tank, $level)`, or `tank_volume` after `use Math::RiceMath::FluidNetwork qw(tank_volume);`. For single precision, call `tank_volume_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | hash ref | see fields | the tank data, as for `tank_area` | none stated |
| `level` | number | m | water depth above the tank bottom in m | Finite and from `min_level` to `max_level`. |

- **Result:** type `volume`. The volume in m^3.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The area times the level.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(tank_volume);

my $tank = { elevation => 10, init_level => 2, min_level => 0.5, max_level => 5, diameter => 6 };
printf "volume=%.6f\n", tank_volume($tank, 3);
```

```text
volume=84.823002
```

### `tank_step`

- **In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

- **Call:** `Math::RiceMath::FluidNetwork::tank_step($tank, $level, $inflow, $dt)`, or `tank_step` after `use Math::RiceMath::FluidNetwork qw(tank_step);`. For single precision, call `tank_step_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | hash ref | see fields | the tank data, as for `tank_area` | none stated |
| `level` | number | m | the present depth in m | Finite and from `min_level` to `max_level`. |
| `inflow` | number | m^3/s | net flow into the tank in m^3/s | Finite. A negative value means the tank drains. |
| `dt` | number | s | time step in s | Finite and more than 0. |

- **Result:** type `next level`. The new level in m. It stays between `min_level` and `max_level`.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: A field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(tank_step);

my $tank = { elevation => 10, init_level => 2, min_level => 0.5, max_level => 5, diameter => 6 };
printf "level=%.6f\n", tank_step($tank, 3, 0.01, 600);
```

```text
level=3.212207
```

### `pattern_factor`

- **In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

- **Call:** `Math::RiceMath::FluidNetwork::pattern_factor($factors, $step, $time)`, or `pattern_factor` after `use Math::RiceMath::FluidNetwork qw(pattern_factor);`. For single precision, call `pattern_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `factors` | array ref | see fields | the pattern, one or more values with no unit | Each value is finite and 0 or more. |
| `step` | number | s | the time that one value lasts, in s | Finite and more than 0. |
| `time` | number | s | the time in s | Finite and 0 or more. |

- **Result:** type `pattern multiplier`. The multiplier, no unit.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(pattern_factor);

printf "factor=%.6f\n", pattern_factor([ 0.8, 1.2, 1 ], 3600, 5000);
```

```text
factor=1.200000
```

### `gga_solve`

- **In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

- **Call:** `Math::RiceMath::FluidNetwork::gga_solve($net, $loss, $options, $work, $heads, $flows)`, or `gga_solve` after `use Math::RiceMath::FluidNetwork qw(gga_solve);`. For single precision, call `gga_solve_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | hash ref | see fields | the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes | All values are finite and the pipe data are valid. |
| `loss` | code ref | see fields | a function that gives `[h, dh/dq]` for a pipe and a flow, for example one that calls `pipe_loss` | none stated |
| `options` | hash ref | see fields | the stop rule | `tolerance` is finite and more than 0. `max_iterations` is 1 or more. |
| `work` | array ref | none | `work` holds at least `work_len` values | Length as the meaning says. |
| `heads` | array ref | m | `heads` holds one value for each junction | Length as the meaning says. |
| `flows` | array ref | m^3/s | `flows` holds one value for each pipe | Length as the meaning says. |

- **Result:** type ``{iterations, change}`; updates work, heads and flows`. The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change. The result is a hash ref with `iterations` and `change`.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: The network, the options or a buffer length is not valid, or `loss` fails. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::Singular` (`kind_name` is `singular`). Cause: A junction has no path of open pipes to a fixed-head node. To correct: Join the junction to a fixed-head node with an open pipe.
  - `Math::RiceMath::FluidNetwork::Error::NoConvergence` (`kind_name` is `no_convergence`). Cause: The solve did not settle within `max_iterations` rounds. To correct: Raise `max_iterations`, make `tolerance` larger, or check the network data.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The global gradient method: it guesses the flows and improves them in rounds until the change is small.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(gga_solve pipe_loss work_len);

my $pipe = { start => 1, end => 0, length => 100, diameter => 0.3, roughness => 130, minor_loss => 0, open => 1 };
my $net = { junctions => [ { elevation => 0, demand => 0.01 } ], fixed => [ { head => 50 } ], pipes => [$pipe] };
my $law  = { kind => 0, viscosity => 0 };
my $loss = sub { my ( $i, $q ) = @_; return pipe_loss( $law, $net->{pipes}[$i], $q ); };
my @work  = (0) x work_len( 1, 1 );
my @heads = (0);
my @flows = (0);
my $stats = gga_solve( $net, $loss, { tolerance => 1e-8, max_iterations => 50 }, \@work, \@heads, \@flows );
printf "head=%.6f flow=%.6f rounds=%d\n", $heads[0], $flows[0], $stats->{iterations};
```

```text
head=49.990952 flow=0.010000 rounds=3
```

### `eps_run`

- **In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

- **Call:** `Math::RiceMath::FluidNetwork::eps_run($model, $options, $buffers, $results)`, or `eps_run` after `use Math::RiceMath::FluidNetwork qw(eps_run);`. For single precision, call `eps_run_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash ref | see fields | the network, the tanks, the demand pattern and the steps | Times in s, levels and heads in m, flows in m^3/s. |
| `hydraulic_step` | number | s | length of one step in s | Finite and more than 0. |
| `pattern_step` | number | s | length of one pattern value in s | Finite and more than 0. |
| `steps` | integer | count | number of steps | 1 or more. The pattern is not empty and has values of 0 or more. |
| `options` | hash ref | see fields | as for `gga_solve` | none stated |
| buffers, results | hash refs | see fields | Buffers and result arrays that you own, with the sizes that the types `EpsBuffers` and `EpsResults` say. | Sizes as the types say. |

- **Result:** type `undef; updates buffers and results`. The heads, flows and tank levels for every step, in your arrays.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: The network, the options or a buffer length is not valid, or `loss` fails. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::Singular` (`kind_name` is `singular`). Cause: A junction has no path of open pipes to a fixed-head node. To correct: Join the junction to a fixed-head node with an open pipe.
  - `Math::RiceMath::FluidNetwork::Error::NoConvergence` (`kind_name` is `no_convergence`). Cause: The solve did not settle within `max_iterations` rounds. To correct: Raise `max_iterations`, make `tolerance` larger, or check the network data.
  - `Math::RiceMath::FluidNetwork::Error::NoValue` (`kind_name` is `no_value`). Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** For each step it sets the demands from the pattern, solves the network with `gga_solve`, and moves each tank with the rule of `tank_step`.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(eps_run work_len);

my $pipe = { start => 1, end => 0, length => 100, diameter => 0.3, roughness => 130, minor_loss => 0, open => 1 };
my $model = {
    junctions  => [ { elevation => 0, demand => 0.01 } ],
    reservoirs => [ { head => 50 } ],
    tanks      => [ { elevation => 20, init_level => 2, min_level => 0.5, max_level => 5, diameter => 6 } ],
    pipes      => [ $pipe, { %{$pipe}, start => 0, end => 2 } ],
    law        => { kind => 0, viscosity => 0 },
    pattern    => [ 1, 1.5 ], pattern_step => 3600, hydraulic_step => 3600, steps => 2,
};
my $results = { heads => [ (0) x 2 ], flows => [ (0) x 4 ], levels => [ (0) x 3 ] };
eps_run( $model, { tolerance => 1e-8, max_iterations => 50 }, { work => [ (0) x work_len( 1, 2 ) ] }, $results );
printf "heads=%.6f %.6f\n", @{ $results->{heads} };
printf "levels=%.6f %.6f %.6f\n", @{ $results->{levels} };
```

```text
heads=35.754355 37.150267
levels=2.000000 5.000000 5.000000
```

### `eps_run_curve_euler`

- **In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume. The level moves with the explicit Euler level step.

- **Call:** `Math::RiceMath::FluidNetwork::eps_run_curve_euler($model, $curves, $options, $buffers, $results)`. For single precision, call `eps_run_curve_euler_f32` with the same arguments.
- **Inputs:** `model`, `options`, `buffers` and `results`: as for `eps_run`. `curves`: an array ref with one entry for each tank, in tank order. Each entry is an array ref of `[level, volume]` pairs in m and m^3. An empty entry gives a round tank.
- **Result:** `undef`; updates `results`. The heads, flows and tank levels for every step, in your arrays.
- **Errors:** `Math::RiceMath::FluidNetwork::Error::InvalidInput` when `curves` is not valid, or an error of `eps_run`.
- **Method:** As for `eps_run`, with the level step of the curve tank.

### `eps_run_curve_trap`

- **In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume. The level moves with the trapezoidal level step.

- **Call:** `Math::RiceMath::FluidNetwork::eps_run_curve_trap($model, $curves, $options, $buffers, $results)`. For single precision, call `eps_run_curve_trap_f32` with the same arguments.
- **Inputs:** `model`, `options`, `buffers` and `results`: as for `eps_run`. `curves`: an array ref with one entry for each tank, in tank order. Each entry is an array ref of `[level, volume]` pairs in m and m^3. An empty entry gives a round tank.
- **Result:** `undef`; updates `results`. The heads, flows and tank levels for every step, in your arrays.
- **Errors:** `Math::RiceMath::FluidNetwork::Error::InvalidInput` when `curves` is not valid, or an error of `eps_run`.
- **Method:** As for `eps_run`, with the level step of the curve tank.

### `inp_counts`

- **In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

- **Call:** `Math::RiceMath::FluidNetwork::inp_counts($text)`, or `inp_counts` after `use Math::RiceMath::FluidNetwork qw(inp_counts);`. For single precision, call `inp_counts_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | string | see fields | the file content as UTF-8 text | It is not a path. |

- **Result:** type ``{junctions, reservoirs, tanks, pipes}` counts`. The number of junctions, reservoirs, tanks and pipes. The keys are `junctions`, `reservoirs`, `tanks` and `pipes`.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::Parse` (`kind_name` is `parse`). Cause: A section header is bad, or a data line comes before any section. It does not check the numbers. To correct: Correct the line that the error names.
- **Method:** It scans the lines of the core sections and counts the data lines.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(inp_counts);

my $text = "[JUNCTIONS]\nJ1 10 0.5\n\n[RESERVOIRS]\nR1 50\n\n[PIPES]\nP1 R1 J1 100 300 130 0 Open\n\n[OPTIONS]\nUnits LPS\n";
my $c = inp_counts($text);
printf "junctions=%d reservoirs=%d tanks=%d pipes=%d\n", @{$c}{qw(junctions reservoirs tanks pipes)};
```

```text
junctions=1 reservoirs=1 tanks=0 pipes=1
```

### `inp_length_factor`

- **In plain words:** Gives the number that turns a length in a file unit into metres.

- **Call:** `Math::RiceMath::FluidNetwork::inp_length_factor($units)`, or `inp_length_factor` after `use Math::RiceMath::FluidNetwork qw(inp_length_factor);`. For single precision, call `inp_length_factor_f32` with the same arguments.
- **Inputs:** the flow unit code of the file.
- **Result:** the value that the example prints.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::Parse` (`kind_name` is `parse`). Cause: A line or number is bad. To correct: Correct the line that the error names.
- **Method:** It reads the lines of the named section.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(inp_length_factor);

printf "%.4f\n", inp_length_factor(1);
```

```text
0.3048
```

### `inp_diameter_factor`

- **In plain words:** Gives the number that turns a pipe diameter in a file unit into metres.

- **Call:** `Math::RiceMath::FluidNetwork::inp_diameter_factor($units)`, or `inp_diameter_factor` after `use Math::RiceMath::FluidNetwork qw(inp_diameter_factor);`. For single precision, call `inp_diameter_factor_f32` with the same arguments.
- **Inputs:** the flow unit code of the file.
- **Result:** the value that the example prints.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::Parse` (`kind_name` is `parse`). Cause: A line or number is bad. To correct: Correct the line that the error names.
- **Method:** It reads the lines of the named section.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(inp_diameter_factor);

printf "%.4f\n", inp_diameter_factor(1);
```

```text
0.0254
```

### `inp_times_read`

- **In plain words:** Reads the TIMES section of a network file, in seconds.

- **Call:** `Math::RiceMath::FluidNetwork::inp_times_read($text)`, or `inp_times_read` after `use Math::RiceMath::FluidNetwork qw(inp_times_read);`. For single precision, call `inp_times_read_f32` with the same arguments.
- **Inputs:** the file content as UTF-8 text.
- **Result:** the value that the example prints.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::Parse` (`kind_name` is `parse`). Cause: A line or number is bad. To correct: Correct the line that the error names.
- **Method:** It reads the lines of the named section.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(inp_times_read);

printf "%d\n", inp_times_read(q{})->{hydraulic_step};
```

```text
3600
```

### `inp_pattern_read`

- **In plain words:** Reads the multipliers of one pattern from the text of a network file.

- **Call:** `Math::RiceMath::FluidNetwork::inp_pattern_read($text, $id, $max)`, or `inp_pattern_read` after `use Math::RiceMath::FluidNetwork qw(inp_pattern_read);`. For single precision, call `inp_pattern_read_f32` with the same arguments.
- **Inputs:** the file content as UTF-8 text; id is the pattern name; max is the most values to read.
- **Result:** the value that the example prints.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::Parse` (`kind_name` is `parse`). Cause: A line or number is bad. To correct: Correct the line that the error names.
- **Method:** It reads the lines of the named section.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(inp_pattern_read);

printf "%d\n", scalar @{ inp_pattern_read("[PATTERNS]\nP1 1 2 3\n", q{P1}, 8) };
```

```text
3
```

### `inp_curve_read`

- **In plain words:** Reads the points of one curve from the text of a network file.

- **Call:** `Math::RiceMath::FluidNetwork::inp_curve_read($text, $id, $max)`, or `inp_curve_read` after `use Math::RiceMath::FluidNetwork qw(inp_curve_read);`. For single precision, call `inp_curve_read_f32` with the same arguments.
- **Inputs:** the file content as UTF-8 text; id is the curve name; max is the most points to read.
- **Result:** the value that the example prints.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::Parse` (`kind_name` is `parse`). Cause: A line or number is bad. To correct: Correct the line that the error names.
- **Method:** It reads the lines of the named section.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(inp_curve_read);

printf "%d\n", inp_curve_read("[CURVES]\nC1 1 2\nC1 3 4\n", q{C1}, 8)->[1][1];
```

```text
4
```

### `inp_pump_read`

- **In plain words:** Reads one pump of the PUMPS section by position.

- **Call:** `Math::RiceMath::FluidNetwork::inp_pump_read($text, $index)`, or `inp_pump_read` after `use Math::RiceMath::FluidNetwork qw(inp_pump_read);`. For single precision, call `inp_pump_read_f32` with the same arguments.
- **Inputs:** the file content as UTF-8 text; index is the position from 0.
- **Result:** the value that the example prints.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::Parse` (`kind_name` is `parse`). Cause: A line or number is bad. To correct: Correct the line that the error names.
- **Method:** It reads the lines of the named section.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(inp_pump_read);

printf "%s\n", inp_pump_read("[PUMPS]\nPU1 A B HEAD C1\n", 0)->{id};
```

```text
PU1
```

### `inp_valve_read`

- **In plain words:** Reads one valve of the VALVES section by position.

- **Call:** `Math::RiceMath::FluidNetwork::inp_valve_read($text, $index)`, or `inp_valve_read` after `use Math::RiceMath::FluidNetwork qw(inp_valve_read);`. For single precision, call `inp_valve_read_f32` with the same arguments.
- **Inputs:** the file content as UTF-8 text; index is the position from 0.
- **Result:** the value that the example prints.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::Parse` (`kind_name` is `parse`). Cause: A line or number is bad. To correct: Correct the line that the error names.
- **Method:** It reads the lines of the named section.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(inp_valve_read);

printf "%s\n", inp_valve_read("[VALVES]\nV1 A B 300 PRV 20 0\n", 0)->{id};
```

```text
V1
```

### `hazen_williams_loss_rhw`

- **In plain words:** Tells you the head loss of a pipe with the rounded Hazen-Williams form, h = 10.67 L |q|^1.852 / (C^1.852 d^4.87).
- **Call:** `hazen_williams_loss_rhw($q, $length, $diameter, $c)`. For single precision, call `hazen_williams_loss_rhw_f32` with the same arguments.
- **Result:** a pair [h, dh/dq]: the head loss in m (it has the sign of the flow) and its slope.
- **Errors:** InvalidInput for inputs outside the domains (length, diameter and c more than 0); NoValue for a nonfinite result.

### `darcy_weisbach_loss_cw`

- **In plain words:** Tells you the head loss of a pipe with the Darcy-Weisbach law and the Colebrook-White friction factor.
- **Call:** `darcy_weisbach_loss_cw($q, $length, $diameter, $roughness, $viscosity)`. For single precision, call `darcy_weisbach_loss_cw_f32` with the same arguments.
- **Result:** a pair [h, dh/dq]: the head loss in m and its slope. The flow is laminar below Reynolds number 2000, blended up to 4000, and Colebrook-White above.
- **Errors:** InvalidInput, NoConvergence, NoValue.

### `sparse_pcg_solve`

- **In plain words:** Solves A x = b for a symmetric positive definite sparse matrix with Jacobi-preconditioned conjugate gradients.
- **Call:** `sparse_pcg_solve($row_ptr, $col, $val, $b, $x, $tol, $max_iter)`. For single precision, call `sparse_pcg_solve_f32` with the same arguments. The array reference `x` holds the start values and, after a successful call, the solution.
- **Result:** the number of iterations done.
- **Errors:** InvalidInput, NoConvergence.

### `inp_read`

- **In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

- **Call:** `Math::RiceMath::FluidNetwork::inp_read($text, $tables)`, or `inp_read` after `use Math::RiceMath::FluidNetwork qw(inp_read);`. For single precision, call `inp_read_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | string | see fields | the file content as UTF-8 text | none stated |
| `tables` | hash ref | see fields | buffers that you own, with the lengths that `inp_counts` gave | Every number in the file must be finite in the number type. |

- **Result:** type ``{units, headloss}`; fills tables`. The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute. The keys are `units` and `headloss`.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `Math::RiceMath::FluidNetwork::Error::Parse` (`kind_name` is `parse`). Cause: A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values. To correct: Correct the line that the error names.
- **Method:** It reads the lines of each section in turn and fills the buffers.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(inp_read);

my $text = "[JUNCTIONS]\nJ1 10 0.5\n\n[RESERVOIRS]\nR1 50\n\n[PIPES]\nP1 R1 J1 100 300 130 0 Open\n\n[OPTIONS]\nUnits LPS\n";
my $tables = {
    junction_ids => [undef], reservoir_ids => [undef], tank_ids => [], pipe_ids => [undef],
    junctions    => [ {} ], reservoirs => [ {} ], tanks => [], pipes => [ {} ],
};
my $opts = inp_read( $text, $tables );
printf "units=%d ids=%s %s %s\n", $opts->{units}, $tables->{junction_ids}[0], $tables->{reservoir_ids}[0], $tables->{pipe_ids}[0];
printf "demand=%.6f head=%.6f length=%.6f\n", $tables->{junctions}[0]{demand}, $tables->{reservoirs}[0]{head}, $tables->{pipes}[0]{length};
```

```text
units=5 ids=J1 R1 P1
demand=0.500000 head=50.000000 length=100.000000
```

### `flow_unit_factor`

- **In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

- **Call:** `Math::RiceMath::FluidNetwork::flow_unit_factor($units)`, or `flow_unit_factor` after `use Math::RiceMath::FluidNetwork qw(flow_unit_factor);`. For single precision, call `flow_unit_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `units` | integer | none | the flow unit that `inp_read` returned (for example gallons per minute or litres per second) | none stated |

- **Result:** type `cubic metres per second per input unit`. The factor. Multiply a file flow by it to get m^3/s.
- **Errors:** none. The function never fails. `flow_unit_factor` gives NaN for a unit code outside 0 to 9.
- **Method:** A fixed table of exact unit definitions.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(flow_unit_factor);

printf "factor=%.6f\n", flow_unit_factor(5);
```

```text
factor=0.001000
```

### `work_len`

- **In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

- **Call:** `Math::RiceMath::FluidNetwork::work_len($junctions, $pipes (counts))`, or `work_len` after `use Math::RiceMath::FluidNetwork qw(work_len);`. For single precision, call `work_len_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `junctions` | integer | see fields | the number of junctions | A count, 0 or more. |
| `pipes` | integer | see fields | the number of pipes | A count, 0 or more. Keep both counts small enough that the result fits in the integer type. |

- **Result:** type `required work length`. The length of the work buffer, as a count of values.
- **Errors:** none. The function never fails.
- **Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(work_len);

printf "work_len=%d\n", work_len( 3, 2 );
```

```text
work_len=16
```

### `check_slices`

- **In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

- **Call:** `Math::RiceMath::FluidNetwork::check_slices($net, $work, $heads, $flows)`, or `check_slices` after `use Math::RiceMath::FluidNetwork qw(check_slices);`. For single precision, call `check_slices_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | hash ref | see fields | the network | Only the counts of junctions and pipes are used. |
| `work` | array ref | see fields | the work buffer | It holds at least `work_len` values. A longer buffer is fine. |
| `heads` | array ref | see fields | one value for each junction | Fixed-head nodes are not counted. |
| `flows` | array ref | see fields | one value for each pipe | Closed pipes are counted. |

- **Result:** type `undef; validates model and slice lengths`. Nothing, when all sizes are right.
- **Errors:**
  - `Math::RiceMath::FluidNetwork::Error::InvalidInput` (`kind_name` is `invalid_input`). Cause: `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order. To correct: Change the input so that it is inside the limits of the Inputs table.
- **Method:** It compares the lengths of the buffers with the counts of the network.
- **Example:** a short call and its printed result.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidNetwork qw(check_slices work_len);

my $pipe = { start => 1, end => 0, length => 100, diameter => 0.3, roughness => 130, minor_loss => 0, open => 1 };
my $net = { junctions => [ { elevation => 0, demand => 0.01 } ], fixed => [ { head => 50 } ], pipes => [$pipe] };
my @work  = (0) x work_len( 1, 1 );
my @heads = (0);
my @flows = (0);
check_slices( $net, \@work, \@heads, \@flows );
print "sizes ok\n";
```

```text
sizes ok
```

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

## Number types

- **Number:** a Perl number. A call without a suffix uses `float64`. A call with the suffix `_f32` uses `float32`, and the result is a Perl number.
- **Pair and triple:** array refs, for example `[loss, slope]` and `[h0, r, c]`.
- **Integer:** counts, indexes, unit codes and `max_iterations`.
- **Records:** hash refs. The keys are the field names in the sections above.

## Accuracy

The test data are rows of inputs and expected results from independent calculations. A report in the repository lists the comparison of the Rust library: 1432 rows for `float64` and 1432 rows for `float32`. For each function it gives `worst`: the largest error, measured in units of the rounding step of the number type times the size of the values. The largest `worst` value in the report is 2279.000 (function `gga_solve`, type `f64`). Each test row has its own bound, and every result stays inside it. A match with the test rows does not prove the accuracy for every real network.

The Perl module has no hydraulic formulas. It calls the C library, which calls the Rust code. The results are the Rust results for `float64` and `float32`.

The batch functions are in the Rust library only.
Not in this language: batch_kernel, force_scalar_kernel, reynolds_batch, minor_loss_batch

## Release notes

The newest entry is first. Only changes that a Perl user can see are listed.

- **CPAN 0.1.2:** Install the Perl module with `cpanm Math::RiceMath::FluidNetwork`. You can also build it from a checkout of the `perl/` folder, as the Install section shows.
- **Rust 0.1.1 (2026-12-08):** The Perl module gives the functions of this Rust release.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, open an issue: [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).

## Why this route

FFI::Platypus calls the existing [C library](c-api.md) without a Perl XS extension.
The binding marshals arguments, results and per-call errors; it contains no hydraulic formulas.
The runtime dependency is FFI::Platypus; all other modules used by the binding are Perl core modules.
SI units and model conventions follow the Rust and C APIs. Results describe heads, flows, losses
and levels; they do not assess network adequacy.

The measured tank fill and event forms are available in Rust. Their bindings come with a separate language task.
Not in this language: tank_fill_time_u, tank_event_time_lin_u, event_step_u

## Technical notes

### Lint and tests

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
