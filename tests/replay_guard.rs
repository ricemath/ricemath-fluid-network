//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the monotonic runs of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

use std::collections::HashMap;

use ricemath_fluid_network::headloss::{hazen_williams_loss, hazen_williams_resistance};
use ricemath_fluid_network::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("hazen_williams_loss", |a| {
        hazen_williams_loss(a[1], a[2], a[3], a[4]).map(|v| common::at(v, a[0]) * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("hazen_williams_loss", |a| {
        hazen_williams_loss(a[1], a[2], a[3], a[4]).map(|v| common::at(v, a[0]) * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("hazen_williams_loss", |a| Ok(a[1] * a[2] + 0.0 * a[0]));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("hazen_williams_loss", |a| {
        hazen_williams_loss(a[1], a[2], a[3], a[4])
            .map(|v| common::at(v, a[0]))
            .map_err(|e| match e {
                Error::InvalidInput { .. } => Error::InvalidInput {
                    name: "x",
                    reason: "test",
                },
                other => other,
            })
    });
}

/// The plain form `r |q|^n` overflows the resistance `r` in `f32` for a thin pipe: the
/// fixture rows reject it (`PLAN.md`, hard cases).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_plain_resistance_form_in_f32() {
    common::replay::<f32, _>("hazen_williams_loss", |a| {
        let r = hazen_williams_resistance(a[2], a[3], a[4])?;
        let h = r * a[1].abs().powf(1.0 / 0.54);
        let h = if a[1] < 0.0 { -h } else { h };
        let v = hazen_williams_loss(a[1], a[2], a[3], a[4])?;
        Ok(if common::int(a[0]) == 0 { h } else { v[1] })
    });
}

/// The plain exponent `ln((h0 - h2) / (h0 - h1)) / ln(q2 / q1)` of a three-point pump curve
/// loses digits when `q2` is near `q1`: the fixture rows reject it (`PLAN.md`, hard cases).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_plain_three_point_exponent() {
    common::replay::<f64, _>("pump_curve_three_points", |a| {
        let (h0, q1, h1, q2, h2) = (a[2], a[3], a[4], a[5], a[6]);
        if !(a[1] == 0.0 && 0.0 < q1 && q1 < q2 && h0 > h1 && h1 > h2 && h2 >= 0.0) {
            return Err(Error::InvalidInput {
                name: "points",
                reason: "test",
            });
        }
        let c = ((h0 - h2) / (h0 - h1)).ln() / (q2 / q1).ln();
        let curve = [h0, (h0 - h1) / q1.powf(c), c];
        if curve[1].is_finite() {
            Ok(curve[common::int(a[0])])
        } else {
            Err(Error::NoValue { reason: "test" })
        }
    });
}

/// The oracle of one fixture file: the value or the error of each row, by the function and
/// the bits of the arguments.
struct Oracle {
    map: HashMap<(String, Vec<u64>), Result<f64, String>>,
}

/// The bits of each value (every NaN maps to one key: an f32 NaN widens to a new payload).
fn bits(a: &[f64]) -> Vec<u64> {
    a.iter()
        .map(|v| if v.is_nan() { u64::MAX } else { v.to_bits() })
        .collect()
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let map = common::rows::<T>()
            .into_iter()
            .map(|r| {
                let v = r.error.clone().map_or(Ok(r.o), Err);
                ((r.function, bits(&r.args)), v)
            })
            .collect();
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, a: &[T]) -> Result<T, Error> {
        let key: Vec<f64> = a.iter().map(|v| v.to_f64()).collect();
        match self.map.get(&(function.to_string(), bits(&key))) {
            Some(Ok(o)) => Ok(T::from_f64(*o)),
            Some(Err(e)) => {
                if let Some(name) = e.strip_prefix("InvalidInput:") {
                    return Err(Error::InvalidInput {
                        name: NAMES.iter().find(|n| **n == name).copied().unwrap_or("?"),
                        reason: "fixture",
                    });
                }
                if let Some(line) = e.strip_prefix("Parse:") {
                    return Err(Error::Parse {
                        line: line.parse().unwrap_or(0),
                        reason: "fixture",
                    });
                }
                if e == "Singular" {
                    return Err(Error::Singular { junction: 0 });
                }
                Err(Error::NoValue { reason: "fixture" })
            }
            None => panic!("{function}: no row for {key:?}"),
        }
    }
}

/// The argument names of the error rows.
const NAMES: [&str; 39] = [
    "c",
    "code",
    "coefficient",
    "curve",
    "diameter",
    "dt",
    "elevation",
    "exponent",
    "factors",
    "fixed",
    "flow",
    "head",
    "hydraulic_step",
    "inflow",
    "init_level",
    "junctions",
    "k",
    "law",
    "length",
    "level",
    "max_level",
    "min_level",
    "n",
    "p_min",
    "p_required",
    "pattern",
    "pipe",
    "pipes",
    "points",
    "pressure",
    "q",
    "re",
    "rel_roughness",
    "required",
    "roughness",
    "speed",
    "step",
    "time",
    "viscosity",
];

fn helper_accepts_the_oracle<T: Float>() -> (usize, usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut functions: Vec<String> = common::rows::<T>()
        .into_iter()
        .map(|r| r.function)
        .collect();
    functions.sort();
    functions.dedup();
    let mut total = (0, 0, 0);
    for function in &functions {
        let (rows, errors, x) =
            common::replay::<T, _>(function, |a| oracle.get(function, a)).counts();
        total = (total.0 + rows, total.1 + errors, total.2 + x);
    }
    assert_eq!(functions.len(), 22);
    total
}

#[test]
fn helper_accepts_the_f64_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f64>(), (1432, 70, 451));
}

#[test]
fn helper_accepts_the_f32_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f32>(), (1432, 71, 437));
}
