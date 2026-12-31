//! Given measured records, when propagating independent errors, then plain bits and analytic slopes agree.
use ricemath_fluid_network::{
    Measured, Pipe, Tank,
    law::{Law, pipe_loss_u},
    tank::{tank_fill_time_u, tank_step_u, tank_volume_u},
    tank_event::{event_step_u, tank_event_time_lin_u},
};

fn measured(x: f64, u: f64) -> Measured<f64> {
    Measured::new(x, u).unwrap()
}
fn tank() -> Tank<Measured<f64>> {
    Tank {
        elevation: Measured::exact(0.0),
        init_level: Measured::exact(1.0),
        min_level: Measured::exact(0.0),
        max_level: Measured::exact(4.0),
        diameter: measured(2.0, 0.01),
    }
}
fn plain() -> Tank<f64> {
    Tank {
        elevation: 0.0,
        init_level: 1.0,
        min_level: 0.0,
        max_level: 4.0,
        diameter: 2.0,
    }
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-15), "{a} != {b}");
}

#[test]
fn cylinder_forms_preserve_bits_and_match_analytic_derivatives() {
    // Given independent diameter, level, flow and duration errors, when evaluating a smooth cylinder, then variances match analytic derivatives.
    let t = tank();
    let p = plain();
    let area = core::f64::consts::PI;
    let v = tank_volume_u(&t, measured(2.0, 0.02)).unwrap();
    assert_eq!(
        v.value.to_bits(),
        ricemath_fluid_network::tank_volume(&p, 2.0)
            .unwrap()
            .to_bits()
    );
    near(
        v.std_dev,
        ((2.0 * area * 0.01).powi(2) + (area * 0.02).powi(2)).sqrt(),
    );
    let step = tank_step_u(
        &t,
        measured(1.0, 0.02),
        measured(0.1, 0.001),
        measured(2.0, 0.01),
    )
    .unwrap();
    assert_eq!(
        step.value.to_bits(),
        ricemath_fluid_network::tank_step(&p, 1.0, 0.1, 2.0)
            .unwrap()
            .to_bits()
    );
    near(
        step.std_dev,
        ((0.2 / area * 0.01).powi(2)
            + 0.02_f64.powi(2)
            + (2.0 / area * 0.001).powi(2)
            + (0.1 / area * 0.01).powi(2))
        .sqrt(),
    );
    for q in [0.1, -0.1] {
        let fill = tank_fill_time_u(&t, measured(1.0, 0.02), measured(q, 0.001)).unwrap();
        let gap = if q > 0.0 { 3.0 } else { 1.0 };
        assert_eq!(
            fill.value.to_bits(),
            ricemath_fluid_network::tank::tank_fill_time(&p, 1.0, q)
                .unwrap()
                .to_bits()
        );
        near(
            fill.std_dev,
            ((area * gap / q.abs() * 0.01).powi(2)
                + (area / q.abs() * 0.02).powi(2)
                + (area * gap / (q * q) * 0.001).powi(2))
            .sqrt(),
        );
    }
    let event = tank_event_time_lin_u(
        &t,
        measured(1.0, 0.02),
        measured(3.0, 0.03),
        measured(0.1, 0.001),
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        event.value.to_bits(),
        ricemath_fluid_network::tank_event::tank_event_time_lin(&p, 1.0, 3.0, 0.1)
            .unwrap()
            .unwrap()
            .to_bits()
    );
    near(
        event.std_dev,
        ((20.0 * area * 0.01).powi(2)
            + (10.0 * area * 0.02).powi(2)
            + (10.0 * area * 0.03).powi(2)
            + (200.0 * area * 0.001).powi(2))
        .sqrt(),
    );
}

#[test]
fn pipe_laws_match_their_analytic_flow_derivatives() {
    // Given exact geometry and uncertain nonzero flow, when selecting each law, then the loss uncertainty equals dh/dq times flow uncertainty.
    for (law, roughness) in [
        (Law::HazenWilliams, 120.0),
        (Law::DarcyWeisbach { viscosity: 1e-6 }, 0.0001),
        (Law::ChezyManning, 0.02),
    ] {
        let p = Pipe {
            start: 0,
            end: 1,
            length: 100.0,
            diameter: 0.2,
            roughness,
            minor_loss: 1.0,
            open: true,
        };
        let m = Pipe {
            start: 0,
            end: 1,
            length: Measured::exact(p.length),
            diameter: Measured::exact(p.diameter),
            roughness: Measured::exact(roughness),
            minor_loss: Measured::exact(1.0),
            open: true,
        };
        let ml = match law {
            Law::DarcyWeisbach { viscosity } => Law::DarcyWeisbach {
                viscosity: Measured::exact(viscosity),
            },
            Law::HazenWilliams => Law::HazenWilliams,
            _ => Law::ChezyManning,
        };
        for q in [0.01, -0.01] {
            let out = pipe_loss_u(ml, &m, measured(q, 1e-5)).unwrap();
            let expected = ricemath_fluid_network::pipe_loss(law, &p, q).unwrap();
            for (a, b) in out.iter().zip(expected) {
                assert_eq!(a.value.to_bits(), b.to_bits());
            }
            near(out[0].std_dev, expected[1] * 1e-5);
            assert!(out[1].std_dev.is_finite());
        }
    }
}

#[test]
fn event_step_uses_selected_slope_and_refuses_a_corner() {
    // Given an optional event, when choosing the earlier time, then only that time contributes; an uncertain tie has no slope.
    let dt = measured(10.0, 0.1);
    for (event, value, sd) in [
        (None, 10.0_f64, 0.1),
        (Some(measured(3.0, 0.02)), 3.0, 0.02),
        (Some(measured(13.0, 0.02)), 10.0, 0.1),
    ] {
        let out = event_step_u(dt, event).unwrap();
        assert_eq!(out.value.to_bits(), value.to_bits());
        near(out.std_dev, sd);
    }
    assert!(event_step_u(dt, Some(measured(10.0, 0.02))).is_err());
    assert_eq!(
        event_step_u(Measured::exact(10.0), Some(Measured::exact(10.0)))
            .unwrap()
            .std_dev,
        0.0
    );
}

#[test]
fn invalid_nominals_clamps_and_absent_events_are_explicit() {
    // Given invalid values or a clamp boundary, when propagating uncertainty, then errors remain explicit and absent events stay absent.
    assert!(tank_volume_u(&tank(), Measured::exact(-1.0)).is_err());
    assert!(tank_fill_time_u(&tank(), Measured::exact(1.0), Measured::exact(0.0)).is_err());
    assert!(
        tank_event_time_lin_u(
            &tank(),
            Measured::exact(1.0),
            Measured::exact(3.0),
            Measured::exact(-0.1)
        )
        .unwrap()
        .is_none()
    );
    let t = Tank {
        diameter: Measured::exact(2.0),
        ..tank()
    };
    let edge = tank_step_u(
        &t,
        measured(4.0, 0.01),
        Measured::exact(0.0),
        Measured::exact(1.0),
    )
    .unwrap();
    near(edge.std_dev, 0.01);
    assert!(edge.warning.is_some());
    assert!(
        tank_step_u(
            &t,
            measured(3.0, 0.01),
            Measured::exact(core::f64::consts::PI),
            Measured::exact(1.0)
        )
        .is_err()
    );
    let clamped = tank_step_u(
        &t,
        measured(1.0, 0.01),
        Measured::exact(100.0),
        Measured::exact(1.0),
    )
    .unwrap();
    assert_eq!(clamped.value, 4.0);
    assert_eq!(clamped.std_dev, 0.0);
}

#[test]
fn f32_forms_keep_native_plain_bits() {
    // Given f32 measurements, when calling each form, then the stored nominal value uses the f32 plain computation.
    let p = Tank {
        elevation: 0.0_f32,
        init_level: 1.0,
        min_level: 0.0,
        max_level: 4.0,
        diameter: 2.0,
    };
    let t = Tank {
        elevation: Measured::exact(p.elevation),
        init_level: Measured::exact(p.init_level),
        min_level: Measured::exact(p.min_level),
        max_level: Measured::exact(p.max_level),
        diameter: Measured::new(p.diameter, 0.01).unwrap(),
    };
    let level = Measured::new(1.0_f32, 0.02).unwrap();
    let q = Measured::new(0.02_f32, 0.001).unwrap();
    let dt = Measured::new(10.0_f32, 0.01).unwrap();
    for (u, v) in [
        (
            tank_volume_u(&t, level).unwrap(),
            ricemath_fluid_network::tank_volume(&p, level.value()).unwrap(),
        ),
        (
            tank_step_u(&t, level, q, dt).unwrap(),
            ricemath_fluid_network::tank_step(&p, level.value(), q.value(), dt.value()).unwrap(),
        ),
        (
            tank_fill_time_u(&t, level, q).unwrap(),
            ricemath_fluid_network::tank::tank_fill_time(&p, level.value(), q.value()).unwrap(),
        ),
        (
            tank_event_time_lin_u(&t, level, Measured::exact(3.0), q)
                .unwrap()
                .unwrap(),
            ricemath_fluid_network::tank_event::tank_event_time_lin(
                &p,
                level.value(),
                3.0,
                q.value(),
            )
            .unwrap()
            .unwrap(),
        ),
        (
            event_step_u(dt, Some(Measured::new(3.0_f32, 0.01).unwrap())).unwrap(),
            3.0,
        ),
    ] {
        assert_eq!(u.value.to_bits(), v.to_bits());
        assert!(u.std_dev > 0.0);
    }
    let p = Pipe {
        start: 0,
        end: 1,
        length: 100.0_f32,
        diameter: 0.2,
        roughness: 120.0,
        minor_loss: 0.0,
        open: true,
    };
    let t = Pipe {
        start: 0,
        end: 1,
        length: Measured::exact(p.length),
        diameter: Measured::exact(p.diameter),
        roughness: Measured::exact(p.roughness),
        minor_loss: Measured::exact(p.minor_loss),
        open: true,
    };
    let out = pipe_loss_u(Law::HazenWilliams, &t, q).unwrap();
    for (u, v) in out
        .iter()
        .zip(ricemath_fluid_network::pipe_loss(Law::HazenWilliams, &p, q.value()).unwrap())
    {
        assert_eq!(u.value.to_bits(), v.to_bits());
    }
}

#[test]
fn measured_geometry_and_limits_contribute_independently() {
    // Given measured geometry and a measured end level, when propagating, then their independent analytic terms are included.
    let t = Tank {
        max_level: measured(4.0, 0.03),
        ..tank()
    };
    let result = tank_fill_time_u(&t, Measured::exact(1.0), Measured::exact(0.1)).unwrap();
    let area = core::f64::consts::PI;
    near(
        result.std_dev,
        libm::hypot(30.0 * area * 0.01, 10.0 * area * 0.03),
    );
    let p = Pipe {
        start: 0,
        end: 1,
        length: measured(100.0, 0.5),
        diameter: measured(0.2, 0.001),
        roughness: measured(120.0, 0.2),
        minor_loss: Measured::exact(0.0),
        open: true,
    };
    let [loss, gradient] = pipe_loss_u(Law::HazenWilliams, &p, Measured::exact(0.01)).unwrap();
    let n = 1.0_f64 / 0.54;
    let diameter_exponent = (2.0_f64 + 0.63) / 0.54; // Velocity q/d^2 and hydraulic radius d/4.
    let relative = libm::sqrt(
        (0.5_f64 / 100.0).powi(2)
            + (diameter_exponent * 0.001 / 0.2).powi(2)
            + (n * 0.2 / 120.0).powi(2),
    );
    near(loss.std_dev, loss.value.abs() * relative);
    near(gradient.std_dev, gradient.value.abs() * relative);
}

#[test]
fn named_list_inputs_have_the_prescribed_monte_carlo_reason() {
    // Given the eight list-input functions, when reading their number-form rows, then each records caller Monte Carlo instead of an unsupported independent-element form.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_number_forms.py").is_file() {
        return;
    }
    for (module, names) in [
        ("quality", &["tank_fifo_outflow", "tank_lifo_outflow"][..]),
        (
            "tank",
            &[
                "pattern_factor",
                "curve_tank_volume",
                "curve_tank_level",
                "curve_tank_fill_time",
                "curve_tank_step",
            ][..],
        ),
        ("tank_event", &["curve_tank_event_time_lin"][..]),
    ] {
        let text =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for name in names {
            let row = text
                .lines()
                .find(|row| row.split('\t').next() == Some(name))
                .unwrap();
            assert!(
                row.ends_with("uncertain: list input, use Monte Carlo of the caller"),
                "{name}: {row}"
            );
        }
    }
}
