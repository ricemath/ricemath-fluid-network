# Release notes

This file lists what is new for a user of `ricemath-fluid-network`. The newest release is first.

## Unreleased

- Go package in `go/`. It has no release yet, so `go get` does not work. Build it from a checkout, as [docs/go.md](docs/go.md) shows.
- C library with 71 functions, a header, error codes and error details. See [docs/c-api.md](docs/c-api.md). It has no package registry. Build it from a checkout.
- Perl, MATLAB and Octave, and Excel pages and code in this repository. They have no package registry. Build them from a checkout.

## Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `reynolds_batch` and `minor_loss_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError::Length`.
- New feature `simd`, off by default. With it, the batch functions use AVX2 or NEON when the processor has it. The results are the same.
- No change to the other functions or their results.

## Python 0.1.1 (2026-12-11)

- First release of the Python package `pyrmathfluidnetwork` on PyPI.
- It gives the same functions as the Rust library, with thread safety and a checked example. See [docs/python.md](docs/python.md).

## JavaScript 0.1.1 (2026-12-10)

- First release of the npm package `@ricemath/fluid-network`. Use Node 22 or later.
- It wraps a WebAssembly module and has TypeScript types. See [docs/wasm.md](docs/wasm.md).

## Rust 0.1.1 (2026-12-08)

- The README is now written for users of the library.
- The version number is the same in every package of the repository.

## Rust 0.1.0 (2026-12-08)

First release on crates.io.

- Head loss: `hazen_williams_resistance`, `hazen_williams_loss`, `reynolds`, `darcy_friction_factor`, `darcy_weisbach_loss`, `manning_loss`, `minor_loss`, `pipe_loss`.
- Pump curves and gain: `pump_curve_one_point`, `pump_curve_three_points`, `pump_gain`.
- Demand: `emitter_flow`, `pressure_demand`.
- Tanks and patterns: `tank_area`, `tank_volume`, `tank_step`, `pattern_factor`.
- Network solves: `gga_solve`, `eps_run`.
- Network files: `inp_counts`, `inp_read`, `flow_unit_factor`.
- All functions work with `f32` and `f64`. The library has `no_std` support, allocates no memory and has one dependency, `libm`.
- The README has a table of the functions, their accuracy and a network example.
