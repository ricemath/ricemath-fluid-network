# Batch benchmarks

Measured on 2026-12-14. Processor family: Intel Core i7, 11th generation
(Tiger Lake, x86-64). Active kernel: `avx2`.
Compiler: `rustc 1.100.0 (0ef1bc386 2026-11-09)`.
The build uses Cargo's release profile and no extra target flags.

Repeat from the repository root on a processor with a supported SIMD kernel:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch -- --ignored --nocapture
```

The program needs no new dependency. It uses the Rust test harness as a manual
benchmark runner. Normal tests skip the timing run. It rejects a scalar fallback
so that the SIMD column always measures a vector kernel. ARM64 selects `neon`;
NEON timings were not measured here.

Each row measures a scalar function loop, the batch API with the scalar kernel
forced, and the batch API with SIMD enabled. Each path writes the same result
buffer. Setup and allocation are outside the timer. Inputs vary by lane. Flow
includes zero and both signs. All inputs are valid. The third input is 1e-6 for
Reynolds numbers and 2 for minor losses. The source defines the input sequence.

Values are median nanoseconds per element from five samples. Each sample processes
two million elements. One warmup call runs before each set of samples. Inputs and
outputs pass through `black_box`. The table is from one complete run.
The processor was not pinned. Scheduling and clock changes can affect the values.

| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) | Loop/SIMD |
|---|---|---:|---:|---:|---:|---:|
| `reynolds_batch` | f32 | 64 | 12.920 | 12.502 | 13.207 | 0.978 |
| `reynolds_batch` | f64 | 64 | 9.694 | 12.843 | 18.814 | 0.515 |
| `minor_loss_batch` | f32 | 64 | 11.889 | 14.420 | 11.790 | 1.008 |
| `minor_loss_batch` | f64 | 64 | 15.880 | 19.137 | 21.543 | 0.737 |
| `reynolds_batch` | f32 | 1000 | 9.835 | 12.893 | 14.201 | 0.693 |
| `reynolds_batch` | f64 | 1000 | 11.084 | 13.043 | 13.825 | 0.802 |
| `minor_loss_batch` | f32 | 1000 | 11.405 | 14.093 | 12.771 | 0.893 |
| `minor_loss_batch` | f64 | 1000 | 15.456 | 20.056 | 14.416 | 1.072 |
| `reynolds_batch` | f32 | 100000 | 9.701 | 19.248 | 13.258 | 0.732 |
| `reynolds_batch` | f64 | 100000 | 9.682 | 14.650 | 14.039 | 0.690 |
| `minor_loss_batch` | f32 | 100000 | 11.437 | 14.640 | 12.285 | 0.931 |
| `minor_loss_batch` | f64 | 100000 | 14.438 | 21.667 | 17.107 | 0.844 |

Loop/SIMD divides scalar loop time by SIMD batch time. A value below 1 means that
SIMD is slower. The gain is small: at most 1.072 in this run. Reynolds batches
were slower than the scalar loop at every size. Most minor loss cases were also
slower. This run gives no broad speed gain. The SIMD path can beat the scalar
batch path while still losing to the scalar loop. Repeat the test for your workload.
Results retain the same bits as the scalar functions.

`tests/benchmarks.rs` checks the table columns, all twelve rows, numeric values,
and the repeat command. It also checks the README feature instructions.

## Batch candidate selection

Batch kernels use slices and at most 64 stack lanes. The scalar function defines each result and error.

| Public function candidates | Decision and reason |
|---|---|
| `reynolds` | Chosen. Fixed arithmetic over three numeric inputs; useful across many pipes. |
| `minor_loss` | Chosen. Fixed arithmetic over three numeric inputs; useful across many fittings; also covers two-value outputs. |
| `pump_curve_one_point` | Left out. Fixed arithmetic qualifies, but curve fitting is setup work. This first API focuses on repeated pipe and fitting evaluations. |
| `tank_area`, `tank_volume`, `tank_step`, `tank_fill_time` | Left out. Arithmetic qualifies, but these need tank records and level checks. The first API uses numeric slices for pipe and fitting evaluations. |
| `hazen_williams_resistance`, `hazen_williams_loss`, `manning_loss`, `darcy_friction_factor`, `darcy_weisbach_loss`, `churchill_friction_factor`, `haaland_friction_factor`, `pump_curve_three_points`, `pump_gain`, `pump_flow_at_head`, `emitter_flow`, `pressure_demand` | Left out. General powers or logarithms dominate (Darcy turbulent cases also branch by flow regime). |
| `colebrook_friction_factor` | Left out. Iteration has an early stop and uses logarithms. |
| `curve_tank_volume`, `curve_tank_level`, `curve_tank_fill_time`, `curve_tank_step` | Left out. Validate and search a variable-length curve. |
| `pattern_factor` | Left out. Validates a variable-length pattern and selects one entry; little arithmetic. |
| `pipe_loss` | Left out. Dispatches to loss laws, most of which use general powers or logarithms. |
| `gga_solve`, `eps_run`, `ldlt_solve` | Left out. Coupled network or matrix operations, rather than independent arithmetic lanes. The network solve also stops on convergence. |
| `inp_counts`, `inp_read` | Left out. Text parsing and variable-length scans. |
| `flow_unit_factor` | Left out. Selects a constant; too little arithmetic to target. |
| `work_len`, `check_slices`, `Network::nodes`, `Network::check`, `Tank::check`, `Options::standard`, `Options::check` | Left out. Sizing, setup or validation helpers; no repeated hydraulic arithmetic kernel. |

`tests/batch.rs` compares scalar bits and errors for both types and replays independent references. No fixture or generator changes are needed.
