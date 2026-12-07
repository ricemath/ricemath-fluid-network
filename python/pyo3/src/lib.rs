// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 module `pyrmfluidnetwork._native_pyo3`.
//!
//! It holds the exception classes of `pyrmfluidnetwork/_errors.py` with the same names, bases and
//! fields, and maps each error of the core crate to the class that the ctypes layer raises for the
//! same C status.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_fluid_network::Error;

/// The import name of this module.
const MODULE: &str = "pyrmfluidnetwork._native_pyo3";

/// Class name stem and Python base class for the C status kinds 1 to 8, in the order of
/// `_errors.ERRORS`.
const KINDS: [(&str, &str); 8] = [
    ("InvalidInput", "ValueError"),
    ("Singular", "ArithmeticError"),
    ("NoConvergence", "ArithmeticError"),
    ("NoValue", "ArithmeticError"),
    ("Parse", "ValueError"),
    ("NullPointer", "ValueError"),
    ("Panic", "RuntimeError"),
    ("UnknownError", "RuntimeError"),
];

/// The kind names of the C library for the kinds 0 to 8 (`rm_fluidnetwork_error_kind_name`).
const KIND_NAMES: [&str; 9] = [
    "ok",
    "invalid_input",
    "singular",
    "no_convergence",
    "no_value",
    "parse",
    "null_pointer",
    "panic",
    "unknown",
];

/// The instance fields of `FluidNetworkError`, as `_errors.py` sets them.
const FIELDS: [&str; 11] = [
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];

/// The status kind of the unknown error.
const UNKNOWN: i32 = 8;

/// The detail of one error: status, field name, reason, and an optional `found` or `index`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Detail {
    status: i32,
    name: &'static str,
    reason: &'static str,
    found: Option<usize>,
    index: Option<usize>,
}

/// The C status and detail of a core error, as the C library writes them.
fn detail_of(error: &Error) -> Detail {
    let plain = |status, name, reason| Detail {
        status,
        name,
        reason,
        found: None,
        index: None,
    };
    match *error {
        Error::InvalidInput { name, reason } => plain(1, name, reason),
        Error::Singular { junction } => Detail {
            index: Some(junction),
            ..plain(2, "junction", "junction has no path to a fixed-head node")
        },
        Error::NoConvergence { iterations } => Detail {
            found: Some(iterations),
            ..plain(3, "iterations", "iteration did not converge")
        },
        Error::NoValue { reason } => plain(4, "", reason),
        Error::Parse { line, reason } => Detail {
            index: Some(line),
            ..plain(5, "line", reason)
        },
        _ => plain(UNKNOWN, "", "unknown error"),
    }
}

/// The class name for a C status, with the rule of `_errors.check`.
fn class_name(status: i32) -> String {
    let kind = status & 255;
    let slot = usize::try_from(kind - 1)
        .unwrap_or(KINDS.len() - 1)
        .min(KINDS.len() - 1);
    let stem = KINDS.get(slot).map_or("UnknownError", |k| k.0);
    format!("{stem}Error")
}

/// The kind name of a C status.
fn kind_name(status: i32) -> &'static str {
    let kind = usize::try_from(status & 255).unwrap_or(KIND_NAMES.len() - 1);
    KIND_NAMES.get(kind).copied().unwrap_or("unknown")
}

/// Builds the Python exception for one error detail.
fn to_pyerr(py: Python<'_>, detail: Detail) -> PyResult<PyErr> {
    let module = py.import(MODULE)?;
    let class = module.getattr(class_name(detail.status).as_str())?;
    let kind_name = kind_name(detail.status);
    let message = format!("{kind_name}: {}: {}", detail.name, detail.reason);
    let error = class.call1((message,))?;
    let position = (detail.status >= 256).then_some((detail.status >> 8) - 1);
    error.setattr("status", detail.status)?;
    error.setattr("kind", detail.status & 255)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", detail.name)?;
    error.setattr("reason", detail.reason)?;
    error.setattr("position", position)?;
    error.setattr("expected", py.None())?;
    error.setattr("found", detail.found)?;
    error.setattr("index", detail.index)?;
    error.setattr("expected_value", py.None())?;
    error.setattr("found_value", py.None())?;
    Ok(PyErr::from_value(error))
}

/// The Python exception for an error of the core crate.
///
/// # Errors
///
/// Gives the error of the class lookup if the module classes cannot be read.
fn core_error(py: Python<'_>, error: &Error) -> PyErr {
    to_pyerr(py, detail_of(error)).unwrap_or_else(|e| e)
}

/// Raises the exception of a C status: for the statuses of core errors the core error is made and
/// mapped; for the other statuses the class of the status is raised.
#[pyfunction]
fn raise_status(py: Python<'_>, status: i32) -> PyResult<()> {
    let error = match status & 255 {
        1 => Error::InvalidInput {
            name: "x",
            reason: "test",
        },
        2 => Error::Singular { junction: 1 },
        3 => Error::NoConvergence { iterations: 1 },
        4 => Error::NoValue { reason: "test" },
        5 => Error::Parse {
            line: 1,
            reason: "test",
        },
        _ => {
            let detail = Detail {
                status,
                name: "",
                reason: "test",
                found: None,
                index: None,
            };
            return Err(to_pyerr(py, detail).unwrap_or_else(|e| e));
        }
    };
    if status & !255 == 0 {
        return Err(core_error(py, &error));
    }
    // A status with an argument position: the same kind, with the position bits of `status`.
    let detail = Detail {
        status,
        ..detail_of(&error)
    };
    Err(to_pyerr(py, detail).unwrap_or_else(|e| e))
}

/// The Python exception for a core error of a call with the parameters `params`: an
/// `InvalidInput` error gets the zero-based position of its parameter, as the C library sets it.
fn call_error(py: Python<'_>, error: &Error, params: &[&str]) -> PyErr {
    let base = detail_of(error);
    let position = match *error {
        Error::InvalidInput { name, .. } => params.iter().position(|p| *p == name),
        _ => None,
    };
    let status = position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(base.status))
        .unwrap_or(base.status);
    to_pyerr(py, Detail { status, ..base }).unwrap_or_else(|e| e)
}

/// The tuple form of a two-value result, as the ctypes layer returns it.
const fn pair<T: Copy>(value: [T; 2]) -> (T, T) {
    let [a, b] = value;
    (a, b)
}

/// A one-value result, unchanged.
const fn one<T>(value: T) -> T {
    value
}

/// Defines the f64 and f32 forms of one scalar function of the core crate. The pure math runs with
/// the GIL released.
macro_rules! scalar {
    ($core:path, $f64:ident, $f32:ident, $convert:ident, $out64:ty, $out32:ty, [$($p:ident),+]) => {
        #[doc = concat!("The f64 form of `", stringify!($core), "`.")]
        #[pyfunction]
        #[pyo3(signature = ($($p),+))]
        fn $f64(py: Python<'_>, $($p: f64),+) -> PyResult<$out64> {
            py.detach(|| $core($($p),+))
                .map($convert)
                .map_err(|e| call_error(py, &e, &[$(stringify!($p)),+]))
        }

        #[doc = concat!("The f32 form of `", stringify!($core), "`.")]
        #[pyfunction]
        #[pyo3(signature = ($($p),+))]
        fn $f32(py: Python<'_>, $($p: f32),+) -> PyResult<$out32> {
            py.detach(|| $core($($p),+))
                .map($convert)
                .map_err(|e| call_error(py, &e, &[$(stringify!($p)),+]))
        }
    };
}

// Module demand.
scalar!(
    ricemath_fluid_network::demand::emitter_flow,
    emitter_flow,
    emitter_flow_f32,
    pair,
    (f64, f64),
    (f32, f32),
    [coefficient, exponent, pressure]
);
scalar!(
    ricemath_fluid_network::demand::pressure_demand,
    pressure_demand,
    pressure_demand_f32,
    pair,
    (f64, f64),
    (f32, f32),
    [required, p_min, p_required, pressure, exponent]
);
// Module darcy.
scalar!(
    ricemath_fluid_network::darcy::reynolds,
    reynolds,
    reynolds_f32,
    one,
    f64,
    f32,
    [q, diameter, viscosity]
);
scalar!(
    ricemath_fluid_network::darcy::darcy_friction_factor,
    darcy_friction_factor,
    darcy_friction_factor_f32,
    one,
    f64,
    f32,
    [re, rel_roughness]
);
scalar!(
    ricemath_fluid_network::darcy::darcy_weisbach_loss,
    darcy_weisbach_loss,
    darcy_weisbach_loss_f32,
    pair,
    (f64, f64),
    (f32, f32),
    [q, length, diameter, roughness, viscosity]
);
scalar!(
    ricemath_fluid_network::darcy::colebrook_friction_factor,
    colebrook_friction_factor,
    colebrook_friction_factor_f32,
    pair,
    (f64, f64),
    (f32, f32),
    [re, rel_roughness]
);
scalar!(
    ricemath_fluid_network::darcy::churchill_friction_factor,
    churchill_friction_factor,
    churchill_friction_factor_f32,
    one,
    f64,
    f32,
    [re, rel_roughness]
);
scalar!(
    ricemath_fluid_network::darcy::haaland_friction_factor,
    haaland_friction_factor,
    haaland_friction_factor_f32,
    one,
    f64,
    f32,
    [re, rel_roughness]
);
// Module headloss.
scalar!(
    ricemath_fluid_network::headloss::hazen_williams_resistance,
    hazen_williams_resistance,
    hazen_williams_resistance_f32,
    one,
    f64,
    f32,
    [length, diameter, c]
);
scalar!(
    ricemath_fluid_network::headloss::hazen_williams_loss,
    hazen_williams_loss,
    hazen_williams_loss_f32,
    pair,
    (f64, f64),
    (f32, f32),
    [q, length, diameter, c]
);
// Module manning.
scalar!(
    ricemath_fluid_network::manning::manning_loss,
    manning_loss,
    manning_loss_f32,
    pair,
    (f64, f64),
    (f32, f32),
    [q, length, diameter, n]
);
// Module minor.
scalar!(
    ricemath_fluid_network::minor::minor_loss,
    minor_loss,
    minor_loss_f32,
    pair,
    (f64, f64),
    (f32, f32),
    [q, diameter, k]
);

/// `ricemath_fluid_network::model::work_len` (the f64 form; the length does not depend on the
/// float type).
#[pyfunction]
#[pyo3(signature = (junctions, pipes))]
fn work_len(junctions: usize, pipes: usize) -> usize {
    ricemath_fluid_network::model::work_len(junctions, pipes)
}

/// `ricemath_fluid_network::model::work_len` (the f32 form).
#[pyfunction]
#[pyo3(signature = (junctions, pipes))]
fn work_len_f32(junctions: usize, pipes: usize) -> usize {
    ricemath_fluid_network::model::work_len(junctions, pipes)
}

/// Adds the functions of the modules that this package binds so far.
fn add_functions(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(emitter_flow, module)?)?;
    module.add_function(wrap_pyfunction!(emitter_flow_f32, module)?)?;
    module.add_function(wrap_pyfunction!(pressure_demand, module)?)?;
    module.add_function(wrap_pyfunction!(pressure_demand_f32, module)?)?;
    module.add_function(wrap_pyfunction!(reynolds, module)?)?;
    module.add_function(wrap_pyfunction!(reynolds_f32, module)?)?;
    module.add_function(wrap_pyfunction!(darcy_friction_factor, module)?)?;
    module.add_function(wrap_pyfunction!(darcy_friction_factor_f32, module)?)?;
    module.add_function(wrap_pyfunction!(darcy_weisbach_loss, module)?)?;
    module.add_function(wrap_pyfunction!(darcy_weisbach_loss_f32, module)?)?;
    module.add_function(wrap_pyfunction!(colebrook_friction_factor, module)?)?;
    module.add_function(wrap_pyfunction!(colebrook_friction_factor_f32, module)?)?;
    module.add_function(wrap_pyfunction!(churchill_friction_factor, module)?)?;
    module.add_function(wrap_pyfunction!(churchill_friction_factor_f32, module)?)?;
    module.add_function(wrap_pyfunction!(haaland_friction_factor, module)?)?;
    module.add_function(wrap_pyfunction!(haaland_friction_factor_f32, module)?)?;
    module.add_function(wrap_pyfunction!(hazen_williams_resistance, module)?)?;
    module.add_function(wrap_pyfunction!(hazen_williams_resistance_f32, module)?)?;
    module.add_function(wrap_pyfunction!(hazen_williams_loss, module)?)?;
    module.add_function(wrap_pyfunction!(hazen_williams_loss_f32, module)?)?;
    module.add_function(wrap_pyfunction!(manning_loss, module)?)?;
    module.add_function(wrap_pyfunction!(manning_loss_f32, module)?)?;
    module.add_function(wrap_pyfunction!(minor_loss, module)?)?;
    module.add_function(wrap_pyfunction!(minor_loss_f32, module)?)?;
    module.add_function(wrap_pyfunction!(work_len, module)?)?;
    module.add_function(wrap_pyfunction!(work_len_f32, module)?)?;
    Ok(())
}

/// Makes a class with `type(name, bases, {"__module__": MODULE})`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    py.import("builtins")?
        .getattr("type")?
        .call1((name, bases, namespace))
}

/// The module `pyrmfluidnetwork._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let builtins = py.import("builtins")?;
    let exception = builtins.getattr("Exception")?;
    let base = make_class(py, "FluidNetworkError", &PyTuple::new(py, [exception])?)?;
    module.add("FluidNetworkError", &base)?;
    let mut errors = Vec::with_capacity(KINDS.len());
    for (stem, python_base) in KINDS {
        let bases = PyTuple::new(py, [base.clone(), builtins.getattr(python_base)?])?;
        let name = format!("{stem}Error");
        let class = make_class(py, &name, &bases)?;
        module.add(name.as_str(), &class)?;
        errors.push(class);
    }
    module.add("ERRORS", errors)?;
    module.add("FIELDS", FIELDS.to_vec())?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    add_functions(module)
}
