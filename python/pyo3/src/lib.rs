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
const KINDS: &str = "ok invalid_input no_value not_converged null_pointer panic unknown_error";
/// The class names of the kinds 1 to 6, as `_errors.py` makes them from the kind names.
const CLASSES: &str = "InvalidInputError NoValueError NotConvergedError NullPointerError \
                       PanicError UnknownError";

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
    found: Option<u64>,
}

/// Returns the fault that the C library records for a crate error with no parameter position:
/// status 1 `invalid_input`, 2 `no_value`, 3 `not_converged`, else 6 `unknown_error`.
fn fault_of(e: &Error) -> Fault {
    match *e {
        Error::InvalidInput { name, reason } => Fault {
            status: 1,
            field: name.into(),
            reason: reason.into(),
            found: None,
        },
        Error::NoValue { reason } => Fault {
            status: 2,
            reason: reason.into(),
            ..Fault::default()
        },
        Error::NotConverged { steps } => Fault {
            status: 3,
            found: Some(u64::from(steps)),
            ..Fault::default()
        },
        _ => Fault {
            status: 6,
            ..Fault::default()
        },
    }
}

/// Makes the exception object of a fault, with the fields that `_errors.ActivityError` sets.
fn exception<'py>(module: &Bound<'py, PyModule>, fault: &Fault) -> PyResult<Bound<'py, PyAny>> {
    let code = fault.status & 255;
    let class = module.getattr("ERRORS")?.get_item(code)?;
    let kind = module.getattr("ErrorKind")?.call1((code,))?;
    let kind_name = usize::try_from(code)
        .ok()
        .and_then(|k| KINDS.split(' ').nth(k));
    let kind_name = kind_name.unwrap_or("unknown");
    let error = class.call1((format!("{kind_name}: {}: {}", fault.field, fault.reason),))?;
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
    found: Option<u64>,
) -> PyResult<()> {
    Err(PyErr::from_value(exception(
        module,
        &Fault {
            status,
            field,
            reason,
            found,
        },
    )?))
}

/// Raises the exception of a sample crate error of each variant: `invalid_input`, `no_value`
/// or `not_converged`. The class is the one that the ctypes layer raises for the same C status.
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
    Err(PyErr::from_value(exception(module, &fault_of(&e))?))
}

/// Adds `ErrorKind`, `ActivityError`, the kind classes and the `ERRORS` list to the module.
fn add_errors(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let members = PyDict::new(py);
    for (code, name) in KINDS.split(' ').enumerate() {
        members.set_item(name.to_uppercase(), code)?;
    }
    let kind = py
        .import("enum")?
        .getattr("IntEnum")?
        .call1(("ErrorKind", members))?;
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
    for (code, class_name) in CLASSES.split_whitespace().enumerate() {
        let second = match code + 1 {
            1 | 4 => py.get_type::<PyValueError>(),
            2 | 3 => py.get_type::<PyArithmeticError>(),
            _ => py.get_type::<PyException>(),
        };
        let bases = PyTuple::new(py, [base.clone(), second.into_any()])?;
        let class = type_.call1((
            class_name,
            bases,
            namespace("A native status of one error kind.")?,
        ))?;
        errors.append(&class)?;
        module.add(class_name, class)?;
    }
    module.add("ERRORS", errors)
}

/// The module `pyrmactivity._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_errors(module)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)
}
