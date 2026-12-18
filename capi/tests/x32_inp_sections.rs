//! X32 through the C exports: remaining .inp sections, unit factors, conversion and writer
//! agree with the Rust results.
use core::ptr::null_mut;
use ricemath_fluid_network::inp_sections as sec;
use ricemath_fluid_network::{self as fluid, FlowUnits};
use ricemath_fluid_network_capi as c;

#[rustfmt::skip]
const NET: &str = "[JUNCTIONS]\nJ1 10.5 3\nJ2 8 0\n[RESERVOIRS]\nR1 50\n[TANKS]\nT1 12 3 1 6 20\n[PIPES]\nP1 R1 J1 1000 12 100 0.25 OPEN\nP2 J1 J2 500.5 8 120 0 CLOSED\nP3 J2 T1 10 6 90\n[OPTIONS]\nUNITS GPM\nHEADLOSS D-W\n[END]\n";
#[rustfmt::skip]
const SECTIONS: &str = "[PATTERNS]\nP1 1 2\nP1 3\n[CURVES]\nC1 0 30\nC1 10 20.5\n[PUMPS]\nPU1 A B HEAD C1 POWER 5 SPEED 0.9\nPU2 B C\n[VALVES]\nV1 A B 300 PRV 40 1.5\nV2 B C 200 gpv 7\n[TIMES]\nDURATION 24:00\nHYDRAULIC TIMESTEP 30 min\n";

fn text(p: c::RmText) -> Option<&'static str> {
    // SAFETY: the export points into the 'static input text; null means absent.
    let bytes = (!p.data.is_null()).then(|| unsafe { core::slice::from_raw_parts(p.data, p.len) });
    bytes.and_then(|b| core::str::from_utf8(b).ok())
}

#[rustfmt::skip]
macro_rules! agree {
    ($name:ident, $t:ty, $pat:ident, $curve:ident, $pump:ident, $valve:ident, $times:ident, $lenf:ident, $diaf:ident, $conv:ident, $write:ident, $read:ident) => {
        mod $name {
            use super::*;
            const Z: $t = <$t as fluid::Float>::ZERO;

            #[test]
            fn patterns_and_curves() {
                let (t, s) = (SECTIONS.as_ptr(), SECTIONS.len());
                let mut count = 0usize;
                let mut out = [Z; 4];
                // SAFETY: every pointer is valid, aligned and sized as each call states; null is allowed for detail.
                unsafe {
                    assert_eq!(c::$pat(t, s, b"P1".as_ptr(), 2, out.as_mut_ptr(), 4, &raw mut count, null_mut()), 0);
                    let mut want = [Z; 4];
                    assert_eq!(sec::inp_pattern_read(SECTIONS, "P1", &mut want), Ok(count));
                    assert_eq!((count, out), (3, want));
                    // Too small a capacity is an input error and leaves the count unchanged.
                    count = 99;
                    assert_eq!(c::$pat(t, s, b"P1".as_ptr(), 2, out.as_mut_ptr(), 2, &raw mut count, null_mut()) & 255, 1);
                    assert_eq!(count, 99);
                    let mut pts = [[Z; 2]; 4];
                    assert_eq!(c::$curve(t, s, b"C1".as_ptr(), 2, pts.as_mut_ptr(), 4, &raw mut count, null_mut()), 0);
                    let mut want = [[Z; 2]; 4];
                    assert_eq!(sec::inp_curve_read(SECTIONS, "C1", &mut want), Ok(count));
                    assert_eq!((count, pts), (2, want));
                }
            }

            #[test]
            fn pumps_valves_times() {
                let (t, s) = (SECTIONS.as_ptr(), SECTIONS.len());
                // SAFETY: every pointer is valid, aligned and sized as each call states; null is allowed for detail.
                unsafe {
                    let mut pump = core::mem::zeroed::<c::RmInpPump<$t>>();
                    for i in 0..3 {
                        assert_eq!(c::$pump(t, s, i, &raw mut pump, null_mut()), 0);
                        match sec::inp_pump_read::<$t>(SECTIONS, i) {
                            Ok(None) => assert_eq!(pump.found, 0),
                            Ok(Some(p)) => {
                                assert_eq!((pump.found, text(pump.id), text(pump.node1), text(pump.node2)), (1, Some(p.id), Some(p.node1), Some(p.node2)));
                                assert_eq!((text(pump.curve), pump.has_power, pump.speed), (p.curve, i32::from(p.power.is_some()), p.speed));
                                assert_eq!(pump.power, p.power.unwrap_or(0.0));
                            }
                            Err(e) => panic!("rust pump read failed: {e:?}"),
                        }
                    }
                    let mut valve = core::mem::zeroed::<c::RmInpValve<$t>>();
                    for (i, kind) in [(0, 0), (1, 5), (2, -1)] {
                        assert_eq!(c::$valve(t, s, i, &raw mut valve, null_mut()), 0);
                        match sec::inp_valve_read::<$t>(SECTIONS, i) {
                            Ok(None) => assert_eq!(valve.found, 0),
                            Ok(Some(v)) => {
                                assert_eq!((valve.found, valve.kind, text(valve.id)), (1, kind, Some(v.id)));
                                assert_eq!((valve.diameter, valve.setting, valve.minor_loss), (v.diameter, v.setting, v.minor_loss));
                            }
                            Err(e) => panic!("rust valve read failed: {e:?}"),
                        }
                    }
                    let mut times = core::mem::zeroed::<c::RmInpTimes<$t>>();
                    assert_eq!(c::$times(t, s, &raw mut times, null_mut()), 0);
                    match sec::inp_times_read::<$t>(SECTIONS) {
                        Ok(w) => assert_eq!((times.duration, times.hydraulic_step, times.pattern_step), (w.duration, w.hydraulic_step, w.pattern_step)),
                        Err(e) => panic!("rust times read failed: {e:?}"),
                    }
                    // A bad pump row is a parse error; a null text is a null-pointer error.
                    let bad = "[PUMPS]\nP A B ZZZ 1";
                    assert_eq!(c::$pump(bad.as_ptr(), bad.len(), 0, &raw mut pump, null_mut()) & 255, 5);
                    assert_eq!(c::$pump(core::ptr::null(), 0, 0, &raw mut pump, null_mut()) & 255, 6);
                }
            }

            #[test]
            fn unit_factors() {
                let mut o = Z;
                let all = [FlowUnits::Cfs, FlowUnits::Gpm, FlowUnits::Mgd, FlowUnits::Imgd, FlowUnits::Afd, FlowUnits::Lps, FlowUnits::Lpm, FlowUnits::Mld, FlowUnits::Cmh, FlowUnits::Cmd];
                // SAFETY: the output pointer is valid; null is allowed for detail.
                unsafe {
                    for (code, u) in (0i32..).zip(all) {
                        assert_eq!(c::$lenf(code, &raw mut o, null_mut()), 0);
                        assert_eq!(o, sec::inp_length_factor::<$t>(u));
                        assert_eq!(c::$diaf(code, &raw mut o, null_mut()), 0);
                        assert_eq!(o, sec::inp_diameter_factor::<$t>(u));
                    }
                    assert_eq!(c::$lenf(10, &raw mut o, null_mut()) & 255, 1);
                }
            }

            #[test]
            fn convert_and_write() {
                let nt = c::RmText { data: core::ptr::null(), len: 0 };
                let (mut jid, mut rid, mut tid, mut pid) = ([nt; 2], [nt; 2], [nt; 2], [nt; 3]);
                let mut js = [c::RmJunction { elevation: Z, demand: Z }; 2];
                let mut rs = [c::RmFixedHead { head: Z }; 2];
                let mut ts = [c::RmTank { elevation: Z, init_level: Z, min_level: Z, max_level: Z, diameter: Z }; 2];
                let mut ps = [c::RmPipe { start: 0, end: 0, length: Z, diameter: Z, roughness: Z, minor_loss: Z, open: 0 }; 3];
                let mut scratch = [0u8; 4096];
                let tables = c::RmInpTables {
                    junction_ids: c::RmSlice { data: jid.as_mut_ptr(), len: 2 }, junctions: c::RmSlice { data: js.as_mut_ptr(), len: 2 },
                    reservoir_ids: c::RmSlice { data: rid.as_mut_ptr(), len: 1 }, reservoirs: c::RmSlice { data: rs.as_mut_ptr(), len: 1 },
                    tank_ids: c::RmSlice { data: tid.as_mut_ptr(), len: 1 }, tanks: c::RmSlice { data: ts.as_mut_ptr(), len: 1 },
                    pipe_ids: c::RmSlice { data: pid.as_mut_ptr(), len: 3 }, pipes: c::RmSlice { data: ps.as_mut_ptr(), len: 3 },
                    scratch: c::RmSlice { data: scratch.as_mut_ptr(), len: scratch.len() },
                };
                let mut opts = c::RmInpOptions { units: 0, headloss: 0 };
                // SAFETY: all arrays are valid, aligned, disjoint and sized as the tables state.
                unsafe { assert_eq!(c::$read(NET.as_ptr(), NET.len(), tables, &raw mut opts, null_mut()), 0); }
                let mut rj = [fluid::Junction { elevation: Z, demand: Z }; 2];
                let mut rr = [fluid::FixedHead { head: Z }; 1];
                let mut rt_t = [fluid::Tank { elevation: Z, init_level: Z, min_level: Z, max_level: Z, diameter: Z }; 1];
                let mut rp = [fluid::Pipe { start: 0, end: 0, length: Z, diameter: Z, roughness: Z, minor_loss: Z, open: false }; 3];
                let (mut a, mut b, mut cc, mut d) = ([""; 2], [""; 1], [""; 1], [""; 3]);
                let mut rt = fluid::InpTables { junction_ids: &mut a, junctions: &mut rj, reservoir_ids: &mut b, reservoirs: &mut rr, tank_ids: &mut cc, tanks: &mut rt_t, pipe_ids: &mut d, pipes: &mut rp };
                let options = fluid::inp_read::<$t>(NET, &mut rt).expect("rust read");
                let (mut buf, mut rbuf, mut n) = ([0u8; 1024], [0u8; 1024], 0usize);
                // SAFETY: as above; the writer reads the tables and writes only `buf`.
                unsafe {
                    assert_eq!(c::$write(opts, tables, buf.as_mut_ptr(), buf.len(), &raw mut n, null_mut()), 0);
                    assert_eq!(c::$write(opts, tables, buf.as_mut_ptr(), 3, &raw mut n, null_mut()) & 255, 1);
                }
                let rn = sec::inp_write(options, &rt, &mut rbuf).expect("rust write");
                assert!(n == rn && buf[..n] == rbuf[..rn], "writer text differs");
                // SAFETY: as above.
                unsafe {
                    assert_eq!(c::$conv(1, tables, null_mut()), 0);
                    assert_eq!(c::$conv(99, tables, null_mut()) & 255, 1);
                }
                sec::inp_convert_si(FlowUnits::Gpm, &mut rt).expect("rust convert");
                assert_eq!((js[0].elevation, js[1].demand, rs[0].head), (rt.junctions[0].elevation, rt.junctions[1].demand, rt.reservoirs[0].head));
                assert_eq!((ps[0].length, ps[0].diameter, ps[1].open), (rt.pipes[0].length, rt.pipes[0].diameter, 0));
                assert_eq!(ts[0].diameter, rt.tanks[0].diameter);
            }
        }
    };
}
#[rustfmt::skip]
agree!(x32_f64, f64, rm_fluidnetwork_inp_pattern_read, rm_fluidnetwork_inp_curve_read, rm_fluidnetwork_inp_pump_read, rm_fluidnetwork_inp_valve_read, rm_fluidnetwork_inp_times_read, rm_fluidnetwork_inp_length_factor, rm_fluidnetwork_inp_diameter_factor, rm_fluidnetwork_inp_convert_si, rm_fluidnetwork_inp_write, rm_fluidnetwork_inp_read);
#[rustfmt::skip]
agree!(x32_f32, f32, rm_fluidnetwork_inp_pattern_read_f32, rm_fluidnetwork_inp_curve_read_f32, rm_fluidnetwork_inp_pump_read_f32, rm_fluidnetwork_inp_valve_read_f32, rm_fluidnetwork_inp_times_read_f32, rm_fluidnetwork_inp_length_factor_f32, rm_fluidnetwork_inp_diameter_factor_f32, rm_fluidnetwork_inp_convert_si_f32, rm_fluidnetwork_inp_write_f32, rm_fluidnetwork_inp_read_f32);
