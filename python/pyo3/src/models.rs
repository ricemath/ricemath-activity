//! The functions of the ctypes package with a model of tables and arrays (`wilson`, `nrtl`,
//! `uniquac`, `unifac`, `unifac_dortmund`) and the pressure functions of `vle`: the same names,
//! parameter names, f64 and f32 forms, results, output writes and errors.

use pyo3::exceptions::{PyKeyError, PyTypeError};
use pyo3::prelude::*;
use pyo3::types::{PyList, PySequence, PyTuple};
use ricemath_activity::{
    Error, Float, Groups, Interaction, nrtl, unifac, unifac_dortmund, uniquac, vle, wilson,
};

use crate::functions::{Params, fail, read_f32, read_f64, write_back};

/// A result type of a function form: how Python values become values of the type.
trait Scalar: Float + Send + Sync + for<'py> IntoPyObject<'py> {
    /// The fill value of a scratch output.
    const ZERO: Self;
    /// Reads a slice input.
    fn read(obj: &Bound<'_, PyAny>) -> PyResult<Vec<Self>>;
    /// Reads one number.
    fn item(obj: &Bound<'_, PyAny>) -> PyResult<Self>;
}

/// Implements [`Scalar`] for one float type with its slice reader.
macro_rules! scalar_type {
    ($t:ty, $read:ident) => {
        impl Scalar for $t {
            const ZERO: Self = 0.0;
            fn read(obj: &Bound<'_, PyAny>) -> PyResult<Vec<Self>> {
                $read(obj)
            }
            fn item(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
                obj.extract()
            }
        }
    };
}
scalar_type!(f64, read_f64);
scalar_type!(f32, read_f32);

/// Makes the C parameter list of a model function: the core names of the model, then the rest.
macro_rules! params {
    ($model:expr; $($rest:literal)*) => {
        &[$model, &["t"], &["x"], &["x_len"], $(&[$rest]),*]
    };
}

/// The core names of the Wilson table.
const WILSON: &[&str] = &["lambda", "n", "a", "b", "e", "f"];
/// The core names of the NRTL model.
const NRTL: &[&str] = &["model", "n", "a", "b", "e", "f", "alpha"];
/// The core names of the UNIQUAC model.
const UNIQUAC: &[&str] = &["model", "n", "a", "b", "e", "f", "r", "q"];
/// The core names of both UNIFAC models.
const UNIFAC: &[&str] = &[
    "model", "n", "m", "r", "q", "main", "nu", "psi", "a", "b", "e", "f",
];

/// The C parameters of the bubble pressure functions.
const BUBBLE: Params = &[
    &["psat"],
    &["psat_len"],
    &["x"],
    &["x_len"],
    &["ln_gamma"],
    &["y"],
    &["y_len"],
    &["out"],
];
/// The C parameters of the dew pressure functions.
const DEW: Params = &[
    &["psat"],
    &["psat_len"],
    &["y"],
    &["y_len"],
    &["ln_gamma"],
    &["work"],
    &["work_len"],
    &["x"],
    &["x_len"],
    &["out"],
];

/// Converts a Python integer as the ctypes `c_size_t` does: modulo the size of `usize`.
fn size(obj: &Bound<'_, PyAny>) -> PyResult<usize> {
    let operator = obj.py().import("operator")?;
    operator.call_method1("and_", (obj, usize::MAX))?.extract()
}

/// Reads a model array. The ctypes layer raises `KeyError` with the parameter name when the
/// argument is not a sequence.
fn model_array<T: Scalar>(obj: &Bound<'_, PyAny>, name: &'static str) -> PyResult<Vec<T>> {
    T::read(obj).map_err(|error| {
        if obj.cast::<PySequence>().is_ok() {
            error
        } else {
            PyKeyError::new_err(name)
        }
    })
}

/// The owned copy of an `Interaction` argument.
struct Table<T> {
    /// Number of rows and columns.
    n: usize,
    /// The coefficient tables a, b, e and f.
    parts: [Vec<T>; 4],
}

impl<T: Scalar> Table<T> {
    /// Reads the attributes of the Python object.
    fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        // The ctypes layer raises TypeError for no table, as its C struct refuses `None`.
        if obj.is_none() {
            return Err(PyTypeError::new_err("an Interaction is needed, not None"));
        }
        let part = |name| T::read(&obj.getattr(name)?);
        let parts = [part("a")?, part("b")?, part("e")?, part("f")?];
        Ok(Self {
            n: size(&obj.getattr("n")?)?,
            parts,
        })
    }

    /// Returns the checked crate view.
    fn view(&self) -> Result<Interaction<'_, T>, Error> {
        let [a, b, e, f] = &self.parts;
        Interaction::new(self.n, a, b, e, f)
    }
}

/// The owned copy of a `Groups` argument.
struct Subgroups<T> {
    /// Number of components and of main groups.
    counts: (usize, usize),
    /// Subgroup volumes, areas and counts.
    values: [Vec<T>; 3],
    /// Main group of each subgroup.
    main: Vec<usize>,
}

impl<T: Scalar> Subgroups<T> {
    /// Reads the attributes of the Python object.
    fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        let part = |name| T::read(&obj.getattr(name)?);
        let values = [part("r")?, part("q")?, part("nu")?];
        let main = obj.getattr("main")?;
        let main = main
            .try_iter()?
            .map(|item| size(&item?))
            .collect::<PyResult<_>>()?;
        Ok(Self {
            counts: (size(&obj.getattr("n")?)?, size(&obj.getattr("m")?)?),
            values,
            main,
        })
    }

    /// Returns the checked crate view.
    fn view(&self) -> Result<Groups<'_, T>, Error> {
        let [r, q, nu] = &self.values;
        Groups::new(self.counts.0, self.counts.1, r, q, &self.main, nu)
    }
}

/// Runs a function with an output slice: on success writes `out`, then `work`, back.
fn vector<'py, T: Scalar>(
    module: &Bound<'py, PyModule>,
    params: Params,
    work: &Bound<'py, PyAny>,
    out: &Bound<'py, PyAny>,
    call: impl FnOnce(&mut [f64], &mut [T]) -> Result<(), Error> + Send,
) -> PyResult<Bound<'py, PyTuple>> {
    let mut scratch = read_f64(work)?;
    // As in the ctypes layer, an `out` that is not a sequence is ignored: the results go to two
    // fresh values, and nothing is written back to the argument.
    let (mut values, echo) = match T::read(out) {
        Ok(values) => (values, true),
        Err(error) if out.cast::<PySequence>().is_ok() => return Err(error),
        Err(_) => (vec![T::ZERO; 2], false),
    };
    module
        .py()
        .detach(|| call(&mut scratch, &mut values))
        .map_err(|e| fail(module, &e, params))?;
    if echo {
        write_back(out, &values)?;
    }
    write_back(work, &scratch)?;
    PyTuple::new(module.py(), values)
}

/// Runs a function with a scalar result.
fn total<T: Scalar>(
    module: &Bound<'_, PyModule>,
    params: Params,
    call: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    module
        .py()
        .detach(call)
        .map_err(|e| fail(module, &e, params))
}

/// The core form of `wilson_ln_gamma`.
type WilsonVector<T> = fn(&Interaction<'_, T>, T, &[T], &mut [f64], &mut [T]) -> Result<(), Error>;
/// The core form of `wilson_gibbs_excess`.
type WilsonTotal<T> = fn(&Interaction<'_, T>, T, &[T]) -> Result<T, Error>;
/// The core form of the NRTL functions with an output slice.
type NrtlVector<T> =
    fn(&Interaction<'_, T>, &[T], T, &[T], &mut [f64], &mut [T]) -> Result<(), Error>;
/// The core form of `nrtl_gibbs_excess`.
type NrtlTotal<T> = fn(&Interaction<'_, T>, &[T], T, &[T]) -> Result<T, Error>;
/// The core form of the UNIQUAC functions with an output slice.
type UniquacVector<T> =
    fn(&[T], &[T], &Interaction<'_, T>, T, &[T], &mut [f64], &mut [T]) -> Result<(), Error>;
/// The core form of `uniquac_gibbs_excess`.
type UniquacTotal<T> = fn(&[T], &[T], &Interaction<'_, T>, T, &[T]) -> Result<T, Error>;
/// The core form of the UNIFAC functions with an output slice.
type UnifacVector<T> =
    fn(&Groups<'_, T>, &Interaction<'_, T>, T, &[T], &mut [f64], &mut [T]) -> Result<(), Error>;
/// The core form of the UNIFAC excess Gibbs energies.
type UnifacTotal<T> =
    fn(&Groups<'_, T>, &Interaction<'_, T>, T, &[T], &mut [f64]) -> Result<T, Error>;

/// The marshaling of `wilson_ln_gamma`.
fn wilson_vector<'py, T: Scalar>(
    (module, core): (&Bound<'py, PyModule>, WilsonVector<T>),
    lambda: &Bound<'py, PyAny>,
    t: T,
    x: &Bound<'py, PyAny>,
    work: &Bound<'py, PyAny>,
    out: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let (table, x) = (Table::<T>::read(lambda)?, T::read(x)?);
    let params = params!(WILSON; "work" "work_len" "out" "out_len");
    vector(module, params, work, out, |work, out| {
        core(&table.view()?, t, &x, work, out)
    })
}

/// The marshaling of `wilson_gibbs_excess`.
fn wilson_total<T: Scalar>(
    (module, core): (&Bound<'_, PyModule>, WilsonTotal<T>),
    lambda: &Bound<'_, PyAny>,
    t: T,
    x: &Bound<'_, PyAny>,
) -> PyResult<T> {
    let (table, x) = (Table::<T>::read(lambda)?, T::read(x)?);
    total(module, params!(WILSON; "out"), || {
        core(&table.view()?, t, &x)
    })
}

/// The marshaling of the NRTL functions with an output slice.
fn nrtl_vector<'py, T: Scalar>(
    (module, core): (&Bound<'py, PyModule>, NrtlVector<T>),
    tau: &Bound<'py, PyAny>,
    alpha: &Bound<'py, PyAny>,
    t: T,
    x: &Bound<'py, PyAny>,
    work: &Bound<'py, PyAny>,
    out: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let table = Table::<T>::read(tau)?;
    let (alpha, x) = (model_array::<T>(alpha, "alpha")?, T::read(x)?);
    let params = params!(NRTL; "work" "work_len" "out" "out_len");
    vector(module, params, work, out, |work, out| {
        core(&table.view()?, &alpha, t, &x, work, out)
    })
}

/// The marshaling of `nrtl_gibbs_excess`.
fn nrtl_total<T: Scalar>(
    (module, core): (&Bound<'_, PyModule>, NrtlTotal<T>),
    tau: &Bound<'_, PyAny>,
    alpha: &Bound<'_, PyAny>,
    t: T,
    x: &Bound<'_, PyAny>,
) -> PyResult<T> {
    let table = Table::<T>::read(tau)?;
    let (alpha, x) = (model_array::<T>(alpha, "alpha")?, T::read(x)?);
    total(module, params!(NRTL; "out"), || {
        core(&table.view()?, &alpha, t, &x)
    })
}

/// The marshaling of the UNIQUAC functions with an output slice.
fn uniquac_vector<'py, T: Scalar>(
    (module, core): (&Bound<'py, PyModule>, UniquacVector<T>),
    r: &Bound<'py, PyAny>,
    q: &Bound<'py, PyAny>,
    tau: &Bound<'py, PyAny>,
    t: T,
    x: &Bound<'py, PyAny>,
    work: &Bound<'py, PyAny>,
    out: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let table = Table::<T>::read(tau)?;
    let (r, q) = (model_array::<T>(r, "r")?, model_array::<T>(q, "q")?);
    let x = T::read(x)?;
    let params = params!(UNIQUAC; "work" "work_len" "out" "out_len");
    vector(module, params, work, out, |work, out| {
        core(&r, &q, &table.view()?, t, &x, work, out)
    })
}

/// The marshaling of `uniquac_gibbs_excess`.
fn uniquac_total<T: Scalar>(
    (module, core): (&Bound<'_, PyModule>, UniquacTotal<T>),
    r: &Bound<'_, PyAny>,
    q: &Bound<'_, PyAny>,
    tau: &Bound<'_, PyAny>,
    t: T,
    x: &Bound<'_, PyAny>,
) -> PyResult<T> {
    let table = Table::<T>::read(tau)?;
    let (r, q) = (model_array::<T>(r, "r")?, model_array::<T>(q, "q")?);
    let x = T::read(x)?;
    total(module, params!(UNIQUAC; "out"), || {
        core(&r, &q, &table.view()?, t, &x)
    })
}

/// The marshaling of the UNIFAC functions with an output slice.
fn unifac_vector<'py, T: Scalar>(
    (module, core): (&Bound<'py, PyModule>, UnifacVector<T>),
    groups: &Bound<'py, PyAny>,
    psi: &Bound<'py, PyAny>,
    t: T,
    x: &Bound<'py, PyAny>,
    work: &Bound<'py, PyAny>,
    out: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let x = T::read(x)?;
    let (groups, table) = (Subgroups::<T>::read(groups)?, Table::<T>::read(psi)?);
    let params = params!(UNIFAC; "work" "work_len" "out" "out_len");
    vector(module, params, work, out, |work, out| {
        core(&groups.view()?, &table.view()?, t, &x, work, out)
    })
}

/// The marshaling of the UNIFAC excess Gibbs energies; on success writes `work` back.
fn unifac_total<'py, T: Scalar>(
    (module, core): (&Bound<'py, PyModule>, UnifacTotal<T>),
    groups: &Bound<'py, PyAny>,
    psi: &Bound<'py, PyAny>,
    t: T,
    x: &Bound<'py, PyAny>,
    work: &Bound<'py, PyAny>,
) -> PyResult<T> {
    let (x, mut scratch) = (T::read(x)?, read_f64(work)?);
    let (groups, table) = (Subgroups::<T>::read(groups)?, Table::<T>::read(psi)?);
    let value = total(module, params!(UNIFAC; "work" "work_len" "out"), || {
        core(&groups.view()?, &table.view()?, t, &x, &mut scratch)
    })?;
    write_back(work, &scratch)?;
    Ok(value)
}

/// Makes the crate activity callback of a Python callable `ln_gamma(x, out)`. The first Python
/// error is kept in `failure`, and the crate call stops with `no_value`, as in the C library.
fn activity<T: Scalar>(
    ln_gamma: &Bound<'_, PyAny>,
    failure: &mut Option<PyErr>,
) -> impl FnMut(&[T], &mut [T]) -> Result<(), Error> {
    move |x, target| {
        let mut call = || -> PyResult<()> {
            let py = ln_gamma.py();
            let result = PyList::new(py, target.iter().copied())?;
            ln_gamma.call1((PyList::new(py, x.iter().copied())?, &result))?;
            for (i, slot) in target.iter_mut().enumerate() {
                *slot = T::item(&result.get_item(i)?)?;
            }
            Ok(())
        };
        call().map_err(|error| {
            failure.get_or_insert(error);
            Error::NoValue {
                reason: "activity callback failed",
            }
        })
    }
}

/// The bubble pressure; on success writes the vapor fractions into `y`.
fn bubble<T: Scalar>(
    module: &Bound<'_, PyModule>,
    psat: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
    ln_gamma: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
) -> PyResult<T> {
    let (psat, x, mut fractions) = (T::read(psat)?, T::read(x)?, T::read(y)?);
    let mut failure = None;
    let callback = activity(ln_gamma, &mut failure);
    let result = vle::bubble_pressure(&psat, &x, callback, &mut fractions);
    if let Some(error) = failure {
        return Err(error);
    }
    let value = result.map_err(|e| fail(module, &e, BUBBLE))?;
    write_back(y, &fractions)?;
    Ok(value)
}

/// The dew pressure; on success writes the liquid fractions into `x`, then `work`.
fn dew<T: Scalar>(
    module: &Bound<'_, PyModule>,
    psat: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    ln_gamma: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
) -> PyResult<T> {
    let (psat, y) = (T::read(psat)?, T::read(y)?);
    let (mut scratch, mut fractions) = (T::read(work)?, T::read(x)?);
    let mut failure = None;
    let callback = activity(ln_gamma, &mut failure);
    let result = vle::dew_pressure(&psat, &y, callback, &mut scratch, &mut fractions);
    if let Some(error) = failure {
        return Err(error);
    }
    let value = result.map_err(|e| fail(module, &e, DEW))?;
    write_back(x, &fractions)?;
    write_back(work, &scratch)?;
    Ok(value)
}

/// Makes the f64 and f32 forms of a model function: the arguments before and after `t`.
macro_rules! forms {
    (
        $name:ident $f32:ident, $module:ident :: $core:ident, $marshal:ident,
        $before:tt, $after:tt, $kind:ident
    ) => {
        forms!(@$kind $name, f64, $module::$core, $marshal, $before, $after);
        forms!(@$kind $f32, f32, $module::$core, $marshal, $before, $after);
    };
    (@tuple $name:ident, $t:ty, $core:path, $marshal:ident,
     ($($before:ident),*), ($($after:ident),*)) => {
        /// A model function with an output slice; returns the output as a tuple.
        #[pyfunction(pass_module)]
        fn $name<'py>(
            module: &Bound<'py, PyModule>,
            $($before: &Bound<'py, PyAny>,)*
            t: $t,
            $($after: &Bound<'py, PyAny>,)*
        ) -> PyResult<Bound<'py, PyTuple>> {
            $marshal((module, $core), $($before,)* t, $($after,)*)
        }
    };
    (@number $name:ident, $t:ty, $core:path, $marshal:ident,
     ($($before:ident),*), ($($after:ident),*)) => {
        /// A model function with a scalar result.
        #[pyfunction(pass_module)]
        fn $name<'py>(
            module: &Bound<'py, PyModule>,
            $($before: &Bound<'py, PyAny>,)*
            t: $t,
            $($after: &Bound<'py, PyAny>,)*
        ) -> PyResult<$t> {
            $marshal((module, $core), $($before,)* t, $($after,)*)
        }
    };
}

forms!(wilson_ln_gamma wilson_ln_gamma_f32, wilson::wilson_ln_gamma,
    wilson_vector, (lambda_), (x, work, out), tuple);
forms!(wilson_gibbs_excess wilson_gibbs_excess_f32, wilson::wilson_gibbs_excess,
    wilson_total, (lambda_), (x), number);
forms!(nrtl_ln_gamma nrtl_ln_gamma_f32, nrtl::nrtl_ln_gamma,
    nrtl_vector, (tau, alpha), (x, work, out), tuple);
forms!(nrtl_ln_gamma_dn nrtl_ln_gamma_dn_f32, nrtl::nrtl_ln_gamma_dn,
    nrtl_vector, (tau, alpha), (x, work, out), tuple);
forms!(nrtl_gibbs_excess nrtl_gibbs_excess_f32, nrtl::nrtl_gibbs_excess,
    nrtl_total, (tau, alpha), (x), number);
forms!(uniquac_ln_gamma uniquac_ln_gamma_f32, uniquac::uniquac_ln_gamma,
    uniquac_vector, (r, q, tau), (x, work, out), tuple);
forms!(uniquac_ln_gamma_dn uniquac_ln_gamma_dn_f32, uniquac::uniquac_ln_gamma_dn,
    uniquac_vector, (r, q, tau), (x, work, out), tuple);
forms!(uniquac_gibbs_excess uniquac_gibbs_excess_f32, uniquac::uniquac_gibbs_excess,
    uniquac_total, (r, q, tau), (x), number);
forms!(unifac_ln_gamma unifac_ln_gamma_f32, unifac::unifac_ln_gamma,
    unifac_vector, (groups, psi), (x, work, out), tuple);
forms!(unifac_gibbs_excess unifac_gibbs_excess_f32, unifac::unifac_gibbs_excess,
    unifac_total, (groups, psi), (x, work), number);
forms!(unifac_dortmund_ln_gamma unifac_dortmund_ln_gamma_f32,
    unifac_dortmund::unifac_dortmund_ln_gamma,
    unifac_vector, (groups, psi), (x, work, out), tuple);
forms!(unifac_dortmund_gibbs_excess unifac_dortmund_gibbs_excess_f32,
    unifac_dortmund::unifac_dortmund_gibbs_excess,
    unifac_total, (groups, psi), (x, work), number);

/// Makes the f64 or f32 forms of the three functions with no temperature.
macro_rules! other_forms {
    ($t:ty, $work_len:ident, $bubble:ident, $dew:ident) => {
        /// The UNIFAC scratch length; the arguments convert as the ctypes `c_size_t`.
        #[pyfunction]
        fn $work_len(n: &Bound<'_, PyAny>, g: &Bound<'_, PyAny>) -> PyResult<usize> {
            Ok(unifac::unifac_work_len(size(n)?, size(g)?))
        }

        /// The bubble pressure.
        #[pyfunction(pass_module)]
        fn $bubble(
            module: &Bound<'_, PyModule>,
            psat: &Bound<'_, PyAny>,
            x: &Bound<'_, PyAny>,
            ln_gamma: &Bound<'_, PyAny>,
            y: &Bound<'_, PyAny>,
        ) -> PyResult<$t> {
            bubble(module, psat, x, ln_gamma, y)
        }

        /// The dew pressure.
        #[pyfunction(pass_module)]
        fn $dew(
            module: &Bound<'_, PyModule>,
            psat: &Bound<'_, PyAny>,
            y: &Bound<'_, PyAny>,
            ln_gamma: &Bound<'_, PyAny>,
            work: &Bound<'_, PyAny>,
            x: &Bound<'_, PyAny>,
        ) -> PyResult<$t> {
            dew(module, psat, y, ln_gamma, work, x)
        }
    };
}
other_forms!(f64, unifac_work_len, bubble_pressure, dew_pressure);
other_forms!(
    f32,
    unifac_work_len_f32,
    bubble_pressure_f32,
    dew_pressure_f32
);

/// Adds each listed function to the module.
macro_rules! add {
    ($module:ident, $($name:ident)*) => {
        $($module.add_function(wrap_pyfunction!($name, $module)?)?;)*
    };
}

/// Adds the public functions of this source module.
pub(crate) fn add_functions(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module,
        wilson_ln_gamma wilson_ln_gamma_f32 wilson_gibbs_excess wilson_gibbs_excess_f32
        nrtl_ln_gamma nrtl_ln_gamma_f32 nrtl_ln_gamma_dn nrtl_ln_gamma_dn_f32
        nrtl_gibbs_excess nrtl_gibbs_excess_f32
        uniquac_ln_gamma uniquac_ln_gamma_f32 uniquac_ln_gamma_dn uniquac_ln_gamma_dn_f32
        uniquac_gibbs_excess uniquac_gibbs_excess_f32
        unifac_ln_gamma unifac_ln_gamma_f32 unifac_gibbs_excess unifac_gibbs_excess_f32
        unifac_dortmund_ln_gamma unifac_dortmund_ln_gamma_f32
        unifac_dortmund_gibbs_excess unifac_dortmund_gibbs_excess_f32
        unifac_work_len unifac_work_len_f32
        bubble_pressure bubble_pressure_f32 dew_pressure dew_pressure_f32
    );
    Ok(())
}
