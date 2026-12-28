# Batch benchmarks

Measured on 2026-12-14. Processor family: Intel Xeon E5 v4
(x86-64). Active kernel: `avx2`.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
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
| `reynolds_batch` | f32 | 64 | 14.551 | 21.002 | 19.015 | 0.765 |
| `reynolds_batch` | f64 | 64 | 8.986 | 12.222 | 18.035 | 0.498 |
| `minor_loss_batch` | f32 | 64 | 17.300 | 21.067 | 17.231 | 1.004 |
| `minor_loss_batch` | f64 | 64 | 16.723 | 20.237 | 21.064 | 0.794 |
| `reynolds_batch` | f32 | 1000 | 12.278 | 14.361 | 20.399 | 0.602 |
| `reynolds_batch` | f64 | 1000 | 17.121 | 21.062 | 26.711 | 0.641 |
| `minor_loss_batch` | f32 | 1000 | 10.931 | 15.227 | 15.652 | 0.698 |
| `minor_loss_batch` | f64 | 1000 | 12.456 | 16.235 | 21.484 | 0.580 |
| `reynolds_batch` | f32 | 100000 | 11.379 | 16.936 | 18.839 | 0.604 |
| `reynolds_batch` | f64 | 100000 | 10.245 | 18.068 | 22.610 | 0.453 |
| `minor_loss_batch` | f32 | 100000 | 12.213 | 16.309 | 19.835 | 0.616 |
| `minor_loss_batch` | f64 | 100000 | 15.993 | 28.031 | 24.715 | 0.647 |

Loop/SIMD divides scalar loop time by SIMD batch time. A value below 1 means that
the batch is slower than the scalar loop. Results retain the same bits as the scalar functions.

### Cause and repair

The kernel already ran inside one `#[target_feature(enable = "avx2")]` function (cause a is not
present) and loaded slices directly (cause b is not present). The cause is c: the arithmetic of
one element is a few multiplications and divisions, and the cost of one element is the check of
the lane and the write of a `Result` value. The vector part cannot win there. Measured before
(the table above, run 1 of the first change) and after, with the median of five runs at 1000
elements (ns per element, scalar loop / SIMD batch before / SIMD batch after):

| Kernel | Type | Loop | SIMD before | SIMD after | Path now |
|---|---|---:|---:|---:|---|
| reynolds_batch | f32 | 14.5 | 18.4 | 17.2 | scalar kernel |
| reynolds_batch | f64 | 11.4 | 17.8 | 8.4 | scalar kernel |
| minor_loss_batch | f32 | 11.4 | 13.0 | 9.3 | AVX2 |
| minor_loss_batch | f64 | 15.9 | 17.7 | 18.1 | scalar kernel |

Only `minor_loss_batch` for `f32` keeps its AVX2 path: over four runs its ratio to the loop at
1000 elements was 1.13, 1.07, 1.19 and 0.91 (median 1.10). The other three kernels were not
faster than the loop and now use the scalar kernel, so the `simd` feature is never slower than
the plain batch. The machine is shared and times vary by 30 percent between runs; the "after"
column is the last of three runs, and the first table is the run before the change.

`tests/benchmarks.rs` checks the table columns, all twelve rows, numeric values,
ratios, processor and compiler details, and the repeat command.
It also checks the README feature instructions. A test in `benches/batch.rs`
checks that each input size includes zero and both flow signs for both types.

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

## Plain calls (time per call)

`benches/plain_calls.rs` times the three most used scalar functions with `std::time::Instant` and no dependency. Method: release profile, f64, `cargo bench -q --bench plain_calls`. Each of five samples runs 2,000,000 calls with inputs that change per call; the table gives the median sample in nanoseconds per call. The numbers come from one run of the head that added the bench. They are a reference for a later check that the plain call stays as fast.

| Function | ns per call |
|---|---|
| `hazen_williams_loss` | 188.4 |
| `minor_loss` | 7.1 |
| `reynolds` | 3.6 |
