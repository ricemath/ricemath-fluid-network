# Release notes

Rust adds `reynolds_batch` and `minor_loss_batch`, with exact scalar results per lane,
typed length errors and a `batch_kernel` query. No allocation is needed.

The crate package that a user downloads now runs its own tests (`cargo test`) with no python3, node or git.

This file lists what is new for a user of `ricemath-fluid-network`. The newest release is first.

## Unreleased
<!-- parts -->
- **Gate (review only):** when a review sets `SKYBUILD_REVIEW_BASE`, `tools/gate.sh` runs only the steps of the languages that the change touches, and the whole gate runs when a shorter step fails. The merge gate runs every step, as before.
- **CI:** the GitHub check runs in the shared tool image.
- **Rust `simd` feature:** only `minor_loss_batch` with `f32` keeps its AVX2 path (faster than the loop at 1000 elements); the other three AVX2 kernels were not faster and now use the scalar kernel. No result changes.
- **Kotlin, PHP, Swift, Visual Basic:** each language has a page that says its package is in preparation and names the page to use now.
- **Rust API (for release 0.2.0):** `Measured` is now the shared type of `ricemath-core` (alias `num_core`), the same for all ricemath libraries. Its fields are private: use `value()` and `std_dev()`, not `.value` and `.std_dev`. `Measured::new` gives the shared error; it changes into `UncertainError` with `?`, with the same text as before. A non-finite value is no longer refused by `Measured::new`: the function that gets it checks it. `Measured::from_fraction` and `Fraction` are new. No result changes.
- **Ada:** the gate runs `gnatcheck` where it is installed (it puts `~/.local/opt/gnatcheck/gate-bin` first on `PATH`), prints the findings and fails on each exit code other than 0, and still prints `SKIPPED: gnatcheck` where the tool is missing; `ada/gnatcheck.rules` names `Goto_Statements` in the exact form; `Combine` and `Demand` in `ricemath_fluid_network-uncertain.adb` are divided into private helpers (cyclomatic complexity 20 or less); no result changes
- **Ada:** the gate runs the AUnit tests and fails, not skips, when `gprbuild` or AUnit is missing; the gate adds `/usr/share/gpr` to `GPR_PROJECT_PATH`; the Ada `Version` constant is 0.1.2 as in `Cargo.toml` (it was 0.1.1); the rest of the library gives the same results (the Eps error texts moved to `Ricemath_Fluid_Network_Texts` so the test build has no accessibility error)
- **CI:** the Alpine job of `release-ci.yml` passes `--config patch.crates-io.ricemath-core.path="vendor/generated/num-core"` with double quotes and no single quote in its script, so cargo gets the quoted path (the single quotes had been removed by the shell); `tests/release_ci_alpine_config.rs` checks both; the other jobs do not change.
- **CI:** the `gate` workflow runs on pushes to `main`, `dev-*` and `release/**` and on tags, not on every task branch; pull requests still run it, and a newer push cancels an older run except for tags and release branches.
- **Go, Ada, WebAssembly and Excel:** `eps_run_curve_euler` and `eps_run_curve_trap` (extended-period runs with tank volume curves) are in `go/`, `ada/`, `wasm/` and `excel/`; Go had them in `go/eps_curve.go` before this change.
- **Tests:** the `work_len` size test in `tests/sverif.rs` parses junction counts as `u128` and counts a value that `usize` cannot hold as an overflow, so the tests no longer stop on a 32-bit computer. The number of cases on a 64-bit computer is unchanged.
- **C, Python and Perl:** new `eps_run_curve_euler` and `eps_run_curve_trap` (extended-period runs with tank volume curves), with `_f32` twins. R, Fortran and the Excel XLL have them too. C# and Java do not have them, as they do not have `eps_run`; each page gives the reason. MATLAB and COBOL cannot call them (C structures by value).
- **COBOL:** `cobol/test/plain_more.cob` calls 24 more functions of the C library (tank, curve tank, controls, network file readers, `work_len`, `ldlt_solve`), `RMTYPES.cpy` has `RM-INP-PUMP` and `RM-INP-VALVE`, and the test `tests/cobol_plain_coverage.rs` fails when a function has no call and no reason. The README names the functions that COBOL cannot call.
- **Tests:** `cargo test` now passes on a computer that has only Rust. A test that needs `cc`, `c++` or `python3` prints `SKIP: <program> is not installed` and returns when the program is missing. With `RICEMATH_REPO_TESTS=1` (set by `tools/gate.sh`) a missing program fails the test.
- **Excel XLL:** adds 18 worksheet functions (`controls_apply_time`, `controls_apply_pressure`, `controls_apply_rules`, `event_step`, `inp_convert_si`, `inp_diameter_factor`, `inp_length_factor`, `inp_pattern_read`, `inp_curve_read`, `inp_pump_read`, `inp_times_read`, `inp_valve_read`, `inp_write`, `node_mix`, `tank_fifo_outflow`, `tank_lifo_outflow`, `tank_event_time_lin`, `curve_tank_event_time_lin`). A new test, `tests/xll_plain_coverage.rs`, reads the C header and fails when a function is not in the XLL. COBOL is not changed yet.
- **Ada:** new packages `Darcy` (`Reynolds`, `Darcy_Friction_Factor`, `Darcy_Weisbach_Loss`, `Colebrook_Friction_Factor`, `Churchill_Friction_Factor`, `Haaland_Friction_Factor`) and `Law_Variants.Darcy_Weisbach_Loss_Cw`, with fixture replay in Float and Long_Float. `Inp.Read` (`inp_read`) is new too. The uncertain forms of the Darcy functions are not in Ada yet.
- **MATLAB:** adds `controls_apply_time`, `controls_apply_pressure`, `controls_apply_rules`, `inp_times_read`, `inp_pattern_read`, `inp_curve_read`, `inp_pump_read`, `inp_valve_read` and `inp_convert_si`. `inp_write` stays out, with the reason on the MATLAB page.
- **Perl, Java and C#:** Perl adds the 11 water quality and tank event functions (five with uncertain inputs). Java adds `controlsApplyTime`, `controlsApplyPressure`, `controlsApplyRules`, `inpPumpRead` and `inpValveRead`. C# adds `InpPumpRead` and `InpValveRead`. A coverage test of each folder reads the C header.
- **R and Excel:** R adds 20 functions (water quality, rounded Hazen-Williams, Colebrook-White, LIN tank event times, INP readers, `inp_convert_si`, `inp_write`), seven of them with uncertain inputs. Excel adds 15 functions (`NODE_MIX`, `TANK_FIFO_OUTFLOW`, `TANK_LIFO_OUTFLOW`, `EVENT_STEP`, the INP pump, valve and pattern readers, `INP_WRITE`, and the water quality and event time functions). The control functions are still open.
- **Ada:** the generic package `Ricemath_Fluid_Network.Uncertain` has a same-name overload with `Measured` inputs (and an optional correlation matrix) for each function with a C uncertainty form that has a plain Ada form. `tests/ada_uncertain_coverage.rs`, run by `tools/gate.sh`, fails when a function with a `_u` or `_propagate` form has no overload and no reason. Seven functions have no Ada form because the plain Ada function is missing (see `docs/ada.md`). Plain calls do not change.
- **Ada:** new `Pump_Read`, `Valve_Read`, `Convert_Si` and `Write` in `Ricemath_Fluid_Network.Inp`, and the uncertain forms `Pump_Gain` and `Pump_Flow_At_Head`. `tests/ada_plain_coverage.rs` reads the C header and fails when a function has no Ada form and no reason.
- **Python:** the release workflow builds a source package (it installs with no built C library) and wheels for free-threaded Python 3.14t; both are build artifacts named `extra-...` and are not on PyPI yet.
- **Excel XLL:** new `_U` worksheet functions `BULK_DECAY_U`, `PIPE_TRAVEL_TIME_U`, `PIPE_STEP_OUTLET_LAG_U`, `WALL_RATE_FIRST_ORDER_U` and `TANK_CMIX_STEP_U`, `PUMP_GAIN_U` and `PUMP_FLOW_AT_HEAD_U`. The gate has a coverage test (`tests/xll_coverage.rs`) that reads the C header and fails when a function with an uncertainty form has no `_U` function in the XLL.
- **C#:** each method in scope has an overload with the same name that takes one `Measured(value, stdDev)` for each input and gives `Uncertain` results with `Value`, `StdDev`, `Gradient` and `Warnings`. The methods with the ending `Propagate` take spans and a correlation matrix. Plain calls do not change.
- **Go:** each function with a `_propagate` form in the C header has a `U` form and a `Propagate` form in the Go module, now also `PumpGain` and `PumpFlowAtHead`. `tests/go_uncertainty_coverage.rs` runs in the gate and fails when a form is missing. Plain calls do not change.
- **C library:** the release has archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows); the baseline archives stay the normal choice.
- **MATLAB and Octave:** the wrappers accept a scalar struct with `value` and `std_dev` for any real input of a function that has a core uncertainty form, and return `value`, `std_dev` and `gradient`. Plain calls do not change.
- **C library:** `_propagate` exports (value, std_dev, optional corr, notes, optional gradient) in the optional uncertainty header, for every function that has a Rust `_propagate` form.
- **Fortran:** the same-name generic calls take `RmMeasured` inputs and give `RmMeasuredOut` outputs with optional `corr` and `grad`. `rm_note_kind`, `rm_note_input` and `rm_note_text` read the notes. Plain calls do not change.
- **COBOL:** the copybooks `RMUNCD.cpy`, `RMUNCL.cpy` and `RMUNCP.cpy` give an entry ending in `-U` for each function that has a `_propagate` form. It passes arrays by reference, takes optional correlations and gives gradients, a note for each output and the note text. `cobol/test/uncertain.cob` checks them and shows the note handling. Plain calls do not change.

- C# and .NET: the NuGet package `RiceMath.FluidNetwork` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64, so no other file is needed. A workflow builds and tests the package on each platform and keeps it as the artifact `nuget-package`. It publishes nothing; the package is not on nuget.org today.

- A test pins the plain public calls (signatures, C header functions and result bits), and [docs/uncertainty-scope.md](docs/uncertainty-scope.md) lists which functions can take uncertain numbers, with their seams. No library code changes.

- Go package in `go/`, released as v0.1.2. Install it with `go get ricemath.com/fluid-network@v0.1.2`, or build it from a checkout, as [docs/go.md](docs/go.md) shows.
- C library with 71 functions, a header, error codes and error details. See [docs/c-api.md](docs/c-api.md). It has no package registry. Build it from a checkout.
- Perl, MATLAB and Octave, and Excel pages and code in this repository. They have no package registry. Build them from a checkout.
- Plain-language function pages in `docs/pages/`.

- **C:** the shared library names itself (`libricemath_fluid_network_capi.so` on Linux, `@rpath/libricemath_fluid_network_capi.dylib` on macOS), not a folder of the build machine, so a program finds it where it is installed. The release checks this, and it runs the library from a folder with no build folder.

## Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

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
