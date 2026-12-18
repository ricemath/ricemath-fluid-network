//! Given tanks and a constant net inflow, when event times are found, then they match
//! analytic values (volume gap over inflow) and the shortened step ends at the event level.
use ricemath_fluid_network::tank::{curve_tank_step, tank_area, tank_step};
use ricemath_fluid_network::tank_event::{
    curve_tank_event_time_lin, event_step, tank_event_time_lin,
};
use ricemath_fluid_network::{Error, Tank};

fn tank() -> Tank<f64> {
    Tank {
        elevation: 0.0,
        init_level: 1.0,
        min_level: 0.0,
        max_level: 4.0,
        diameter: 2.0,
    }
}
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs()
}

#[test]
fn constant_area_fill_time_is_volume_over_inflow() {
    let t = tank();
    let want = (4.0 - 1.0) * tank_area(&t).unwrap() / 0.02;
    let got = tank_event_time_lin(&t, 1.0, 4.0, 0.02).unwrap().unwrap();
    assert!(close(got, want));
}

#[test]
fn variable_area_time_to_target_level() {
    // Test numbers: curve points (1, 2) and (2, 8): gap 6 m^3 at 3 m^3/s is 2 s.
    let curve = [[0.0, 0.0], [1.0, 2.0], [2.0, 8.0], [4.0, 32.0]];
    let got = curve_tank_event_time_lin(&curve, 1.0, 2.0, 3.0)
        .unwrap()
        .unwrap();
    assert!(close(got, 2.0));
    let got = curve_tank_event_time_lin(&curve, 2.0, 0.0, -2.0)
        .unwrap()
        .unwrap();
    assert!(close(got, 4.0));
}

#[test]
fn shortened_step_ends_at_event_level() {
    let curve = [[0.0, 0.0], [4.0, 8.0]];
    let event = curve_tank_event_time_lin(&curve, 1.0, 3.0, 0.5).unwrap();
    let dt = event_step(100.0, event).unwrap();
    assert!(close(dt, 4.0));
    assert!(close(curve_tank_step(&curve, 1.0, 0.5, dt).unwrap(), 3.0));
    let t = tank();
    let event = tank_event_time_lin(&t, 1.0, 3.0, 0.02).unwrap();
    let dt = event_step(1000.0, event).unwrap();
    assert!(close(tank_step(&t, 1.0, 0.02, dt).unwrap(), 3.0));
}

#[test]
fn no_event_for_zero_or_away_flow() {
    let t = tank();
    let curve = [[0.0, 0.0], [4.0, 8.0]];
    assert_eq!(tank_event_time_lin(&t, 1.0, 3.0, 0.0), Ok(None));
    assert_eq!(tank_event_time_lin(&t, 1.0, 3.0, -0.1), Ok(None));
    assert_eq!(curve_tank_event_time_lin(&curve, 1.0, 3.0, -1.0), Ok(None));
    assert_eq!(event_step(10.0, None), Ok(10.0));
    assert_eq!(event_step(10.0, Some(20.0)), Ok(10.0));
}

#[test]
fn invalid_inputs_are_errors() {
    let t = tank();
    assert!(matches!(
        tank_event_time_lin(&t, 1.0, 9.0, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(tank_event_time_lin(&t, 1.0, 3.0, f64::NAN).is_err());
    assert!(event_step(0.0, None).is_err());
}
