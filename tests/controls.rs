//! Simple controls and rule-based controls.
//!
//! Expected values come from the control semantics of the public-domain EPANET 2 Users Manual
//! (EPA/600/R-00/057) as remembered (`read: none`, no locator): a simple control sets a link
//! when a node value is above or below a limit or at a time; a rule applies its THEN actions
//! when its premises hold, else its ELSE actions; the higher priority wins a conflict.

use ricemath_fluid_network::{
    Cmp, Condition, ControlBuffers, Controls, Error, FixedHead, Join, Junction, LinkAction,
    LinkCommand, LinkState, Options, Pipe, Premise, Rule, SimpleControl, Trigger, controls_solve,
    work_len,
};

const J: [Junction<f64>; 1] = [Junction {
    elevation: 10.0,
    demand: 0.01,
}];
const F: [FixedHead<f64>; 1] = [FixedHead { head: 50.0 }];
const ON: LinkState<f64> = LinkState {
    open: true,
    setting: 1.0,
};

fn pipe() -> Pipe<f64> {
    Pipe {
        start: 1,
        end: 0,
        length: 100.0,
        diameter: 0.3,
        roughness: 100.0,
        minor_loss: 0.0,
        open: true,
    }
}

fn act(link: usize, command: LinkCommand<f64>) -> LinkAction<f64> {
    LinkAction { link, command }
}

fn when(join: Join, value: f64) -> Premise<f64> {
    Premise {
        join,
        condition: Condition::Time {
            cmp: Cmp::Above,
            value,
        },
    }
}

fn solve(limit: f64) -> (bool, [f64; 2]) {
    let simple = [SimpleControl {
        action: act(1, LinkCommand::Close),
        trigger: Trigger::Pressure {
            node: 0,
            cmp: Cmp::Above,
            value: limit,
        },
    }];
    let controls = Controls::new(&J, &F, 2, &simple, &[]).unwrap();
    let mut pipes = [pipe(), pipe()];
    let mut links = [ON; 2];
    let (mut work, mut heads, mut flows) = (vec![0.0; work_len(1, 2)], [0.0; 1], [0.0; 2]);
    let buffers = ControlBuffers {
        links: &mut links,
        work: &mut work,
        heads: &mut heads,
        flows: &mut flows,
    };
    controls_solve(
        &controls,
        &mut pipes,
        |_, q| Ok([q, 1.0]),
        &Options::standard(),
        buffers,
    )
    .unwrap();
    assert_eq!(pipes[1].open, links[1].open);
    (links[1].open, flows)
}

#[test]
fn pressure_above_limit_closes_link_and_stops_its_flow() {
    // Pressure head at N is about 40 m, above 20 m.
    let (open, flows) = solve(20.0);
    assert!(!open);
    assert!(flows[1].abs() <= 0.0);
    assert!((flows[0] - 0.01).abs() < 1e-9);
}

#[test]
fn pressure_below_limit_leaves_link_open() {
    let (open, flows) = solve(100.0);
    assert!(open);
    assert!((flows[1] - 0.005).abs() < 1e-9);
}

#[test]
fn later_control_wins_and_a_repeat_changes_nothing() {
    let simple = [
        SimpleControl {
            action: act(0, LinkCommand::Setting(2.0)),
            trigger: Trigger::Pressure {
                node: 0,
                cmp: Cmp::Above,
                value: 0.0,
            },
        },
        SimpleControl {
            action: act(0, LinkCommand::Setting(3.0)),
            trigger: Trigger::Pressure {
                node: 0,
                cmp: Cmp::Below,
                value: 100.0,
            },
        },
    ];
    let controls = Controls::new(&J, &F, 1, &simple, &[]).unwrap();
    let mut links = [ON];
    assert!(controls.apply_pressure(&[50.0], &mut links).unwrap());
    // Both hold: the later control wins, and a second pass changes nothing.
    assert!((links[0].setting - 3.0).abs() <= 0.0);
    assert!(!controls.apply_pressure(&[50.0], &mut links).unwrap());
}

#[test]
fn controls_that_keep_switching_return_no_convergence() {
    // Test law h = q: the head is 49.995 with two open pipes and 49.99 with one, so
    // each solve switches the second pipe again.
    let trigger = |cmp| Trigger::Head {
        node: 0,
        cmp,
        value: 49.992,
    };
    let simple = [
        SimpleControl {
            action: act(1, LinkCommand::Close),
            trigger: trigger(Cmp::Above),
        },
        SimpleControl {
            action: act(1, LinkCommand::Open),
            trigger: trigger(Cmp::Below),
        },
    ];
    let controls = Controls::new(&J, &F, 2, &simple, &[]).unwrap();
    let mut pipes = [pipe(), pipe()];
    let mut links = [ON; 2];
    let (mut work, mut heads, mut flows) = (vec![0.0; work_len(1, 2)], [0.0; 1], [0.0; 2]);
    let buffers = ControlBuffers {
        links: &mut links,
        work: &mut work,
        heads: &mut heads,
        flows: &mut flows,
    };
    let got = controls_solve(
        &controls,
        &mut pipes,
        |_, q| Ok([q, 1.0]),
        &Options::standard(),
        buffers,
    );
    assert!(matches!(got, Err(Error::NoConvergence { .. })));
}

#[test]
fn time_control_acts_at_its_step_and_not_before() {
    let simple = [
        SimpleControl {
            action: act(0, LinkCommand::Close),
            trigger: Trigger::AtTime(7200.0),
        },
        SimpleControl {
            action: act(0, LinkCommand::Setting(0.5)),
            trigger: Trigger::AtTime(7200.0),
        },
    ];
    let controls = Controls::new(&J, &F, 1, &simple, &[]).unwrap();
    let mut links = [ON];
    assert!(!controls.apply_time(None, 0.0, &mut links).unwrap());
    assert!(!controls.apply_time(Some(0.0), 3600.0, &mut links).unwrap());
    assert_eq!(links[0], ON);
    assert!(
        controls
            .apply_time(Some(3600.0), 7200.0, &mut links)
            .unwrap()
    );
    assert_eq!(
        links[0],
        LinkState {
            open: false,
            setting: 0.5
        }
    );
    // It fires once: a later step does not undo a later change.
    links[0] = ON;
    assert!(
        !controls
            .apply_time(Some(7200.0), 10800.0, &mut links)
            .unwrap()
    );
}

fn run(rules: &[Rule<'_, f64>], time: f64, links: [LinkState<f64>; 1]) -> LinkState<f64> {
    let controls = Controls::new(&J, &F, 1, &[], rules).unwrap();
    let mut next = [ON];
    controls
        .apply_rules(&[50.0], time, &links, &mut next)
        .unwrap();
    next[0]
}

fn rule<'a>(
    premises: &'a [Premise<f64>],
    then_actions: &'a [LinkAction<f64>],
    else_actions: &'a [LinkAction<f64>],
    priority: Option<u32>,
) -> Rule<'a, f64> {
    Rule {
        premises,
        then_actions,
        else_actions,
        priority,
    }
}

#[test]
fn higher_priority_rule_sets_the_link() {
    let p = [when(Join::And, 0.0)];
    let low = [act(0, LinkCommand::Setting(2.0))];
    let high = [act(0, LinkCommand::Setting(4.0))];
    for (a, b) in [(Some(1), Some(5)), (None, Some(0))] {
        let rules = [rule(&p, &low, &[], a), rule(&p, &high, &[], b)];
        assert!((run(&rules, 1.0, [ON]).setting - 4.0).abs() <= 0.0);
        let swapped = [rules[1], rules[0]];
        assert!((run(&swapped, 1.0, [ON]).setting - 4.0).abs() <= 0.0);
    }
    // Equal priority: the first rule wins.
    let rules = [rule(&p, &low, &[], Some(1)), rule(&p, &high, &[], Some(1))];
    assert!((run(&rules, 1.0, [ON]).setting - 2.0).abs() <= 0.0);
}

#[test]
fn else_action_applies_when_condition_is_false() {
    let p = [when(Join::And, 100.0)];
    let close = [act(0, LinkCommand::Close)];
    let set = [act(0, LinkCommand::Setting(0.25))];
    let rules = [rule(&p, &close, &set, None)];
    assert_eq!(
        run(&rules, 100.0, [ON]),
        LinkState {
            open: true,
            setting: 0.25
        }
    );
    assert_eq!(
        run(&rules, 101.0, [ON]),
        LinkState {
            open: false,
            setting: 1.0
        }
    );
}

#[test]
fn or_binds_tighter_than_and() {
    // (true OR false) AND false is false; true OR (false AND false) would be true.
    let p = [
        when(Join::And, 0.0),
        when(Join::Or, 100.0),
        when(Join::And, 100.0),
    ];
    let close = [act(0, LinkCommand::Close)];
    assert!(run(&[rule(&p, &close, &[], None)], 1.0, [ON]).open);
}

#[test]
fn status_setting_and_head_premises_read_the_old_state() {
    let p = [
        Premise {
            join: Join::And,
            condition: Condition::Status {
                link: 0,
                open: true,
            },
        },
        Premise {
            join: Join::And,
            condition: Condition::Setting {
                link: 0,
                cmp: Cmp::Below,
                value: 2.0,
            },
        },
        Premise {
            join: Join::And,
            condition: Condition::Head {
                node: 1,
                cmp: Cmp::Above,
                value: 49.0,
            },
        },
        Premise {
            join: Join::And,
            condition: Condition::Pressure {
                node: 0,
                cmp: Cmp::Below,
                value: 41.0,
            },
        },
    ];
    let close = [act(0, LinkCommand::Close)];
    let open = [act(0, LinkCommand::Open)];
    let rules = [rule(&p, &close, &open, None)];
    assert!(!run(&rules, 0.0, [ON]).open);
    assert!(
        run(
            &rules,
            0.0,
            [LinkState {
                open: false,
                setting: 1.0
            }]
        )
        .open
    );
}

#[test]
fn unknown_link_or_node_is_an_error() {
    let bad_link = [SimpleControl {
        action: act(3, LinkCommand::Open),
        trigger: Trigger::AtTime(0.0),
    }];
    let bad_node = [SimpleControl {
        action: act(0, LinkCommand::Open),
        trigger: Trigger::Pressure {
            node: 9,
            cmp: Cmp::Above,
            value: 1.0,
        },
    }];
    for simple in [bad_link, bad_node] {
        let got = Controls::new(&J, &F, 1, &simple, &[]);
        assert!(matches!(
            got,
            Err(Error::InvalidInput { name: "simple", .. })
        ));
    }
    let p = [when(Join::And, 0.0)];
    let bad = [act(1, LinkCommand::Open)];
    let ok = [act(0, LinkCommand::Open)];
    let node = [Premise {
        join: Join::And,
        condition: Condition::Head {
            node: 2,
            cmp: Cmp::Above,
            value: 0.0,
        },
    }];
    let fixed_pressure = [Premise {
        join: Join::And,
        condition: Condition::Pressure {
            node: 1,
            cmp: Cmp::Above,
            value: 0.0,
        },
    }];
    for r in [
        rule(&p, &bad, &[], None),
        rule(&p, &ok, &bad, None),
        rule(&node, &ok, &[], None),
        rule(&fixed_pressure, &ok, &[], None),
        rule(&[], &ok, &[], None),
    ] {
        let rules = [r];
        let got = Controls::new(&J, &F, 1, &[], &rules);
        assert!(matches!(
            got,
            Err(Error::InvalidInput { name: "rules", .. })
        ));
    }
}

#[test]
fn wrong_lengths_and_values_are_errors() {
    let controls = Controls::new(&J, &F, 1, &[], &[]).unwrap();
    let mut two = [ON; 2];
    let mut one = [ON];
    assert!(controls.apply_pressure(&[1.0], &mut two).is_err());
    assert!(controls.apply_pressure(&[], &mut one).is_err());
    assert!(controls.apply_time(None, f64::NAN, &mut one).is_err());
    assert!(controls.apply_rules(&[1.0], 0.0, &one, &mut two).is_err());
    let nan = [SimpleControl {
        action: act(0, LinkCommand::Setting(f64::NAN)),
        trigger: Trigger::AtTime(0.0),
    }];
    assert!(Controls::new(&J, &F, 1, &nan, &[]).is_err());
}
