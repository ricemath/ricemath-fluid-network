//! Tests of the cylindrical tank and the demand pattern: the replay of every fixture
//! row (routes O and X) and the properties of route P (the level limits, a zero inflow,
//! the volume change of an unclamped step, the repeating pattern).

mod common;

use ricemath_fluid_network::model::Tank;
use ricemath_fluid_network::tank::{pattern_factor, tank_area, tank_step, tank_volume};
use ricemath_fluid_network::{Error, Float};

fn area_of<T: Float>(a: &[T]) -> Result<T, Error> {
    tank_area(&common::tank(&a[0..5]))
}

fn volume_of<T: Float>(a: &[T]) -> Result<T, Error> {
    tank_volume(&common::tank(&a[0..5]), a[5])
}

fn step_of<T: Float>(a: &[T]) -> Result<T, Error> {
    tank_step(&common::tank(&a[0..5]), a[5], a[6], a[7])
}

fn factor_of<T: Float>(a: &[T]) -> Result<T, Error> {
    let n = common::int(a[0]);
    pattern_factor(&a[1..=n], a[n + 1], a[n + 2])
}

#[test]
fn tank_area_replays_f64() {
    let r = common::replay::<f64, _>("tank_area", area_of);
    assert_eq!(r.counts(), (8, 5, 3));
}

#[test]
fn tank_area_replays_f32() {
    let r = common::replay::<f32, _>("tank_area", area_of);
    assert_eq!(r.counts(), (8, 5, 3));
}

#[test]
fn tank_volume_replays_f64() {
    let r = common::replay::<f64, _>("tank_volume", volume_of);
    assert_eq!(r.counts(), (9, 1, 0));
}

#[test]
fn tank_volume_replays_f32() {
    let r = common::replay::<f32, _>("tank_volume", volume_of);
    assert_eq!(r.counts(), (9, 1, 0));
}

#[test]
fn tank_step_replays_f64() {
    let r = common::replay::<f64, _>("tank_step", step_of);
    assert_eq!(r.counts(), (122, 2, 0));
}

#[test]
fn tank_step_replays_f32() {
    let r = common::replay::<f32, _>("tank_step", step_of);
    assert_eq!(r.counts(), (122, 2, 0));
}

#[test]
fn pattern_factor_replays_f64() {
    let r = common::replay::<f64, _>("pattern_factor", factor_of);
    assert_eq!(r.counts(), (29, 4, 0));
}

#[test]
fn pattern_factor_replays_f32() {
    let r = common::replay::<f32, _>("pattern_factor", factor_of);
    assert_eq!(r.counts(), (29, 4, 0));
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(f64::MIN_POSITIVE)
}

fn cylinder<T: Float>(diameter: f64, min_level: f64, level: f64, max_level: f64) -> Tank<T> {
    Tank {
        elevation: T::from_f64(10.0),
        init_level: T::from_f64(level),
        min_level: T::from_f64(min_level),
        max_level: T::from_f64(max_level),
        diameter: T::from_f64(diameter),
    }
}

/// Route P: the new level stays in `[min_level, max_level]` for inflows of both signs.
#[test]
fn step_stays_inside_the_level_limits() {
    let tank: Tank<f64> = cylinder(10.0, 0.5, 2.0, 5.0);
    let mut saw_min = false;
    let mut saw_max = false;
    for i in 0..50 {
        let inflow = (f64::from(i) - 24.5) * 0.2;
        let new = tank_step(&tank, 2.0, inflow, 3_600.0).unwrap();
        assert!(
            new >= tank.min_level && new <= tank.max_level,
            "{inflow} {new}"
        );
        saw_min |= new.to_bits() == tank.min_level.to_bits();
        saw_max |= new.to_bits() == tank.max_level.to_bits();
    }
    assert!(saw_min && saw_max);
    let flat: Tank<f64> = cylinder(1.0, 1.0, 1.0, 1.0);
    for inflow in [-4.0_f64, 0.0, 4.0] {
        let new = tank_step(&flat, 1.0, inflow, 600.0).unwrap();
        assert_eq!(new.to_bits(), 1.0_f64.to_bits());
    }
}

/// Route P: zero inflow keeps the level bit for bit, including at both limits.
#[test]
fn zero_inflow_keeps_the_level() {
    for (min_level, level, max_level) in [(0.0, 0.0, 12.0), (0.5, 2.0, 5.0), (0.5, 5.0, 5.0)] {
        let tank: Tank<f64> = cylinder(8.0, min_level, level, max_level);
        for dt in [1.0_f64, 60.0, 3_600.0] {
            let new = tank_step(&tank, level, 0.0, dt).unwrap();
            assert_eq!(new.to_bits(), level.to_bits(), "{level} {dt}");
        }
    }
}

/// Route P: an unclamped step changes the volume by `inflow * dt`.
#[test]
fn unclamped_step_changes_the_volume_by_inflow_dt() {
    let tank: Tank<f64> = cylinder(4.0, 0.0, 5.0, 10.0);
    let area = tank_area(&tank).unwrap();
    // Match the starting level to the flow scale so subtracting nearly equal levels
    // does not dominate the relative error of the volume change for tiny inflows.
    for (level, inflows) in [
        (5.0_f64, [-0.02_f64, 0.02, 0.1]),
        (1e-5, [-1e-6, 1e-6, 2e-6]),
    ] {
        for inflow in inflows {
            for dt in [1.0_f64, 10.0, 60.0] {
                let new = tank_step(&tank, level, inflow, dt).unwrap();
                assert!(
                    new > tank.min_level && new < tank.max_level,
                    "{inflow} {dt} {new}"
                );
                let change = area * (new - level);
                assert!(rel(change, inflow * dt) < 1e-12, "{inflow} {dt} {change}");
            }
        }
    }
}

/// Route P: `time` and `time + len * step` give the same factor, over ten periods.
#[test]
fn pattern_repeats_with_its_period() {
    let factors = [1.0_f64, 1.4, 0.6, 0.25];
    let step = 3_600.0_f64;
    let period = 4.0 * step;
    let base = 1_234.0_f64;
    let first = pattern_factor(&factors, step, base).unwrap();
    let mut time = base;
    for _ in 0..10 {
        let next = pattern_factor(&factors, step, time + period).unwrap();
        assert_eq!(
            next.to_bits(),
            pattern_factor(&factors, step, time).unwrap().to_bits(),
            "{time}"
        );
        time += period;
    }
    assert_eq!(
        pattern_factor(&factors, step, time).unwrap().to_bits(),
        first.to_bits()
    );
    assert_eq!(
        pattern_factor(&factors, step, 0.0).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
    assert_eq!(
        pattern_factor(&[2.0_f64], step, 50_000.0)
            .unwrap()
            .to_bits(),
        2.0_f64.to_bits()
    );
}

/// Route P: the `f32` values agree with `f64` within `1e-5` relative.
#[test]
fn f32_agrees_with_f64() {
    let wide64: Tank<f64> = cylinder(10.0, 0.5, 2.0, 5.0);
    let wide32: Tank<f32> = cylinder(10.0, 0.5, 2.0, 5.0);
    let agree = |name: &str, a: f32, b: f64| {
        assert!(rel(f64::from(a), b) < 1e-5, "{name}: {a} {b}");
    };
    agree(
        "area",
        tank_area(&wide32).unwrap(),
        tank_area(&wide64).unwrap(),
    );
    agree(
        "volume",
        tank_volume(&wide32, 2.0).unwrap(),
        tank_volume(&wide64, 2.0).unwrap(),
    );
    agree(
        "step",
        tank_step(&wide32, 2.0, 0.02, 60.0).unwrap(),
        tank_step(&wide64, 2.0, 0.02, 60.0).unwrap(),
    );
    agree(
        "clamped step",
        tank_step(&wide32, 2.0, 3.0, 3_600.0).unwrap(),
        tank_step(&wide64, 2.0, 3.0, 3_600.0).unwrap(),
    );
    let factors64 = [1.0_f64, 1.4, 0.6, 0.25];
    let factors32 = [1.0_f32, 1.4, 0.6, 0.25];
    agree(
        "pattern",
        pattern_factor(&factors32, 0.5, 1_000_000.0).unwrap(),
        pattern_factor(&factors64, 0.5, 1_000_000.0).unwrap(),
    );
}
