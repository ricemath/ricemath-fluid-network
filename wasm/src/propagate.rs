//! Uncertainty calls: the core propagation of each in-scope function, with independent inputs.
//!
//! Slots in: the `N` nominal values, then the `N` standard deviations, in plain-call order.
//! Slots out, for each output: value, `std_dev`, note kind (0 none, 1 near limit, 2 unavailable),
//! the one-based position of the named input (0 none), the byte count of the reason, the reason
//! bytes, then the `N` gradient entries. Unavailable outputs hold NaN for numbers.
use super::{FUNCTION_NAMES, Fault, Float, PARAMS, fluid};
use fluid::{Output, Propagated, UncertainError, Warning};

type Call<T, const N: usize, const K: usize> =
    fn(
        [T; N],
        [T; N],
        Option<&[[T; N]; N]>,
    ) -> Result<[Output<Propagated<T, N>>; K], UncertainError>;

/// Maps an uncertainty error to the error kinds of the plain calls.
fn fault(e: UncertainError) -> Fault {
    Fault::Core(match e {
        UncertainError::Plain(e) => e,
        UncertainError::InvalidStdDev { .. } => fluid::Error::InvalidInput {
            name: "std_dev",
            reason: "must be finite and not negative",
        },
        UncertainError::InvalidCorrelation { reason } => fluid::Error::InvalidInput {
            name: "corr",
            reason,
        },
        UncertainError::NoOutput { reason } => fluid::Error::NoValue { reason },
        _ => fluid::Error::InvalidInput {
            name: "value",
            reason: "uncertainty error",
        },
    })
}

fn position(names: &[&str], input: &str) -> f64 {
    names
        .iter()
        .position(|n| *n == input)
        .and_then(|p| u32::try_from(p + 1).ok())
        .map_or(0.0, f64::from)
}

fn run<T: Float, const N: usize, const K: usize>(
    names: &[&str],
    args: &[f64],
    out: &mut Vec<f64>,
    call: Call<T, N, K>,
) -> Result<(), Fault> {
    if args.len() != 2 * N {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let at = |i: usize| T::from_f64(args.get(i).copied().unwrap_or(f64::NAN));
    let x: [T; N] = core::array::from_fn(at);
    let s: [T; N] = core::array::from_fn(|i| at(i + N));
    let mut result = Vec::new();
    for output in call(x, s, None).map_err(fault)? {
        match output {
            Output::Available(p) => {
                let (kind, input) = match p.warning {
                    None => (0.0, 0.0),
                    Some(Warning::NearLimit { input }) => (1.0, position(names, input)),
                    Some(_) => (1.0, 0.0),
                };
                result.extend([p.value.to_f64(), p.std_dev.to_f64(), kind, input, 0.0]);
                result.extend(p.gradient.iter().map(|g| g.to_f64()));
            }
            Output::Unavailable { reason, input } => {
                result.extend([f64::NAN, f64::NAN, 2.0, position(names, input)]);
                result.push(f64::from(u32::try_from(reason.len()).unwrap_or(0)));
                result.extend(reason.bytes().map(f64::from));
                result.extend([f64::NAN; N]);
            }
        }
    }
    *out = result;
    Ok(())
}

macro_rules! one {
    ($f:path) => {
        |x, s, c| $f(x, s, c).map(|p| [Output::Available(p)])
    };
}

/// Propagates the uncertainty of the numbered function. Results are cleared on any failure.
/// # Errors
/// Returns `BadCall` for a wrong slot count or an unsupported function, and `Core` for core errors.
pub fn propagate<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let index = usize::try_from(function).unwrap_or(usize::MAX);
    let name = FUNCTION_NAMES
        .get(index)
        .ok_or(Fault::BadCall("unknown function"))?;
    let names: Vec<&str> = PARAMS
        .get(index)
        .map(|groups| groups.iter().filter_map(|g| g.first().copied()).collect())
        .unwrap_or_default();
    let (a, o) = (args, out);
    match name.to_bytes() {
        b"emitter_flow" => run::<T, 3, 2>(&names, a, o, fluid::emitter_flow_propagate),
        b"pressure_demand" => run::<T, 5, 2>(&names, a, o, fluid::pressure_demand_propagate),
        b"reynolds" => run::<T, 3, 1>(&names, a, o, one!(fluid::darcy::reynolds_propagate)),
        b"darcy_friction_factor" => run::<T, 2, 1>(
            &names,
            a,
            o,
            one!(fluid::darcy::darcy_friction_factor_propagate),
        ),
        b"darcy_weisbach_loss" => {
            run::<T, 5, 2>(&names, a, o, fluid::darcy::darcy_weisbach_loss_propagate)
        }
        b"colebrook_friction_factor" => run::<T, 2, 2>(
            &names,
            a,
            o,
            fluid::darcy::colebrook_friction_factor_propagate,
        ),
        b"churchill_friction_factor" => run::<T, 2, 1>(
            &names,
            a,
            o,
            one!(fluid::darcy::churchill_friction_factor_propagate),
        ),
        b"haaland_friction_factor" => run::<T, 2, 1>(
            &names,
            a,
            o,
            one!(fluid::darcy::haaland_friction_factor_propagate),
        ),
        b"hazen_williams_resistance" => run::<T, 3, 1>(
            &names,
            a,
            o,
            one!(fluid::hazen_williams_resistance_propagate),
        ),
        b"hazen_williams_loss" => {
            run::<T, 4, 2>(&names, a, o, fluid::hazen_williams_loss_propagate)
        }
        b"manning_loss" => run::<T, 4, 2>(&names, a, o, fluid::manning_loss_propagate),
        b"minor_loss" => run::<T, 3, 2>(&names, a, o, fluid::minor_loss_propagate),
        b"pump_curve_one_point" => {
            run::<T, 2, 3>(&names, a, o, fluid::pump_curve_one_point_propagate)
        }
        b"bulk_decay" => run::<T, 3, 1>(&names, a, o, one!(fluid::quality::bulk_decay_propagate)),
        b"wall_rate_first_order" => run::<T, 3, 1>(
            &names,
            a,
            o,
            one!(fluid::quality::wall_rate_first_order_propagate),
        ),
        b"pipe_travel_time" => run::<T, 3, 1>(
            &names,
            a,
            o,
            one!(fluid::quality::pipe_travel_time_propagate),
        ),
        b"pipe_step_outlet_lag" => run::<T, 5, 1>(
            &names,
            a,
            o,
            one!(fluid::quality::pipe_step_outlet_lag_propagate),
        ),
        b"tank_cmix_step" => {
            run::<T, 6, 1>(&names, a, o, one!(fluid::quality::tank_cmix_step_propagate))
        }
        b"hazen_williams_loss_rhw" => run::<T, 4, 2>(
            &names,
            a,
            o,
            fluid::law_variants::hazen_williams_loss_rhw_propagate,
        ),
        b"darcy_weisbach_loss_cw" => run::<T, 5, 2>(
            &names,
            a,
            o,
            fluid::law_variants::darcy_weisbach_loss_cw_propagate,
        ),
        _ => Err(Fault::BadCall("no uncertainty call")),
    }
}
