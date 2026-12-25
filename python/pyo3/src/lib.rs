//! The pyo3 module `pyrmathconv._native_pyo3`.
//!
//! It holds the exception classes of `pyrmathconv`, with the names, bases, fields and status numbers
//! of the ctypes layer (`python/pyrmathconv/_errors.py`), and maps each error of `ricemath-conv` to
//! the class that the ctypes layer raises for the same C status.
#![forbid(unsafe_code)]

use pyo3::exceptions::{PyArithmeticError, PyException, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_conv::Error;

mod functions;
mod keep;

/// The full name of the module.
const MODULE: &str = "pyrmathconv._native_pyo3";

/// The low byte of a status is the kind; the bytes above it are the position plus one.
const KIND_MASK: i64 = 0xFF;

/// C kind of success; a status of kind 0 with a position above it still raises.
const OK: i64 = 0;
/// C status of `Error::InvalidInput`.
const INVALID_INPUT: i64 = 1;
/// C status of `Error::NoValue`.
const NO_VALUE: i64 = 2;
/// C status of a null pointer.
const NULL_POINTER: i64 = 3;
/// C status of a caught panic.
const PANIC: i64 = 4;
/// C status of a core error that the C library does not know.
const UNKNOWN_ERROR: i64 = 5;

/// The bit of each optional detail field in the `set` mask of the C detail.
const SET_BITS: [(&str, i64); 5] = [
    ("expected", 1),
    ("found", 2),
    ("index", 4),
    ("expected_value", 8),
    ("found_value", 16),
];

/// The class name of each kind that has its own class; any other kind is `UnknownConvError`.
const KINDS: [(i64, &str); 4] = [
    (INVALID_INPUT, "InvalidInputError"),
    (NO_VALUE, "NoValueError"),
    (NULL_POINTER, "NullPointerError"),
    (PANIC, "PanicError"),
];

/// The kind name of the C library (`rm_conv_error_kind_name`) for a status.
fn kind_name(status: i64) -> &'static str {
    match status & KIND_MASK {
        OK => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NULL_POINTER => "null_pointer",
        PANIC => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The C status of a core error, as the C library writes it.
fn status_of(error: &Error) -> i64 {
    match error {
        Error::InvalidInput { .. } => INVALID_INPUT,
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// The argument name and the reason of a core error.
fn text_of(error: &Error) -> (&'static str, &'static str) {
    match error {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } => ("", reason),
        _ => ("", "unknown core error"),
    }
}

/// A new class `name` in this module, with the bases `bases` and the doc string `doc`.
fn new_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let dict = PyDict::new(py);
    dict.set_item("__module__", MODULE)?;
    dict.set_item("__doc__", doc)?;
    py.get_type::<PyType>().call1((name, bases, dict))
}

/// The exception for `status`, with the fields of the ctypes `ConvError`.
fn error_for(
    module: &Bound<'_, PyModule>,
    status: i64,
    name: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let kind = status & KIND_MASK;
    let class_name = KINDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or("UnknownConvError", |(_, class)| *class);
    let class = module.getattr(class_name)?;
    let kind_name = kind_name(status);
    let error = class.call1((format!("{kind_name}: {name}: {reason}"),))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    let position = (status > KIND_MASK).then(|| (status >> 8) - 1);
    error.setattr("position", position)?;
    for (field, _) in SET_BITS {
        error.setattr(field, module.py().None())?;
    }
    Ok(PyErr::from_value(error))
}

/// The exception for a core error: the class that the ctypes layer raises for its C status.
fn error_from_core(module: &Bound<'_, PyModule>, error: &Error) -> PyErr {
    let (name, reason) = text_of(error);
    error_for(module, status_of(error), name, reason).unwrap_or_else(|failure| failure)
}

/// Raise the exception of the C status `status`, as `pyrmathconv._errors.check` does.
#[pyfunction]
#[pyo3(pass_module, signature = (status, name = "", reason = ""))]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i64,
    name: &str,
    reason: &str,
) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(error_for(module, status, name, reason)?)
}

/// Raise the exception of a core error of kind `kind` (`"invalid_input"` or `"no_value"`).
#[pyfunction]
#[pyo3(pass_module)]
fn raise_core_error(module: &Bound<'_, PyModule>, kind: &str) -> PyResult<()> {
    let error = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "x",
            reason: "the slice is empty",
        },
        "no_value" => Error::NoValue {
            reason: "a length does not fit in usize",
        },
        _ => {
            return Err(PyValueError::new_err(
                "kind must be invalid_input or no_value",
            ));
        }
    };
    Err(error_from_core(module, &error))
}

/// The module `pyrmathconv._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    module.setattr("__name__", MODULE)?;
    let conv = new_class(
        py,
        "ConvError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        "A failed call of the C library, with the code and the detail of that call.",
    )?;
    module.add("ConvError", &conv)?;
    let classes = [
        (
            "InvalidInputError",
            Some(py.get_type::<PyValueError>()),
            "Kind 1: an input is invalid.",
        ),
        (
            "NoValueError",
            Some(py.get_type::<PyArithmeticError>()),
            "Kind 2: the numeric result does not exist.",
        ),
        (
            "NullPointerError",
            Some(py.get_type::<PyValueError>()),
            "Kind 3: a required pointer is null.",
        ),
        (
            "PanicError",
            Some(py.get_type::<PyRuntimeError>()),
            "Kind 4: an internal panic was caught.",
        ),
        ("UnknownConvError", None, "Kind 5 or any other kind."),
    ];
    for (name, base, doc) in classes {
        let bases = match base {
            Some(base) => PyTuple::new(py, [conv.clone(), base.into_any()])?,
            None => PyTuple::new(py, [conv.clone()])?,
        };
        module.add(name, new_class(py, name, &bases, doc)?)?;
    }
    let kinds = PyDict::new(py);
    for (kind, class) in KINDS {
        kinds.set_item(kind, module.getattr(class)?)?;
    }
    module.add("KINDS", kinds)?;
    module.add("KIND_MASK", KIND_MASK)?;
    let set_bits = PyDict::new(py);
    for (field, bit) in SET_BITS {
        set_bits.set_item(field, bit)?;
    }
    module.add("SET_BITS", set_bits)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    functions::add(module)?;
    Ok(())
}
