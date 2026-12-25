//! The pyo3 module `pyrmathactivity._native_pyo3`, with the exception classes of
//! `python/pyrmathactivity/_errors.py` (the same objects when that module imports); the class for a
//! status is `ERRORS[status & 255]`.

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple, PyType};
use ricemath_activity::Error;

mod functions;
mod keep;

/// The C status kinds 0 to 9, by number (the `rm_activity_error_kind_name` texts).
const KINDS: &str = "ok invalid_input no_value not_converged null_pointer panic unknown_error \
                    bad_std_dev bad_correlation unavailable";
/// The class names of the kinds 1 to 9, as `_errors.py` makes them from the kind names.
const CLASSES: &str = "InvalidInputError NoValueError NotConvergedError NullPointerError \
                       PanicError UnknownError BadStdDevError BadCorrelationError UnavailableError";

/// The details of one failed call, as the C `rm_activity_error_detail`: the status (the kind in
/// the low byte, the parameter position plus 1 above it), the field, the reason and the found value.
pub(crate) type Fault<'a> = (i32, &'a str, &'a str, Option<u64>);

/// Returns the fault that the C library records for a crate error with no parameter position:
/// status 1 `invalid_input`, 2 `no_value`, 3 `not_converged`, else 6 `unknown_error`.
pub(crate) fn fault_of(e: &Error) -> Fault<'static> {
    match *e {
        Error::InvalidInput { name, reason } => (1, name, reason, None),
        Error::NoValue { reason } => (2, "", reason, None),
        Error::NotConverged { steps } => (3, "", "", Some(u64::from(steps))),
        _ => (6, "", "", None),
    }
}

/// Makes the exception object of a fault, with the fields that `_errors.ActivityError` sets.
pub(crate) fn exception<'py>(
    module: &Bound<'py, PyModule>,
    fault: Fault<'_>,
) -> PyResult<Bound<'py, PyAny>> {
    let (status, field, reason, found) = fault;
    let code = status & 255;
    let class = module.getattr("ERRORS")?.get_item(code)?;
    let kind = module.getattr("ErrorKind")?.call1((code,))?;
    let kind_name = usize::try_from(code)
        .ok()
        .and_then(|k| KINDS.split(' ').nth(k));
    let kind_name = kind_name.unwrap_or("unknown");
    // `__new__` only: the `_errors.ActivityError` initializer reads a C detail record, and the
    // fields come from the fault here. `BaseException.__new__` sets `args` to the message.
    let message = format!("{kind_name}: {field}: {reason}");
    let error = class.call_method1("__new__", (&class, message))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", field)?;
    error.setattr("reason", reason)?;
    let position = status >> 8;
    error.setattr("position", (position != 0).then(|| position - 1))?;
    if let Some(found) = found {
        error.setattr("found", found)?;
    }
    Ok(error)
}

/// Raises the exception of a fault `(status, field, reason, found)`.
///
/// The test hook for the status-to-class map: the ctypes layer raises `ERRORS[status & 255]`.
#[pyfunction(pass_module)]
fn raise_status(module: &Bound<'_, PyModule>, fault: Fault<'_>) -> PyResult<()> {
    Err(PyErr::from_value(exception(module, fault)?))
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
    Err(PyErr::from_value(exception(module, fault_of(&e))?))
}

/// Adds `ErrorKind`, `ActivityError`, the kind classes and the `ERRORS` list to the module.
///
/// When `pyrmathactivity._errors` imports, the module uses those same classes, so that one
/// `except pyrmathactivity.ActivityError` catches the errors of both bindings. Else (no C library)
/// it makes classes with the same names, bases and order.
fn add_errors(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    if let Ok(shared) = py.import("pyrmathactivity._errors") {
        for name in ["ErrorKind", "ActivityError", "ERRORS"]
            .into_iter()
            .chain(CLASSES.split_whitespace())
        {
            module.add(name, shared.getattr(name)?)?;
        }
        return Ok(());
    }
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
            1 | 4 | 7 | 8 => py.get_type::<PyValueError>(),
            2 | 3 | 9 => py.get_type::<PyArithmeticError>(),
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

/// Adds each public name of the ctypes layer that has no native form here: the same objects, so
/// names, arguments, errors and results are equal. Wilson and the scalar electrolyte functions
/// use this registration. Those functions run through the C library.
/// With no C library (the ctypes layer does not import) the module has its native names only.
fn add_ctypes_names(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let Ok(ctypes) = py.import("pyrmathactivity._functions") else {
        return Ok(());
    };
    let native = py.import("pyrmathactivity._native")?;
    let not_found = native.getattr("LibraryNotFoundError")?;
    module.add("LibraryNotFoundError", not_found)?;
    let table: Vec<(String, String)> = ctypes.getattr("ALL_FUNCTIONS")?.extract()?;
    let functions = table
        .iter()
        .flat_map(|(name, _)| [name.clone(), format!("{name}_f32")]);
    for name in functions.chain(["Groups".into(), "Interaction".into()]) {
        if !module.hasattr(name.as_str())? {
            module.add(name.as_str(), ctypes.getattr(name.as_str())?)?;
        }
    }
    Ok(())
}

/// The module `pyrmathactivity._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_errors(module)?;
    functions::add_functions(module)?;
    add_ctypes_names(module)?;
    module.add("__version__", ricemath_activity::VERSION)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)
}
