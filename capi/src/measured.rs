//! Measured convenience exports: one `_u` and one `_f32_u` call for each in-scope function.
//!
//! Each call takes the plain arguments in plain order, each real input as a measured pair
//! (`value`, `std_dev`), and writes one measured output (or one per field of a result
//! structure) with a note. The call builds on the correlated propagation code of
//! `uncertain.rs` with independent inputs. The output changes only when the return is 0.
use super::uncertain::{Call, Io, compute};
use super::{Float, RmFluidnetworkErrorDetail, finish, run};
use core::ptr::{null, null_mut};
use ricemath_fluid_network::{self as fluid, Output};

/// A measured real input: value then standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

/// A measured output: value, standard deviation, then note.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MeasuredOut<T> {
    value: T,
    std_dev: T,
    note: i32,
}

/// A result structure: one measured output for each field, in plain output order.
#[repr(C)]
#[derive(Debug)]
pub struct Res<T, const K: usize> {
    items: [MeasuredOut<T>; K],
}

/// Runs one measured call.
unsafe fn measure<T: Float, const N: usize, const K: usize>(
    x: [T; N],
    s: [T; N],
    names: &[&str],
    call: Call<T, N, K>,
    out: *mut Res<T, K>,
    detail: *mut RmFluidnetworkErrorDetail,
) -> i32 {
    let io = Io {
        value: x.as_ptr(),
        std_dev: s.as_ptr(),
        corr: null(),
        out_value: null_mut(),
        out_std_dev: null_mut(),
        out_note: null_mut(),
        out_grad: null_mut(),
        detail,
    };
    let nulls = [("out", out.is_null())];
    let params: [&[&str]; 7] = core::array::from_fn(|i| {
        if i == N {
            &["out"][..]
        } else {
            names.get(i + 1).map_or(&[][..], core::slice::from_ref)
        }
    });
    let result = run(&nulls, &params, || compute(&io, names, call));
    if let Ok(d) = &result {
        let items = core::array::from_fn(|k| MeasuredOut {
            value: d.value.get(k).copied().unwrap_or(T::ZERO),
            std_dev: d.std_dev.get(k).copied().unwrap_or(T::ZERO),
            note: d.note.get(k).copied().unwrap_or(0),
        });
        // SAFETY: the caller guarantees aligned writable storage for one result; null was checked.
        unsafe { out.write(Res { items }) };
    }
    // SAFETY: the caller provides optional writable detail storage.
    unsafe { finish(result.map(|_| ()), detail) }
}

macro_rules! measured {
    ($doc:literal, $f64:ident, $f32:ident, $n:literal, $k:literal, [$($a:ident),*], $call:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or points to writable storage for one result; `detail` is null or
        /// writable. The output changes only on success.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64($($a: Measured<f64>,)* out: *mut Res<f64, $k>, detail: *mut RmFluidnetworkErrorDetail) -> i32 {
            // SAFETY: the caller upholds the contract above.
            unsafe { measure::<f64, $n, $k>([$($a.value),*], [$($a.std_dev),*], &["value", $(stringify!($a)),*], $call, out, detail) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// As the `f64` form, with `float` elements.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($a: Measured<f32>,)* out: *mut Res<f32, $k>, detail: *mut RmFluidnetworkErrorDetail) -> i32 {
            // SAFETY: the caller upholds the contract above.
            unsafe { measure::<f32, $n, $k>([$($a.value),*], [$($a.std_dev),*], &["value", $(stringify!($a)),*], $call, out, detail) }
        }
    };
}
macro_rules! one {
    ($f:path) => {
        |x, s, c| $f(x, s, c).map(|p| [Output::Available(p)])
    };
}

#[rustfmt::skip]
/// The exported measured calls.
pub mod exports {
    use super::{Measured, Res, Output, RmFluidnetworkErrorDetail, fluid, measure};
    measured!("Reynolds number with measured inputs.", rm_fluid_network_reynolds_u, rm_fluid_network_reynolds_f32_u, 3, 1, [q, diameter, viscosity], one!(fluid::darcy::reynolds_propagate));
    measured!("Darcy friction factor with measured inputs.", rm_fluid_network_darcy_friction_factor_u, rm_fluid_network_darcy_friction_factor_f32_u, 2, 1, [re, rel_roughness], one!(fluid::darcy::darcy_friction_factor_propagate));
    measured!("Colebrook factor and derivative with measured inputs.", rm_fluid_network_colebrook_friction_factor_u, rm_fluid_network_colebrook_friction_factor_f32_u, 2, 2, [re, rel_roughness], fluid::darcy::colebrook_friction_factor_propagate);
    measured!("Churchill friction factor with measured inputs.", rm_fluid_network_churchill_friction_factor_u, rm_fluid_network_churchill_friction_factor_f32_u, 2, 1, [re, rel_roughness], one!(fluid::darcy::churchill_friction_factor_propagate));
    measured!("Haaland friction factor with measured inputs.", rm_fluid_network_haaland_friction_factor_u, rm_fluid_network_haaland_friction_factor_f32_u, 2, 1, [re, rel_roughness], one!(fluid::darcy::haaland_friction_factor_propagate));
    measured!("Darcy-Weisbach loss and derivative with measured inputs.", rm_fluid_network_darcy_weisbach_loss_u, rm_fluid_network_darcy_weisbach_loss_f32_u, 5, 2, [q, length, diameter, roughness, viscosity], fluid::darcy::darcy_weisbach_loss_propagate);
    measured!("Emitter flow and derivative with measured inputs.", rm_fluid_network_emitter_flow_u, rm_fluid_network_emitter_flow_f32_u, 3, 2, [coefficient, exponent, pressure], fluid::emitter_flow_propagate);
    measured!("Pressure demand and derivative with measured inputs.", rm_fluid_network_pressure_demand_u, rm_fluid_network_pressure_demand_f32_u, 5, 2, [required, p_min, p_required, pressure, exponent], fluid::pressure_demand_propagate);
    measured!("Hazen-Williams resistance with measured inputs.", rm_fluid_network_hazen_williams_resistance_u, rm_fluid_network_hazen_williams_resistance_f32_u, 3, 1, [length, diameter, c], one!(fluid::hazen_williams_resistance_propagate));
    measured!("Hazen-Williams loss and derivative with measured inputs.", rm_fluid_network_hazen_williams_loss_u, rm_fluid_network_hazen_williams_loss_f32_u, 4, 2, [q, length, diameter, c], fluid::hazen_williams_loss_propagate);
    measured!("Manning loss and derivative with measured inputs.", rm_fluid_network_manning_loss_u, rm_fluid_network_manning_loss_f32_u, 4, 2, [q, length, diameter, n], fluid::manning_loss_propagate);
    measured!("Minor loss and derivative with measured inputs.", rm_fluid_network_minor_loss_u, rm_fluid_network_minor_loss_f32_u, 3, 2, [q, diameter, k], fluid::minor_loss_propagate);
    measured!("One-point pump curve with measured inputs.", rm_fluid_network_pump_curve_one_point_u, rm_fluid_network_pump_curve_one_point_f32_u, 2, 3, [flow, head], fluid::pump_curve_one_point_propagate);
    measured!("Pump gain and slope with measured inputs.", rm_fluid_network_pump_gain_u, rm_fluid_network_pump_gain_f32_u, 5, 2, [h0, r, c, speed, q], fluid::pump_gain_propagate);
    measured!("Pump flow at a head and slope with measured inputs.", rm_fluid_network_pump_flow_at_head_u, rm_fluid_network_pump_flow_at_head_f32_u, 5, 2, [h0, r, c, speed, head], fluid::pump::pump_flow_at_head_propagate);
    measured!("Bulk decay with measured inputs.", rm_fluid_network_bulk_decay_u, rm_fluid_network_bulk_decay_f32_u, 3, 1, [c0, k, time], one!(fluid::quality::bulk_decay_propagate));
    measured!("First-order wall rate with measured inputs.", rm_fluid_network_wall_rate_first_order_u, rm_fluid_network_wall_rate_first_order_f32_u, 3, 1, [kw, kf, radius], one!(fluid::quality::wall_rate_first_order_propagate));
    measured!("Pipe travel time with measured inputs.", rm_fluid_network_pipe_travel_time_u, rm_fluid_network_pipe_travel_time_f32_u, 3, 1, [length, diameter, flow], one!(fluid::quality::pipe_travel_time_propagate));
    measured!("Pipe outlet concentration with measured inputs.", rm_fluid_network_pipe_step_outlet_lag_u, rm_fluid_network_pipe_step_outlet_lag_f32_u, 5, 1, [c_old, c_new, k, travel_time, time], one!(fluid::quality::pipe_step_outlet_lag_propagate));
    measured!("Complete-mix tank step with measured inputs.", rm_fluid_network_tank_cmix_step_u, rm_fluid_network_tank_cmix_step_f32_u, 6, 1, [volume, conc, c_in, inflow, outflow, dt], one!(fluid::quality::tank_cmix_step_propagate));
    measured!("Hazen-Williams loss, RHW variant with measured inputs.", rm_fluid_network_hazen_williams_loss_rhw_u, rm_fluid_network_hazen_williams_loss_rhw_f32_u, 4, 2, [q, length, diameter, c], fluid::law_variants::hazen_williams_loss_rhw_propagate);
    measured!("Darcy-Weisbach loss, Colebrook variant with measured inputs.", rm_fluid_network_darcy_weisbach_loss_cw_u, rm_fluid_network_darcy_weisbach_loss_cw_f32_u, 5, 2, [q, length, diameter, roughness, viscosity], fluid::law_variants::darcy_weisbach_loss_cw_propagate);
}
