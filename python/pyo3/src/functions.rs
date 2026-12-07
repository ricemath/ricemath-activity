//! The public functions of the ctypes package, by source module: the same names, parameter
//! names and f64 and f32 forms. Slices come through the buffer protocol (or any sequence of
//! numbers, as the ctypes layer accepts); the GIL is released around the pure math.

use pyo3::buffer::PyBuffer;
use pyo3::prelude::*;
use pyo3::types::{PyList, PySlice, PyTuple};
use ricemath_activity::{Error, binary, regular};

use crate::{Fault, exception, fault_of};

/// The core names of each C parameter, in C order: the position of the group that holds the
/// name of an `invalid_input` error is the position in the status, as the C library sets it.
type Params = &'static [&'static [&'static str]];

/// The C parameters of the binary functions.
const BINARY: Params = &[&["a12"], &["a21"], &["x1"], &["out"]];
/// The C parameters of the regular functions with an output slice.
const REGULAR_VECTOR: Params = &[
    &["model", "v", "delta"],
    &["t"],
    &["x"],
    &["x_len"],
    &["out"],
    &["out_len"],
];
/// The C parameters of the regular functions with a scalar output.
const REGULAR_SCALAR: Params = &[
    &["model", "v", "delta"],
    &["t"],
    &["x"],
    &["x_len"],
    &["out"],
];

/// Returns the Python exception of a crate error, with the status that the C library sets.
fn fail(module: &Bound<'_, PyModule>, e: &Error, params: Params) -> PyErr {
    let (kind, field, reason, found): Fault<'static> = fault_of(e);
    let position = params.iter().position(|p| p.contains(&field));
    let status = match (kind, position.and_then(|p| i32::try_from(p).ok())) {
        (1, Some(p)) => p
            .checked_add(1)
            .and_then(|p| p.checked_mul(256))
            .map_or(kind, |p| p + kind),
        _ => kind,
    };
    match exception(module, (status, field, reason, found)) {
        Ok(error) => PyErr::from_value(error),
        Err(error) => error,
    }
}

/// Makes the reader of one slice element type: a buffer of that exact item format, else any
/// sequence of numbers (as the ctypes layer converts each item).
macro_rules! reader {
    ($name:ident, $t:ty) => {
        /// Reads a slice input through the buffer protocol, else as a sequence of numbers.
        fn $name(obj: &Bound<'_, PyAny>) -> PyResult<Vec<$t>> {
            match PyBuffer::<$t>::get(obj) {
                Ok(buffer) => buffer.to_vec(obj.py()),
                Err(_) => obj.extract::<Vec<$t>>(),
            }
        }
    };
}
reader!(read_f64, f64);
reader!(read_f32, f32);

/// Writes the results back into the caller's output sequence, as the ctypes layer does.
fn write_back<T: for<'py> IntoPyObject<'py> + Copy>(
    out: &Bound<'_, PyAny>,
    values: &[T],
) -> PyResult<()> {
    let py = out.py();
    out.set_item(PySlice::full(py), PyList::new(py, values.iter().copied())?)
}

/// Makes the f64 and f32 forms of one binary function.
macro_rules! binary_fn {
    ($name:ident, $f32:ident, $core:path, pair) => {
        binary_fn!(@one $name, f64, $core, pair);
        binary_fn!(@one $f32, f32, $core, pair);
    };
    ($name:ident, $f32:ident, $core:path, scalar) => {
        binary_fn!(@one $name, f64, $core, scalar);
        binary_fn!(@one $f32, f32, $core, scalar);
    };
    (@one $name:ident, $t:ty, $core:path, pair) => {
        /// A binary model function; errors raise the ctypes error classes.
        #[pyfunction(pass_module)]
        fn $name(module: &Bound<'_, PyModule>, a12: $t, a21: $t, x1: $t) -> PyResult<($t, $t)> {
            match module.py().detach(|| $core(a12, a21, x1)) {
                Ok([g1, g2]) => Ok((g1, g2)),
                Err(e) => Err(fail(module, &e, BINARY)),
            }
        }
    };
    (@one $name:ident, $t:ty, $core:path, scalar) => {
        /// A binary model function; errors raise the ctypes error classes.
        #[pyfunction(pass_module)]
        fn $name(module: &Bound<'_, PyModule>, a12: $t, a21: $t, x1: $t) -> PyResult<$t> {
            module
                .py()
                .detach(|| $core(a12, a21, x1))
                .map_err(|e| fail(module, &e, BINARY))
        }
    };
}
binary_fn!(
    margules_ln_gamma,
    margules_ln_gamma_f32,
    binary::margules_ln_gamma,
    pair
);
binary_fn!(
    margules_gibbs_excess,
    margules_gibbs_excess_f32,
    binary::margules_gibbs_excess,
    scalar
);
binary_fn!(
    van_laar_ln_gamma,
    van_laar_ln_gamma_f32,
    binary::van_laar_ln_gamma,
    pair
);
binary_fn!(
    van_laar_gibbs_excess,
    van_laar_gibbs_excess_f32,
    binary::van_laar_gibbs_excess,
    scalar
);
binary_fn!(
    margules_ln_gamma_dx,
    margules_ln_gamma_dx_f32,
    binary::margules_ln_gamma_dx,
    pair
);
binary_fn!(
    margules_stability,
    margules_stability_f32,
    binary::margules_stability,
    scalar
);
binary_fn!(
    van_laar_ln_gamma_dx,
    van_laar_ln_gamma_dx_f32,
    binary::van_laar_ln_gamma_dx,
    pair
);
binary_fn!(
    van_laar_stability,
    van_laar_stability_f32,
    binary::van_laar_stability,
    scalar
);

/// Makes the f64 and f32 forms of one regular solution function.
macro_rules! regular_fn {
    ($name:ident, $f32:ident, $core:path, $kind:ident) => {
        regular_fn!(@$kind $name, f64, read_f64, $core);
        regular_fn!(@$kind $f32, f32, read_f32, $core);
    };
    (@vector $name:ident, $t:ty, $read:ident, $core:path) => {
        /// A regular solution function with an output slice; returns the output as a tuple.
        #[pyfunction(pass_module)]
        fn $name<'py>(
            module: &Bound<'py, PyModule>,
            v: &Bound<'py, PyAny>,
            delta: &Bound<'py, PyAny>,
            t: $t,
            x: &Bound<'py, PyAny>,
            out: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyTuple>> {
            let (v, delta, x, mut values) = ($read(v)?, $read(delta)?, $read(x)?, $read(out)?);
            module
                .py()
                .detach(|| $core(&v, &delta, t, &x, &mut values))
                .map_err(|e| fail(module, &e, REGULAR_VECTOR))?;
            write_back(out, &values)?;
            PyTuple::new(module.py(), values)
        }
    };
    (@scalar $name:ident, $t:ty, $read:ident, $core:path) => {
        /// A regular solution function with a scalar result.
        #[pyfunction(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            v: &Bound<'_, PyAny>,
            delta: &Bound<'_, PyAny>,
            t: $t,
            x: &Bound<'_, PyAny>,
        ) -> PyResult<$t> {
            let (v, delta, x) = ($read(v)?, $read(delta)?, $read(x)?);
            module
                .py()
                .detach(|| $core(&v, &delta, t, &x))
                .map_err(|e| fail(module, &e, REGULAR_SCALAR))
        }
    };
}
regular_fn!(
    regular_ln_gamma,
    regular_ln_gamma_f32,
    regular::regular_ln_gamma,
    vector
);
regular_fn!(
    regular_gibbs_excess,
    regular_gibbs_excess_f32,
    regular::regular_gibbs_excess,
    scalar
);
regular_fn!(
    regular_flory_huggins_ln_gamma,
    regular_flory_huggins_ln_gamma_f32,
    regular::regular_flory_huggins_ln_gamma,
    vector
);
regular_fn!(
    regular_flory_huggins_gibbs_excess,
    regular_flory_huggins_gibbs_excess_f32,
    regular::regular_flory_huggins_gibbs_excess,
    scalar
);
regular_fn!(
    regular_ln_gamma_dn,
    regular_ln_gamma_dn_f32,
    regular::regular_ln_gamma_dn,
    vector
);
regular_fn!(
    regular_flory_huggins_ln_gamma_dn,
    regular_flory_huggins_ln_gamma_dn_f32,
    regular::regular_flory_huggins_ln_gamma_dn,
    vector
);

/// Adds the functions of one list to the module.
macro_rules! add {
    ($module:ident, $($f:ident),* $(,)?) => {
        $( $module.add_function(wrap_pyfunction!($f, $module)?)?; )*
    };
}

/// Adds the public functions of the source modules `binary` and `regular`.
pub(crate) fn add_functions(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(
        module,
        margules_ln_gamma,
        margules_ln_gamma_f32,
        margules_gibbs_excess,
        margules_gibbs_excess_f32,
        van_laar_ln_gamma,
        van_laar_ln_gamma_f32,
        van_laar_gibbs_excess,
        van_laar_gibbs_excess_f32,
        margules_ln_gamma_dx,
        margules_ln_gamma_dx_f32,
        margules_stability,
        margules_stability_f32,
        van_laar_ln_gamma_dx,
        van_laar_ln_gamma_dx_f32,
        van_laar_stability,
        van_laar_stability_f32,
        regular_ln_gamma,
        regular_ln_gamma_f32,
        regular_gibbs_excess,
        regular_gibbs_excess_f32,
        regular_flory_huggins_ln_gamma,
        regular_flory_huggins_ln_gamma_f32,
        regular_flory_huggins_gibbs_excess,
        regular_flory_huggins_gibbs_excess_f32,
        regular_ln_gamma_dn,
        regular_ln_gamma_dn_f32,
        regular_flory_huggins_ln_gamma_dn,
        regular_flory_huggins_ln_gamma_dn_f32,
    );
    Ok(())
}
