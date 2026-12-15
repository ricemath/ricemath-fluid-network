//! Manual batch timings. Run the ignored test in release mode with `simd`.
#![cfg(feature = "simd")]

use core::hint::black_box;
use ricemath_fluid_network::{
    BatchError, Error, Float, batch_kernel, force_scalar_kernel, minor_loss, minor_loss_batch,
    reynolds, reynolds_batch,
};
use std::io::{self, Write};
use std::time::Instant;

type Batch<T, V> = fn(&[T], &[T], &[T], &mut [Result<V, Error>]) -> Result<(), BatchError>;

// Five samples, each with at least two million lane evaluations. Keep setup out of timing.
fn time(count: u32, mut run: impl FnMut()) -> f64 {
    let repeats = (2_000_000 / count).max(1);
    let mut samples = [0.0; 5];
    run();
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            run();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(repeats) / f64::from(count);
    }
    samples.sort_by(f64::total_cmp);
    samples.into_iter().nth(2).unwrap_or_default()
}

fn inputs<T: Float>(count: u32, third: f64) -> [Vec<T>; 3] {
    let q: Vec<_> = (0..count)
        .map(|i| T::from_f64((f64::from(i % 127) - 63.0) * 0.001))
        .collect();
    let diameter: Vec<_> = (0..count)
        .map(|i| T::from_f64(0.1 + f64::from(i % 31) * 0.01))
        .collect();
    let third = vec![T::from_f64(third); q.len()];
    [q, diameter, third]
}

fn measure<T: Float, V: Copy>(
    name: &str,
    count: u32,
    third: f64,
    initial: V,
    scalar: fn(T, T, T) -> Result<V, Error>,
    batch: Batch<T, V>,
) -> io::Result<()> {
    let [q, diameter, third] = inputs(count, third);
    let mut output = vec![Ok(initial); q.len()];
    let scalar_time = time(count, || {
        for (((&q, &d), &k), out) in black_box(&q)
            .iter()
            .zip(black_box(&diameter))
            .zip(black_box(&third))
            .zip(&mut output)
        {
            *out = scalar(q, d, k);
        }
        black_box(&output);
    });
    let mut batch_times = [0.0; 2];
    for (forced, elapsed) in [true, false].into_iter().zip(&mut batch_times) {
        force_scalar_kernel(forced);
        *elapsed = time(count, || {
            assert!(
                batch(
                    black_box(&q),
                    black_box(&diameter),
                    black_box(&third),
                    black_box(&mut output),
                )
                .is_ok()
            );
            black_box(&output);
        });
    }
    let [scalar_batch, simd_batch] = batch_times;
    writeln!(
        io::stdout().lock(),
        "| `{name}` | {} | {count} | {scalar_time:.3} | {scalar_batch:.3} | {simd_batch:.3} | {:.3} |",
        core::any::type_name::<T>(),
        scalar_time / simd_batch,
    )
}

#[test]
#[ignore = "manual timing run; use --release --features simd --ignored --nocapture"]
fn benchmark() -> io::Result<()> {
    force_scalar_kernel(false);
    assert_ne!(batch_kernel(), "scalar", "a SIMD kernel must be available");
    writeln!(io::stdout().lock(), "Kernel: {}", batch_kernel())?;
    writeln!(
        io::stdout().lock(),
        "| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) | Loop/SIMD |"
    )?;
    writeln!(io::stdout().lock(), "|---|---|---:|---:|---:|---:|---:|")?;
    for count in [64, 1000, 100_000] {
        measure(
            "reynolds_batch",
            count,
            1e-6,
            0.0_f32,
            reynolds,
            reynolds_batch,
        )?;
        measure(
            "reynolds_batch",
            count,
            1e-6,
            0.0_f64,
            reynolds,
            reynolds_batch,
        )?;
        measure(
            "minor_loss_batch",
            count,
            2.0,
            [0.0_f32; 2],
            minor_loss,
            minor_loss_batch,
        )?;
        measure(
            "minor_loss_batch",
            count,
            2.0,
            [0.0_f64; 2],
            minor_loss,
            minor_loss_batch,
        )?;
    }
    Ok(())
}

#[test]
fn given_each_batch_size_when_inputs_are_built_then_flows_cover_both_signs_and_zero() {
    for count in [64, 1000, 100_000] {
        for flows in [inputs::<f32>(count, 2.0)[0].iter().map(|v| f64::from(*v)).collect::<Vec<_>>(), inputs::<f64>(count, 2.0)[0].clone()] {
            assert!(flows.iter().any(|&q| q < 0.0));
            assert!(flows.iter().any(|&q| q > 0.0));
            assert!(flows.contains(&0.0));
        }
    }
}
