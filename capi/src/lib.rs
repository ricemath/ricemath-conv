//! Stateless C boundary; modes 0, 1 and 2 mean full, same and valid.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_conv::{Error, Mode};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_CONV_OK: i32 = 0;
/// Core `Error::InvalidInput`.
pub const RM_CONV_INVALID_INPUT: i32 = 1;
/// Core `Error::NoValue`.
pub const RM_CONV_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_CONV_NULL_POINTER: i32 = 3;
/// An internal panic was caught.
pub const RM_CONV_PANIC: i32 = 4;
/// An unrecognized core error.
pub const RM_CONV_UNKNOWN_ERROR: i32 = 5;
/// The expected integer field is set.
pub const RM_CONV_DETAIL_EXPECTED: u32 = 1;
/// The found integer field is set.
pub const RM_CONV_DETAIL_FOUND: u32 = 2;
/// The index field is set.
pub const RM_CONV_DETAIL_INDEX: u32 = 4;
/// The expected floating value is set.
pub const RM_CONV_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found floating value is set.
pub const RM_CONV_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error details; unset fields and unused text bytes are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmConvErrorDetail {
    /// Full return code.
    pub code: i32,
    /// Bit mask of populated numeric fields.
    pub set: u32,
    /// Expected integer.
    pub expected: u64,
    /// Observed integer.
    pub found: u64,
    /// Offending index.
    pub index: u64,
    /// Expected floating value.
    pub expected_value: f64,
    /// Observed floating value.
    pub found_value: f64,
    /// NUL-terminated argument name.
    pub field: [c_char; 32],
    /// NUL-terminated reason.
    pub reason: [c_char; 128],
}
impl Default for RmConvErrorDetail {
    fn default() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
}

/// A stateless boundary failure.
#[derive(Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
impl Fault {
    /// Render this failure without allocation.
    #[must_use]
    pub fn detail(&self) -> RmConvErrorDetail {
        RmConvErrorDetail {
            code: self.code,
            field: text(self.field),
            reason: text(self.reason),
            ..RmConvErrorDetail::default()
        }
    }
}
fn text<const N: usize>(value: &str) -> [c_char; N] {
    let mut out = [0; N];
    let mut end = value.len().min(N.saturating_sub(1));
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    for (dest, byte) in out.iter_mut().zip(value.bytes().take(end)) {
        *dest = c_char::from_ne_bytes([byte]);
    }
    out
}
fn positioned(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}
/// Map a core error to its C kind and optional parameter position.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    fault_of(e, params).code
}
/// Preserve a core error's texts and map its parameter name to a C position.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    match e {
        Error::InvalidInput { name, reason } => Fault {
            code: positioned(
                RM_CONV_INVALID_INPUT,
                params.iter().position(|names| names.contains(name)),
            ),
            field: name,
            reason,
        },
        Error::NoValue { reason } => Fault {
            code: RM_CONV_NO_VALUE,
            field: "",
            reason,
        },
        _ => Fault {
            code: RM_CONV_UNKNOWN_ERROR,
            field: "",
            reason: "unknown core error",
        },
    }
}
fn run<T>(
    pointers: &[(bool, &'static str, usize)],
    call: impl FnOnce() -> Result<T, Fault>,
) -> Result<T, Fault> {
    for &(is_null, field, position) in pointers {
        if is_null {
            return Err(Fault {
                code: positioned(RM_CONV_NULL_POINTER, Some(position)),
                field,
                reason: "the pointer is null",
            });
        }
    }
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)).unwrap_or_else(|_| {
            Err(Fault {
                code: RM_CONV_PANIC,
                field: "",
                reason: "the library had an internal error",
            })
        })
    }
    #[cfg(not(feature = "std"))]
    {
        call()
    }
}
unsafe fn put<T>(out: *mut T, value: T) {
    // SAFETY: the boundary caller provides a valid output, checked non-null by run.
    unsafe {
        out.write(value);
    }
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmConvErrorDetail) -> i32 {
    let value = result
        .err()
        .map_or_else(RmConvErrorDetail::default, |fault| fault.detail());
    let code = value.code;
    if !detail.is_null() {
        // SAFETY: the boundary caller provides writable detail storage when non-null.
        unsafe {
            detail.write(value);
        }
    }
    code
}
macro_rules! abi {
    (usize) => { usize };
    (mode) => { i32 };
    (out) => { *mut usize };
}
macro_rules! null {
    ($value:ident, usize) => {
        false
    };
    ($value:ident, mode) => {
        false
    };
    ($value:ident, out) => {
        $value.is_null()
    };
}
macro_rules! names {
    ($name:ident) => {
        &[stringify!($name)]
    };
}
macro_rules! export {
    ($doc:literal, $name:ident, $f32:ident, ($($param:ident: $kind:ident),*), $body:expr) => {
        export!(@one $doc, $name, ($($param: $kind),*), $body);
        export!(@one $doc, $f32, ($($param: $kind),*), $body);
    };
    (@one $doc:literal, $name:ident, ($($param:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for writes of their types.
        /// Output and detail storage must not overlap and must have exclusive access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($param: abi!($kind),)* detail: *mut RmConvErrorDetail) -> i32 {
            let params: &[&[&str]] = &[$(names!($param)),*];
            let checks = [$(null!($param, $kind)),*];
            let pointers = checks.into_iter().zip(params).enumerate()
                .find(|(_, (is_null, _))| *is_null);
            let result = if let Some((position, (_, names))) = pointers {
                Err(Fault { code: positioned(RM_CONV_NULL_POINTER, Some(position)),
                    field: names.first().copied().unwrap_or(""), reason: "the pointer is null" })
            } else { run(&[], || $body(params, $($param),*)) };
            // SAFETY: detail obeys the caller contract or is null.
            unsafe { finish(result, detail) }
        }
    };
}

/// Return the low-byte error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return a static NUL-terminated kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_error_kind_name(code: i32) -> *const c_char {
    match rm_conv_error_kind(code) {
        RM_CONV_OK => c"ok".as_ptr(),
        RM_CONV_INVALID_INPUT => c"invalid_input".as_ptr(),
        RM_CONV_NO_VALUE => c"no_value".as_ptr(),
        RM_CONV_NULL_POINTER => c"null_pointer".as_ptr(),
        RM_CONV_PANIC => c"panic".as_ptr(),
        RM_CONV_UNKNOWN_ERROR => c"unknown_error".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}
const fn version_bytes<const N: usize>() -> [u8; N] {
    let mut out = [0; N];
    let (mut src, mut dest) = (ricemath_conv::VERSION.as_bytes(), out.as_mut_slice());
    while let (Some((byte, rest)), Some((slot, tail))) = (src.split_first(), dest.split_first_mut())
    {
        *slot = *byte;
        src = rest;
        dest = tail;
    }
    out
}
static VERSION: [u8; ricemath_conv::VERSION.len() + 1] = version_bytes();
/// Return the core version as a static NUL-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_version() -> *const c_char {
    VERSION.as_ptr().cast()
}

export!("Return the output length in samples; modes 0/1/2 are full/same/valid.", rm_conv_output_len, rm_conv_output_len_f32,
(nx: usize, nk: usize, mode: mode, out: out), |params, nx, nk, mode, out| {
    let mode = match mode { 0 => Mode::Full, 1 => Mode::Same, 2 => Mode::Valid,
        _ => return Err(fault_of(&Error::InvalidInput { name: "mode", reason: "must be 0, 1 or 2" }, params)), };
    let value = ricemath_conv::output_len(nx, nk, mode).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run has rejected null outputs and the caller guarantees writable storage.
    unsafe { put(out, value); }
    Ok(())
});

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };

    macro_rules! boundary_test {
        ($test:ident, $function:ident) => {
            #[test]
            fn $test() {
                for line in include_str!("../../tests/fixtures/exact.tsv").lines() {
                    let columns: std::vec::Vec<_> = line.split('\t').collect();
                    if columns.first() != Some(&"output_len") {
                        continue;
                    }
                    let args: std::vec::Vec<_> = columns[1].split(',').collect();
                    let nx = args[0].parse::<usize>().unwrap();
                    let nk = args[1].parse::<usize>().unwrap();
                    let (mode, core_mode) = match args[2] {
                        "full" => (0, Mode::Full),
                        "same" => (1, Mode::Same),
                        "valid" => (2, Mode::Valid),
                        _ => panic!("fixture mode"),
                    };
                    let mut out = 73;
                    let mut detail = Fault {
                        code: 99,
                        field: "",
                        reason: "",
                    }
                    .detail();
                    // SAFETY: both pointers refer to live, distinct writable objects.
                    let code = unsafe { $function(nx, nk, mode, &mut out, &mut detail) };
                    match ricemath_conv::output_len(nx, nk, core_mode) {
                        Ok(value) => {
                            assert_eq!(code, 0);
                            assert_eq!(out.to_ne_bytes(), value.to_ne_bytes());
                            assert_eq!(detail, RmConvErrorDetail::default());
                        }
                        Err(error) => {
                            assert_eq!(out, 73);
                            assert_eq!(
                                code,
                                error_code(&error, &[&["nx"], &["nk"], &["mode"], &["out"]])
                            );
                            assert_eq!(
                                detail,
                                fault_of(&error, &[&["nx"], &["nk"], &["mode"], &["out"]]).detail()
                            );
                        }
                    }
                }
                let mut out = 73;
                let mut detail = RmConvErrorDetail::default();
                // SAFETY: both pointers refer to live, distinct writable objects.
                assert_eq!(unsafe { $function(0, 1, 0, &mut out, &mut detail) }, 257);
                assert_eq!(detail.field, text("nx"));
                assert_eq!(detail.reason, text("must not be 0"));
                assert_eq!(out, 73);
                // SAFETY: out is writable and detail may be null.
                assert_eq!(
                    unsafe { $function(0, 1, 0, &mut out, ptr::null_mut()) },
                    257
                );
                // SAFETY: null output is rejected before use; detail is writable.
                assert_eq!(
                    unsafe { $function(0, 0, 99, ptr::null_mut(), &mut detail) },
                    1027
                );
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: out is writable and detail may be null.
                assert_eq!(
                    unsafe { $function(1, 1, 99, &mut out, ptr::null_mut()) },
                    769
                );
                assert_eq!(out, 73);
            }
        };
    }
    boundary_test!(boundary_f64, rm_conv_output_len);
    boundary_test!(boundary_f32, rm_conv_output_len_f32);

    #[test]
    fn detail_layout_and_text() {
        assert_eq!(size_of::<RmConvErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmConvErrorDetail, code),
                offset_of!(RmConvErrorDetail, set),
                offset_of!(RmConvErrorDetail, expected),
                offset_of!(RmConvErrorDetail, found),
                offset_of!(RmConvErrorDetail, index),
                offset_of!(RmConvErrorDetail, expected_value),
                offset_of!(RmConvErrorDetail, found_value),
                offset_of!(RmConvErrorDetail, field),
                offset_of!(RmConvErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        let value: [c_char; 4] = text("ééé");
        assert_eq!(
            value,
            [
                c_char::from_ne_bytes([0xc3]),
                c_char::from_ne_bytes([0xa9]),
                0,
                0
            ]
        );
        let error = Error::InvalidInput {
            name: "k",
            reason: "bad",
        };
        assert_eq!(error_code(&error, &[&[], &["nk", "k"]]), 513);
        assert_eq!(error_code(&error, &[]), 1);
        assert_eq!(error_code(&Error::NoValue { reason: "large" }, &[]), 2);
    }

    #[test]
    fn fixed_functions() {
        for (code, name) in [
            (0, "ok"),
            (257, "invalid_input"),
            (2, "no_value"),
            (3, "null_pointer"),
            (4, "panic"),
            (5, "unknown_error"),
            (255, "unknown"),
        ] {
            assert_eq!(rm_conv_error_kind(code), code & 255);
            // SAFETY: the fixed function returns a static NUL-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_conv_error_kind_name(code)) }.to_str(),
                Ok(name)
            );
        }
        // SAFETY: version is a static NUL-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_conv_version()) }.to_str(),
            Ok(ricemath_conv::VERSION)
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_is_a_fault() {
        let result = run(&[], || -> Result<(), Fault> { panic!("test panic") });
        let fault = result.unwrap_err();
        assert_eq!(fault.code, RM_CONV_PANIC);
        assert_eq!(fault.reason, "the library had an internal error");
    }
}
