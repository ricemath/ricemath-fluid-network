//! Given .inp text, when the section readers, the unit conversion and the writer run, then
//! results match the file text and exact unit definitions (1 ft = 0.3048 m, 1 inch = 0.0254 m,
//! 1 US gallon = 3.785411784 L, 1 minute = 60 s).
use ricemath_fluid_network::inp_sections::{
    ValveKind, inp_convert_si, inp_curve_read, inp_diameter_factor, inp_length_factor,
    inp_pattern_read, inp_pump_read, inp_times_read, inp_valve_read, inp_write,
};
use ricemath_fluid_network::{
    Error, FixedHead, FlowUnits, InpTables, Junction, Pipe, Tank, inp_counts, inp_read,
};

#[test]
fn pattern_joins_lines_and_checks_capacity() {
    let text = "[patterns]\nP1 1 2 ; c\nP2 9\nP1 3\n[END]\nP1 7";
    let mut out = [0.0_f64; 3];
    assert_eq!(inp_pattern_read(text, "P1", &mut out), Ok(3));
    assert_eq!(out, [1.0, 2.0, 3.0]);
    assert_eq!(inp_pattern_read(text, "none", &mut out), Ok(0));
    let mut small = [0.0_f64; 2];
    assert!(matches!(
        inp_pattern_read(text, "P1", &mut small),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        inp_pattern_read("[PATTERNS]\nP1 x", "P1", &mut out),
        Err(Error::Parse { line: 2, .. })
    ));
}

#[test]
fn curve_points_and_errors() {
    let text = "[CURVES]\nC1\t0 30\nC2 1 1\nC1 10 20.5";
    let mut out = [[0.0_f32; 2]; 2];
    assert_eq!(inp_curve_read(text, "C1", &mut out), Ok(2));
    assert_eq!(out, [[0.0, 30.0], [10.0, 20.5]]);
    assert!(matches!(
        inp_curve_read("[CURVES]\nC1 5", "C1", &mut out),
        Err(Error::Parse { line: 2, .. })
    ));
}

#[test]
fn pump_rows() {
    let text = "[PUMPS]\nA N1 N2 head C1\nB N2 N3 power 7.5 speed 0.8\nC N1 N2 bogus 1";
    let a = inp_pump_read::<f64>(text, 0).unwrap().unwrap();
    assert_eq!(
        (a.id, a.node2, a.curve, a.power, a.speed),
        ("A", "N2", Some("C1"), None, 1.0)
    );
    let b = inp_pump_read::<f64>(text, 1).unwrap().unwrap();
    assert_eq!((b.power, b.speed, b.curve), (Some(7.5), 0.8, None));
    assert_eq!(
        inp_pump_read::<f64>(text, 2),
        Err(Error::Parse {
            line: 4,
            reason: "unknown keyword"
        })
    );
    assert_eq!(inp_pump_read::<f64>("[PUMPS]\nA N1 N2", 1), Ok(None));
}

#[test]
fn valve_rows() {
    let text = "[VALVES]\nV1 A B 300 prv 40\nV2 B C 200 TCV 2.5 0.3\nV3 B C 1 XXX 1";
    let v = inp_valve_read::<f64>(text, 1).unwrap().unwrap();
    assert_eq!(
        (v.kind, v.diameter, v.setting, v.minor_loss),
        (ValveKind::Tcv, 200.0, 2.5, 0.3)
    );
    assert_eq!(
        inp_valve_read::<f64>(text, 0).unwrap().unwrap().kind,
        ValveKind::Prv
    );
    assert!(matches!(
        inp_valve_read::<f64>(text, 2),
        Err(Error::Parse { line: 4, .. })
    ));
    assert!(matches!(
        inp_valve_read::<f64>("[VALVES]\nV A B 1 PRV", 0),
        Err(Error::Parse { .. })
    ));
}

#[test]
fn times_forms() {
    let text = "[TIMES]\nDuration 24:30:15\nHydraulic Timestep 0:15\nPattern Timestep 2\nQuality Timestep 5 min";
    let t = inp_times_read::<f64>(text).unwrap();
    assert_eq!(
        (t.duration, t.hydraulic_step, t.pattern_step),
        (88215.0, 900.0, 7200.0)
    );
    let d = inp_times_read::<f64>("[TIMES]\nDuration 2 days").unwrap();
    assert_eq!((d.duration, d.hydraulic_step), (172_800.0, 3600.0));
    let m = inp_times_read::<f64>("[TIMES]\nHydraulic Timestep 90 SEC").unwrap();
    assert_eq!(m.hydraulic_step, 90.0);
    assert!(matches!(
        inp_times_read::<f64>("[TIMES]\nDuration 2 years"),
        Err(Error::Parse { .. })
    ));
    assert!(matches!(
        inp_times_read::<f64>("[TIMES]\nDuration -1"),
        Err(Error::Parse { .. })
    ));
    assert_eq!(inp_times_read::<f64>("").unwrap().duration, 0.0);
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * b.abs()
}

#[test]
fn unit_factors_and_conversion() {
    assert_eq!(inp_length_factor::<f64>(FlowUnits::Mgd), 0.3048);
    assert_eq!(inp_length_factor::<f64>(FlowUnits::Cmh), 1.0);
    assert_eq!(inp_diameter_factor::<f64>(FlowUnits::Cfs), 0.0254);
    assert_eq!(inp_diameter_factor::<f64>(FlowUnits::Mld), 0.001);
    let mut j = [Junction {
        elevation: 10.0_f64,
        demand: 60.0,
    }];
    let mut r = [FixedHead { head: 100.0 }];
    let mut k = [Tank {
        elevation: 1.0,
        init_level: 2.0,
        min_level: 0.0,
        max_level: 4.0,
        diameter: 10.0,
    }];
    let mut p = [Pipe {
        start: 0,
        end: 1,
        length: 1000.0,
        diameter: 12.0,
        roughness: 100.0,
        minor_loss: 0.5,
        open: true,
    }];
    let mut t = InpTables {
        junction_ids: &mut [""],
        junctions: &mut j,
        reservoir_ids: &mut [""],
        reservoirs: &mut r,
        tank_ids: &mut [""],
        tanks: &mut k,
        pipe_ids: &mut [""],
        pipes: &mut p,
    };
    inp_convert_si(FlowUnits::Gpm, &mut t).unwrap();
    assert!(close(j[0].elevation, 3.048));
    assert!(close(j[0].demand, 60.0 * 0.003_785_411_784 / 60.0));
    assert!(close(r[0].head, 30.48));
    assert!(close(k[0].diameter, 3.048));
    assert!(close(p[0].length, 304.8));
    assert!(close(p[0].diameter, 0.3048));
    assert_eq!((p[0].roughness, p[0].minor_loss), (100.0, 0.5));
}

const NET: &str = "[JUNCTIONS]\nJ1 10.5 3\nJ2 8 0\n[RESERVOIRS]\nR1 50\n[TANKS]\nT1 12 3 1 6 20\n[PIPES]\nP1 R1 J1 1000 12 100 0.25 OPEN\nP2 J1 J2 500.5 8 120 0 CLOSED\nP3 J2 T1 10 6 90\n[OPTIONS]\nUNITS LPS\nHEADLOSS D-W\n[END]\n";

#[test]
fn write_then_read_round_trips() {
    let c = inp_counts(NET).unwrap();
    assert_eq!((c.junctions, c.pipes), (2, 3));
    let (mut ji, mut ri, mut ti, mut pi) = ([""; 2], [""; 1], [""; 1], [""; 3]);
    let mut j = [Junction {
        elevation: 0.0_f64,
        demand: 0.0,
    }; 2];
    let mut r = [FixedHead { head: 0.0 }; 1];
    let mut k = [Tank {
        elevation: 0.0,
        init_level: 0.0,
        min_level: 0.0,
        max_level: 0.0,
        diameter: 0.0,
    }; 1];
    let mut p = [Pipe {
        start: 0,
        end: 0,
        length: 0.0,
        diameter: 0.0,
        roughness: 0.0,
        minor_loss: 0.0,
        open: true,
    }; 3];
    let mut t = InpTables {
        junction_ids: &mut ji,
        junctions: &mut j,
        reservoir_ids: &mut ri,
        reservoirs: &mut r,
        tank_ids: &mut ti,
        tanks: &mut k,
        pipe_ids: &mut pi,
        pipes: &mut p,
    };
    let o = inp_read(NET, &mut t).unwrap();
    let mut buf = [0u8; 1024];
    let n = inp_write(o, &t, &mut buf).unwrap();
    let mut small = [0u8; 20];
    assert!(matches!(
        inp_write(o, &t, &mut small),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let text = core::str::from_utf8(&buf[..n]).unwrap();
    let (mut ji2, mut ri2, mut ti2, mut pi2) = ([""; 2], [""; 1], [""; 1], [""; 3]);
    let (mut j2, mut r2, mut k2, mut p2) = (j, r, k, p);
    let mut t2 = InpTables {
        junction_ids: &mut ji2,
        junctions: &mut j2,
        reservoir_ids: &mut ri2,
        reservoirs: &mut r2,
        tank_ids: &mut ti2,
        tanks: &mut k2,
        pipe_ids: &mut pi2,
        pipes: &mut p2,
    };
    assert_eq!(inp_read(text, &mut t2).unwrap(), o);
    assert_eq!((ji2, ri2, ti2, pi2), (ji, ri, ti, pi));
    assert_eq!((j2, r2, k2, p2), (j, r, k, p));
}
