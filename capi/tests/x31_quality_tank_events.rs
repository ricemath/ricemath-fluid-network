//! X31 through the C exports: quality and tank events agree with the Rust results.
use core::ptr::null_mut;
use ricemath_fluid_network::{self as fluid, quality, tank_event};
use ricemath_fluid_network_capi as c;

macro_rules! agree {
    ($name:ident, $events:ident, $t:ty, $s:expr, $bulk:ident, $mix:ident, $fifo:ident, $lifo:ident, $cmix:ident, $lag:ident, $trav:ident, $wall:ident, $tev:ident, $cev:ident, $step:ident) => {
        #[test]
        fn $name() {
            let tol: $t = $s;
            let k = |x: f64| -> $t { <$t as fluid::Float>::from_f64(x) };
            let near = |a: $t, b: $t| assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} vs {b}");
            let mut o: $t = 0.0;
            let op = &raw mut o;
            let (v, cn): ([$t; 3], [$t; 3]) = ([1.0, 2.0, 3.0], [4.0, 1.0, 2.0]);
            // SAFETY: every pointer is valid, aligned and sized as each call states; null is allowed for detail.
            unsafe {
                assert_eq!(c::$bulk(8.0, 0.1, 3.0, op, null_mut()), 0);
                near(o, quality::bulk_decay(k(8.0), 0.1, 3.0).unwrap());
                assert_eq!(c::$wall(0.2, 0.5, 0.1, op, null_mut()), 0);
                near(o, quality::wall_rate_first_order(k(0.2), 0.5, 0.1).unwrap());
                assert_eq!(c::$mix(v.as_ptr(), cn.as_ptr(), 3, op, null_mut()), 0);
                near(o, quality::node_mix(&v, &cn).unwrap());
                assert_eq!(c::$trav(100.0, 0.3, 0.05, op, null_mut()), 0);
                near(o, quality::pipe_travel_time(k(100.0), 0.3, 0.05).unwrap());
                assert_eq!(c::$lag(1.0, 3.0, 0.01, 50.0, 80.0, op, null_mut()), 0);
                near(
                    o,
                    quality::pipe_step_outlet_lag(k(1.0), 3.0, 0.01, 50.0, 80.0).unwrap(),
                );
                assert_eq!(c::$cmix(100.0, 1.0, 3.0, 0.5, 0.2, 60.0, op, null_mut()), 0);
                near(
                    o,
                    quality::tank_cmix_step(k(100.0), 1.0, 3.0, 0.5, 0.2, 60.0).unwrap(),
                );
                assert_eq!(c::$fifo(v.as_ptr(), cn.as_ptr(), 3, 2.5, op, null_mut()), 0);
                near(o, quality::tank_fifo_outflow(&v, &cn, 2.5).unwrap());
                assert_eq!(c::$lifo(v.as_ptr(), cn.as_ptr(), 3, 2.5, op, null_mut()), 0);
                near(o, quality::tank_lifo_outflow(&v, &cn, 2.5).unwrap());
                // A zero total inflow is an input error and leaves the output unchanged.
                let z = [k(0.0), 0.0];
                o = 7.0;
                assert_eq!(c::$mix(z.as_ptr(), z.as_ptr(), 2, op, null_mut()) & 255, 1);
                assert_eq!(o, 7.0);
                assert_eq!(
                    c::$mix(core::ptr::null(), z.as_ptr(), 2, op, null_mut()) & 255,
                    6
                );
            }
        }
        #[test]
        fn $events() {
            let tol: $t = $s;
            let k = |x: f64| -> $t { <$t as fluid::Float>::from_f64(x) };
            let near = |a: $t, b: $t| assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} vs {b}");
            let mut o: $t = 0.0;
            let op = &raw mut o;
            let [e, i, lo, hi, d]: [$t; 5] = [0.0, 1.0, 0.0, 5.0, 4.0];
            let tank = fluid::Tank {
                elevation: e,
                init_level: i,
                min_level: lo,
                max_level: hi,
                diameter: d,
            };
            let ct = c::RmTank {
                elevation: e,
                init_level: i,
                min_level: lo,
                max_level: hi,
                diameter: d,
            };
            let curve = [[k(0.0), 0.0], [2.0, 10.0], [4.0, 30.0]];
            let mut p: [$t; 2] = [0.0; 2];
            // SAFETY: tank, curve and output pointers are valid, aligned and sized as each call states.
            unsafe {
                assert_eq!(c::$tev(&ct, 1.0, 3.0, 0.5, &raw mut p, null_mut()), 0);
                let e = tank_event::tank_event_time_lin(&tank, 1.0, 3.0, 0.5)
                    .unwrap()
                    .unwrap();
                near(p[0], e);
                assert_eq!(p[1], 1.0);
                assert_eq!(c::$tev(&ct, 1.0, 3.0, -0.5, &raw mut p, null_mut()), 0);
                assert_eq!(
                    tank_event::tank_event_time_lin(&tank, 1.0, 3.0, -0.5).unwrap(),
                    None
                );
                assert_eq!(p, [0.0, 0.0]);
                assert_eq!(
                    c::$cev(curve.as_ptr(), 3, 1.0, 3.0, 0.5, &raw mut p, null_mut()),
                    0
                );
                near(
                    p[0],
                    tank_event::curve_tank_event_time_lin(&curve, 1.0, 3.0, 0.5)
                        .unwrap()
                        .unwrap(),
                );
                assert_eq!(p[1], 1.0);
                assert_eq!(c::$step(60.0, 20.0, 1, op, null_mut()), 0);
                near(o, tank_event::event_step(k(60.0), Some(20.0)).unwrap());
                assert_eq!(c::$step(60.0, 20.0, 0, op, null_mut()), 0);
                near(o, tank_event::event_step(k(60.0), None).unwrap());
            }
        }
    };
}

agree!(
    x31_c_agrees_f64,
    x31_c_events_agree_f64,
    f64,
    1e-12,
    rm_fluidnetwork_bulk_decay,
    rm_fluidnetwork_node_mix,
    rm_fluidnetwork_tank_fifo_outflow,
    rm_fluidnetwork_tank_lifo_outflow,
    rm_fluidnetwork_tank_cmix_step,
    rm_fluidnetwork_pipe_step_outlet_lag,
    rm_fluidnetwork_pipe_travel_time,
    rm_fluidnetwork_wall_rate_first_order,
    rm_fluidnetwork_tank_event_time_lin,
    rm_fluidnetwork_curve_tank_event_time_lin,
    rm_fluidnetwork_event_step
);
agree!(
    x31_c_agrees_f32,
    x31_c_events_agree_f32,
    f32,
    1e-6,
    rm_fluidnetwork_bulk_decay_f32,
    rm_fluidnetwork_node_mix_f32,
    rm_fluidnetwork_tank_fifo_outflow_f32,
    rm_fluidnetwork_tank_lifo_outflow_f32,
    rm_fluidnetwork_tank_cmix_step_f32,
    rm_fluidnetwork_pipe_step_outlet_lag_f32,
    rm_fluidnetwork_pipe_travel_time_f32,
    rm_fluidnetwork_wall_rate_first_order_f32,
    rm_fluidnetwork_tank_event_time_lin_f32,
    rm_fluidnetwork_curve_tank_event_time_lin_f32,
    rm_fluidnetwork_event_step_f32
);
