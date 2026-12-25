//! Simple controls and rule-based controls that change the status and the setting of links.
//!
//! A link is a number into the caller's [`LinkState`] slice. In [`Controls::solve`] link `k`
//! is pipe `k` for `k < pipes.len()`; later numbers are free for caller-held pumps and
//! valves (a pump speed for [`pump_gain`](crate::pump_gain), a loss coefficient for
//! [`minor_loss`](crate::minor_loss)). Node numbers are those of [`crate::model`].
//!
//! Source: the control semantics of L. A. Rossman, EPANET 2 Users Manual,
//! EPA/600/R-00/057, written from memory (`read: none`, no locator). Rules of this crate:
//! "above" and "below" are strict; `OR` binds tighter than `AND`; a priority is higher
//! than no priority; on equal priority the first rule wins; in one list the later of two
//! controls or actions on the same link wins. No allocation.
//!
//! Pressures are pressure heads (m): head minus elevation, for junctions only. Heads are
//! in m, times in s, settings have the unit of the caller.

use crate::error::{Error, check_finite, check_non_negative, invalid};
use crate::float::Float;
use crate::gga::gga_solve;
use crate::model::{FixedHead, Junction, Network, Options, Pipe, Stats};

/// The comparison of a value with a limit; both are strict.
///
/// ```
/// use ricemath_fluid_network::Cmp;
/// assert_ne!(Cmp::Above, Cmp::Below);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmp {
    /// The value is greater than the limit.
    Above,
    /// The value is less than the limit.
    Below,
}

impl Cmp {
    fn holds<T: Float>(self, value: T, limit: T) -> bool {
        match self {
            Self::Above => value > limit,
            Self::Below => value < limit,
        }
    }
}

/// The state of a link: open or closed, and a setting (finite, not less than 0; unit of
/// the caller).
///
/// ```
/// use ricemath_fluid_network::LinkState;
/// let link = LinkState { open: true, setting: 1.0_f64 };
/// assert!(link.open);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkState<T> {
    /// The status: `true` is open.
    pub open: bool,
    /// The setting (pump speed, valve loss coefficient or other).
    pub setting: T,
}

/// What a control does to a link.
///
/// ```
/// use ricemath_fluid_network::LinkCommand;
/// let half_speed = LinkCommand::Setting(0.5_f64);
/// assert_ne!(half_speed, LinkCommand::Close);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LinkCommand<T> {
    /// Open the link; the setting stays.
    Open,
    /// Close the link; the setting stays.
    Close,
    /// Set the setting (finite, not less than 0); the status stays.
    Setting(T),
}

/// A command for one link.
///
/// ```
/// use ricemath_fluid_network::{LinkAction, LinkCommand};
/// let action = LinkAction::<f64> { link: 0, command: LinkCommand::Close };
/// assert_eq!(action.link, 0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkAction<T> {
    /// The link number, less than the link count of [`Controls::new`].
    pub link: usize,
    /// The command.
    pub command: LinkCommand<T>,
}

impl<T: Float> LinkAction<T> {
    fn apply(&self, state: &mut LinkState<T>) {
        match self.command {
            LinkCommand::Open => state.open = true,
            LinkCommand::Close => state.open = false,
            LinkCommand::Setting(value) => state.setting = value,
        }
    }

    /// Whether both act on the same property of the same link.
    fn competes(&self, other: &Self) -> bool {
        let setting = |c| matches!(c, LinkCommand::Setting(_));
        self.link == other.link && setting(self.command) == setting(other.command)
    }
}

/// The trigger of a simple control.
///
/// ```
/// use ricemath_fluid_network::{Cmp, Trigger};
/// let high = Trigger::Pressure { node: 0, cmp: Cmp::Above, value: 30.0_f64 };
/// assert_ne!(high, Trigger::AtTime(3600.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trigger<T> {
    /// The pressure head of a junction is above or below a limit (m, finite).
    Pressure {
        /// The junction number.
        node: usize,
        /// The comparison.
        cmp: Cmp,
        /// The limit (m).
        value: T,
    },
    /// The total head of any node is above or below a limit (m, finite), for a tank level.
    Head {
        /// The node number.
        node: usize,
        /// The comparison.
        cmp: Cmp,
        /// The limit (m).
        value: T,
    },
    /// The simulation time reaches this value (s, finite, not less than 0).
    AtTime(T),
}

/// A simple control: one action with one trigger.
///
/// ```
/// use ricemath_fluid_network::{LinkAction, LinkCommand, SimpleControl, Trigger};
/// let action = LinkAction { link: 0, command: LinkCommand::Close };
/// let control = SimpleControl { action, trigger: Trigger::AtTime(3600.0_f64) };
/// assert_eq!(control.action.link, 0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimpleControl<T> {
    /// What it does.
    pub action: LinkAction<T>,
    /// When it does it.
    pub trigger: Trigger<T>,
}

/// The condition of a rule premise. Limits must be finite.
///
/// ```
/// use ricemath_fluid_network::Condition;
/// let closed = Condition::<f64>::Status { link: 0, open: false };
/// assert_ne!(closed, Condition::Status { link: 0, open: true });
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Condition<T> {
    /// The pressure head (m) of a junction.
    Pressure {
        /// The junction number.
        node: usize,
        /// The comparison.
        cmp: Cmp,
        /// The limit (m).
        value: T,
    },
    /// The total head (m) of any node.
    Head {
        /// The node number.
        node: usize,
        /// The comparison.
        cmp: Cmp,
        /// The limit (m).
        value: T,
    },
    /// The simulation time (s).
    Time {
        /// The comparison.
        cmp: Cmp,
        /// The limit (s).
        value: T,
    },
    /// The status of a link.
    Status {
        /// The link number.
        link: usize,
        /// The status that makes the condition true.
        open: bool,
    },
    /// The setting of a link.
    Setting {
        /// The link number.
        link: usize,
        /// The comparison.
        cmp: Cmp,
        /// The limit (unit of the setting).
        value: T,
    },
}

/// How a premise joins the premises before it. `OR` binds tighter than `AND`.
///
/// ```
/// use ricemath_fluid_network::Join;
/// assert_ne!(Join::And, Join::Or);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    /// Logical and.
    And,
    /// Logical or.
    Or,
}

/// One premise of a rule. The `join` of the first premise has no effect.
///
/// ```
/// use ricemath_fluid_network::{Cmp, Condition, Join, Premise};
/// let condition = Condition::Time { cmp: Cmp::Above, value: 60.0_f64 };
/// let premise = Premise { join: Join::And, condition };
/// assert_eq!(premise.join, Join::And);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Premise<T> {
    /// The join with the premises before.
    pub join: Join,
    /// The condition.
    pub condition: Condition<T>,
}

/// A rule: IF premises THEN actions ELSE actions, with a priority.
///
/// ```
/// use ricemath_fluid_network::Rule;
/// let rule = Rule::<f64> {
///     premises: &[], then_actions: &[], else_actions: &[], priority: Some(2),
/// };
/// assert!(rule.priority > None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule<'a, T> {
    /// The premises, at least one.
    pub premises: &'a [Premise<T>],
    /// The actions when the premises hold.
    pub then_actions: &'a [LinkAction<T>],
    /// The actions when the premises do not hold; may be empty.
    pub else_actions: &'a [LinkAction<T>],
    /// A greater value wins a conflict; `None` is lowest.
    pub priority: Option<u32>,
}

/// A checked set of simple controls and rules.
///
/// ```
/// use ricemath_fluid_network::Controls;
/// let controls = Controls::<f64>::new(&[], &[], 0, &[], &[]);
/// assert!(controls.is_ok());
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Controls<'a, T> {
    junctions: &'a [Junction<T>],
    fixed: &'a [FixedHead<T>],
    links: usize,
    simple: &'a [SimpleControl<T>],
    rules: &'a [Rule<'a, T>],
}

impl<'a, T: Float> Controls<'a, T> {
    /// Checks and holds controls for a network with `links` links. Elevations and fixed
    /// heads are in m and finite.
    ///
    /// # Usage
    ///
    /// Build once, then call [`apply_time`](Self::apply_time),
    /// [`apply_pressure`](Self::apply_pressure) and [`apply_rules`](Self::apply_rules), or
    /// [`Controls::solve`].
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with the name `simple` or `rules` for a link or node that
    /// does not exist, a pressure on a fixed-head node, a value outside its range, or a
    /// rule without premises.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::{Controls, LinkAction, LinkCommand, SimpleControl, Trigger};
    /// let action = LinkAction { link: 4, command: LinkCommand::Open };
    /// let simple = [SimpleControl { action, trigger: Trigger::AtTime(0.0_f64) }];
    /// assert!(Controls::new(&[], &[], 1, &simple, &[]).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`solve`](Self::solve): the related call.
    /// # References
    /// - No outside source: the method is defined or derived in the method section.
    /// - Method: docs/methods/controls.md#controlsnew
    /// - Gap: no source was read and no derivation is written.
    pub fn new(
        junctions: &'a [Junction<T>],
        fixed: &'a [FixedHead<T>],
        links: usize,
        simple: &'a [SimpleControl<T>],
        rules: &'a [Rule<'a, T>],
    ) -> Result<Self, Error> {
        let set = Self {
            junctions,
            fixed,
            links,
            simple,
            rules,
        };
        for control in simple {
            set.check_action("simple", &control.action)?;
            match control.trigger {
                Trigger::Pressure { node, value, .. } => {
                    Self::check_node("simple", node, junctions.len(), value)?;
                }
                Trigger::Head { node, value, .. } => {
                    Self::check_node("simple", node, junctions.len() + fixed.len(), value)?;
                }
                Trigger::AtTime(time) => check_non_negative("simple", time)?,
            }
        }
        for rule in rules {
            if rule.premises.is_empty() {
                return Err(invalid("rules", "a rule needs a premise"));
            }
            for premise in rule.premises {
                set.check_condition(premise.condition)?;
            }
            for action in rule.then_actions.iter().chain(rule.else_actions) {
                set.check_action("rules", action)?;
            }
        }
        Ok(set)
    }

    fn check_link(&self, name: &'static str, link: usize) -> Result<(), Error> {
        if link < self.links {
            Ok(())
        } else {
            Err(invalid(name, "link does not exist"))
        }
    }

    fn check_node(name: &'static str, node: usize, nodes: usize, v: T) -> Result<(), Error> {
        if node >= nodes {
            return Err(invalid(name, "node does not exist, or has no pressure"));
        }
        check_finite(name, v)
    }

    fn check_action(&self, name: &'static str, action: &LinkAction<T>) -> Result<(), Error> {
        self.check_link(name, action.link)?;
        match action.command {
            LinkCommand::Setting(value) => check_non_negative(name, value),
            LinkCommand::Open | LinkCommand::Close => Ok(()),
        }
    }

    fn check_condition(&self, condition: Condition<T>) -> Result<(), Error> {
        let nj = self.junctions.len();
        match condition {
            Condition::Pressure { node, value, .. } => Self::check_node("rules", node, nj, value),
            Condition::Head { node, value, .. } => {
                Self::check_node("rules", node, nj + self.fixed.len(), value)
            }
            Condition::Time { value, .. } => check_finite("rules", value),
            Condition::Status { link, .. } => self.check_link("rules", link),
            Condition::Setting { link, value, .. } => {
                self.check_link("rules", link)?;
                check_finite("rules", value)
            }
        }
    }

    fn check_heads(&self, heads: &[T]) -> Result<(), Error> {
        if heads.len() != self.junctions.len() {
            return Err(invalid("heads", "one head per junction is needed"));
        }
        heads.iter().try_for_each(|&h| check_finite("heads", h))
    }

    fn check_links(&self, name: &'static str, len: usize) -> Result<(), Error> {
        if len == self.links {
            Ok(())
        } else {
            Err(invalid(name, "one state per link is needed"))
        }
    }

    fn total_head(&self, heads: &[T], node: usize) -> Option<T> {
        heads.get(node).copied().or_else(|| {
            let f = node.checked_sub(heads.len())?;
            self.fixed.get(f).map(|f| f.head)
        })
    }

    fn pressure_holds(&self, heads: &[T], node: usize, cmp: Cmp, limit: T) -> bool {
        match (heads.get(node), self.junctions.get(node)) {
            (Some(&h), Some(j)) => cmp.holds(h - j.elevation, limit),
            _ => false,
        }
    }

    /// Runs the simple controls that `active` selects, in list order; `true` on a change.
    fn run_simple(&self, links: &mut [LinkState<T>], active: impl Fn(Trigger<T>) -> bool) -> bool {
        let mut changed = false;
        for (k, state) in links.iter_mut().enumerate() {
            let mut next = *state;
            for control in self.simple {
                if control.action.link == k && active(control.trigger) {
                    control.action.apply(&mut next);
                }
            }
            changed |= next != *state;
            *state = next;
        }
        changed
    }

    /// Applies the time controls of the step at `time` (s): each with a time `t` such that
    /// `previous < t <= time`, or `t <= time` for the first step (`previous` is `None`).
    /// Returns whether a link changed.
    ///
    /// # Usage
    ///
    /// Call before the solve of each step. A step longer than the distance to `t` acts at
    /// its end; end a step at `t` to act exactly then. Both times are finite.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `previous`, `time` or a wrong `links` length.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::Controls;
    /// let controls = Controls::<f64>::new(&[], &[], 0, &[], &[]).unwrap();
    /// assert_eq!(controls.apply_time(None, 0.0, &mut []), Ok(false));
    /// ```
    ///
    /// # See also
    ///
    /// - [`apply_pressure`](Self::apply_pressure): the related call.
    /// # References
    /// - No outside source: the method is defined or derived in the method section.
    /// - Method: docs/methods/controls.md#controlsapply_time
    /// - Gap: no source was read and no derivation is written.
    pub fn apply_time(
        &self,
        previous: Option<T>,
        time: T,
        links: &mut [LinkState<T>],
    ) -> Result<bool, Error> {
        if let Some(p) = previous {
            check_finite("previous", p)?;
        }
        check_finite("time", time)?;
        self.check_links("links", links.len())?;
        Ok(self.run_simple(links, |trigger| match trigger {
            Trigger::AtTime(t) => t <= time && previous.is_none_or(|p| p < t),
            Trigger::Pressure { .. } | Trigger::Head { .. } => false,
        }))
    }

    /// Applies the node controls (pressure and head) for the junction heads `heads` (m).
    /// Returns whether a link changed.
    ///
    /// # Usage
    ///
    /// Call after a solve; solve again while it returns `true`, as [`Controls::solve`] does.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `heads` (length, finite) or `links` (length).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::Controls;
    /// let controls = Controls::<f64>::new(&[], &[], 0, &[], &[]).unwrap();
    /// assert_eq!(controls.apply_pressure(&[], &mut []), Ok(false));
    /// ```
    ///
    /// # See also
    ///
    /// - [`apply_time`](Self::apply_time): the related call.
    /// # References
    /// - No outside source: the method is defined or derived in the method section.
    /// - Method: docs/methods/controls.md#controlsapply_pressure
    /// - Gap: no source was read and no derivation is written.
    pub fn apply_pressure(&self, heads: &[T], links: &mut [LinkState<T>]) -> Result<bool, Error> {
        self.check_heads(heads)?;
        self.check_links("links", links.len())?;
        Ok(self.run_simple(links, |trigger| match trigger {
            Trigger::Pressure { node, cmp, value } => self.pressure_holds(heads, node, cmp, value),
            Trigger::Head { node, cmp, value } => self
                .total_head(heads, node)
                .is_some_and(|h| cmp.holds(h, value)),
            Trigger::AtTime(_) => false,
        }))
    }

    fn holds(&self, condition: Condition<T>, heads: &[T], time: T, links: &[LinkState<T>]) -> bool {
        match condition {
            Condition::Pressure { node, cmp, value } => {
                self.pressure_holds(heads, node, cmp, value)
            }
            Condition::Head { node, cmp, value } => self
                .total_head(heads, node)
                .is_some_and(|h| cmp.holds(h, value)),
            Condition::Time { cmp, value } => cmp.holds(time, value),
            Condition::Status { link, open } => links.get(link).is_some_and(|l| l.open == open),
            Condition::Setting { link, cmp, value } => {
                links.get(link).is_some_and(|l| cmp.holds(l.setting, value))
            }
        }
    }

    /// The THEN or ELSE actions of a rule.
    fn chosen(
        &self,
        rule: &Rule<'a, T>,
        heads: &[T],
        time: T,
        links: &[LinkState<T>],
    ) -> &'a [LinkAction<T>] {
        let (mut all, mut group) = (true, false);
        for (i, premise) in rule.premises.iter().enumerate() {
            let value = self.holds(premise.condition, heads, time, links);
            if i == 0 {
                group = value;
            } else if premise.join == Join::Or {
                group |= value;
            } else {
                all &= group;
                group = value;
            }
        }
        if all && group {
            rule.then_actions
        } else {
            rule.else_actions
        }
    }

    /// Evaluates all rules on the states `links`, the junction heads `heads` (m) and the
    /// time `time` (s), and writes the new states to `next`. Returns whether a link
    /// changed.
    ///
    /// # Usage
    ///
    /// Call once per rule time step. Every premise reads `links`, never `next`. The status
    /// and the setting of a link are resolved apart, each by the highest priority.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `heads`, `time`, `links` or `next`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::Controls;
    /// let controls = Controls::<f64>::new(&[], &[], 0, &[], &[]).unwrap();
    /// assert_eq!(controls.apply_rules(&[], 0.0, &[], &mut []), Ok(false));
    /// ```
    ///
    /// # See also
    ///
    /// - [`apply_time`](Self::apply_time): the related call.
    /// # References
    /// - No outside source: the method is defined or derived in the method section.
    /// - Method: docs/methods/controls.md#controlsapply_rules
    /// - Gap: no source was read and no derivation is written.
    pub fn apply_rules(
        &self,
        heads: &[T],
        time: T,
        links: &[LinkState<T>],
        next: &mut [LinkState<T>],
    ) -> Result<bool, Error> {
        self.check_heads(heads)?;
        check_finite("time", time)?;
        self.check_links("links", links.len())?;
        self.check_links("next", next.len())?;
        next.copy_from_slice(links);
        for (i, rule) in self.rules.iter().enumerate() {
            for action in self.chosen(rule, heads, time, links) {
                let beaten = self.rules.iter().enumerate().any(|(j, other)| {
                    let higher = other.priority > rule.priority
                        || (other.priority == rule.priority && j < i);
                    higher
                        && self
                            .chosen(other, heads, time, links)
                            .iter()
                            .any(|a| a.competes(action))
                });
                if let (false, Some(state)) = (beaten, next.get_mut(action.link)) {
                    action.apply(state);
                }
            }
        }
        Ok(*next != *links)
    }

    /// Solves the network, applies the node controls and solves again until no link changes.
    ///
    /// Sets `pipes[k].open` from link `k` before each solve. Settings are not written to the
    /// pipes: the caller's `loss` closure and data use them. Units as in [`gga_solve`].
    ///
    /// # Usage
    ///
    /// Call [`Controls::apply_time`] and [`Controls::apply_rules`] between time steps, then this
    /// for the step. There are at most `options.max_iterations` solves.
    ///
    /// # Errors
    ///
    /// The errors of [`gga_solve`] and [`Controls::apply_pressure`]; `InvalidInput` for fewer
    /// links than pipes; [`Error::NoConvergence`] when the controls keep changing a link.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::{ControlBuffers, Controls, FixedHead, Junction};
    /// use ricemath_fluid_network::{LinkState, Options, Pipe};
    /// let j = [Junction { elevation: 0.0, demand: 0.125_f64 }];
    /// let f = [FixedHead { head: 1.0 }];
    /// let mut p = [Pipe { start: 1, end: 0, length: 1.0, diameter: 1.0,
    ///     roughness: 1.0, minor_loss: 0.0, open: true }];
    /// let controls = Controls::new(&j, &f, 1, &[], &[]).unwrap();
    /// let mut links = [LinkState { open: true, setting: 1.0 }];
    /// let (mut work, mut heads, mut flows) = ([0.0; 4], [0.0], [0.0]);
    /// let buffers = ControlBuffers {
    ///     links: &mut links, work: &mut work, heads: &mut heads, flows: &mut flows,
    /// };
    /// controls.solve(&mut p, |_, q| Ok([q, 1.0]), &Options::standard(), buffers).unwrap();
    /// assert!((flows[0] - 0.125).abs() < 1e-15);
    /// ```
    ///
    /// # See also
    ///
    /// - [`gga_solve`]: the solve without controls.
    /// # References
    /// - No outside source: the method is defined or derived in the method section.
    /// - Method: docs/methods/controls.md#controlssolve
    /// - Gap: no source was read and no derivation is written.
    pub fn solve<F: FnMut(usize, T) -> Result<[T; 2], Error>>(
        &self,
        pipes: &mut [Pipe<T>],
        mut loss: F,
        options: &Options<T>,
        buffers: ControlBuffers<'_, T>,
    ) -> Result<Stats<T>, Error> {
        let ControlBuffers {
            links,
            work,
            heads,
            flows,
        } = buffers;
        self.check_links("links", links.len())?;
        if links.len() < pipes.len() {
            return Err(invalid("links", "one state per pipe is needed"));
        }
        for _ in 0..options.max_iterations {
            for (pipe, link) in pipes.iter_mut().zip(links.iter()) {
                pipe.open = link.open;
            }
            let net = Network {
                junctions: self.junctions,
                fixed: self.fixed,
                pipes,
            };
            let stats = gga_solve(&net, &mut loss, options, work, heads, flows)?;
            if !self.apply_pressure(heads, links)? {
                return Ok(stats);
            }
        }
        Err(Error::NoConvergence {
            iterations: options.max_iterations,
        })
    }
}

/// The caller storage of [`Controls::solve`]; see [`gga_solve`] for `work`, `heads` (m) and
/// `flows` (m^3/s).
///
/// ```
/// use ricemath_fluid_network::ControlBuffers;
/// let buffers = ControlBuffers::<f64> {
///     links: &mut [], work: &mut [], heads: &mut [], flows: &mut [],
/// };
/// assert!(buffers.links.is_empty());
/// ```
#[derive(Debug)]
pub struct ControlBuffers<'a, T> {
    /// One state per link of [`Controls::new`], in and out.
    pub links: &'a mut [LinkState<T>],
    /// Work values.
    pub work: &'a mut [T],
    /// One head per junction.
    pub heads: &'a mut [T],
    /// One flow per pipe; 0 for a closed pipe.
    pub flows: &'a mut [T],
}
