//! Fixed-seed laws for controls, gradient solves, sparse solves and tank events.
#![cfg(test)]

const MODULES: [&str; 4] = ["controls", "gga", "sparse", "tank_event"];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}

use ricemath_fluid_network::sparse::{PcgStop, sparse_pcg_solve};
use ricemath_fluid_network::tank::{curve_tank_step, tank_step};
use ricemath_fluid_network::tank_event::{
    curve_tank_event_time_lin, event_step, tank_event_time_lin,
};
use ricemath_fluid_network::{
    Cmp, Condition, Controls, FixedHead, Join, Junction, LinkAction, LinkCommand, LinkState,
    Network, Options, Pipe, Premise, Rule, SimpleControl, Tank, Trigger, gga_solve, work_len,
};

const CASES: usize = 2000;

/// Xorshift64, with a separate reproducible seed in each law.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }

    fn number(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * f64::from(self.next()) / 4_294_967_296.0
    }

    fn count(&mut self, low: u32, high: u32) -> usize {
        usize::try_from(low + self.next() % (high - low)).unwrap()
    }
}

fn close_control(node: usize, trigger: Trigger<f64>) -> SimpleControl<f64> {
    SimpleControl {
        action: LinkAction {
            link: node,
            command: LinkCommand::Close,
        },
        trigger,
    }
}

fn path_pipe(start: usize, end: usize, diameter: f64) -> Pipe<f64> {
    Pipe {
        start,
        end,
        length: 1.0,
        diameter,
        roughness: 1.0,
        minor_loss: 0.0,
        open: true,
    }
}

fn checked<T>(result: Result<T, ricemath_fluid_network::Error>, input: &str) -> T {
    result.unwrap_or_else(|error| panic!("{input}: {error:?}"))
}

// Tolerance source: docs/methods/controls.md defines commands as exact assignments
// and strict comparisons, so these identities require exact states, with no tolerance.
#[test]
fn controls_pressure_is_head_minus_elevation_and_is_idempotent() {
    let mut random = Random(101);
    for case in 0..CASES {
        let n = random.count(1, 9);
        let junctions: Vec<_> = (0..n)
            .map(|_| Junction {
                elevation: random.number(-50.0, 50.0),
                demand: 0.0,
            })
            .collect();
        let heads: Vec<_> = (0..n).map(|_| random.number(-100.0, 100.0)).collect();
        let limits: Vec<_> = heads
            .iter()
            .zip(&junctions)
            .enumerate()
            .map(|(i, (head, j))| {
                if case % 4 == 0 {
                    head - j.elevation
                } else {
                    random.number(-100.0, 100.0) + f64::from(u32::try_from(i).unwrap())
                }
            })
            .collect();
        let pressure: Vec<_> = limits
            .iter()
            .enumerate()
            .map(|(node, &value)| {
                close_control(
                    node,
                    Trigger::Pressure {
                        node,
                        cmp: Cmp::Above,
                        value,
                    },
                )
            })
            .collect();
        // Head controls at zero elevation compare the same pressure values,
        // without rounding a translated threshold at a strict boundary.
        let total: Vec<_> = limits
            .iter()
            .enumerate()
            .map(|(node, &value)| {
                close_control(
                    node,
                    Trigger::Head {
                        node,
                        cmp: Cmp::Above,
                        value,
                    },
                )
            })
            .collect();
        let pressures: Vec<_> = heads
            .iter()
            .zip(&junctions)
            .map(|(h, j)| h - j.elevation)
            .collect();
        let flat = vec![
            Junction {
                elevation: 0.0,
                demand: 0.0
            };
            n
        ];
        let context =
            format!("case={case}, junctions={junctions:?}, heads={heads:?}, limits={limits:?}");
        let a = checked(Controls::new(&junctions, &[], n, &pressure, &[]), &context);
        let b = checked(Controls::new(&flat, &[], n, &total, &[]), &context);
        let mut actual = vec![
            LinkState {
                open: true,
                setting: 1.0
            };
            n
        ];
        let mut expected = actual.clone();
        let changed = checked(a.apply_pressure(&heads, &mut actual), &context);
        assert_eq!(
            changed,
            checked(b.apply_pressure(&pressures, &mut expected), &context),
            "case={case}, junctions={junctions:?}, heads={heads:?}, limits={limits:?}"
        );
        assert_eq!(
            actual, expected,
            "case={case}, heads={heads:?}, limits={limits:?}"
        );
        for ((state, &p), &limit) in actual.iter().zip(&pressures).zip(&limits) {
            assert_eq!(state.open, p <= limit, "case={case}, p={p}, limit={limit}");
        }
        assert!(
            !checked(a.apply_pressure(&heads, &mut actual), &context),
            "case={case}, heads={heads:?}, limits={limits:?}"
        );
    }
}

// Tolerance source: docs/methods/controls.md#controlsapply_time uses exact interval
// membership and assignment. Splitting the interval must preserve the exact final state.
#[test]
fn controls_time_interval_partition_preserves_state() {
    let mut random = Random(103);
    for case in 0..CASES {
        let n = random.count(1, 9);
        let end = random.number(1.0, 10000.0);
        let middle = random.number(0.0, end);
        let controls: Vec<_> = (0..random.count(1, 17))
            .map(|i| SimpleControl {
                action: LinkAction {
                    link: random.count(0, u32::try_from(n).unwrap()),
                    command: LinkCommand::Setting(random.number(0.0, 10.0)),
                },
                // Include both interval endpoints and the partition boundary.
                trigger: Trigger::AtTime(match i % 4 {
                    0 => 0.0,
                    1 => middle,
                    2 => end,
                    _ => random.number(0.0, end),
                }),
            })
            .collect();
        // List order is time order for the partition identity when controls conflict.
        let mut controls = controls;
        controls.sort_by(|a, b| {
            let time = |c: &SimpleControl<f64>| match c.trigger {
                Trigger::AtTime(t) => t,
                _ => 0.0,
            };
            time(a).total_cmp(&time(b))
        });
        let context = format!("case={case}, end={end}, middle={middle}, controls={controls:?}");
        let c = checked(Controls::new(&[], &[], n, &controls, &[]), &context);
        let mut whole = vec![
            LinkState {
                open: true,
                setting: 0.0
            };
            n
        ];
        let mut split = whole.clone();
        checked(c.apply_time(None, end, &mut whole), &context);
        checked(c.apply_time(None, middle, &mut split), &context);
        checked(c.apply_time(Some(middle), end, &mut split), &context);
        assert_eq!(
            whole, split,
            "case={case}, end={end}, middle={middle}, controls={controls:?}"
        );
        assert!(
            !checked(c.apply_time(Some(end), end, &mut split), &context),
            "case={case}, end={end}, controls={controls:?}"
        );
    }
}

// Tolerance source: docs/methods/controls.md#controlsapply_rules defines a strict
// priority winner and copies settings exactly. Distinct priorities make order irrelevant.
#[test]
fn controls_distinct_priorities_are_invariant_under_rule_reversal() {
    let mut random = Random(107);
    for case in 0..CASES {
        let n = random.count(2, 9);
        let time = random.number(0.0, 1000.0);
        let premises = [Premise {
            join: Join::And,
            condition: Condition::Time {
                cmp: Cmp::Above,
                value: time - 1.0,
            },
        }];
        let actions: Vec<_> = (0..n)
            .map(|_| {
                [LinkAction {
                    link: 0,
                    command: LinkCommand::Setting(random.number(0.0, 10.0)),
                }]
            })
            .collect();
        let mut rules: Vec<_> = actions
            .iter()
            .enumerate()
            .map(|(i, action)| Rule {
                premises: &premises,
                then_actions: action,
                else_actions: &[],
                priority: Some(u32::try_from(i).unwrap()),
            })
            .collect();
        let old = [LinkState {
            open: true,
            setting: 0.0,
        }];
        let mut forward = old;
        let context = format!("case={case}, time={time}, actions={actions:?}");
        let controls = checked(Controls::new(&[], &[], 1, &[], &rules), &context);
        checked(
            controls.apply_rules(&[], time, &old, &mut forward),
            &context,
        );
        rules.reverse();
        let mut backward = old;
        let controls = checked(Controls::new(&[], &[], 1, &[], &rules), &context);
        checked(
            controls.apply_rules(&[], time, &old, &mut backward),
            &context,
        );
        assert_eq!(
            forward, backward,
            "case={case}, time={time}, actions={actions:?}"
        );
        let LinkCommand::Setting(winner) = actions.last().unwrap()[0].command else {
            panic!("case={case}, expected setting command: {actions:?}");
        };
        assert_eq!(
            forward[0].setting.to_bits(),
            winner.to_bits(),
            "case={case}, actions={actions:?}"
        );
    }
}

// Tolerance source: PLAN.md's network validation bound permits k up to 16384 times
// eps and output scale. docs/methods/gga.md gives continuity and energy; on a tree
// q is the downstream demand sum and a linear loss gives H_end = H_start - r*q.
#[test]
fn gga_tree_has_closed_form_flows_and_heads() {
    let mut random = Random(109);
    for case in 0..CASES {
        let n = random.count(1, 9);
        let junctions: Vec<_> = (0..n)
            .map(|_| Junction {
                elevation: random.number(-10.0, 10.0),
                demand: random.number(-0.5, 1.0),
            })
            .collect();
        let fixed = [FixedHead {
            head: random.number(-10.0, 10.0),
        }];
        let resistance: Vec<_> = (0..n).map(|_| random.number(0.5, 5.0)).collect();
        let pipes: Vec<_> = (0..n)
            .map(|i| {
                let upstream = if i == 0 { n } else { i - 1 };
                let (start, end) = if random.count(0, 2) == 0 {
                    (upstream, i)
                } else {
                    (i, upstream)
                };
                path_pipe(start, end, random.number(0.1, 1.0))
            })
            .collect();
        let net = Network {
            junctions: &junctions,
            fixed: &fixed,
            pipes: &pipes,
        };
        let mut work = vec![0.0; work_len(n, n)];
        let (mut heads, mut flows) = (vec![0.0; n], vec![0.0; n]);
        let context = format!(
            "case={case}, junctions={junctions:?}, fixed={fixed:?}, pipes={pipes:?}, r={resistance:?}"
        );
        let stats = gga_solve(
            &net,
            |k, q| Ok([resistance[k] * q, resistance[k]]),
            &Options::standard(),
            &mut work,
            &mut heads,
            &mut flows,
        )
        .unwrap_or_else(|error| panic!("{context}: {error:?}"));
        assert!(
            stats.change <= Options::<f64>::standard().tolerance,
            "{context}"
        );
        let mut head = fixed[0].head;
        let scale = 1.0
            + fixed[0].head.abs()
            + junctions.iter().map(|j| j.demand.abs()).sum::<f64>()
                * resistance.iter().sum::<f64>();
        let tolerance = 16384.0 * f64::EPSILON * scale;
        for i in 0..n {
            let downstream: f64 = junctions[i..].iter().map(|j| j.demand).sum();
            head -= resistance[i] * downstream;
            let flow = if pipes[i].end == i {
                downstream
            } else {
                -downstream
            };
            assert!(
                (heads[i] - head).abs() <= tolerance,
                "{context}, i={i}, H={}, expected={head}",
                heads[i]
            );
            assert!(
                (flows[i] - flow).abs() <= tolerance,
                "{context}, i={i}, q={}, expected={flow}",
                flows[i]
            );
        }
    }
}

// Tolerance source: src/sparse.rs PcgStop documents ||r|| <= tol*||b||.
// docs/methods/sparse.md defines A*x=b. Construct b from a known x and check
// that round trip plus the true residual. Strict diagonal dominance is >= 2,
// so the infinity norm of the error is <= ||r||_infinity/2. PLAN.md's minimum
// k=16 roundoff allowance covers forming each three-term row and its residual.
#[test]
fn sparse_matrix_product_round_trips_through_solve() {
    let mut random = Random(113);
    for case in 0..CASES {
        let n = random.count(1, 17);
        let edges: Vec<_> = (1..n).map(|_| random.number(-1.0, -0.1)).collect();
        let diagonal: Vec<_> = (0..n).map(|_| random.number(4.0, 6.0)).collect();
        let expected: Vec<_> = (0..n).map(|_| random.number(-2.0, 2.0)).collect();
        let (mut rp, mut col, mut val, mut b) = (vec![0], vec![], vec![], vec![]);
        for i in 0..n {
            let mut rhs = diagonal[i] * expected[i];
            if i > 0 {
                col.push(i - 1);
                val.push(edges[i - 1]);
                rhs += edges[i - 1] * expected[i - 1];
            }
            col.push(i);
            val.push(diagonal[i]);
            if i + 1 < n {
                col.push(i + 1);
                val.push(edges[i]);
                rhs += edges[i] * expected[i + 1];
            }
            b.push(rhs);
            rp.push(col.len());
        }
        let context =
            format!("case={case}, diagonal={diagonal:?}, edges={edges:?}, x={expected:?}, b={b:?}");
        let (mut actual, mut work) = (vec![0.0; n], vec![0.0; 4 * n]);
        let stop = PcgStop {
            tol: 1e-11,
            max_iter: 4 * n,
        };
        sparse_pcg_solve(&rp, &col, &val, &b, &mut actual, &mut work, stop)
            .unwrap_or_else(|error| panic!("{context}: {error:?}"));
        let norm_b = b.iter().map(|v| v * v).sum::<f64>().sqrt();
        let rounding = 16.0 * f64::EPSILON * norm_b;
        let bound = stop.tol * norm_b + rounding;
        let mut residual_squared = 0.0;
        for i in 0..n {
            let product: f64 = (rp[i]..rp[i + 1]).map(|k| val[k] * actual[col[k]]).sum();
            residual_squared += (product - b[i]).powi(2);
            assert!(
                (actual[i] - expected[i]).abs() <= bound / 2.0,
                "{context}, i={i}, got={}",
                actual[i]
            );
        }
        assert!(
            residual_squared.sqrt() <= bound,
            "{context}, residual={}, bound={bound}",
            residual_squared.sqrt()
        );
    }
}

// Tolerance source: docs/methods/tank_event.md derives t=volume_gap/q;
// docs/methods/tank.md defines the inverse step. Use PLAN.md's minimum k=16
// eps*scale allowance for the bounded products, differences and inverse step.
#[test]
fn tank_event_cylinder_time_round_trips_to_target() {
    let mut random = Random(127);
    for case in 0..CASES {
        let tank = Tank {
            elevation: random.number(-50.0, 50.0),
            init_level: 1.0,
            min_level: 0.0,
            max_level: 10.0,
            diameter: random.number(0.1, 10.0),
        };
        let (low, high) = (random.number(0.0, 4.0), random.number(6.0, 10.0));
        let (level, target, q) = if random.count(0, 2) == 0 {
            (low, high, random.number(0.01, 2.0))
        } else {
            (high, low, -random.number(0.01, 2.0))
        };
        let context = format!("case={case}, tank={tank:?}, level={level}, target={target}, q={q}");
        let event = checked(tank_event_time_lin(&tank, level, target, q), &context)
            .unwrap_or_else(|| panic!("{context}: missing event"));
        let dt = checked(event_step(event * 2.0, Some(event)), &context);
        let got = checked(tank_step(&tank, level, q, dt), &context);
        assert!(
            (got - target).abs() <= 16.0 * f64::EPSILON * tank.max_level,
            "{context}, got={got}"
        );
        assert_eq!(
            tank_event_time_lin(&tank, level, target, -q),
            Ok(None),
            "{context}"
        );
        assert_eq!(
            tank_event_time_lin(&tank, level, target, 0.0),
            Ok(None),
            "{context}"
        );
        assert_eq!(
            event_step(event / 2.0, Some(event)),
            Ok(event / 2.0),
            "{context}"
        );
        assert_eq!(event_step(event, None), Ok(event), "{context}");
    }
}

// Tolerance source: docs/methods/tank_event.md#curve_tank_event_time_lin uses
// the volume gap and docs/methods/tank.md specifies piecewise linear inversion.
// PLAN.md's minimum k=16 eps*scale bound covers interpolation and the inverse step.
#[test]
fn tank_event_curve_time_round_trips_across_segments() {
    let mut random = Random(131);
    for case in 0..CASES {
        let n = random.count(2, 10);
        let mut curve = vec![[0.0, 0.0]];
        let (mut level, mut volume) = (0.0, 0.0);
        for _ in 1..n {
            level += random.number(1.0, 2.0);
            volume += random.number(1.0, 4.0);
            curve.push([level, volume]);
        }
        let low = if case % 4 == 0 {
            0.0
        } else {
            random.number(0.0, level / 4.0)
        };
        let high = if case % 4 == 0 {
            level
        } else {
            random.number(3.0 * level / 4.0, level)
        };
        let q = random.number(0.01, 2.0);
        let (start, target, inflow) = if random.count(0, 2) == 0 {
            (low, high, q)
        } else {
            (high, low, -q)
        };
        let context =
            format!("case={case}, curve={curve:?}, start={start}, target={target}, q={inflow}");
        let event = checked(
            curve_tank_event_time_lin(&curve, start, target, inflow),
            &context,
        )
        .unwrap_or_else(|| panic!("{context}: missing event"));
        let dt = checked(event_step(event * 2.0, Some(event)), &context);
        let got = checked(curve_tank_step(&curve, start, inflow, dt), &context);
        assert!(
            (got - target).abs() <= 16.0 * f64::EPSILON * level,
            "{context}, got={got}"
        );
        assert_eq!(
            curve_tank_event_time_lin(&curve, start, target, -inflow),
            Ok(None),
            "{context}"
        );
        assert_eq!(
            curve_tank_event_time_lin(&curve, start, target, 0.0),
            Ok(None),
            "{context}"
        );
        assert_eq!(
            curve_tank_event_time_lin(&curve, start, start, inflow),
            Ok(Some(0.0)),
            "{context}"
        );
    }
}
