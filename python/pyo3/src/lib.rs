//! Python module `pyrmfluidchannel._native_pyo3`: the exception classes of the package and the map
//! from a core error to the class that the ctypes layer raises for the same C status.
//!
//! The classes are made at module start with the built-in `type`, with the same names, bases,
//! annotated fields and status numbers as `python/pyrmfluidchannel/_errors.py`.

use pyo3::exceptions::{PyArithmeticError, PyException, PyIndexError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple, PyType};
use ricemath_fluid_channel::Error;

/// Name of the module that holds the classes.
const MODULE: &str = "pyrmfluidchannel._native_pyo3";

/// C status kinds (low byte of a status), as in the C library.
const INVALID_INPUT: i32 = 1;
const OUT_OF_RANGE: i32 = 2;
const NO_VALUE: i32 = 3;
const NO_CONVERGENCE: i32 = 4;
const UNKNOWN_ERROR: i32 = 7;

/// Kind names of the C library, indexed by the kind number 0 to 7.
const KIND_NAMES: [&str; 8] = [
    "ok",
    "invalid_input",
    "out_of_range",
    "no_value",
    "no_convergence",
    "null_pointer",
    "panic",
    "unknown_error",
];

/// Fields of the detail, in the order of the bits of `set`.
const DETAIL_FIELDS: [&str; 5] = [
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];

/// The C kind name of a full status: the name of its low byte, or `unknown`.
fn kind_name(status: i32) -> &'static str {
    usize::try_from(status & 255)
        .ok()
        .and_then(|kind| KIND_NAMES.get(kind).copied())
        .unwrap_or("unknown")
}

/// The class name of a kind: `invalid_input` gives `InvalidInputError`, as `_errors.py` does.
fn class_name(kind: &str) -> String {
    let stem = kind.strip_suffix("_error").unwrap_or(kind);
    let mut name: String = stem
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first
                    .to_uppercase()
                    .chain(chars.flat_map(char::to_lowercase))
                    .collect()
            })
        })
        .collect();
    name.push_str("Error");
    name
}

/// The status of a core error: kind plus 256 times the 1-based position of the field in `params`.
fn status_of(error: &Error, params: &[&str]) -> i32 {
    let at = |kind: i32, name: &str| {
        (1..)
            .zip(params)
            .find(|(_, param)| **param == name)
            .map_or(kind, |(position, _)| kind + 256 * position)
    };
    match error {
        Error::InvalidInput { name, .. } => at(INVALID_INPUT, name),
        Error::OutOfRange { name, .. } => at(OUT_OF_RANGE, name),
        Error::NoValue { .. } => NO_VALUE,
        Error::NoConvergence { .. } => NO_CONVERGENCE,
        _ => UNKNOWN_ERROR,
    }
}

/// The field name and the reason of a core error.
fn text_of(error: &Error) -> (&'static str, &'static str) {
    match error {
        Error::InvalidInput { name, reason } | Error::OutOfRange { name, reason } => {
            (*name, *reason)
        }
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    }
}

/// Make the exception for a full status, with the class that the ctypes layer selects:
/// `ERRORS[min(status & 255, 7)]`.
fn exception(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<PyErr> {
    let module = py.import(MODULE)?;
    let errors = module.getattr("ERRORS")?;
    let index = usize::try_from((status & 255).min(UNKNOWN_ERROR)).unwrap_or(0);
    let class = errors.get_item(index)?;
    let kind = kind_name(status);
    let instance = class.call1((format!("{kind}: {name}: {reason}"),))?;
    instance.setattr("status", status)?;
    instance.setattr("kind", status & 255)?;
    instance.setattr("kind_name", kind)?;
    instance.setattr("name", name)?;
    instance.setattr("reason", reason)?;
    let position = if status >= 256 {
        Some((status >> 8) - 1)
    } else {
        None
    };
    instance.setattr("position", position)?;
    for field in DETAIL_FIELDS {
        instance.setattr(field, py.None())?;
    }
    Ok(PyErr::from_value(instance))
}

/// Turn a core error into the Python exception of its C status; `params` are the C parameter
/// names of the call, in order, which give the position part of the status. If the module or a
/// class cannot be read, the result is that error of Python.
#[must_use]
pub fn to_pyerr(py: Python<'_>, error: &Error, params: &[&str]) -> PyErr {
    let (name, reason) = text_of(error);
    exception(py, status_of(error, params), name, reason).unwrap_or_else(|failure| failure)
}

/// Sample core errors, one of each variant, for the tests of the status map.
const SAMPLES: [Error; 4] = [
    Error::InvalidInput {
        name: "width",
        reason: "must be greater than 0",
    },
    Error::OutOfRange {
        name: "depth",
        reason: "is out of range",
    },
    Error::NoValue {
        reason: "the result is not a finite value of the type",
    },
    Error::NoConvergence {
        reason: "the iteration did not converge",
    },
];

/// Raise the exception of sample core error `index` (0 to 3), with the C parameter names
/// `params`. Test hook of the status map.
#[pyfunction]
#[pyo3(name = "_raise_sample")]
fn raise_sample(py: Python<'_>, index: usize, params: &Bound<'_, PyList>) -> PyResult<()> {
    let error = SAMPLES
        .get(index)
        .ok_or_else(|| PyIndexError::new_err("no sample core error with this index"))?;
    let owned: Vec<String> = params.extract()?;
    let names: Vec<&str> = owned.iter().map(String::as_str).collect();
    Err(to_pyerr(py, error, &names))
}

/// Raise the exception of a full C status with a field name and a reason. Test hook of the
/// class choice.
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<()> {
    Err(exception(py, status, name, reason)?)
}

/// Make class `name` with `bases` and the given docstring and annotations.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
    annotations: Option<&Bound<'py, PyDict>>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    if let Some(annotations) = annotations {
        namespace.set_item("__annotations__", annotations)?;
    }
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// Module start: make the classes and the `ERRORS` list, and add the test hooks.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let optional_int = py.eval(c"int | None", None, None)?;
    let optional_float = py.eval(c"float | None", None, None)?;
    let annotations = PyDict::new(py);
    for field in DETAIL_FIELDS {
        let kind = if field.ends_with("_value") {
            &optional_float
        } else {
            &optional_int
        };
        annotations.set_item(field, kind)?;
    }
    let root = make_class(
        py,
        "FluidChannelError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        "Expose the full status, argument position and caller-owned detail.",
        Some(&annotations),
    )?;
    module.add("FluidChannelError", &root)?;
    let errors = PyList::new(py, [&root])?;
    for kind in 1..=UNKNOWN_ERROR {
        let name = class_name(kind_name(kind));
        let base = match kind {
            1 | 2 | 5 => py.get_type::<PyValueError>(),
            3 | 4 | 6 => py.get_type::<PyArithmeticError>(),
            _ => py.get_type::<PyException>(),
        };
        let bases = PyTuple::new(py, [root.clone(), base.into_any()])?;
        let class = make_class(py, &name, &bases, &format!("C {name} failure."), None)?;
        module.add(name.as_str(), &class)?;
        errors.append(class)?;
    }
    module.add("ERRORS", errors)?;
    module.add_function(wrap_pyfunction!(raise_sample, module)?)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    Ok(())
}
