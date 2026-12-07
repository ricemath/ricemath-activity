//! The pyo3 module `pyrmactivity._native_pyo3`: the activity crate without the C library.
//!
//! The exception classes have the names, base classes, fields and status numbers of the
//! classes in `python/pyrmactivity/_errors.py`. The class for a status is `ERRORS[status & 255]`,
//! as in the ctypes layer. A crate [`Error`] gets the status that the C library gives it.

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple, PyType};
use ricemath_activity::Error;

/// The C status kinds 0 to 6, by number (the `rm_activity_error_kind_name` texts).
const KIND_NAMES: [&str; 7] = [
    "ok",
    "invalid_input",
    "no_value",
    "not_converged",
    "null_pointer",
    "panic",
    "unknown_error",
];

/// The C status of the kind `invalid_input`.
const INVALID_INPUT: i32 = 1;
/// The C status of the kind `no_value`.
const NO_VALUE: i32 = 2;
/// The C status of the kind `not_converged`.
const NOT_CONVERGED: i32 = 3;
/// The C status of the kind `unknown_error`.
const UNKNOWN_ERROR: i32 = 6;

/// The details of one failed call: the same fields as the C `rm_activity_error_detail`.
#[derive(Debug, Default)]
struct Fault {
    /// The C status: the kind in the low byte, the parameter position plus 1 above it.
    status: i32,
    /// The core argument or field name.
    field: String,
    /// The core reason text.
    reason: String,
    /// The found value (the number of steps of `not_converged`), when present.
    found: Option<f64>,
}

/// Returns the fault that the C library records for a crate error with no parameter position.
fn fault_of(e: &Error) -> Fault {
    match *e {
        Error::InvalidInput { name, reason } => Fault {
            status: INVALID_INPUT,
            field: name.into(),
            reason: reason.into(),
            found: None,
        },
        Error::NoValue { reason } => Fault {
            status: NO_VALUE,
            reason: reason.into(),
            ..Fault::default()
        },
        Error::NotConverged { steps } => Fault {
            status: NOT_CONVERGED,
            found: Some(f64::from(steps)),
            ..Fault::default()
        },
        _ => Fault {
            status: UNKNOWN_ERROR,
            ..Fault::default()
        },
    }
}

/// Returns the kind name of a status (the low byte), or `"unknown"`.
fn kind_name(status: i32) -> &'static str {
    usize::try_from(status & 255)
        .ok()
        .and_then(|k| KIND_NAMES.get(k).copied())
        .unwrap_or("unknown")
}

/// Returns the class name of a kind, as `_errors.py` makes it from the kind name.
fn class_name(kind: &str) -> String {
    let name: String = kind
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect::<String>()
            })
        })
        .collect();
    let stem = name.strip_suffix("Error").unwrap_or(&name);
    format!("{stem}Error")
}

/// Makes the exception object of a fault, with the fields that `_errors.ActivityError` sets.
fn exception<'py>(module: &Bound<'py, PyModule>, fault: &Fault) -> PyResult<Bound<'py, PyAny>> {
    let errors = module.getattr("ERRORS")?;
    let class = errors.get_item(fault.status & 255)?;
    let kind = module.getattr("ErrorKind")?.call1((fault.status & 255,))?;
    let kind_name = kind_name(fault.status);
    let message = format!("{kind_name}: {}: {}", fault.field, fault.reason);
    let error = class.call1((message,))?;
    error.setattr("status", fault.status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", fault.field.as_str())?;
    error.setattr("reason", fault.reason.as_str())?;
    let position = fault.status >> 8;
    error.setattr("position", (position != 0).then(|| position - 1))?;
    if let Some(found) = fault.found {
        error.setattr("found", found)?;
    }
    Ok(error)
}

/// Returns the Python exception for a crate error: the class that the ctypes layer raises
/// for the same C status.
///
/// # Errors
///
/// A Python error when the module state is not complete.
fn to_py_err(module: &Bound<'_, PyModule>, e: &Error) -> PyErr {
    match exception(module, &fault_of(e)) {
        Ok(error) => PyErr::from_value(error),
        Err(failure) => failure,
    }
}

/// Raises the exception of a C status with the given details (`found` is optional).
///
/// The test hook for the status-to-class map: the ctypes layer raises `ERRORS[status & 255]`.
#[pyfunction(pass_module)]
#[pyo3(signature = (status, field, reason, found=None))]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    field: String,
    reason: String,
    found: Option<f64>,
) -> PyResult<()> {
    let fault = Fault {
        status,
        field,
        reason,
        found,
    };
    Err(PyErr::from_value(exception(module, &fault)?))
}

/// Raises the exception of a sample crate error of each variant: `invalid_input`, `no_value`
/// or `not_converged`.
#[pyfunction(pass_module)]
fn raise_core_error(module: &Bound<'_, PyModule>, variant: &str) -> PyResult<()> {
    let e = match variant {
        "invalid_input" => Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        },
        "no_value" => Error::NoValue {
            reason: "the result is not a finite value of the type",
        },
        "not_converged" => Error::NotConverged { steps: 3 },
        _ => return Err(PyValueError::new_err(format!("unknown variant {variant}"))),
    };
    Err(to_py_err(module, &e))
}

/// Adds `ErrorKind`, `ActivityError`, the kind classes and the `ERRORS` list to the module.
fn add_errors(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let members = PyDict::new(py);
    for (code, name) in KIND_NAMES.iter().enumerate() {
        members.set_item(name.to_uppercase(), code)?;
    }
    let int_enum = py.import("enum")?.getattr("IntEnum")?;
    let kind = int_enum.call1(("ErrorKind", members))?;
    kind.setattr("__module__", module.name()?)?;
    module.add("ErrorKind", kind)?;

    let type_ = py.get_type::<PyType>();
    let namespace = |doc: &str| -> PyResult<Bound<'_, PyDict>> {
        let dict = PyDict::new(py);
        dict.set_item("__module__", module.name()?)?;
        dict.set_item("__doc__", doc)?;
        Ok(dict)
    };
    let base = type_.call1((
        "ActivityError",
        PyTuple::new(py, [py.get_type::<PyException>()])?,
        namespace("Native status, kind, core name, reason, position and present numeric details.")?,
    ))?;
    let errors = PyList::new(py, [&base])?;
    module.add("ActivityError", &base)?;
    for (code, name) in KIND_NAMES.iter().enumerate().skip(1) {
        let second = match code {
            1 | 4 => py.get_type::<PyValueError>(),
            2 | 3 => py.get_type::<PyArithmeticError>(),
            _ => py.get_type::<PyException>(),
        };
        let class_name = class_name(name);
        let class = type_.call1((
            class_name.as_str(),
            PyTuple::new(py, [base.clone(), second.into_any()])?,
            namespace("A native status of one error kind.")?,
        ))?;
        errors.append(&class)?;
        module.add(class_name.as_str(), class)?;
    }
    module.add("ERRORS", errors)
}

/// The module `pyrmactivity._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_errors(module)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    Ok(())
}
