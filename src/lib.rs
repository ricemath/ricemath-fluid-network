//! Hydraulics of water pipe networks, for `f32` and `f64`: head loss laws, pump curves,
//! emitters and pressure-driven demand, the steady-state solve by the global gradient
//! method of Todini and Pilati, tanks and demand patterns for an extended-period
//! simulation, and a reader for the core sections of the EPANET input format.
//!
//! Release 0.1 holds the Hazen-Williams, Darcy-Weisbach (with a laminar, transition and
//! Swamee-Jain turbulent friction factor) and Manning head losses with their derivatives,
//! minor losses, pump curves (one point, three points, speed by the affinity laws), emitter
//! flow and pressure-driven demand, the gradient solver of a network of junctions,
//! fixed-head nodes and pipes, tanks and demand patterns, the extended-period run, and the
//! input file reader. Every function is generic over the sealed trait [`Float`] and returns
//! a value or an [`Error`].
//!
//! Every public function and public type of the function modules is also re-exported at the
//! crate root:
//!
//! ```
//! use ricemath_fluid_network::{
//!     darcy_friction_factor, darcy_weisbach_loss, emitter_flow, eps_run, flow_unit_factor,
//!     gga_solve, hazen_williams_loss, hazen_williams_resistance, inp_counts, inp_read,
//!     manning_loss, minor_loss, pattern_factor, pipe_loss, pressure_demand,
//!     pump_curve_one_point, pump_curve_three_points, pump_gain, reynolds, tank_area, tank_step,
//!     tank_volume,
//! };
//! ```
//!
//! Units are SI: lengths and heads in m, flows in m^3/s, times in s (the input file reader
//! gives the values of the file as they are written, with the units that the file names).
//! The crate is `no_std` without the default feature `std`. It allocates nothing: the
//! solvers work in caller slices. The crate has two dependencies: `libm`, for the elementary
//! functions, and `ricemath-core`, the shared crate of the `Measured` and `Fraction` types.
//! All transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! The results are only as correct as the network model and the data that the caller
//! gives. An engineer checks the model and every result that is used for a real system.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_fluid_network::headloss::hazen_williams_loss;
//! // Test numbers: 0.1 m^3/s in 1000 m of 0.3 m pipe, C = 130.
//! let [h, _slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0).unwrap();
//! assert!((h - 6.43258).abs() < 1e-5);
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;
mod numeric_slope;
mod uncertain_friction;

#[cfg(feature = "simd")]
mod simd;

pub mod batch;
pub mod controls;
pub mod darcy;
pub mod demand;
pub mod eps;
pub mod eps_curve;
pub mod gga;
pub mod headloss;
pub mod inp;
pub mod inp_sections;
pub mod law;
pub mod law_variants;
pub mod linalg;
pub mod manning;
pub mod minor;
pub mod model;
pub mod pump;
pub mod quality;
pub mod sparse;
pub mod tank;
pub mod tank_event;
pub mod uncertain;

pub use error::Error;
pub use float::Float;
pub use model::{
    FixedHead, GRAVITY, Junction, Network, Options, Pipe, Stats, Tank, check_slices, work_len,
};
pub use number::{ExactNumber, Fraction};
pub use uncertain::{Measured, Output, Propagated, Uncertain, UncertainError, Warning};

// Root-level re-exports of the functions and types of the function modules.
pub use law::pipe_loss_u;
pub use tank::{tank_fill_time_u, tank_step_u, tank_volume_u};
pub use tank_event::{event_step_u, tank_event_time_lin_u};

pub use batch::{BatchError, batch_kernel, minor_loss_batch, reynolds_batch};
pub use controls::{
    Cmp, Condition, ControlBuffers, Controls, Join, LinkAction, LinkCommand, LinkState, Premise,
    Rule, SimpleControl, Trigger,
};
pub use darcy::{darcy_friction_factor, darcy_weisbach_loss, reynolds};
pub use demand::{
    emitter_flow, emitter_flow_propagate, emitter_flow_u, pressure_demand,
    pressure_demand_propagate, pressure_demand_u,
};
pub use eps::{EpsBuffers, EpsModel, EpsResults, eps_run};
pub use gga::gga_solve;
pub use headloss::{
    hazen_williams_loss, hazen_williams_loss_propagate, hazen_williams_loss_u,
    hazen_williams_resistance, hazen_williams_resistance_propagate, hazen_williams_resistance_u,
};
pub use inp::{
    FlowUnits, HeadlossFormula, InpCounts, InpOptions, InpTables, flow_unit_factor, inp_counts,
    inp_read,
};
pub use law::{Law, pipe_loss};
pub use manning::{manning_loss, manning_loss_propagate, manning_loss_u};
pub use minor::{minor_loss, minor_loss_propagate, minor_loss_u};
pub use pump::{
    pump_curve_one_point, pump_curve_one_point_propagate, pump_curve_one_point_u,
    pump_curve_three_points, pump_gain, pump_gain_propagate, pump_gain_u,
};
#[cfg(feature = "simd")]
#[doc(hidden)]
pub use simd::force_scalar_kernel;
pub use tank::{pattern_factor, tank_area, tank_step, tank_volume};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
