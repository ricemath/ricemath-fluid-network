//! The model types of a pipe network and their checks.
//!
//! Design points G2 to G5 (`PLAN.md`). Units are SI: lengths and heads in m, flows in
//! m^3/s, times in s. A network has junctions (unknown head, a demand), fixed-head nodes
//! (reservoirs, or tanks at one time step) and pipes. Node numbers: junction `j` is node
//! `j`, fixed-head node `f` is node `junctions.len() + f`. A pipe goes from `start` to
//! `end`; a flow from `start` to `end` is positive.

use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid};
use crate::float::Float;

/// The standard acceleration of gravity, 9.806 65 m/s^2 (a defined value), used by every
/// head loss that has `g` in its formula.
pub const GRAVITY: f64 = 9.806_65;

/// A junction: a node with an unknown head and a demand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Junction<T> {
    /// The elevation of the node (m). The pressure head is the head minus the elevation.
    pub elevation: T,
    /// The demand (m^3/s): the flow that leaves the network at the node. A negative value
    /// is an inflow.
    pub demand: T,
}

/// A fixed-head node: a reservoir, or a tank at one time step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedHead<T> {
    /// The total head of the node (m).
    pub head: T,
}

/// A pipe between two nodes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pipe<T> {
    /// The start node (node number of the module doc).
    pub start: usize,
    /// The end node.
    pub end: usize,
    /// The length (m), greater than 0.
    pub length: T,
    /// The inner diameter (m), greater than 0.
    pub diameter: T,
    /// The roughness of the head loss law of the caller, greater than 0: the Hazen-Williams
    /// `C`, the Darcy-Weisbach absolute roughness (m) or the Manning `n` (s/m^(1/3)).
    pub roughness: T,
    /// The minor loss coefficient `K` (not less than 0) of the fittings of the pipe.
    pub minor_loss: T,
    /// False for a closed pipe: it carries no flow and does not join its nodes.
    pub open: bool,
}

/// A cylindrical tank (for the extended-period simulation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tank<T> {
    /// The elevation of the tank bottom (m). The head of the tank is the elevation plus
    /// the water level.
    pub elevation: T,
    /// The water level at the start (m).
    pub init_level: T,
    /// The lowest water level (m).
    pub min_level: T,
    /// The highest water level (m).
    pub max_level: T,
    /// The diameter (m), greater than 0.
    pub diameter: T,
}

impl<T: Float> Tank<T> {
    /// Checks the tank: `elevation` finite; `0 <= min_level <= init_level <= max_level`,
    /// all finite; `diameter` finite and greater than 0. The error names the field.
    ///
    /// # Usage
    ///
    /// Validate tank data without calculating a result; [`crate::tank_area`] and the
    /// other tank functions already perform this check. Elevation, levels and diameter
    /// are in m, with the finite ranges above. Levels are depths above the bottom,
    /// not total heads. Equal minimum, initial and maximum levels are accepted.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `elevation` if non-finite, `min_level` if non-finite
    /// or negative, `init_level` if non-finite or below the minimum, `max_level` if
    /// non-finite or below the initial level, or `diameter` if non-finite or nonpositive.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::Tank;
    /// let tank = Tank {
    ///     elevation: 30.0_f64, init_level: 2.0, min_level: 0.5,
    ///     max_level: 5.0, diameter: 10.0,
    /// };
    /// assert_eq!(Tank::check(&tank), Ok(()));
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::tank_area`]: checked area; [`crate::tank_step`]: checked level update.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/model.md#tankcheck`
    pub fn check(&self) -> Result<(), Error> {
        check_finite("elevation", self.elevation)?;
        check_non_negative("min_level", self.min_level)?;
        check_finite("init_level", self.init_level)?;
        if self.init_level < self.min_level {
            return Err(invalid("init_level", "must not be less than min_level"));
        }
        check_finite("max_level", self.max_level)?;
        if self.max_level < self.init_level {
            return Err(invalid("max_level", "must not be less than init_level"));
        }
        check_positive("diameter", self.diameter)
    }
}

/// A network at one time step: borrowed slices of its parts.
#[derive(Clone, Copy, Debug)]
pub struct Network<'a, T> {
    /// The junctions (nodes `0 .. junctions.len()`).
    pub junctions: &'a [Junction<T>],
    /// The fixed-head nodes (nodes `junctions.len() ..`).
    pub fixed: &'a [FixedHead<T>],
    /// The pipes.
    pub pipes: &'a [Pipe<T>],
}

impl<T: Float> Network<'_, T> {
    /// The number of nodes: junctions plus fixed-head nodes.
    ///
    /// # Usage
    ///
    /// Use this dimensionless count for node indexing; use [`work_len`] for scratch
    /// storage. Junction indices come first, then fixed-head indices. The slices may
    /// be empty: counting does not validate a network or establish connectivity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::{FixedHead, Junction, Network};
    /// let junctions = [Junction { elevation: 10.0_f64, demand: 0.01 }];
    /// let fixed = [FixedHead { head: 50.0 }];
    /// let net = Network { junctions: &junctions, fixed: &fixed, pipes: &[] };
    /// assert_eq!(Network::nodes(&net), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Network::check`]: validate model data; [`work_len`]: required scratch length.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/model.md#networknodes`
    #[must_use]
    pub fn nodes(&self) -> usize {
        self.junctions.len() + self.fixed.len()
    }

    /// Checks the network, in this order: each junction has a finite elevation and demand
    /// (name `junctions`); there is at least one fixed-head node and each head is finite
    /// (`fixed`); there is at least one pipe, and each pipe has `start` and `end` less than
    /// [`Network::nodes`] and different, `length`, `diameter` and `roughness` finite and
    /// greater than 0, and `minor_loss` finite and not less than 0 (`pipes`).
    ///
    /// # Usage
    ///
    /// Validate model data before use; use [`check_slices`] separately for buffers.
    /// Elevations, heads, lengths and diameters are in m; demands in m^3/s may be
    /// negative for inflow. Roughness units follow the chosen law; minor loss is
    /// dimensionless. Use the finite ranges above and indices below [`Network::nodes`].
    /// Zero junctions are allowed. A successful check does not establish a path to a
    /// fixed head; [`crate::gga_solve`] detects singular networks during the solve.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `junctions` for a non-finite elevation or demand;
    /// `fixed` for an empty slice or non-finite head; `pipes` for an empty slice,
    /// invalid endpoints, non-finite or nonpositive length, diameter or roughness,
    /// or non-finite or negative minor loss. Closed pipes are checked too.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::{FixedHead, Junction, Network, Pipe};
    /// let junctions = [Junction { elevation: 10.0_f64, demand: 0.01 }];
    /// let fixed = [FixedHead { head: 50.0 }];
    /// let pipes = [Pipe {
    ///     start: 1, end: 0, length: 100.0, diameter: 0.2,
    ///     roughness: 120.0, minor_loss: 0.0, open: true,
    /// }];
    /// let net = Network { junctions: &junctions, fixed: &fixed, pipes: &pipes };
    /// assert_eq!(Network::check(&net), Ok(()));
    /// ```
    ///
    /// # See also
    ///
    /// [`check_slices`]: check buffer sizes; [`crate::gga_solve`]: solve and test connectivity.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/model.md#networkcheck`
    pub fn check(&self) -> Result<(), Error> {
        let finite = |v: T| v.is_finite();
        if !self
            .junctions
            .iter()
            .all(|j| finite(j.elevation) && finite(j.demand))
        {
            return Err(invalid("junctions", "elevation and demand must be finite"));
        }
        if self.fixed.is_empty() || !self.fixed.iter().all(|f| finite(f.head)) {
            return Err(invalid(
                "fixed",
                "must hold at least one node, each with a finite head",
            ));
        }
        let n = self.nodes();
        let pipe_ok = |p: &Pipe<T>| {
            p.start < n
                && p.end < n
                && p.start != p.end
                && check_positive("pipes", p.length).is_ok()
                && check_positive("pipes", p.diameter).is_ok()
                && check_positive("pipes", p.roughness).is_ok()
                && check_non_negative("pipes", p.minor_loss).is_ok()
        };
        if self.pipes.is_empty() || !self.pipes.iter().all(pipe_ok) {
            return Err(invalid(
                "pipes",
                "must hold at least one pipe; nodes in range and different; length, \
                 diameter, roughness > 0; minor_loss >= 0",
            ));
        }
        Ok(())
    }
}

/// The options of an iterative solve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options<T> {
    /// The stop rule: the iteration stops when the sum of `|change of flow|` over the open
    /// pipes is not more than `tolerance` times the sum of `|flow|`. Finite and greater
    /// than 0.
    pub tolerance: T,
    /// The largest number of iterations, at least 1.
    pub max_iterations: usize,
}

impl<T: Float> Options<T> {
    /// The standard options: `tolerance = sqrt(eps)` of the type, `max_iterations = 100`.
    /// The fixtures use these options.
    ///
    /// # Usage
    ///
    /// Start a solve with type-specific defaults; construct [`Options`] directly to
    /// choose a finite positive dimensionless tolerance and at least one iteration.
    /// The `f32` tolerance is coarser than `f64` because each uses its own epsilon.
    /// This tolerance measures relative flow change, not an absolute head error in m.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::Options;
    /// let options = Options::<f64>::standard();
    /// assert_eq!(options.max_iterations, 100);
    /// assert_eq!(options.check(), Ok(()));
    /// ```
    ///
    /// # See also
    ///
    /// [`Options::check`]: validate custom options; [`crate::gga_solve`]: use the options.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/model.md#optionsstandard`
    #[must_use]
    pub fn standard() -> Self {
        Self {
            tolerance: T::EPSILON.sqrt(),
            max_iterations: 100,
        }
    }

    /// Checks the options (name `options`).
    ///
    /// # Usage
    ///
    /// Validate custom solve options; use [`Options::standard`] for defaults.
    /// `tolerance` is finite, dimensionless and greater than 0; `max_iterations` is
    /// an integer count of at least 1. Zero tolerance is invalid, even when an exact
    /// solution is expected; this check does not guarantee convergence.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `options` when `tolerance` is not finite and greater than 0
    /// or `max_iterations` is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::Options;
    /// let options = Options { tolerance: 1e-6_f64, max_iterations: 100 };
    /// assert_eq!(Options::check(&options), Ok(()));
    /// ```
    ///
    /// # See also
    ///
    /// [`Options::standard`]: type-specific defaults; [`crate::gga_solve`]: iterative solve.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/model.md#optionscheck`
    pub fn check(&self) -> Result<(), Error> {
        if check_positive("options", self.tolerance).is_ok() && self.max_iterations > 0 {
            Ok(())
        } else {
            Err(invalid(
                "options",
                "tolerance must be finite and > 0, max_iterations >= 1",
            ))
        }
    }
}

/// What an iterative solve did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats<T> {
    /// The number of iterations (linear solves) done.
    pub iterations: usize,
    /// The relative flow change of the last iteration (the quantity of the stop rule).
    pub change: T,
}

/// Tells you how many values the work buffer of a network solve must hold. Use it before you
/// call `gga_solve`.
///
/// The length of the `work` slice that a solve of a network with `junctions` junctions and
/// `pipes` pipes needs: `junctions
        .saturating_mul(junctions.saturating_add(1))
        .saturating_add(pipes.saturating_mul(2))`.
///
/// # Usage
///
/// Size caller-owned scratch storage for [`crate::gga_solve`]; use [`check_slices`]
/// to validate existing buffers. Inputs are dimensionless counts, including closed
/// pipes; fixed-head nodes are not junctions. Zero counts are allowed. Counts must
/// be small enough that the expression above fits in `usize`; this function does not validate counts.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::work_len;
/// assert_eq!(work_len(1, 1), 4);
/// ```
///
/// # How it fits
///
/// Use it before [`gga_solve`](crate::gga::gga_solve) or [`eps_run`](crate::eps::eps_run).
/// [`check_slices`] checks the buffer that you made.
///
/// # See also
///
/// [`check_slices`]: validate buffer sizes; [`crate::gga_solve`]: consume scratch storage.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/model.md#work_len`
#[must_use]
pub fn work_len(junctions: usize, pipes: usize) -> usize {
    junctions
        .saturating_mul(junctions.saturating_add(1))
        .saturating_add(pipes.saturating_mul(2))
}

/// Checks that your buffers have the right sizes for a network solve. Use it to find a size
/// mistake before you start the solve.
///
/// Checks the caller slices of a solve: `work.len() >= work_len(..)` (name `work`),
/// `heads.len() == junctions` (`heads`), `flows.len() == pipes` (`flows`).
///
/// # Usage
///
/// Validate buffer lengths before solving; use [`Network::check`] for model data.
/// `net` supplies dimensionless counts; the required scratch length must fit in
/// `usize` as for [`work_len`]. Buffers hold scratch values, junction heads in m,
/// and pipe flows in m^3/s respectively; their contents are not checked here.
/// Include closed pipes in `flows`, but exclude fixed heads from `heads`.
/// Extra scratch space is accepted; extra head or flow entries are rejected.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `work` if shorter than [`work_len`], `heads` if
/// its length differs from the junction count, or `flows` if its length differs
/// from the pipe count, in that order.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{FixedHead, Junction, Network, Pipe, check_slices};
/// let junctions = [Junction { elevation: 10.0_f64, demand: 0.01 }];
/// let fixed = [FixedHead { head: 50.0 }];
/// let pipes = [Pipe {
///     start: 1, end: 0, length: 100.0, diameter: 0.2,
///     roughness: 120.0, minor_loss: 0.0, open: true,
/// }];
/// let net = Network { junctions: &junctions, fixed: &fixed, pipes: &pipes };
/// assert_eq!(check_slices(&net, &[0.0; 4], &[0.0], &[0.0]), Ok(()));
/// ```
///
/// # How it fits
///
/// It uses [`work_len`] for the size of the work buffer. [`gga_solve`](crate::gga::gga_solve)
/// runs the same check before it starts.
///
/// # See also
///
/// [`work_len`]: scratch length; [`Network::check`]: model data validation.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/model.md#check_slices`
pub fn check_slices<T: Float>(
    net: &Network<'_, T>,
    work: &[T],
    heads: &[T],
    flows: &[T],
) -> Result<(), Error> {
    if work.len() < work_len(net.junctions.len(), net.pipes.len()) {
        return Err(invalid("work", "must hold at least work_len values"));
    }
    if heads.len() != net.junctions.len() {
        return Err(invalid("heads", "must hold one value per junction"));
    }
    if flows.len() != net.pipes.len() {
        return Err(invalid("flows", "must hold one value per pipe"));
    }
    Ok(())
}

/// The flow area `pi d^2 / 4` of a circle of diameter `d`.
pub(crate) fn area<T: Float>(d: T) -> T {
    T::PI * d * d / T::from_f64(4.0)
}

#[cfg(test)]
mod tests {
    use super::{FixedHead, Junction, Network, Options, Pipe, Tank, area, check_slices, work_len};
    use crate::error::Error;
    use crate::float::Float;

    fn pipe(start: usize, end: usize) -> Pipe<f64> {
        Pipe {
            start,
            end,
            length: 100.0,
            diameter: 0.2,
            roughness: 120.0,
            minor_loss: 0.0,
            open: true,
        }
    }

    fn name(r: Result<(), Error>) -> &'static str {
        match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "none",
        }
    }

    #[test]
    fn network_checks() {
        let j = [Junction {
            elevation: 10.0,
            demand: 0.01,
        }];
        let f = [FixedHead { head: 50.0 }];
        let p = [pipe(1, 0)];
        let net = Network {
            junctions: &j,
            fixed: &f,
            pipes: &p,
        };
        assert_eq!(net.nodes(), 2);
        assert_eq!(net.check(), Ok(()));
        let bad_j = [Junction {
            elevation: f64::NAN,
            demand: 0.0,
        }];
        assert_eq!(
            name(
                Network {
                    junctions: &bad_j,
                    ..net
                }
                .check()
            ),
            "junctions"
        );
        assert_eq!(name(Network { fixed: &[], ..net }.check()), "fixed");
        assert_eq!(name(Network { pipes: &[], ..net }.check()), "pipes");
        for bad in [
            pipe(0, 0),
            pipe(0, 2),
            Pipe {
                length: 0.0,
                ..pipe(0, 1)
            },
            Pipe {
                minor_loss: -1.0,
                ..pipe(0, 1)
            },
            Pipe {
                roughness: f64::INFINITY,
                ..pipe(0, 1)
            },
        ] {
            let p = [bad];
            assert_eq!(name(Network { pipes: &p, ..net }.check()), "pipes");
        }
        let w = [0.0_f64; 4];
        let (h, q) = ([0.0_f64; 1], [0.0_f64; 1]);
        assert_eq!(work_len(1, 1), 4);
        assert_eq!(check_slices(&net, &w, &h, &q), Ok(()));
        assert_eq!(name(check_slices(&net, &w[..3], &h, &q)), "work");
        assert_eq!(name(check_slices(&net, &w, &h[..0], &q)), "heads");
        assert_eq!(name(check_slices(&net, &w, &h, &q[..0])), "flows");
    }

    #[test]
    fn tank_and_option_checks() {
        let t = Tank {
            elevation: 30.0_f64,
            init_level: 2.0,
            min_level: 0.5,
            max_level: 5.0,
            diameter: 10.0,
        };
        assert_eq!(t.check(), Ok(()));
        assert_eq!(
            name(
                Tank {
                    init_level: 0.1,
                    ..t
                }
                .check()
            ),
            "init_level"
        );
        assert_eq!(
            name(
                Tank {
                    max_level: 1.0,
                    ..t
                }
                .check()
            ),
            "max_level"
        );
        assert_eq!(
            name(
                Tank {
                    min_level: -1.0,
                    ..t
                }
                .check()
            ),
            "min_level"
        );
        assert_eq!(name(Tank { diameter: 0.0, ..t }.check()), "diameter");
        assert_eq!(
            name(
                Tank {
                    elevation: f64::NAN,
                    ..t
                }
                .check()
            ),
            "elevation"
        );
        let o = Options::<f32>::standard();
        assert_eq!(o.max_iterations, 100);
        assert_eq!(o.tolerance.to_bits(), Float::sqrt(f32::EPSILON).to_bits());
        assert_eq!(o.check(), Ok(()));
        assert_eq!(
            name(
                Options {
                    max_iterations: 0,
                    ..o
                }
                .check()
            ),
            "options"
        );
        assert!((area(2.0_f64) - core::f64::consts::PI).abs() < 1e-15);
    }
}
