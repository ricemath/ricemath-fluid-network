//! Correlated propagation exports: one `_propagate` pair for each in-scope function.
//!
//! Each export reads `value`, `std_dev` and an optional row-major `corr`, calls the Rust
//! `_propagate` function, and writes `out_value`, `out_std_dev`, `out_note` and an optional
//! row-major `out_grad` (one row per output) only when the call succeeds.
use super::{
    Error, Float, RmFluidnetworkErrorDetail, finish, fluid, input_error, mutable, run, slice,
};
use fluid::{Output, Propagated, UncertainError, Warning};

/// Pointers of one export.
pub(crate) struct Io<T> {
    pub(crate) value: *const T,
    pub(crate) std_dev: *const T,
    pub(crate) corr: *const T,
    pub(crate) out_value: *mut T,
    pub(crate) out_std_dev: *mut T,
    pub(crate) out_note: *mut i32,
    pub(crate) out_grad: *mut T,
    pub(crate) detail: *mut RmFluidnetworkErrorDetail,
}

/// The complete result, held until every check has passed.
pub(crate) struct Done<T, const N: usize, const K: usize> {
    pub(crate) value: [T; K],
    pub(crate) std_dev: [T; K],
    pub(crate) note: [i32; K],
    pub(crate) grad: [[T; N]; K],
}

fn to_error(e: UncertainError) -> Error {
    match e {
        UncertainError::Plain(e) => e,
        UncertainError::InvalidStdDev { .. } => {
            input_error("std_dev", "must be finite and not negative")
        }
        UncertainError::InvalidCorrelation { reason } => input_error("corr", reason),
        UncertainError::NoOutput { reason } => Error::NoValue { reason },
        _ => input_error("value", "uncertainty error"),
    }
}

/// Note code: kind plus 256 times the one-based position of the named input.
fn note(kind: i32, names: &[&str], input: &str) -> i32 {
    names
        .iter()
        .skip(1)
        .position(|n| *n == input)
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .map_or(kind, |p| p + kind)
}

pub(crate) type Call<T, const N: usize, const K: usize> =
    fn(
        [T; N],
        [T; N],
        Option<&[[T; N]; N]>,
    ) -> Result<[Output<Propagated<T, N>>; K], UncertainError>;

pub(crate) fn compute<T: Float, const N: usize, const K: usize>(
    io: &Io<T>,
    names: &[&str],
    call: Call<T, N, K>,
) -> Result<Done<T, N, K>, Error> {
    // SAFETY: the caller guarantees N readable elements in `value`; null was checked.
    let xs = unsafe { slice(io.value, N) }?;
    // SAFETY: the caller guarantees N readable elements in `std_dev`; null was checked.
    let ss = unsafe { slice(io.std_dev, N) }?;
    let at = |a: &[T], i: usize| a.get(i).copied().unwrap_or(T::ZERO);
    let x: [T; N] = core::array::from_fn(|i| at(xs, i));
    let s: [T; N] = core::array::from_fn(|i| at(ss, i));
    let r: [[T; N]; N] = if io.corr.is_null() {
        [[T::ZERO; N]; N]
    } else {
        // SAFETY: the caller guarantees N*N readable elements in `corr` when it is not null.
        let cs = unsafe { slice(io.corr, N * N) }?;
        core::array::from_fn(|i| core::array::from_fn(|j| at(cs, i * N + j)))
    };
    let out = call(x, s, if io.corr.is_null() { None } else { Some(&r) }).map_err(to_error)?;
    let nan = T::from_f64(f64::NAN);
    let r = out.map(|o| result_of(&o, names, nan));
    Ok(Done {
        value: r.map(|t| t.0),
        std_dev: r.map(|t| t.1),
        note: r.map(|t| t.2),
        grad: r.map(|t| t.3),
    })
}

/// Value, standard deviation, note and gradient of one output; NaN when unavailable.
fn result_of<T: Float, const N: usize>(
    o: &Output<Propagated<T, N>>,
    names: &[&str],
    nan: T,
) -> (T, T, i32, [T; N]) {
    match o {
        Output::Available(p) => {
            let n = match p.warning {
                None => 0,
                Some(Warning::NearLimit { input }) => note(1, names, input),
                Some(_) => 1,
            };
            (p.value, p.std_dev, n, p.gradient)
        }
        Output::Unavailable { input, .. } => (nan, nan, note(2, names, input), [nan; N]),
    }
}

/// Runs one export. `names[0]` is `"value"`, then the input names in plain-call order.
unsafe fn propagate<T: Float, const N: usize, const K: usize>(
    io: &Io<T>,
    names: &[&str],
    call: Call<T, N, K>,
) -> i32 {
    let nulls = [
        ("value", io.value.is_null()),
        ("std_dev", io.std_dev.is_null()),
        ("corr", false),
        ("out_value", io.out_value.is_null()),
        ("out_std_dev", io.out_std_dev.is_null()),
        ("out_note", io.out_note.is_null()),
        ("out_grad", false),
    ];
    let params: [&[&str]; 7] = [
        names,
        &["std_dev"],
        &["corr"],
        &["out_value"],
        &["out_std_dev"],
        &["out_note"],
        &["out_grad"],
    ];
    let result = run(&nulls, &params, || compute(io, names, call));
    if let Ok(d) = &result {
        // SAFETY: the caller guarantees K writable elements in `out_value`.
        if let Ok(o) = unsafe { mutable(io.out_value, K) } {
            o.copy_from_slice(&d.value);
        }
        // SAFETY: the caller guarantees K writable elements in `out_std_dev`.
        if let Ok(o) = unsafe { mutable(io.out_std_dev, K) } {
            o.copy_from_slice(&d.std_dev);
        }
        // SAFETY: the caller guarantees K writable elements in `out_note`.
        if let Ok(o) = unsafe { mutable(io.out_note, K) } {
            o.copy_from_slice(&d.note);
        }
        if !io.out_grad.is_null() {
            // SAFETY: the caller guarantees K*N writable elements in `out_grad` when not null.
            if let Ok(o) = unsafe { mutable(io.out_grad, K * N) } {
                for (row, g) in o.chunks_mut(N.max(1)).zip(&d.grad) {
                    row.copy_from_slice(g);
                }
            }
        }
    }
    // SAFETY: the caller provides optional writable detail storage.
    unsafe { finish(result.map(|_| ()), io.detail) }
}

macro_rules! propagate {
    ($doc:literal, $f64:ident, $f32:ident, $n:literal, $k:literal, [$($name:literal),*], $call:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `value` and `std_dev` hold the inputs in plain-call order; `corr` is null or
        /// row-major; outputs hold one element for each result, `out_grad` is null or
        /// row-major with one row for each result. Outputs change only on success.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64(value: *const f64, std_dev: *const f64, corr: *const f64, out_value: *mut f64, out_std_dev: *mut f64, out_note: *mut i32, out_grad: *mut f64, detail: *mut RmFluidnetworkErrorDetail) -> i32 {
            let io = Io { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail };
            // SAFETY: the caller upholds the contract above.
            unsafe { propagate::<f64, $n, $k>(&io, &["value", $($name),*], $call) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// As the `f64` form, with `float` elements.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32(value: *const f32, std_dev: *const f32, corr: *const f32, out_value: *mut f32, out_std_dev: *mut f32, out_note: *mut i32, out_grad: *mut f32, detail: *mut RmFluidnetworkErrorDetail) -> i32 {
            let io = Io { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail };
            // SAFETY: the caller upholds the contract above.
            unsafe { propagate::<f32, $n, $k>(&io, &["value", $($name),*], $call) }
        }
    };
}
macro_rules! one {
    ($f:path) => {
        |x, s, c| $f(x, s, c).map(|p| [Output::Available(p)])
    };
}

#[rustfmt::skip]
/// The exported propagation functions.
pub mod exports {
    use super::{Io, Output, RmFluidnetworkErrorDetail, fluid, propagate};
    propagate!("Reynolds number with propagated uncertainty.", rm_fluidnetwork_reynolds_propagate, rm_fluidnetwork_reynolds_propagate_f32, 3, 1, ["q", "diameter", "viscosity"], one!(fluid::darcy::reynolds_propagate));
    propagate!("Darcy friction factor with propagated uncertainty.", rm_fluidnetwork_darcy_friction_factor_propagate, rm_fluidnetwork_darcy_friction_factor_propagate_f32, 2, 1, ["re", "rel_roughness"], one!(fluid::darcy::darcy_friction_factor_propagate));
    propagate!("Colebrook factor and derivative with propagated uncertainty (two outputs).", rm_fluidnetwork_colebrook_friction_factor_propagate, rm_fluidnetwork_colebrook_friction_factor_propagate_f32, 2, 2, ["re", "rel_roughness"], fluid::darcy::colebrook_friction_factor_propagate);
    propagate!("Churchill friction factor with propagated uncertainty.", rm_fluidnetwork_churchill_friction_factor_propagate, rm_fluidnetwork_churchill_friction_factor_propagate_f32, 2, 1, ["re", "rel_roughness"], one!(fluid::darcy::churchill_friction_factor_propagate));
    propagate!("Haaland friction factor with propagated uncertainty.", rm_fluidnetwork_haaland_friction_factor_propagate, rm_fluidnetwork_haaland_friction_factor_propagate_f32, 2, 1, ["re", "rel_roughness"], one!(fluid::darcy::haaland_friction_factor_propagate));
    propagate!("Darcy-Weisbach loss and derivative with propagated uncertainty (two outputs).", rm_fluidnetwork_darcy_weisbach_loss_propagate, rm_fluidnetwork_darcy_weisbach_loss_propagate_f32, 5, 2, ["q", "length", "diameter", "roughness", "viscosity"], fluid::darcy::darcy_weisbach_loss_propagate);
    propagate!("Emitter flow and derivative with propagated uncertainty (two outputs).", rm_fluidnetwork_emitter_flow_propagate, rm_fluidnetwork_emitter_flow_propagate_f32, 3, 2, ["coefficient", "exponent", "pressure"], fluid::emitter_flow_propagate);
    propagate!("Pressure demand and derivative with propagated uncertainty (two outputs).", rm_fluidnetwork_pressure_demand_propagate, rm_fluidnetwork_pressure_demand_propagate_f32, 5, 2, ["required", "p_min", "p_required", "pressure", "exponent"], fluid::pressure_demand_propagate);
    propagate!("Hazen-Williams resistance with propagated uncertainty.", rm_fluidnetwork_hazen_williams_resistance_propagate, rm_fluidnetwork_hazen_williams_resistance_propagate_f32, 3, 1, ["length", "diameter", "c"], one!(fluid::hazen_williams_resistance_propagate));
    propagate!("Hazen-Williams loss and derivative with propagated uncertainty (two outputs).", rm_fluidnetwork_hazen_williams_loss_propagate, rm_fluidnetwork_hazen_williams_loss_propagate_f32, 4, 2, ["q", "length", "diameter", "c"], fluid::hazen_williams_loss_propagate);
    propagate!("Manning loss and derivative with propagated uncertainty (two outputs).", rm_fluidnetwork_manning_loss_propagate, rm_fluidnetwork_manning_loss_propagate_f32, 4, 2, ["q", "length", "diameter", "n"], fluid::manning_loss_propagate);
    propagate!("Minor loss and derivative with propagated uncertainty (two outputs).", rm_fluidnetwork_minor_loss_propagate, rm_fluidnetwork_minor_loss_propagate_f32, 3, 2, ["q", "diameter", "k"], fluid::minor_loss_propagate);
    propagate!("One-point pump curve with propagated uncertainty (three outputs).", rm_fluidnetwork_pump_curve_one_point_propagate, rm_fluidnetwork_pump_curve_one_point_propagate_f32, 2, 3, ["flow", "head"], fluid::pump_curve_one_point_propagate);
    propagate!("Pump gain and slope with propagated uncertainty (two outputs).", rm_fluidnetwork_pump_gain_propagate, rm_fluidnetwork_pump_gain_propagate_f32, 5, 2, ["h0", "r", "c", "speed", "q"], fluid::pump_gain_propagate);
    propagate!("Pump flow at a head and slope with propagated uncertainty (two outputs).", rm_fluidnetwork_pump_flow_at_head_propagate, rm_fluidnetwork_pump_flow_at_head_propagate_f32, 5, 2, ["h0", "r", "c", "speed", "head"], fluid::pump::pump_flow_at_head_propagate);
    propagate!("Bulk decay with propagated uncertainty.", rm_fluidnetwork_bulk_decay_propagate, rm_fluidnetwork_bulk_decay_propagate_f32, 3, 1, ["c0", "k", "time"], one!(fluid::quality::bulk_decay_propagate));
    propagate!("First-order wall rate with propagated uncertainty.", rm_fluidnetwork_wall_rate_first_order_propagate, rm_fluidnetwork_wall_rate_first_order_propagate_f32, 3, 1, ["kw", "kf", "radius"], one!(fluid::quality::wall_rate_first_order_propagate));
    propagate!("Pipe travel time with propagated uncertainty.", rm_fluidnetwork_pipe_travel_time_propagate, rm_fluidnetwork_pipe_travel_time_propagate_f32, 3, 1, ["length", "diameter", "flow"], one!(fluid::quality::pipe_travel_time_propagate));
    propagate!("Pipe outlet concentration with propagated uncertainty.", rm_fluidnetwork_pipe_step_outlet_lag_propagate, rm_fluidnetwork_pipe_step_outlet_lag_propagate_f32, 5, 1, ["c_old", "c_new", "k", "travel_time", "time"], one!(fluid::quality::pipe_step_outlet_lag_propagate));
    propagate!("Complete-mix tank step with propagated uncertainty.", rm_fluidnetwork_tank_cmix_step_propagate, rm_fluidnetwork_tank_cmix_step_propagate_f32, 6, 1, ["volume", "conc", "c_in", "inflow", "outflow", "dt"], one!(fluid::quality::tank_cmix_step_propagate));
    propagate!("Hazen-Williams loss, RHW variant, with propagated uncertainty (two outputs).", rm_fluidnetwork_hazen_williams_loss_rhw_propagate, rm_fluidnetwork_hazen_williams_loss_rhw_propagate_f32, 4, 2, ["q", "length", "diameter", "c"], fluid::law_variants::hazen_williams_loss_rhw_propagate);
    propagate!("Darcy-Weisbach loss, Colebrook variant, with propagated uncertainty (two outputs).", rm_fluidnetwork_darcy_weisbach_loss_cw_propagate, rm_fluidnetwork_darcy_weisbach_loss_cw_propagate_f32, 5, 2, ["q", "length", "diameter", "roughness", "viscosity"], fluid::law_variants::darcy_weisbach_loss_cw_propagate);
}
