# ricemath-fluid-network

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/bl <<cut 1539 chars by kit>>

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. En <<cut 278 chars by kit>>

This crate is the Rust version. It gives head loss and head in m of water, flow in m^3/s and tank level in m.
It uses the Hazen-Williams, Darcy-Weisbach and Chezy-Manning head loss methods and the Todini-Pilati global gradient method.

## Install

For Perl, install [Math::RiceMath::FluidNetwork](docs/perl.md) with `cpanm Math::RiceMath::FluidNetwork`.

For Ada, add the [ricemath_fluid_network](docs/ada.md) crate with `alr with ricemath_fluid_network`.

Run this command in your project folder:

```sh
cargo add ricemath-fluid-network
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-fluid-network = "0.1"
```

Import a function in your code:

```rust
use ricemath_fluid_network::hazen_williams_loss;
```

Supported versions and platforms:

- Latest release: 0.1.2 on crates.io. The declared minimum Rust version is `1.85`. This is not a claim of a tested build on that toolchain.
- The crate is plain Rust. It runs on every platform that Rust supports.
- `no_std` support: the default feature is `std`. For `no_std`, set `default-features = false` on the dependency.
- No allocation: all work and result buffers are slices that you own.
- Without `simd`, no unsafe code is compiled.
- `f32` and `f64` work with every function.
- One dependency: `libm`. Transcendental math goes through `libm` via the sealed `Float` trait.

## SIMD batches

The `simd` feature is off by default. To enable it, use:

```toml
ricemath-fluid-network = { version = "0.1", features = ["simd"] }
```

It adds AVX2 kernels on supported x86-64 processors and NEON kernels on ARM64.
These kernels process `reynolds_batch` and `minor_loss_batch` for `f32` and `f64`.
Other processors use the scalar kernel. Each result has the same bits as the scalar
function, and errors stay the same. The feature permits unsafe code inside the kernels.
Speed depends on the function and batch size. See the [measured timings](docs/benchmarks.md).

## Quick start

This program gets a result. The inputs are test values: flow in m^3/s, length and inner diameter in m. C has no unit.
Head loss follows the sign of the flow.

```rust
use ricemath_fluid_network::{Error, hazen_williams_loss};

fn main() -> Result<(), Error> {
    // Flow in m^3/s, length and inner diameter in m, C without unit.
    let [head_loss, slope] = hazen_williams_loss(
        0.1_f64,
        1000.0,
        0.3,
        130.0,
    )?;
    println!("head loss = {head_loss:.3} m");
    println!("slope = {slope:.1} m per m^3/s");
    Ok(())
}
```

```text
head loss = 6.433 m
slope = 119.1 m per m^3/s
```

This program shows an error. The function checks its inputs and gives `Err` for a bad value.

```rust
use ricemath_fluid_network::{Error, hazen_williams_loss};

fn main() {
    // The diameter is negative, so the call gives an error.
    let result: Result<[f64; 2], Error> =
        hazen_williams_loss(0.1, 1000.0, -0.3, 130.0);
    match result {
        Ok([head_loss, _]) => println!("head loss = {head_loss:.3} m"),
        Err(error) => println!("error: {error}"),
    }
}
```

```text
error: invalid input diameter: must be finite and greater than 0
```

## Functions

Each function is available at the crate root. Run `cargo doc --offline --locked --no-deps --open` for the API pages.
The index below links each function to its section.
For head loss functions, `[h, dh/dq]` has units `[m, m/(m^3/s)]`.
Lengths and diameters are in m. Kinematic viscosity is in m^2/s. Pressure arguments are pressure heads in m, not pressures in Pa.
All numeric arguments must be finite. Every function works with `f32` and `f64`. In the signatures, `T` stands for one of them.
Each example is the body of a function that returns `Result<(), Error>`. The example values are test numbers, not network design guidance.
The functions find hydraulic quantities from the data of the caller. They do not assess network adequacy and contain no design limits. Check the model and the results before real use.

- [`hazen_williams_resistance`](#hazen_williams_resistance): Hazen-Williams resistance, SI velocity form; inputs Length/diameter m, C dimensionless; r in m/(m^3/s)^n, n = 1/0.54.
- [`hazen_williams_loss`](#hazen_williams_loss): Signed Hazen-Williams loss and slope; inputs Flow m^3/s, length/diameter m, C dimensionless; [h, dh/dq].
- [`batch_kernel`](#batch_kernel): No inputs; returns a kernel name; inputs Reports `"scalar"`, `"avx2"` or `"neon"`.
- [`force_scalar_kernel`](#force_scalar_kernel): on: bool; inputs Test hook; forces the scalar kernel.
- [`reynolds_batch`](#reynolds_batch): q: m^3/s; diameter: m; viscosity: m^2/s; result: no unit; inputs Scalar Reynolds formula for each lane.
- [`minor_loss_batch`](#minor_loss_batch): q: m^3/s; diameter: m; k: no unit; result: m and s/m^2; inputs Scalar minor loss and derivative for each lane.
- [`reynolds`](#reynolds): Reynolds number from pipe flow; inputs Flow m^3/s, diameter m, viscosity m^2/s; dimensionless Re.
- [`darcy_friction_factor`](#darcy_friction_factor): Darcy friction factor: laminar, Hermite transition, Swamee-Jain; inputs Re and relative roughness dimensionless; dimensionless factor.
- [`darcy_weisbach_loss`](#darcy_weisbach_loss): Darcy-Weisbach loss and slope; inputs Flow m^3/s, length/diameter/absolute roughness m, viscosity m^2/s; [h, dh/dq].
- [`manning_loss`](#manning_loss): Chezy-Manning full circular pipe loss; inputs Flow m^3/s, length/diameter m, n in s/m^(1/3); [h, dh/dq].
- [`minor_loss`](#minor_loss): Fitting loss from coefficient K; inputs Flow m^3/s, diameter m, K dimensionless; [h, dh/dq].
- [`pump_curve_one_point`](#pump_curve_one_point): Quadratic pump curve from one operating point; inputs Flow m^3/s, head m; [h0 in m, r in m/(m^3/s)^c, c dimensionless].
- [`pump_curve_three_points`](#pump_curve_three_points): Power-law pump curve from shutoff and two operating points; inputs Points [m^3/s, m]; [h0 in m, r in m/(m^3/s)^c, c dimensionless].
- [`pump_gain`](#pump_gain): Pump gain and slope using speed affinity laws; inputs Curve as above, relative speed dimensionless, flow m^3/s; [m, m/(m^3/s)].
- [`emitter_flow`](#emitter_flow): Power-law emitter flow and pressure derivative; inputs Head m, coefficient (m^3/s)/m^exponent, exponent dimensionless; [m^3/s, (m^3/s)/m].
- [`pressure_demand`](#pressure_demand): Wagner-Shamir-Marks pressure-driven demand; inputs Demand m^3/s, heads m, exponent dimensionless; [m^3/s, (m^3/s)/m].
- [`tank_area`](#tank_area): Cylindrical tank cross-section; inputs Tank dimensions m; area m^2.
- [`tank_volume`](#tank_volume): Cylindrical tank water volume; inputs Tank dimensions and level m; volume m^3.
- [`tank_step`](#tank_step): Explicit mass balance with level clamp; inputs Level m, net inflow m^3/s, duration s; level m.
- [`pattern_factor`](#pattern_factor): Repeating piecewise constant demand multiplier; inputs Factors dimensionless, step/time s; dimensionless factor.
- [`pipe_loss`](#pipe_loss): Select head loss law and add minor loss; inputs Pipe data in selected law's units, flow m^3/s; [h, dh/dq].
- [`gga_solve`](#gga_solve): Todini-Pilati global gradient steady-state solve; inputs SI network and loss closure; heads m, flows m^3/s, dimensionless convergence change.
- [`eps_run`](#eps_run): Fixed-step extended-period hydraulic simulation; inputs SI model, time steps s; heads/levels m, flows m^3/s.
- [`inp_counts`](#inp_counts): Count supported EPANET .inp records; inputs Text; dimensionless record counts.
- [`inp_read`](#inp_read): Read supported EPANET .inp records into slices; inputs Text; values retain file units, options identify flow units and loss law.
- [`flow_unit_factor`](#flow_unit_factor): Convert a flow unit to SI; inputs FlowUnits enum; factor in (m^3/s) per file flow unit.
- [`work_len`](#work_len): Size steady-state solver workspace; inputs Junction/pipe counts; dimensionless count of float slots.
- [`check_slices`](#check_slices): Validate workspace and result lengths; inputs Network and slices; unitless length checks.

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

### `hazen_williams_resistance`

- **In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

- **Call:**

```rust
pub fn hazen_williams_resistance<T: Float>(
    length: T,
    diameter: T,
    c: T,
) -> Result<T, Error>
```

- **Inputs:**

- `length`: type `T`; unit m; pipe length in m. Limits: Finite and more than 0.
- `diameter`: type `T`; unit m; inside diameter in m. Limits: Finite and more than 0.
- `c`: type `T`; unit none; Hazen-Williams roughness number, no unit. Limits: Finite and more than 0.

- **Result:** type `T`, unit m/(m^3/s)^n, with n = 1/0.54. The resistance `r`, so that the loss is `r` times the flow to a power.
- **Errors:**

- `Error::InvalidInput`: `length`, `diameter` or `c` is not finite or is not more than 0. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe). Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::hazen_williams_resistance;

let r = hazen_williams_resistance(1000.0_f64, 0.3, 130.0)?;
println!("r = {r:.1}");
```

```text
r = 457.3
```

- **Method:** One formula with the Hazen-Williams constant and the pipe size.

### `hazen_williams_loss`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

- **Call:**

```rust
pub fn hazen_williams_loss<T: Float>(
    q: T,
    length: T,
    diameter: T,
    c: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `q`: type `T`; unit m^3/s; flow in m^3/s. Limits: Finite. A negative value means the water flows the other way.
- `length`: type `T`; unit m; pipe length in m. Limits: Finite and more than 0.
- `diameter`: type `T`; unit m; inside diameter in m. Limits: Finite and more than 0. Do not give mm.
- `c`: type `T`; unit none; Hazen-Williams roughness number, no unit. Limits: Finite and more than 0.

- **Result:** type `[T; 2]`, unit m and m/(m^3/s). A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0).
- **Errors:**

- `Error::InvalidInput`: `q` is not finite. Give a value that is inside
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 50606 bytes)
