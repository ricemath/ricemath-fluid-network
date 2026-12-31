# ricemath-fluid-network

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. For example, you give it a pipe that is 100 m long and 0.2 m wide, and a flow of 0.05 m^3/s. It tells you how much pressure the water loses in that pipe.

This crate is the Rust version. It gives head loss and head in m of water, flow in m^3/s and tank level in m.
It uses the Hazen-Williams, Darcy-Weisbach and Chezy-Manning head loss methods and the Todini-Pilati global gradient method.

## Install

For Perl, install [Math::RiceMath::FluidNetwork](docs/perl.md) with `cpanm Math::RiceMath::FluidNetwork`.

For Ada, the [ricemath_fluid_network](docs/ada.md) crate is not in the Alire index yet. Build it from the source: the page has the steps.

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
- Two dependencies: `libm`, for the elementary functions, and `ricemath-core`, the shared number crate that holds the `Measured` and `Fraction` types. Transcendental math goes through `libm` via the sealed `Float` trait.

## SIMD batches

The `simd` feature is off by default. To enable it, use:

```toml
ricemath-fluid-network = { version = "0.1", features = ["simd"] }
```

It adds an AVX2 kernel on supported x86-64 processors (for `minor_loss_batch` with `f32` only;
the other x86-64 kernels were not faster than the plain loop and use the scalar kernel) and
NEON kernels on ARM64. Other processors use the scalar kernel. Each result has the same bits as the scalar
function, and errors stay the same. The feature permits unsafe code inside the kernels.
Speed depends on the function and batch size. See the [measured timings](docs/benchmarks.md).

## Quick start

See [Worked examples](docs/pages/examples.md) for pipe loss, pump gain and demand pattern calculations.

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

- `Error::InvalidInput`: `q` is not finite. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::hazen_williams_loss;

let [h, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
println!("h = {h:.3} m, slope = {slope:.1}");
```

```text
h = 6.433 m, slope = 119.1
```

- **Method:** The Hazen-Williams power law of the flow, with its exact slope.

### `reynolds`

- **In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

- **Call:**

```rust
pub fn reynolds<T: Float>(
    q: T,
    diameter: T,
    viscosity: T,
) -> Result<T, Error>
```

- **Inputs:**

- `q`: type `T`; unit m^3/s; flow in m^3/s. Limits: Finite. The sign is ignored.
- `diameter`: type `T`; unit m; inside diameter in m. Limits: Finite and more than 0.
- `viscosity`: type `T`; unit m^2/s; kinematic viscosity of the water in m^2/s. Limits: Finite and more than 0. Do not give dynamic viscosity.

- **Result:** type `T`, unit none. The Reynolds number, no unit.
- **Errors:**

- `Error::InvalidInput`: `q` is not finite. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::reynolds;

let re = reynolds(0.05_f64, 0.2, 1.0e-6)?;
println!("Re = {re:.0}");
```

```text
Re = 318310
```

- **Method:** Flow speed times diameter, divided by the viscosity.

### `darcy_friction_factor`

- **In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

- **Call:**

```rust
pub fn darcy_friction_factor<T: Float>(
    re: T,
    rel_roughness: T,
) -> Result<T, Error>
```

- **Inputs:**

- `re`: type `T`; unit none; Reynolds number, no unit. Limits: Finite and more than 0.
- `rel_roughness`: type `T`; unit none; wall roughness divided by diameter, no unit. Limits: Finite and 0 or more. Do not give the roughness in m.

- **Result:** type `T`, unit none. The Darcy friction factor, no unit.
- **Errors:**

- `Error::InvalidInput`: `re` is not finite or is not more than 0. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::darcy_friction_factor;

let f = darcy_friction_factor(100_000.0_f64, 0.001)?;
println!("f = {f:.4}");
```

```text
f = 0.0223
```

- **Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.

### `darcy_weisbach_loss`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

- **Call:**

```rust
pub fn darcy_weisbach_loss<T: Float>(
    q: T,
    length: T,
    diameter: T,
    roughness: T,
    viscosity: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `q`: type `T`; unit m^3/s; flow in m^3/s. Limits: Finite.
- `length`: type `T`; unit m; pipe length in m. Limits: Finite and more than 0.
- `diameter`: type `T`; unit m; inside diameter in m. Limits: Finite and more than 0.
- `roughness`: type `T`; unit m; wall roughness in m. Limits: Finite and 0 or more. Do not give mm or a relative value.
- `viscosity`: type `T`; unit m^2/s; kinematic viscosity in m^2/s. Limits: Finite and more than 0.

- **Result:** type `[T; 2]`, unit m and m/(m^3/s). A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**

- `Error::InvalidInput`: `q` is not finite. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::darcy_weisbach_loss;

let [h, slope] = darcy_weisbach_loss(
    0.05_f64,
    100.0,
    0.2,
    0.0001,
    1.0e-6,
)?;
println!("h = {h:.3} m, slope = {slope:.1}");
```

```text
h = 1.179 m, slope = 45.5
```

- **Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.

### `manning_loss`

- **In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

- **Call:**

```rust
pub fn manning_loss<T: Float>(
    q: T,
    length: T,
    diameter: T,
    n: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `q`: type `T`; unit m^3/s; flow in m^3/s. Limits: Finite.
- `length`: type `T`; unit m; pipe length in m. Limits: Finite and more than 0.
- `diameter`: type `T`; unit m; inside diameter in m. Limits: Finite and more than 0.
- `n`: type `T`; unit s/m^(1/3); Manning roughness in s/m^(1/3). Limits: Finite and more than 0. Do not give a Hazen-Williams C.

- **Result:** type `[T; 2]`, unit m and m/(m^3/s). A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**

- `Error::InvalidInput`: `q` is not finite. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::manning_loss;

let [h, slope] = manning_loss(0.05_f64, 100.0, 0.2, 0.013)?;
println!("h = {h:.3} m, slope = {slope:.1}");
```

```text
h = 2.324 m, slope = 93.0
```

- **Method:** The Manning formula for a pipe that is full.

### `minor_loss`

- **In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

- **Call:**

```rust
pub fn minor_loss<T: Float>(
    q: T,
    diameter: T,
    k: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `q`: type `T`; unit m^3/s; flow in m^3/s. Limits: Finite.
- `diameter`: type `T`; unit m; inside diameter in m. Limits: Finite and more than 0.
- `k`: type `T`; unit none; loss coefficient of the fitting, no unit. Limits: Finite and 0 or more. It is not a length.

- **Result:** type `[T; 2]`, unit m and m/(m^3/s). A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**

- `Error::InvalidInput`: `q` is not finite. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::minor_loss;

let [h, slope] = minor_loss(0.05_f64, 0.2, 0.5)?;
println!("h = {h:.4} m, slope = {slope:.2}");
```

```text
h = 0.0646 m, slope = 2.58
```

- **Method:** The loss is `k` times the velocity head of the flow.

### `pump_curve_one_point`

- **In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

- **Call:**

```rust
pub fn pump_curve_one_point<T: Float>(
    flow: T,
    head: T,
) -> Result<[T; 3], Error>
```

- **Inputs:**

- `flow`: type `T`; unit m^3/s; design flow in m^3/s. Limits: Finite and more than 0.
- `head`: type `T`; unit m; design head in m. Limits: Finite and more than 0.

- **Result:** type `[T; 3]`, unit m, m/(m^3/s)^c and none. The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2).
- **Errors:**

- `Error::InvalidInput`: `flow` or `head` is not finite or is not more than 0. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when a result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::pump_curve_one_point;

let [h0, r, c] = pump_curve_one_point(0.05_f64, 30.0)?;
println!("h0 = {h0:.1} m, r = {r:.0}, c = {c}");
```

```text
h0 = 40.0 m, r = 4000, c = 2
```

- **Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.
- **Notes:** A pump curve is a standalone calculation. The network functions do not use pumps.

### `pump_curve_three_points`

- **In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

- **Call:**

```rust
pub fn pump_curve_three_points<T: Float>(
    points: [[T; 2]; 3],
) -> Result<[T; 3], Error>
```

- **Inputs:**

- `points`: type `[[T; 2]; 3]`; unit m^3/s and m; three pairs `[flow, head]`. Limits: Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0).

- **Result:** type `[T; 3]`, unit m, m/(m^3/s)^c and none. The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent.
- **Errors:**

- `Error::InvalidInput`: A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite. Give a value that is inside the limits of the Inputs table. The error names the argument.

- **Example:**

```rust
use ricemath_fluid_network::pump_curve_three_points;

let points = [[0.0_f64, 40.0], [0.05, 32.0], [0.1, 15.0]];
let [h0, r, c] = pump_curve_three_points(points)?;
println!("h0 = {h0:.1} m, r = {r:.1}, c = {c:.3}");
```

```text
h0 = 40.0 m, r = 1101.0, c = 1.644
```

- **Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.

### `pump_gain`

- **In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

- **Call:**

```rust
pub fn pump_gain<T: Float>(
    curve: [T; 3],
    speed: T,
    q: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `curve`: type `[T; 3]`; unit m, m/(m^3/s)^c, none; `[h0, r, c]` from a curve function. Limits: All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0.
- `speed`: type `T`; unit none; speed as a ratio of the full speed (1 is full speed), no unit. Limits: Finite and more than 0. Do not give rpm.
- `q`: type `T`; unit m^3/s; flow in m^3/s. Limits: Finite and 0 or more.

- **Result:** type `[T; 2]`, unit m and m/(m^3/s). A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0).
- **Errors:**

- `Error::InvalidInput`: `curve`, `speed` or `q` is out of range. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when a result is not finite (the slope at no flow when `c` is below 1). Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::{pump_curve_one_point, pump_gain};

let curve = pump_curve_one_point(0.05_f64, 30.0)?;
let [h, slope] = pump_gain(curve, 1.0, 0.03)?;
println!("gain = {h:.2} m, slope = {slope:.1}");
```

```text
gain = 36.40 m, slope = -240.0
```

- **Method:** The curve at full speed, scaled with the pump affinity laws.

### `emitter_flow`

- **In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

- **Call:**

```rust
pub fn emitter_flow<T: Float>(
    coefficient: T,
    exponent: T,
    pressure: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `coefficient`: type `T`; unit (m^3/s) per m^exponent; flow in m^3/s at 1 m of pressure head. Limits: Finite and 0 or more.
- `exponent`: type `T`; unit none; power of the pressure, no unit. Limits: Finite and more than 0.
- `pressure`: type `T`; unit m; pressure head in m. Limits: Finite. Do not give Pa.

- **Result:** type `[T; 2]`, unit m^3/s and (m^3/s)/m. A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0.
- **Errors:**

- `Error::InvalidInput`: `coefficient` is not finite or is below 0. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::emitter_flow;

let [q, slope] = emitter_flow(0.001_f64, 0.5, 20.0)?;
println!("q = {q:.5} m^3/s, slope = {slope:.6}");
```

```text
q = 0.00447 m^3/s, slope = 0.000112
```

- **Method:** A power law of the pressure head.
- **Notes:** An emitter is a standalone calculation. The network functions do not use emitters.

### `pressure_demand`

- **In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

- **Call:**

```rust
pub fn pressure_demand<T: Float>(
    required: T,
    p_min: T,
    p_required: T,
    pressure: T,
    exponent: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `required`: type `T`; unit m^3/s; full demand in m^3/s. Limits: Finite and 0 or more.
- `p_min`: type `T`; unit m; pressure head in m at or below which the flow is 0. Limits: Finite.
- `p_required`: type `T`; unit m; pressure head in m at or above which the flow is the full demand. Limits: Finite and more than `p_min`.
- `pressure`: type `T`; unit m; the pressure head in m. Limits: Finite. It is the fourth argument.
- `exponent`: type `T`; unit none; power for the range between the two limits, no unit. Limits: Finite and more than 0.

- **Result:** type `[T; 2]`, unit m^3/s and (m^3/s)/m. A pair `[q, dq/dp]`: the flow in m^3/s and its slope.
- **Errors:**

- `Error::InvalidInput`: `required` is not finite or is below 0. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::pressure_demand;

let [q, slope] = pressure_demand(0.01_f64, 0.0, 20.0, 12.0, 0.5)?;
println!("q = {q:.5} m^3/s, slope = {slope:.6}");
```

```text
q = 0.00775 m^3/s, slope = 0.000323
```

- **Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.
- **Notes:** Pressure-driven demand is a standalone calculation. The network functions do not use it.

### `tank_area`

- **In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

- **Call:**

```rust
pub fn tank_area<T: Float>(tank: &Tank<T>) -> Result<T, Error>
```

- **Inputs:**

- `tank`: type `&Tank<T>`; unit see Tank; the tank data. Limits: Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0.

Type that this function uses:

- `Tank<T>` is a struct. `elevation` (`T`) is the height of the tank bottom in m. `init_level`, `min_level` and `max_level` (`T`) are water depths in m. `diameter` (`T`) is the inside diameter in m. The tank is a cylinder.

- **Result:** type `T`, unit m^2. The area in m^2.
- **Errors:**

- `Error::InvalidInput`: A field of the tank is out of range. It also fails when the area is not finite. Give a value that is inside the limits of the Inputs table. The error names the argument.

- **Example:**

```rust
use ricemath_fluid_network::{Tank, tank_area};

let tank = Tank {
    elevation: 30.0_f64,
    init_level: 2.0,
    min_level: 0.5,
    max_level: 5.0,
    diameter: 10.0,
};
let area = tank_area(&tank)?;
println!("area = {area:.2} m^2");
```

```text
area = 78.54 m^2
```

- **Method:** Pi times the diameter squared, divided by 4.

### `tank_volume`

- **In plain words:** Tells you how much water a round tank holds at a given level.

- **Call:**

```rust
pub fn tank_volume<T: Float>(
    tank: &Tank<T>,
    level: T,
) -> Result<T, Error>
```

- **Inputs:**

- `tank`: type `&Tank<T>`; unit see Tank; the tank data, as for `tank_area`. Limits: -
- `level`: type `T`; unit m; water depth above the tank bottom in m. Limits: Finite and from `min_level` to `max_level`.

- **Result:** type `T`, unit m^3. The volume in m^3.
- **Errors:**

- `Error::InvalidInput`: A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite. Give a value that is inside the limits of the Inputs table. The error names the argument.

- **Example:**

```rust
use ricemath_fluid_network::{Tank, tank_volume};

let tank = Tank {
    elevation: 30.0_f64,
    init_level: 2.0,
    min_level: 0.5,
    max_level: 5.0,
    diameter: 10.0,
};
let volume = tank_volume(&tank, 2.0)?;
println!("volume = {volume:.2} m^3");
```

```text
volume = 157.08 m^3
```

- **Method:** The area times the level.

### `tank_step`

- **In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

- **Call:**

```rust
pub fn tank_step<T: Float>(
    tank: &Tank<T>,
    level: T,
    inflow: T,
    dt: T,
) -> Result<T, Error>
```

- **Inputs:**

- `tank`: type `&Tank<T>`; unit see Tank; the tank data, as for `tank_area`. Limits: -
- `level`: type `T`; unit m; the present depth in m. Limits: Finite and from `min_level` to `max_level`.
- `inflow`: type `T`; unit m^3/s; net flow into the tank in m^3/s. Limits: Finite. A negative value means the tank drains.
- `dt`: type `T`; unit s; time step in s. Limits: Finite and more than 0.

- **Result:** type `T`, unit m. The new level in m. It stays between `min_level` and `max_level`.
- **Errors:**

- `Error::InvalidInput`: A field of the tank is out of range or `level` is out of range. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::{Tank, tank_step};

let tank = Tank {
    elevation: 30.0_f64,
    init_level: 2.0,
    min_level: 0.5,
    max_level: 5.0,
    diameter: 10.0,
};
let level = tank_step(&tank, 2.0, 0.01, 3600.0)?;
println!("level = {level:.4} m");
```

```text
level = 2.4584 m
```

- **Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.

### `pattern_factor`

- **In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

- **Call:**

```rust
pub fn pattern_factor<T: Float>(
    factors: &[T],
    step: T,
    time: T,
) -> Result<T, Error>
```

- **Inputs:**

- `factors`: type `&[T]`; unit none; the pattern, one or more values with no unit. Limits: Each value is finite and 0 or more.
- `step`: type `T`; unit s; the time that one value lasts, in s. Limits: Finite and more than 0.
- `time`: type `T`; unit s; the time in s. Limits: Finite and 0 or more.

- **Result:** type `T`, unit none. The multiplier, no unit.
- **Errors:**

- `Error::InvalidInput`: `factors` is empty or holds a bad value. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::pattern_factor;

let factors = [0.6_f64, 1.0, 1.4];
let factor = pattern_factor(&factors, 3600.0, 5400.0)?;
println!("factor = {factor}");
```

```text
factor = 1
```

- **Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.

### `pipe_loss`

- **In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

- **Call:**

```rust
pub fn pipe_loss<T: Float>(
    law: Law<T>,
    pipe: &Pipe<T>,
    q: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `law`: type `Law<T>`; unit see Law; the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning. Limits: -
- `pipe`: type `&Pipe<T>`; unit see Pipe; the pipe data. Limits: `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says.
- `q`: type `T`; unit m^3/s; flow in m^3/s. Limits: Finite.

Types that this function uses:

- `Law<T>` is an enum. `Law::HazenWilliams` uses a pipe `roughness` that is the C value (no unit). `Law::DarcyWeisbach { viscosity }` uses a `roughness` in m and a kinematic viscosity in m^2/s. `Law::ChezyManning` uses a `roughness` that is the Manning n in s/m^(1/3).
- `Pipe<T>` is a struct. `start` and `end` (`usize`) are node indexes. `length` and `diameter` (`T`) are in m. `roughness` (`T`) follows the law. `minor_loss` (`T`) is the sum of the fitting coefficients K, no unit. `open` (`bool`) is `false` for a closed pipe. Positive flow goes from `start` to `end`.

- **Result:** type `[T; 2]`, unit m and m/(m^3/s). A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**

- `Error::InvalidInput`: The viscosity of the law is not finite or is not more than 0. Give a value that is inside the limits of the Inputs table. The error names the argument.
- `Error::NoValue`: It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite. Use values that give a finite result.

- **Example:**

```rust
use ricemath_fluid_network::{Law, Pipe, pipe_loss};

let pipe = Pipe {
    start: 0,
    end: 1,
    length: 100.0_f64,
    diameter: 0.2,
    roughness: 130.0,
    minor_loss: 1.0,
    open: true,
};
let [h, slope] = pipe_loss(Law::HazenWilliams, &pipe, 0.05)?;
println!("h = {h:.3} m, slope = {slope:.1}");
```

```text
h = 1.413 m, slope = 52.7
```

- **Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.

### `gga_solve`

- **In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

- **Call:**

```rust
pub fn gga_solve<T: Float><F: FnMut(usize, T) -> Result<[T; 2], Error>>(
    net: &Network<'_, T>,
    loss: F,
    options: &Options<T>,
    work: &mut [T],
    heads: &mut [T],
    flows: &mut [T],
) -> Result<Stats<T>, Error>
```

- **Inputs:**

- `net`: type `&Network<T>`; unit see Network; The network. Limits: All values finite. Pipe data valid.
- `loss`: type `FnMut(usize, T) -> Result<[T; 2], Error>`; unit m and m/(m^3/s); A function that gives `[h, dh/dq]` for a pipe index and a flow, for example one that calls `pipe_loss`. Limits: It must not fail for the flows of the solve.
- `options`: type `&Options<T>`; unit see Options; The stop rule. Limits: `tolerance` finite and more than 0. `max_iterations` 1 or more.
- `work`: type `&mut [T]`; unit count of values; Work buffer that you own. Limits: Length at least `work_len(junctions, pipes)`.
- `heads`: type `&mut [T]`; unit m; Result buffer: one head for each junction. Limits: Length equal to the number of junctions.
- `flows`: type `&mut [T]`; unit m^3/s; Result buffer: one flow for each pipe. Limits: Length equal to the number of pipes. Closed pipes count.

Types that this function uses:

- `Junction<T>` has `elevation` (`T`, m) and `demand` (`T`, m^3/s). Positive demand leaves the junction. Negative demand is an inflow.
- `FixedHead<T>` has `head` (`T`, m). It is a node with a known head, such as a reservoir.
- `Network<'a, T>` has three borrowed slices: `junctions`, `fixed` and `pipes`. Number the junctions first and the fixed-head nodes after them. A pipe names its nodes with these numbers.
- `Options<T>` has `tolerance` (`T`) and `max_iterations` (`usize`). `Options::standard()` gives the default values.
- `Stats<T>` is described under Result.

- **Result:** type `Stats<T>`, unit none (the heads and flows are in your buffers). The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change. Fields of `Stats`: `iterations` (`usize`, the number of rounds) and `change` (`T`, the last change between two rounds).
- **Errors:**

- `Error::InvalidInput`: the network, the options or a buffer length is not valid. Correct the argument that the error names.
- `Error::Singular`: a junction has no path of open pipes to a fixed-head node. Connect the junction or open a pipe.
- `Error::NoConvergence`: the solve did not settle within `max_iterations`. Raise `max_iterations` or check the model.
- `Error::NoValue`: a result is not finite in the number type. Check the values of the model.
- Any error that the `loss` function gives is passed on.

- **Example:**

```rust
use ricemath_fluid_network::{
    FixedHead, Junction, Law, Network, Options, Pipe, gga_solve,
    pipe_loss, work_len,
};

let junctions = [
    Junction {
        elevation: 0.0_f64,
        demand: 0.01,
    },
    Junction {
        elevation: 0.0,
        demand: 0.02,
    },
];
let reservoirs = [FixedHead { head: 50.0 }];
let pipe = Pipe {
    start: 2,
    end: 0,
    length: 100.0,
    diameter: 0.3,
    roughness: 130.0,
    minor_loss: 0.0,
    open: true,
};
let pipes = [
    pipe,
    Pipe {
        start: 0,
        end: 1,
        ..pipe
    },
];
let network = Network {
    junctions: &junctions,
    fixed: &reservoirs,
    pipes: &pipes,
};
let mut work = vec![0.0; work_len(2, 2)];
let (mut heads, mut flows) = ([0.0; 2], [0.0; 2]);
let stats = gga_solve(
    &network,
    |k, q| pipe_loss(Law::HazenWilliams, &pipes[k], q),
    &Options::standard(),
    &mut work,
    &mut heads,
    &mut flows,
)?;
println!("heads = [{:.4}, {:.4}] m", heads[0], heads[1]);
println!("flows = [{:.4}, {:.4}] m^3/s", flows[0], flows[1]);
println!("rounds = {}", stats.iterations);
```

```text
heads = [49.9308, 49.8981] m
flows = [0.0300, 0.0200] m^3/s
rounds = 3
```

- **Method:** The global gradient method: it guesses the flows and improves them in rounds until the change is small.
- **Notes:** The solver uses dense LDL^T factorisation with O(n^3) work. It is for small and medium networks. No speed test or maximum network size is claimed. Pressure head is total head minus elevation. A pipe with `open: false` carries no flow. The library does not allocate memory: all buffers are yours.

### `eps_run`

- **In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

- **Call:**

```rust
pub fn eps_run<T: Float>(
    model: &EpsModel<'_, T>,
    options: &Options<T>,
    buffers: EpsBuffers<'_, T>,
    results: EpsResults<'_, T>,
) -> Result<(), Error>
```

- **Inputs:**

- `model`: type `&EpsModel<T>`; unit see EpsModel; The network, the tanks, the demand pattern and the steps. Limits: `hydraulic_step` and `pattern_step` finite and more than 0. `steps` 1 or more. The pattern is not empty and has values of 0 or more.
- `options`: type `&Options<T>`; unit see Options; The stop rule of each solve, as for `gga_solve`. Limits: `tolerance` finite and more than 0. `max_iterations` 1 or more.
- `buffers`: type `EpsBuffers<T>`; unit see EpsBuffers; Work space that you own. Limits: Lengths as in the description of `EpsBuffers`.
- `results`: type `EpsResults<T>`; unit see EpsResults; Result arrays that you own. Limits: Lengths as in the description of `EpsResults`.

Types that this function uses:

- `EpsModel<'a, T>` has the slices `junctions`, `reservoirs`, `tanks` and `pipes`, the `law` (`Law<T>`), the demand `pattern` (a slice of `T`), `pattern_step` (s), `hydraulic_step` (s) and `steps` (`usize`). Numbering: junctions first, then reservoirs, then tanks.
- `EpsBuffers<'b, T>` has `work` (length at least `work_len` of junctions and pipes), `junctions` (a scratch copy with the length of the junctions of the model) and `fixed` (one `FixedHead` for each reservoir and each tank).
- `EpsResults<'r, T>` has `heads` (one value for each junction and each step), `flows` (one value for each pipe and each step) and `levels` (one value for each tank, for the start and for each step: tanks times steps plus one).

- **Result:** type `()`, unit none (the results are in your arrays). The heads, flows and tank levels for every step, in your arrays.
- **Errors:**

- `Error::InvalidInput`: a tank, the network, the pattern, a step, `steps`, the options or a buffer length is not valid. Correct the argument that the error names.
- `Error::Singular` and `Error::NoConvergence`: the solve of a step failed. See `gga_solve`.
- `Error::NoValue`: a time, a demand, a tank head or an inflow is not finite. Check the values of the model.
- After an error the arrays hold partial values. Do not use them.

- **Example:**

```rust
use ricemath_fluid_network::{
    EpsBuffers, EpsModel, EpsResults, FixedHead, Junction, Law, Options,
    Pipe, Tank, eps_run,
    work_len,
};

let junctions = [Junction {
    elevation: 0.0_f64,
    demand: 0.01,
}];
let tanks = [Tank {
    elevation: 30.0,
    init_level: 2.0,
    min_level: 0.5,
    max_level: 5.0,
    diameter: 10.0,
}];
let pipes = [Pipe {
    start: 1,
    end: 0,
    length: 100.0,
    diameter: 0.3,
    roughness: 130.0,
    minor_loss: 0.0,
    open: true,
}];
let model = EpsModel {
    junctions: &junctions,
    reservoirs: &[],
    tanks: &tanks,
    pipes: &pipes,
    law: Law::HazenWilliams,
    pattern: &[1.0, 2.0],
    pattern_step: 60.0,
    hydraulic_step: 60.0,
    steps: 2,
};
let mut work = vec![0.0; work_len(1, 1)];
let mut scratch = junctions;
let mut fixed = [FixedHead { head: 0.0 }; 1];
let (mut heads, mut flows, mut levels) = ([0.0; 2], [0.0; 2], [0.0; 3]);
eps_run(
    &model,
    &Options::standard(),
    EpsBuffers {
        work: &mut work,
        junctions: &mut scratch,
        fixed: &mut fixed,
    },
    EpsResults {
        heads: &mut heads,
        flows: &mut flows,
        levels: &mut levels,
    },
)?;
println!("flows = [{:.5}, {:.5}] m^3/s", flows[0], flows[1]);
println!(
    "levels = [{:.4}, {:.4}, {:.4}] m",
    levels[0], levels[1], levels[2]
);
```

```text
flows = [0.01000, 0.02000] m^3/s
levels = [2.0000, 1.9924, 1.9771] m
```

- **Method:** For each step it sets the demands from the pattern, solves the network with `gga_solve`, and moves each tank with the rule of `tank_step`.
- **Notes:** Demands use the pattern factor at the start of each step. Tank head is bottom elevation plus level. The results keep heads and flows for each step. The levels include the first and the last values. Tank updates use fixed steps and clamp levels to the limits of the caller. Pipes stay open at tank limits. No tank event step occurs between two steps. The run has no pumps, valves, emitters, pressure-driven demand, controls or water quality.

### `inp_counts`

- **In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

- **Call:**

```rust
pub fn inp_counts(text: &str) -> Result<InpCounts, Error>
```

- **Inputs:**

- `text`: type `&str`; unit text; the file content as UTF-8 text. Limits: It is not a path.

- **Result:** type `InpCounts`, unit count. The number of junctions, reservoirs, tanks and pipes. Fields of `InpCounts`: `junctions`, `reservoirs`, `tanks` and `pipes`. All are `usize` counts.
- **Errors:**

- `Error::Parse`: a section header is bad, or a data line comes before any section. The error holds the line number. Correct that line of the file.
- `inp_counts` does not check the numbers.

- **Example:**

```rust
use ricemath_fluid_network::inp_counts;

let text = "[JUNCTIONS]
 J1 10 0.5
 J2 8 0.25
[RESERVOIRS]
 R1 50
[PIPES]
 P1 R1 J1 500 300 120
 P2 J1 J2 400 200 120
[OPTIONS]
 Units LPS
 Headloss H-W
[END]
";
let counts = inp_counts(text)?;
println!(
    "{} junctions, {} reservoirs, {} tanks, {} pipes",
    counts.junctions, counts.reservoirs, counts.tanks, counts.pipes
);
```

```text
2 junctions, 1 reservoirs, 0 tanks, 2 pipes
```

- **Method:** It scans the lines of the core sections and counts the data lines.
- **Notes:** The reader supports the sections JUNCTIONS, RESERVOIRS, TANKS and PIPES, and the options UNITS and HEADLOSS. It accepts TITLE and skips the other sections.

### `inp_read`

- **In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

- **Call:**

```rust
pub fn inp_read<'a, T: Float>(
    text: &'a str,
    tables: &mut InpTables<'_, 'a, T>,
) -> Result<InpOptions, Error>
```

- **Inputs:**

- `text`: type `&str`; unit text; The file content as UTF-8 text. Limits: It is text, not a path.
- `tables`: type `&mut InpTables<T>`; unit see InpTables; Buffers that you own. Limits: Lengths equal the counts that `inp_counts` gave. Every number in the file is finite in the number type.

Types that this function uses:

- `InpTables<'t, 'a, T>` has an id slice and a table slice for each kind of record: `junction_ids` and `junctions`, `reservoir_ids` and `reservoirs`, `tank_ids` and `tanks`, `pipe_ids` and `pipes`. The ids borrow the input text.
- `FlowUnits` is an enum of the ten flow units: `Cfs`, `Gpm`, `Mgd`, `Imgd`, `Afd`, `Lps`, `Lpm`, `Mld`, `Cmh` and `Cmd`.
- `HeadlossFormula` is an enum: `HazenWilliams`, `DarcyWeisbach` and `ChezyManning`.

- **Result:** type `InpOptions`, unit none. The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute. Fields of `InpOptions`: `units` (`FlowUnits`) and `headloss` (`HeadlossFormula`).
- **Errors:**

- `Error::Parse`: a section header is bad, or a data line comes before any section, or the file has another format error. The error holds the line number. Correct that line of the file.
- `Error::InvalidInput`: a buffer has the wrong length. Use the lengths that `inp_counts` gave.
- After an error the buffers can hold partial values. Do not use them.

- **Example:**

```rust
use ricemath_fluid_network::{
    FixedHead,
    InpTables,
    Junction,
    Pipe,
    inp_counts,
    inp_read,
};

let text = "[JUNCTIONS]
 J1 10 0.5
 J2 8 0.25
[RESERVOIRS]
 R1 50
[PIPES]
 P1 R1 J1 500 300 120
 P2 J1 J2 400 200 120
[OPTIONS]
 Units LPS
 Headloss H-W
[END]
";
let counts = inp_counts(text)?;
let mut junctions = vec![
    Junction {
        elevation: 0.0_f64,
        demand: 0.0
    };
    counts.junctions
];
let mut reservoirs = vec![FixedHead { head: 0.0 }; counts.reservoirs];
let mut pipes = vec![
    Pipe {
        start: 0,
        end: 0,
        length: 1.0,
        diameter: 1.0,
        roughness: 1.0,
        minor_loss: 0.0,
        open: true,
    };
    counts.pipes
];
let mut tables = InpTables {
    junction_ids: &mut vec![""; counts.junctions],
    junctions: &mut junctions,
    reservoir_ids: &mut vec![""; counts.reservoirs],
    reservoirs: &mut reservoirs,
    tank_ids: &mut [],
    tanks: &mut [],
    pipe_ids: &mut vec![""; counts.pipes],
    pipes: &mut pipes,
};
let options = inp_read(text, &mut tables)?;
println!(
    "units = {:?}, headloss = {:?}",
    options.units, options.headloss
);
println!(
    "{} has demand {} (file flow unit)",
    tables.junction_ids[0], tables.junctions[0].demand
);
println!(
    "{} runs from node {} to node {}",
    tables.pipe_ids[0], tables.pipes[0].start, tables.pipes[0].end
);
```

```text
units = Lps, headloss = HazenWilliams
J1 has demand 0.5 (file flow unit)
P1 runs from node 2 to node 0
```

- **Method:** It reads the lines of each section in turn and fills the buffers.
- **Notes:** The ids borrow the input text. The reader does not apply patterns, tank volume curves or extra record fields. Values keep the units of the file. Convert all other dimensions and the roughness values to SI before you solve. Reading a file is not a complete unit conversion. This reader is not a full EPANET simulator and makes no compatibility claim.

### `flow_unit_factor`

- **In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

- **Call:**

```rust
pub fn flow_unit_factor<T: Float>(units: FlowUnits) -> T
```

- **Inputs:**

- `units`: type `FlowUnits`; unit none; the flow unit that `inp_read` returned (for example gallons per minute or litres per second). Limits: -

- **Result:** type `T`, unit (m^3/s) per file flow unit. The factor. Multiply a file flow by it to get m^3/s.
- **Errors:**

- None. This function never fails.

- **Example:**

```rust
use ricemath_fluid_network::{FlowUnits, flow_unit_factor};

let factor = flow_unit_factor::<f64>(FlowUnits::Lps);
println!("1 L/s = {factor} m^3/s");
```

```text
1 L/s = 0.001 m^3/s
```

- **Method:** A fixed table of exact unit definitions.
- **Notes:** It converts flows only.

### `work_len`

- **In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

- **Call:**

```rust
pub fn work_len(junctions: usize, pipes: usize) -> usize
```

- **Inputs:**

- `junctions`: type `usize`; unit count; the number of junctions. Limits: A count, 0 or more.
- `pipes`: type `usize`; unit count; the number of pipes. Limits: A count, 0 or more. Keep both counts small enough that the result fits in the integer type.

- **Result:** type `usize`, unit count of values. The length of the work buffer, as a count of values.
- **Errors:**

- None. This function never fails.

- **Example:**

```rust
use ricemath_fluid_network::work_len;

println!("work values = {}", work_len(2, 2));
```

```text
work values = 10
```

- **Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.

### `check_slices`

- **In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

- **Call:**

```rust
pub fn check_slices<T: Float>(
    net: &Network<'_, T>,
    work: &[T],
    heads: &[T],
    flows: &[T],
) -> Result<(), Error>
```

- **Inputs:**

- `net`: type `&Network<T>`; unit see Network; the network. Limits: Only the counts of junctions and pipes are used.
- `work`: type `&[T]`; unit count of values; the work buffer. Limits: It holds at least `work_len` values. A longer buffer is fine.
- `heads`: type `&[T]`; unit m; one value for each junction. Limits: Fixed-head nodes are not counted.
- `flows`: type `&[T]`; unit m^3/s; one value for each pipe. Limits: Closed pipes are counted.

- **Result:** type `()`, unit none. Nothing, when all sizes are right.
- **Errors:**

- `Error::InvalidInput`: `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order. Give a value that is inside the limits of the Inputs table. The error names the argument.

- **Example:**

```rust
use ricemath_fluid_network::{
    FixedHead,
    Junction,
    Network,
    Pipe,
    check_slices,
};

let junctions = [Junction {
    elevation: 0.0_f64,
    demand: 0.01,
}];
let reservoirs = [FixedHead { head: 50.0 }];
let pipes = [Pipe {
    start: 1,
    end: 0,
    length: 100.0,
    diameter: 0.3,
    roughness: 130.0,
    minor_loss: 0.0,
    open: true,
}];
let network = Network {
    junctions: &junctions,
    fixed: &reservoirs,
    pipes: &pipes,
};
let (work, heads, flows) = ([0.0; 4], [0.0; 1], [0.0; 2]);
match check_slices(&network, &work, &heads, &flows) {
    Ok(()) => println!("sizes are right"),
    Err(error) => println!("error: {error}"),
}
```

```text
error: invalid input flows: must hold one value per pipe
```

- **Method:** It compares the lengths of the buffers with the counts of the network.


**Other items.** These items are not listed above: the types `Junction`, `FixedHead`, `Pipe`, `Tank`, `Network`, `Options`, `Stats`, `Law`, `EpsModel`, `EpsBuffers`, `EpsResults`, `FlowUnits`, `HeadlossFormula`, `InpCounts`, `InpOptions`, `InpTables`, `Float` and `Error`, and the constant `GRAVITY` in m/s^2. `Network::check`, `Tank::check` and `Options::check` check input data. `Network::nodes` counts nodes. `Options::standard` gives the solver defaults. The module function [`linalg::ldlt_solve`](https://github.com/ricemath/ricemath-fluid-network/blob/main/src/linalg.rs) solves a dense symmetric positive definite system in place. Its units follow the matrix and the right-hand side of the caller.

### `tank_fill_time_u`

**In plain words:** Gives the time until a cylindrical tank fills or empties, with a standard deviation for independent measured inputs.

- [`tank_fill_time_u`](#tank_fill_time_u): Time to the cylindrical tank limit with independent input uncertainty; inputs Tank dimensions and level m, net inflow m^3/s, each with a standard deviation; result and standard deviation s. See `src/tank.rs` for a runnable example and [the propagation method](docs/methods/tank.md#tank_fill_time_u).

### `tank_event_time_lin_u`

**In plain words:** Gives the time until a cylindrical tank reaches a target level, with a standard deviation for independent measured inputs. It gives no event when the target is not reached.

- [`tank_event_time_lin_u`](#tank_event_time_lin_u): Time to a target tank level with independent input uncertainty; inputs Tank dimensions, current and target levels m, net inflow m^3/s, each with a standard deviation; optional result and standard deviation s. See `src/tank_event.rs` for a runnable example and [the propagation method](docs/methods/tank_event.md#tank_event_time_lin_u).

### `event_step_u`

**In plain words:** Ends a time step at the first event and gives its standard deviation for independent measured inputs.

- [`event_step_u`](#event_step_u): Step ending at the selected event with independent input uncertainty; inputs Requested duration and optional event time s, each with a standard deviation; result and standard deviation s. See `src/tank_event.rs` for a runnable example and [the propagation method](docs/methods/tank_event.md#event_step_u).


## Errors

Functions return `Result` when validation or calculation can fail.
Each error has a cause and a correction:

- `InvalidInput` names the first invalid argument and says why. Correct that argument.
- `NoValue` reports a result that is not finite in the selected type. Use values that give a finite result.
- `Singular` identifies a failed pivot, for example a junction with no path to a fixed head. Connect the junction.
- `NoConvergence` records that the iterations are exhausted. Raise the iteration limit or check the model.
- `Parse` gives an input line and a reason. Correct that line of the file.

See [src/error.rs](https://github.com/ricemath/ricemath-fluid-network/blob/main/src/error.rs) for the full error enum. `Error` implements `Display`, as the second quick start example shows.

## Number types

Each function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds the result one time. Its `name_u` form takes measured numbers. Its `name_ratio` form takes integers and exact ratios. A ratio result is exact when the function has an exact ratio formula; otherwise it rounds once to `f64`. A 64-bit integer that `f64` cannot hold exactly is an error. The complete list is in [`docs/number-forms.tsv`](docs/number-forms.tsv).

For example, `hazen_williams_resistance(1000.0_f64, 0.3, 130.0)` returns about `457.338`; `hazen_williams_resistance_f32(1000.0_f32, 0.3, 130.0)` returns about `457.338_f32`; `hazen_williams_resistance_ratio(1000_i64, (3, 10), 130_i64)` returns about `457.338` after one rounding because this function has no exact ratio formula. With measured inputs, call `hazen_williams_resistance_u(Measured::new(1000.0, 1.0)?, Measured::new(0.3, 0.01)?, Measured::new(130.0, 1.0)?)`.

## Accuracy

Each function was run for many test cases with `f32` and with `f64`.
The results were compared with reference values from the Python package mpmath at 60 digits, or with independent forms at 100 digits.
Where the Python packages fluids, numpy or scipy have the same calculation, the results were also compared with them.
Reading input files and the extended-period run have no such package. Property tests check them.
The numbers below are the largest differences found.
The unit is `eps * scale + tiny` of each test case. `eps` is the machine epsilon of the type. `scale` is the size of the case. `tiny` is the smallest normal positive value of the type.
They are not relative errors or percentages, and they are not bounds for any real network.
Agreement on test cases does not prove accuracy for arbitrary real networks.
The full numbers are in [the validation report](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/validation-report.json).

| Function | `f64` | `f32` |
|---|---:|---:|
| `hazen_williams_resistance` | 3.610e1 | 6.008e0 |
| `hazen_williams_loss` | 2.781e1 | 7.305e0 |
| `reynolds` | 9.651e-1 | 9.168e-1 |
| `darcy_friction_factor` | 1.852e0 | 1.723e0 |
| `darcy_weisbach_loss` | 1.508e0 | 1.655e0 |
| `manning_loss` | 3.484e0 | 3.277e0 |
| `minor_loss` | 1.846e0 | 1.763e0 |
| `pump_curve_one_point` | 9.600e-1 | 5.798e-1 |
| `pump_curve_three_points` | 1.081e1 | 1.230e1 |
| `pump_gain` | 1.166e0 | 1.108e0 |
| `emitter_flow` | 9.273e-1 | 6.941e-1 |
| `pressure_demand` | 1.172e0 | 8.906e-1 |
| `tank_area` | 0.000e0 | 3.200e-1 |
| `tank_volume` | 0.000e0 | 3.200e-1 |
| `tank_step` | 1.667e-1 | 4.501e-1 |
| `pattern_factor` | 0.000e0 | 0.000e0 |
| `gga_solve` | 2.279e3 | 7.155e2 |
| `inp_counts` | 0.000e0 | 0.000e0 |
| `inp_read` | 0.000e0 | 0.000e0 |
| `flow_unit_factor` | 7.133e-1 | 0.000e0 |
| `pipe_loss` | 1.176e1 | 3.546e0 |
| `eps_run` | 9.646e0 | 1.159e1 |

## Sources

The code is written new from the mathematics. No upstream network solver code was ported.
The methods are:

- Head loss: the Hazen-Williams, Darcy-Weisbach and Chezy-Manning formulas, with the Swamee-Jain friction factor.
- Network solve: the Todini-Pilati global gradient method, with a dense LDL^T solver.
- Pressure-driven demand: the Wagner-Shamir-Marks power law.
- Input files: a subset of the EPANET input format.

No source paper or solver code was read. No design standard was read. The papers and the EPANET manual are named, but their text was not read.
[PROVENANCE.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/PROVENANCE.md) lists each source, its licence and whether it was read.
[NOTICE](https://github.com/ricemath/ricemath-fluid-network/blob/main/NOTICE) records third-party material used in design and validation.

The [bibliography](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/bibliography.md) names the source of each function.

### batch_kernel

**In plain words:** Report the Rust batch implementation. Returns `"scalar"` without the `simd` feature. With the `simd` feature on, it returns `"avx2"` on an x86-64 processor that has AVX2, `"neon"` on an ARM64 processor, and `"scalar"` on any other processor.

On ARM64, the `simd` feature selects `"neon"`.

### force_scalar_kernel

**In plain words:** Force the scalar batch kernel for tests. It exists only with the `simd` feature. Pass `true` to force it and `false` to allow the vector kernel.

### reynolds_batch

**In plain words:** Calculate a Reynolds number for each flow, diameter and viscosity in slices. Pass a mutable slice of `Result<T, Error>`. Units and input rules follow `reynolds`.

### minor_loss_batch

**In plain words:** Calculate a minor loss and its flow derivative for each flow, diameter and coefficient in slices. Pass a mutable slice of `Result<[T; 2], Error>`. Units and input rules follow `minor_loss`.

Both batch functions are in the Rust library only. All slices must have the same length; empty slices are valid. Each output has the exact scalar value or error. A `BatchError::Length` leaves all output entries unchanged.

## Numbers with an uncertainty

In Rust, `Measured` is the type of the shared number crate, `ricemath-core`. All ricemath libraries share it, so a measured number of one library goes into a `_u` function of another with no conversion. Its fields are private: read them with `value()` and `std_dev()`.

A plain call takes plain numbers, and it never changes. If you know the standard deviation of each input, call the same
function with the ending `_u` and pass one `Measured::new(value, std_dev)` for each input, in the same order:

```rust
let [h, _] = hazen_williams_loss_u(
    Measured::new(0.1_f64, 0.005)?,
    Measured::exact(1000.0),
    Measured::new(0.3, 0.003)?,
    Measured::new(130.0, 5.0)?,
)?;
```

The value of the result has the same bits as the plain result. [The guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has the full example, the warnings and the limits of the method.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/CHANGELOG.md) has the full list.
### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `reynolds_batch` and `minor_loss_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError::Length`.
- New feature `simd`, off by default. With it, the batch functions use AVX2 or NEON when the processor has it. The results are the same.
- No change to the other functions or their results.


### Rust 0.1.1 (2026-12-08)

- The README is now written for users of the library.
- The version number is the same in every package of the repository.

### Rust 0.1.0 (2026-12-08)

First release on crates.io.

- Head loss: `hazen_williams_resistance`, `hazen_williams_loss`, `reynolds`, `darcy_friction_factor`, `darcy_weisbach_loss`, `manning_loss`, `minor_loss`, `pipe_loss`.
- Pump curves and gain: `pump_curve_one_point`, `pump_curve_three_points`, `pump_gain`.
- Demand: `emitter_flow`, `pressure_demand`.
- Tanks and patterns: `tank_area`, `tank_volume`, `tank_step`, `pattern_factor`.
- Network solves: `gga_solve`, `eps_run`.
- Network files: `inp_counts`, `inp_read`, `flow_unit_factor`.
- All functions work with `f32` and `f64`. The library has `no_std` support, allocates no memory and has two dependencies, `libm` (elementary functions) and `ricemath-core` (the shared `Measured` and `Fraction` types).
- The README has a table of the functions, their accuracy and a network example.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
