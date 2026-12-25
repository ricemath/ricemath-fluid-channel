//! Python module `pyrmathfluidchannel._native_pyo3`: the exception classes of the package and the map
//! from a core error to the class that the ctypes layer raises for the same C status.
//!
//! The classes are made at module start with the built-in `type`, with the same names, bases,
//! annotated fields and status numbers as `python/pyrmathfluidchannel/_errors.py`.

use pyo3::exceptions::{PyArithmeticError, PyException, PyIndexError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple, PyType};
use ricemath_fluid_channel::Error;

mod expansion;
mod functions;
mod keep;

/// Name of the module that holds the classes.
const MODULE: &str = "pyrmathfluidchannel._native_pyo3";

/// Kind names of the C library, for the kind numbers 0 to 7 (low byte of a status).
const KINDS: &str = "ok invalid_input out_of_range no_value no_convergence null_pointer panic \
                     unknown_error";

/// Class names of kinds 1 to 7: the kind name without `_error`, in title case, plus `Error`.
const CLASSES: &str = "InvalidInputError OutOfRangeError NoValueError NoConvergenceError \
                       NullPointerError PanicError UnknownError";

/// Fields of the detail, in the order of the bits of `set`.
const DETAIL_FIELDS: &str = "expected found index expected_value found_value";

/// Kind number of `unknown_error`, the class of every low byte above it.
const UNKNOWN_ERROR: i32 = 7;

/// The C kind name of a full status: the name of its low byte, or `unknown`.
fn kind_name(status: i32) -> &'static str {
    usize::try_from(status & 255)
        .ok()
        .and_then(|kind| KINDS.split(' ').nth(kind))
        .unwrap_or("unknown")
}

/// The core field names inside a C parameter, as the C library maps them.
fn fields(parameter: &str) -> &'static [&'static str] {
    match parameter {
        "section" => &["width", "bottom_width", "side_slope", "diameter", "kind"],
        "depths_len" => &["depths"],
        "reach" => &["discharge", "n", "slope", "k", "g"],
        "culvert" => &[
            "diameter",
            "span",
            "rise",
            "length",
            "n",
            "entrance_loss",
            "barrel",
        ],
        _ => &[],
    }
}

/// The status, field name and reason of a core error. The status is the kind plus 256 times the
/// 1-based position in `params` of the first parameter that is the field or that holds it.
fn parts(error: &Error, params: &[&str]) -> (i32, &'static str, &'static str) {
    let at = |kind: i32, name: &str| {
        (1..)
            .zip(params)
            .find(|(_, param)| **param == name || fields(param).contains(&name))
            .map_or(kind, |(position, _)| kind + 256 * position)
    };
    match error {
        Error::InvalidInput { name, reason } => (at(1, name), name, reason),
        Error::OutOfRange { name, reason } => (at(2, name), name, reason),
        Error::NoValue { reason } => (3, "", reason),
        Error::NoConvergence { reason } => (4, "", reason),
        _ => (UNKNOWN_ERROR, "", ""),
    }
}

/// Make the exception for a full status, with the class that the ctypes layer selects:
/// `ERRORS[min(status & 255, 7)]`.
fn exception(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<PyErr> {
    let errors = py.import(MODULE)?.getattr("ERRORS")?;
    let class = errors.get_item(usize::try_from((status & 255).min(UNKNOWN_ERROR)).unwrap_or(0))?;
    let kind = kind_name(status);
    let instance = class.call1((format!("{kind}: {name}: {reason}"),))?;
    instance.setattr("status", status)?;
    instance.setattr("kind", status & 255)?;
    instance.setattr("kind_name", kind)?;
    instance.setattr("name", name)?;
    instance.setattr("reason", reason)?;
    instance.setattr("position", (status >= 256).then_some((status >> 8) - 1))?;
    for field in DETAIL_FIELDS.split(' ') {
        instance.setattr(field, py.None())?;
    }
    Ok(PyErr::from_value(instance))
}

/// Turn a core error into the Python exception of its C status; `params` are the C parameter
/// names of the call, in order, which give the position part of the status. If the module or a
/// class cannot be read, the result is that error of Python.
#[must_use]
pub fn to_pyerr(py: Python<'_>, error: &Error, params: &[&str]) -> PyErr {
    let (status, name, reason) = parts(error, params);
    exception(py, status, name, reason).unwrap_or_else(|failure| failure)
}

/// Raise the exception of a sample core error, one of each variant by `index` (0 to 3), with the
/// C parameter names `params`. Test hook of the status map.
#[pyfunction]
fn raise_sample(py: Python<'_>, index: usize, params: &Bound<'_, PyList>) -> PyResult<()> {
    let (name, reason) = match index {
        0 => ("width", "must be greater than 0"),
        1 => ("depth", "is out of range"),
        2 => ("", "the result is not a finite value of the type"),
        3 => ("", "the iteration did not converge"),
        _ => {
            return Err(PyIndexError::new_err(
                "no sample core error with this index",
            ));
        }
    };
    let error = match index {
        0 => Error::InvalidInput { name, reason },
        1 => Error::OutOfRange { name, reason },
        2 => Error::NoValue { reason },
        _ => Error::NoConvergence { reason },
    };
    let owned: Vec<String> = params.extract()?;
    let names: Vec<&str> = owned.iter().map(String::as_str).collect();
    Err(to_pyerr(py, &error, &names))
}

/// Raise the exception of a full C status with a field name and a reason. Test hook of the
/// class choice.
#[pyfunction]
fn raise_status(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<()> {
    Err(exception(py, status, name, reason)?)
}

/// Make class `name` with `bases`, a docstring and annotations, through the built-in `type`.
fn make_class<'py>(
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
    annotations: &Bound<'py, PyDict>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = bases.py();
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__annotations__", annotations)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// Module start: make the classes and the `ERRORS` list, and add the test hooks.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let annotations = PyDict::new(py);
    for field in DETAIL_FIELDS.split(' ') {
        let kind = if field.ends_with("_value") {
            c"float | None"
        } else {
            c"int | None"
        };
        annotations.set_item(field, py.eval(kind, None, None)?)?;
    }
    let doc = "Expose the full status, argument position and caller-owned detail.";
    let bases = PyTuple::new(py, [py.get_type::<PyException>()])?;
    let root = make_class("FluidChannelError", &bases, doc, &annotations)?;
    module.add("FluidChannelError", &root)?;
    let errors = PyList::new(py, [&root])?;
    for (kind, name) in (1..=UNKNOWN_ERROR).zip(CLASSES.split(' ')) {
        let base = match kind {
            1 | 2 | 5 => py.get_type::<PyValueError>(),
            3 | 4 | 6 => py.get_type::<PyArithmeticError>(),
            _ => py.get_type::<PyException>(),
        };
        let bases = PyTuple::new(py, [root.clone(), base.into_any()])?;
        let class = make_class(
            name,
            &bases,
            &format!("C {name} failure."),
            &PyDict::new(py),
        )?;
        module.add(name, &class)?;
        errors.append(class)?;
    }
    module.add("ERRORS", errors)?;
    module.add_function(wrap_pyfunction!(raise_sample, module)?)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    expansion::register(module)?;
    functions::register(module)
}
