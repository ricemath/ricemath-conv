//! The error type of every function, and the shared input checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and writes nothing before they pass.

use core::fmt;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: an empty slice, a slice that is too short, a length that the
    /// method does not accept, a kernel that is longer than the signal where the mode needs it
    /// shorter, or a parameter outside its domain. `name` is the argument as in the signature
    /// (`"x"`, `"k"`, `"out"`, `"scratch"`, `"snr"`, `"nx"`).
    InvalidInput {
        /// The name of the argument, as in the signature.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but a length or a count does not fit in `usize`.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] with `name` and `reason`.
pub(crate) const fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`] of a length that does not fit in `usize`.
pub(crate) const fn too_large() -> Error {
    Error::NoValue {
        reason: "a length does not fit in usize",
    }
}

/// `Ok(())` when `len >= need`, else [`Error::InvalidInput`] with `name` ("too short").
pub(crate) fn at_least(name: &'static str, len: usize, need: usize) -> Result<(), Error> {
    if len >= need {
        Ok(())
    } else {
        Err(invalid(
            name,
            "the slice is too short (see the length helper)",
        ))
    }
}

/// `Ok(())` when `len > 0`, else [`Error::InvalidInput`] with `name` ("must not be empty").
pub(crate) fn not_empty(name: &'static str, len: usize) -> Result<(), Error> {
    if len > 0 {
        Ok(())
    } else {
        Err(invalid(name, "must not be empty"))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, at_least, not_empty, too_large};

    #[test]
    fn checks() {
        assert_eq!(at_least("out", 3, 3), Ok(()));
        assert!(matches!(
            at_least("out", 2, 3),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert_eq!(not_empty("x", 1), Ok(()));
        assert!(matches!(
            not_empty("k", 0),
            Err(Error::InvalidInput { name: "k", .. })
        ));
        assert!(matches!(too_large(), Error::NoValue { .. }));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input x: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
