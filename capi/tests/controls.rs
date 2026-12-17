//! Controls through the C exports: tagged numeric records agree with the Rust results.
use ricemath_fluid_network::{self as fluid, Float};
use ricemath_fluid_network_capi as capi;

const SIMPLE: [f64; 14] = [
    0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 30.0, 1.0, 2.0, 5.0, 2.0, 0.0, 0.0, 10.0,
];
const RULES: [f64; 13] = [
    1.0, 3.0, 1.0, 1.0, 0.0, 0.0, 3.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0,
];

macro_rules! controls_test {
    ($name:ident, $t:ty, $time:ident, $pressure:ident, $rules:ident) => {
        #[test]
        fn $name() {
            // Given records of two simple controls and one rule, when each method is called
            // through C, then the result and the link pairs equal the Rust call.
            type T = $t;
            let f = <T as Float>::from_f64;
            let conv = |v: &[f64]| v.iter().map(|x| f(*x)).collect::<Vec<T>>();
            let (elevations, fixed, simple, rules) =
                (conv(&[0.0]), conv(&[50.0]), conv(&SIMPLE), conv(&RULES));
            let fresh = || {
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
            };
            let pairs = |s: &[fluid::LinkState<T>]| {
                s.iter()
                    .flat_map(|l| [if l.open { T::ONE } else { T::ZERO }, l.setting])
                    .collect::<Vec<T>>()
            };
            let junctions = [fluid::Junction {
                elevation: T::ZERO,
                demand: T::ZERO,
            }];
            let heads_fixed = [fluid::FixedHead { head: f(50.0) }];
            let simple_rust = [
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
            let rule_rust = [fluid::Rule {
                premises: &premise,
                then_actions: &then,
                else_actions: &[],
                priority: Some(3),
            }];
            let controls =
                fluid::Controls::new(&junctions, &heads_fixed, 2, &simple_rust, &rule_rust)
                    .unwrap();
            let scratch = vec![0_u8; 4096];
            let slot = || capi::RmSlice {
                data: scratch.as_ptr().cast_mut(),
                len: scratch.len(),
            };
            let (mut out, mut detail) = (9_usize, capi::RmFluidnetworkErrorDetail::default());

            let mut expected = fresh();
            let changed = controls
                .apply_time(Some(f(5.0)), f(10.0), &mut expected)
                .unwrap();
            let mut links = pairs(&fresh());
            // SAFETY: every pointer is valid for its length; the buffers are disjoint.
            let code = unsafe {
                capi::$time(
                    elevations.as_ptr(),
                    1,
                    fixed.as_ptr(),
                    1,
                    simple.as_ptr(),
                    simple.len(),
                    rules.as_ptr(),
                    rules.len(),
                    f(5.0),
                    1,
                    f(10.0),
                    links.as_mut_ptr(),
                    2,
                    slot(),
                    &raw mut out,
                    &raw mut detail,
                )
            };
            assert_eq!((code, out == usize::from(changed)), (0, true));
            assert_eq!(links, pairs(&expected));

            let mut expected = fresh();
            let changed = controls.apply_pressure(&[f(40.0)], &mut expected).unwrap();
            let (mut links, heads) = (pairs(&fresh()), [f(40.0)]);
            // SAFETY: every pointer is valid for its length; the buffers are disjoint.
            let code = unsafe {
                capi::$pressure(
                    elevations.as_ptr(),
                    1,
                    fixed.as_ptr(),
                    1,
                    simple.as_ptr(),
                    simple.len(),
                    rules.as_ptr(),
                    rules.len(),
                    heads.as_ptr(),
                    1,
                    links.as_mut_ptr(),
                    2,
                    slot(),
                    &raw mut out,
                    &raw mut detail,
                )
            };
            assert_eq!((code, out == usize::from(changed)), (0, true));
            assert_eq!(links, pairs(&expected));

            let (current, mut next) = (fresh(), fresh());
            let changed = controls
                .apply_rules(&[f(40.0)], T::ZERO, &current, &mut next)
                .unwrap();
            let (cur, mut got) = (pairs(&current), pairs(&fresh()));
            // SAFETY: every pointer is valid for its length; the buffers are disjoint.
            let code = unsafe {
                capi::$rules(
                    elevations.as_ptr(),
                    1,
                    fixed.as_ptr(),
                    1,
                    simple.as_ptr(),
                    simple.len(),
                    rules.as_ptr(),
                    rules.len(),
                    heads.as_ptr(),
                    1,
                    T::ZERO,
                    cur.as_ptr(),
                    got.as_mut_ptr(),
                    2,
                    slot(),
                    &raw mut out,
                    &raw mut detail,
                )
            };
            assert_eq!((code, out == usize::from(changed)), (0, true));
            assert_eq!(got, pairs(&next));

            // Given a malformed record, when called, then an input error leaves the links unchanged.
            let bad = [9.0_f64; 7].map(f);
            let mut links = pairs(&fresh());
            // SAFETY: every pointer is valid for its length; the buffers are disjoint.
            let code = unsafe {
                capi::$pressure(
                    elevations.as_ptr(),
                    1,
                    fixed.as_ptr(),
                    1,
                    bad.as_ptr(),
                    bad.len(),
                    rules.as_ptr(),
                    0,
                    heads.as_ptr(),
                    1,
                    links.as_mut_ptr(),
                    2,
                    slot(),
                    &raw mut out,
                    &raw mut detail,
                )
            };
            assert_eq!(code & 255, 1);
            assert_eq!(links, pairs(&fresh()));
        }
    };
}

controls_test!(
    controls_f64_agree_with_rust,
    f64,
    rm_fluidnetwork_controls_apply_time,
    rm_fluidnetwork_controls_apply_pressure,
    rm_fluidnetwork_controls_apply_rules
);
controls_test!(
    controls_f32_agree_with_rust,
    f32,
    rm_fluidnetwork_controls_apply_time_f32,
    rm_fluidnetwork_controls_apply_pressure_f32,
    rm_fluidnetwork_controls_apply_rules_f32
);
