//! Time per call of the three most used scalar functions. No dependency.
//! Run: `cargo bench -q --bench plain_calls`

use core::hint::black_box;
use ricemath_fluid_network::{hazen_williams_loss, minor_loss, reynolds};
use std::time::Instant;

const CALLS: u32 = 2_000_000;

/// Median of five samples, in nanoseconds per call.
fn time(mut call: impl FnMut(f64) -> f64) -> f64 {
    let mut samples = [0.0_f64; 5];
    let mut sink = 0.0;
    for sample in &mut samples {
        let start = Instant::now();
        for i in 0..CALLS {
            sink += call(black_box(0.01 + f64::from(i % 64) * 1.0e-4));
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS);
    }
    black_box(sink);
    samples.sort_by(f64::total_cmp);
    samples[2]
}

fn main() {
    let hw = time(|q| hazen_williams_loss(q, 100.0, 0.2, 120.0).map_or(0.0, |r| r[0]));
    let minor = time(|q| minor_loss(q, 0.2, 1.5).map_or(0.0, |r| r[0]));
    let re = time(|q| reynolds(q, 0.2, 1.0e-6).unwrap_or(0.0));
    println!("hazen_williams_loss f64 {hw:.1} ns/call");
    println!("minor_loss f64 {minor:.1} ns/call");
    println!("reynolds f64 {re:.1} ns/call");
}
