//! Controls through the C exports: tagged numeric records agree with the Rust results.
use ricemath_fluid_network::{self as fluid, Float};
use ricemath_fluid_network_capi as capi;

const SIMPLE: [f64; 14] = [
    0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 30.0, 1.0, 2.0, 5.0, 2.0, 0.0, 0.0, 10.0,
];
const RULES: [f64; 13] = [
    1.0, 3.0, 1.0, 1.0, 0.0, 0.0, 3.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0,
];

/// The records of the C call, as numbers of the tested type.
struct Records<T> {
    elevations: Vec<T>,
    fixed: Vec<T>,
    simple: Vec<T>,
    rules: Vec<T>,
}

fn records<T: Float>() -> Records<T> {
    let conv = |v: &[f64]| v.iter().map(|x| T::from_f64(*x)).collect::<Vec<T>>();
    Records {
        elevations: conv(&[0.0]),
        fixed: conv(&[50.0]),
        simple: conv(&SIMPLE),
        rules: conv(&RULES),
    }
}

fn fresh<T: Float>() -> [fluid::LinkState<T>; 2] {
    [
        fluid::LinkState {
            open: true,
            setting: T::ONE,
        },
        fluid::LinkState {
            open: true,
            setting: T::TWO,
        },
    ]
}

fn pairs<T: Float>(s: &[fluid::LinkState<T>]) -> Vec<T> {
    s.iter()
        .flat_map(|l| [if l.open { T::ONE } else { T::ZERO }, l.setting])
        .collect()
}

/// Calls `check` with the Rust `Controls` that the records of [`records`] describe.
fn with_controls<T: Float, R>(
    check: impl FnOnce(&fluid::Controls<'_, T>) -> Result<R, fluid::Error>,
) -> Result<R, fluid::Error> {
    let f = T::from_f64;
    let junctions = [fluid::Junction {
        elevation: T::ZERO,
        demand: T::ZERO,
    }];
    let heads_fixed = [fluid::FixedHead { head: f(50.0) }];
    let simple = [
        fluid::SimpleControl {
            action: fluid::LinkAction {
                link: 0,
                command: fluid::LinkCommand::Close,
            },
            trigger: fluid::Trigger::Pressure {
                node: 0,
                cmp: fluid::Cmp::Above,
                value: f(30.0),
            },
        },
        fluid::SimpleControl {
            action: fluid::LinkAction {
                link: 1,
                command: fluid::LinkCommand::Setting(f(5.0)),
            },
            trigger: fluid::Trigger::AtTime(f(10.0)),
        },
    ];
    let premise = [fluid::Premise {
        join: fluid::Join::And,
        condition: fluid::Condition::Status {
            link: 0,
            open: true,
        },
    }];
    let then = [fluid::LinkAction {
        link: 1,
        command: fluid::LinkCommand::Close,
    }];
    let rule = [fluid::Rule {
        premises: &premise,
        then_actions: &then,
        else_actions: &[],
        priority: Some(3),
    }];
    let controls = fluid::Controls::new(&junctions, &heads_fixed, 2, &simple, &rule)?;
    check(&controls)
}

fn slot(scratch: &[u8]) -> capi::RmSlice<u8> {
    capi::RmSlice {
        data: scratch.as_ptr().cast_mut(),
        len: scratch.len(),
    }
}

macro_rules! controls_tests {
    ($module:ident, $t:ty, $time:ident, $pressure:ident, $rules:ident) => {
        mod $module {
            use super::*;
            type T = $t;

            #[test]
            fn apply_time_agrees_with_rust() {
                // Given records of two simple controls and one rule, when apply_time is called
                // through C, then the result and the link pairs equal the Rust call.
                let f = <T as Float>::from_f64;
                let r = records::<T>();
                let mut expected = fresh::<T>();
                let changed =
                    with_controls(|c| c.apply_time(Some(f(5.0)), f(10.0), &mut expected)).unwrap();
                let scratch = vec![0_u8; 4096];
                let (mut out, mut detail) = (9_usize, capi::RmFluidnetworkErrorDetail::default());
                let mut links = pairs(&fresh::<T>());
                // SAFETY: every pointer is valid for its length; the buffers are disjoint.
                let code = unsafe {
                    capi::$time(
                        r.elevations.as_ptr(),
                        1,
                        r.fixed.as_ptr(),
                        1,
                        r.simple.as_ptr(),
                        r.simple.len(),
                        r.rules.as_ptr(),
                        r.rules.len(),
                        f(5.0),
                        1,
                        f(10.0),
                        links.as_mut_ptr(),
                        2,
                        slot(&scratch),
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!((code, out == usize::from(changed)), (0, true));
                assert_eq!(links, pairs(&expected));
            }

            #[test]
            fn apply_pressure_agrees_with_rust() {
                // Given the same records, when apply_pressure is called through C, then the
                // result and the link pairs equal the Rust call.
                let f = <T as Float>::from_f64;
                let r = records::<T>();
                let mut expected = fresh::<T>();
                let changed =
                    with_controls(|c| c.apply_pressure(&[f(40.0)], &mut expected)).unwrap();
                let scratch = vec![0_u8; 4096];
                let (mut out, mut detail) = (9_usize, capi::RmFluidnetworkErrorDetail::default());
                let (mut links, heads) = (pairs(&fresh::<T>()), [f(40.0)]);
                // SAFETY: every pointer is valid for its length; the buffers are disjoint.
                let code = unsafe {
                    capi::$pressure(
                        r.elevations.as_ptr(),
                        1,
                        r.fixed.as_ptr(),
                        1,
                        r.simple.as_ptr(),
                        r.simple.len(),
                        r.rules.as_ptr(),
                        r.rules.len(),
                        heads.as_ptr(),
                        1,
                        links.as_mut_ptr(),
                        2,
                        slot(&scratch),
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!((code, out == usize::from(changed)), (0, true));
                assert_eq!(links, pairs(&expected));
            }

            #[test]
            fn apply_rules_agrees_with_rust() {
                // Given the same records, when apply_rules is called through C, then the
                // result and the next pairs equal the Rust call.
                let f = <T as Float>::from_f64;
                let r = records::<T>();
                let (current, mut next) = (fresh::<T>(), fresh::<T>());
                let changed =
                    with_controls(|c| c.apply_rules(&[f(40.0)], T::ZERO, &current, &mut next))
                        .unwrap();
                let scratch = vec![0_u8; 4096];
                let (mut out, mut detail) = (9_usize, capi::RmFluidnetworkErrorDetail::default());
                let (cur, mut got, heads) = (pairs(&current), pairs(&fresh::<T>()), [f(40.0)]);
                // SAFETY: every pointer is valid for its length; the buffers are disjoint.
                let code = unsafe {
                    capi::$rules(
                        r.elevations.as_ptr(),
                        1,
                        r.fixed.as_ptr(),
                        1,
                        r.simple.as_ptr(),
                        r.simple.len(),
                        r.rules.as_ptr(),
                        r.rules.len(),
                        heads.as_ptr(),
                        1,
                        T::ZERO,
                        cur.as_ptr(),
                        got.as_mut_ptr(),
                        2,
                        slot(&scratch),
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!((code, out == usize::from(changed)), (0, true));
                assert_eq!(got, pairs(&next));
            }

            #[test]
            fn malformed_record_leaves_links_unchanged() {
                // Given a malformed record, when called, then an input error leaves the links
                // unchanged.
                let f = <T as Float>::from_f64;
                let r = records::<T>();
                let scratch = vec![0_u8; 4096];
                let (mut out, mut detail) = (9_usize, capi::RmFluidnetworkErrorDetail::default());
                let (bad, heads) = ([9.0_f64; 7].map(f), [f(40.0)]);
                let mut links = pairs(&fresh::<T>());
                // SAFETY: every pointer is valid for its length; the buffers are disjoint.
                let code = unsafe {
                    capi::$pressure(
                        r.elevations.as_ptr(),
                        1,
                        r.fixed.as_ptr(),
                        1,
                        bad.as_ptr(),
                        bad.len(),
                        r.rules.as_ptr(),
                        0,
                        heads.as_ptr(),
                        1,
                        links.as_mut_ptr(),
                        2,
                        slot(&scratch),
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code & 255, 1);
                assert_eq!(links, pairs(&fresh::<T>()));
            }
        }
    };
}

controls_tests!(
    controls_f64,
    f64,
    rm_fluidnetwork_controls_apply_time,
    rm_fluidnetwork_controls_apply_pressure,
    rm_fluidnetwork_controls_apply_rules
);
controls_tests!(
    controls_f32,
    f32,
    rm_fluidnetwork_controls_apply_time_f32,
    rm_fluidnetwork_controls_apply_pressure_f32,
    rm_fluidnetwork_controls_apply_rules_f32
);
