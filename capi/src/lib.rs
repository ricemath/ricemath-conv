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
mod number_forms;
pub use number_forms::*;
use ricemath_conv::ExactNumber;
/// A C ratio with a nonzero denominator. Integral values must fit exactly in double.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}
impl RmRatio {
    fn real(self) -> Option<f64> {
        let num = i128::from(self.num);
        let den = i128::from(self.den);
        if den == 0 {
            return None;
        }
        if num % den == 0 {
            return i64::try_from(num / den).ok()?.to_f64();
        }
        (self.num, self.den).to_f64()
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
    let (kind, field, reason) = match e {
        Error::InvalidInput { name, reason } => (RM_CONV_INVALID_INPUT, *name, *reason),
        Error::NoValue { reason } => (RM_CONV_NO_VALUE, "", *reason),
        _ => (RM_CONV_UNKNOWN_ERROR, "", "unknown core error"),
    };
    let position = params
        .iter()
        .position(|names| !field.is_empty() && names.contains(&field));
    Fault {
        code: positioned(kind, position),
        field,
        reason,
    }
}
fn run<T>(
    pointers: impl IntoIterator<Item = (bool, &'static str, usize)>,
    call: impl FnOnce() -> Result<T, Fault>,
) -> Result<T, Fault> {
    for (is_null, field, position) in pointers {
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
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).unwrap_or_else(|_| {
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
    if !detail.is_null() {
        // SAFETY: the boundary caller provides writable detail storage when non-null.
        unsafe {
            detail.write(value);
        }
    }
    value.code
}
/// ABI rules: f64 is C double and f32 is C float; generic floats have both exports.
/// Integers retain their widths: `u64/uint64_t`, `i64/int64_t`, `usize/size_t`, `u32/uint32_t`.
/// Booleans are `int32_t` 0 or 1; data-free enums are `int32_t` codes.
/// A slice is a pointer and `size_t` length; even an empty slice needs a non-null pointer.
/// Results use `repr(C)` mirrors with `From` conversions; `Option` uses a value and `int32_t` flag.
/// `Vec` results use a caller buffer, capacity and written count; callbacks use a C function
/// pointer and `void *ctx`. Scratch is opaque workspace; its fields have no defined values.
macro_rules! abi {
    (input, $real:ty) => { *const $real };
    (output, $real:ty) => { *mut $real };
    (scratch, $real:ty) => { *mut RmConvComplex<$real> };
    (real, $real:ty) => { $real };
    (peaks, $real:ty) => { *mut RmConvPeak<$real> };
    (peak_in, $real:ty) => { *const RmConvPeak<$real> };
    (value, $real:ty) => { *mut $real };
    ($kind:ident, $real:ty) => { abi!($kind) };
    (integers) => { *const i64 };
    (words) => { *mut u64 };
    (indices) => { *mut usize };
    (work64) => { *mut f64 };
    (signed_words) => { *mut i64 };
    (lens) => { *const usize };
    (method) => { i32 };
    (flag) => { i32 };
    (code) => { *mut i32 };
    (usize) => { usize };
    (mode) => { i32 };
    (out) => { *mut usize };
}
macro_rules! null {
    ($value:ident, integers) => {
        $value.is_null()
    };
    ($value:ident, words) => {
        $value.is_null()
    };
    ($value:ident, indices) => {
        $value.is_null()
    };
    ($value:ident, peaks) => {
        $value.is_null()
    };
    ($value:ident, peak_in) => {
        $value.is_null()
    };
    ($value:ident, work64) => {
        $value.is_null()
    };
    ($value:ident, signed_words) => {
        $value.is_null()
    };
    ($value:ident, input) => {
        $value.is_null()
    };
    ($value:ident, output) => {
        $value.is_null()
    };
    ($value:ident, scratch) => {
        $value.is_null()
    };
    ($value:ident, usize) => {
        false
    };
    ($value:ident, mode) => {
        false
    };
    ($value:ident, out) => {
        $value.is_null()
    };
    ($value:ident, value) => {
        $value.is_null()
    };
    ($value:ident, lens) => {
        $value.is_null()
    };
    ($value:ident, code) => {
        $value.is_null()
    };
    ($value:ident, $plain:ident) => {
        false
    };
}
macro_rules! names {
    (out_lo) => {
        &["out_lo", "out"]
    };
    ($name:ident) => {
        &[stringify!($name)]
    };
}
macro_rules! export {
    ($doc:literal, $name:ident, $f32:ident, ($($param:ident: $kind:ident),*), $params:ident, $written:ident, $function:path, ($($arg:expr),*)) => {
        export!($doc, $name, $f32, ($($param: $kind),*), |$params, $($param),*| {
            let value = $function($($arg),*).map_err(|e| fault_of(&e, $params))?;
            // SAFETY: run checked written and the caller provides writable storage.
            unsafe { put($written, value); }
            Ok(())
        });
    };
    ($doc:literal, $name:ident, none, ($($param:ident: $kind:ident),*), $body:expr) => {
        export!(@one $doc, $name, f64, ($($param: $kind),*), $body);
    };
    ($doc:literal, $name:ident, $f32:ident, ($($param:ident: $kind:ident),*), $body:expr) => {
        export!(@one $doc, $name, f64, ($($param: $kind),*), $body);
        export!(@one $doc, $f32, f32, ($($param: $kind),*), $body);
    };
    (@one $doc:literal, $name:ident, $real:ty, ($($param:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their stated lengths and types,
        /// with total byte sizes at most `isize::MAX`, in single live allocations.
        /// Inputs must be initialized. Scratch must hold initialized floating values.
        /// Mutable buffers must not overlap each other, inputs, outputs or detail.
        /// Output and detail storage must not overlap and must have exclusive access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($param: abi!($kind, $real),)* detail: *mut RmConvErrorDetail) -> i32 {
            let params: &[&[&str]] = &[$(names!($param)),*];
            let checks = [$(null!($param, $kind)),*];
            let pointers = checks.into_iter().zip([$(stringify!($param)),*]).enumerate()
                .map(|(position, (is_null, name))| (is_null, name, position));
            let result = run(pointers, || $body(params, $($param),*));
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
    let mut src = ricemath_conv::VERSION.as_bytes();
    let mut dest: &mut [u8] = &mut out;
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
/// One peak for C: indices are `size_t`, the other fields have the unit of the axis or the curve.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmConvPeak<T> {
    /// Index of the peak sample.
    pub index: usize,
    /// Position refined with a parabola.
    pub position: T,
    /// The sample value at the index.
    pub height: T,
    /// The parabola value at its vertex.
    pub fit_height: T,
    /// Height above the higher of the two lowest values on each side.
    pub prominence: T,
    /// Index of the lowest sample on the left.
    pub left_base: usize,
    /// Index of the lowest sample on the right.
    pub right_base: usize,
    /// Width at the chosen fraction of the prominence.
    pub width: T,
    /// Axis value of the left crossing.
    pub left_x: T,
    /// Axis value of the right crossing.
    pub right_x: T,
}
/// C complex storage; scratch contents are unspecified, including field order during use.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmConvComplex<T> {
    /// Real component.
    pub re: T,
    /// Imaginary component.
    pub im: T,
}
impl<T> From<ricemath_conv::Complex<T>> for RmConvComplex<T> {
    fn from(value: ricemath_conv::Complex<T>) -> Self {
        Self {
            re: value.re,
            im: value.im,
        }
    }
}
fn mode(value: i32, params: &[&[&str]]) -> Result<Mode, Fault> {
    match value {
        0 => Ok(Mode::Full),
        1 => Ok(Mode::Same),
        2 => Ok(Mode::Valid),
        _ => Err(fault_of(
            &Error::InvalidInput {
                name: "mode",
                reason: "must be 0, 1 or 2",
            },
            params,
        )),
    }
}
macro_rules! read {
    ($p:ident, $n:ident) => {{
        // SAFETY: run checked non-null; caller guarantees initialized readable storage.
        unsafe { core::slice::from_raw_parts($p, $n) }
    }};
}
macro_rules! write {
    ($p:ident, $n:ident) => {{
        // SAFETY: run checked non-null; caller guarantees exclusive initialized storage.
        unsafe { core::slice::from_raw_parts_mut($p, $n) }
    }};
}
unsafe fn workspace<'a, T: ricemath_conv::Float>(
    p: *mut RmConvComplex<T>,
    n: usize,
) -> &'a mut [ricemath_conv::Complex<T>] {
    const {
        assert!(size_of::<RmConvComplex<T>>() == size_of::<ricemath_conv::Complex<T>>());
        assert!(align_of::<RmConvComplex<T>>() == align_of::<ricemath_conv::Complex<T>>());
    }
    // SAFETY: the caller provides exclusive initialized float storage of this size/alignment.
    // All float bit patterns are valid; the core overwrites scratch before reading it,
    // so no correspondence between the two types' field orders is required.
    unsafe { core::slice::from_raw_parts_mut(p.cast(), n) }
}
macro_rules! scratch {
    ($p:ident, $n:ident) => {{
        // SAFETY: run checked non-null and caller guarantees exclusive workspace storage.
        unsafe { workspace($p, $n) }
    }};
}
export!("Core `fft_len` length helper.", rm_conv_fft_len, rm_conv_fft_len_f32, (nx: usize, nk: usize, out: out), params, out, ricemath_conv::mode::fft_len, (nx, nk));
export!("Core `fft_scratch_len` length helper.", rm_conv_fft_scratch_len, rm_conv_fft_scratch_len_f32, (nx: usize, nk: usize, out: out), params, out, ricemath_conv::mode::fft_scratch_len, (nx, nk));
export!("Core `oa_block_len` length helper.", rm_conv_oa_block_len, rm_conv_oa_block_len_f32, (nx: usize, nk: usize, out: out), params, out, ricemath_conv::mode::oa_block_len, (nx, nk));
export!("Core `oa_scratch_len` length helper.", rm_conv_oa_scratch_len, rm_conv_oa_scratch_len_f32, (nx: usize, nk: usize, out: out), params, out, ricemath_conv::mode::oa_scratch_len, (nx, nk));
export!("Core `stream_scratch_len` length helper.", rm_conv_stream_scratch_len, rm_conv_stream_scratch_len_f32, (nk: usize, block: usize, out: out), params, out, ricemath_conv::mode::stream_scratch_len, (nk, block));
export!("Core `wiener_scratch_len` length helper.", rm_conv_wiener_scratch_len, rm_conv_wiener_scratch_len_f32, (ny: usize, out: out), params, out, ricemath_conv::mode::wiener_scratch_len, (ny));
export!("Core `circular_convolve`; returns the written sample count.", rm_conv_circular_convolve, rm_conv_circular_convolve_f32, (x: input, nx: usize, k: input, nk: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::circular::circular_convolve, (read!(x, nx), read!(k, nk), write!(out, nout)));
export!("Core `circular_correlate`; returns the written sample count.", rm_conv_circular_correlate, rm_conv_circular_correlate_f32, (x: input, nx: usize, k: input, nk: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::circular::circular_correlate, (read!(x, nx), read!(k, nk), write!(out, nout)));
export!("Core `circular_convolve_2d`; returns the written sample count.", rm_conv_circular_convolve_2d, rm_conv_circular_convolve_2d_f32, (x: input, nx: usize, rows: usize, k: input, nk: usize, k_rows: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::circular::circular_convolve_2d, (read!(x, nx), rows, read!(k, nk), k_rows, write!(out, nout)));
export!("Core `circular_correlate_2d`; returns the written sample count.", rm_conv_circular_correlate_2d, rm_conv_circular_correlate_2d_f32, (x: input, nx: usize, rows: usize, k: input, nk: usize, k_rows: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::circular::circular_correlate_2d, (read!(x, nx), rows, read!(k, nk), k_rows, write!(out, nout)));
export!("Core `convolve`; returns the written sample count.", rm_conv_convolve, rm_conv_convolve_f32, (x: input, nx: usize, k: input, nk: usize, mode: mode, out: output, nout: usize, written: out), params, written, ricemath_conv::direct::convolve, (read!(x, nx), read!(k, nk), self::mode(mode, params)?, write!(out, nout)));
export!("Core `correlate`; returns the written sample count.", rm_conv_correlate, rm_conv_correlate_f32, (x: input, nx: usize, k: input, nk: usize, mode: mode, out: output, nout: usize, written: out), params, written, ricemath_conv::direct::correlate, (read!(x, nx), read!(k, nk), self::mode(mode, params)?, write!(out, nout)));
export!("Core `fftconvolve`; returns the written sample count.", rm_conv_fftconvolve, rm_conv_fftconvolve_f32, (x: input, nx: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::fftconv::fftconvolve, (read!(x, nx), read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `fftcorrelate`; returns the written sample count.", rm_conv_fftcorrelate, rm_conv_fftcorrelate_f32, (x: input, nx: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::fftconv::fftcorrelate, (read!(x, nx), read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch)));
export!("Return the output length in samples; modes 0/1/2 are full/same/valid.", rm_conv_output_len, rm_conv_output_len_f32,
(nx: usize, nk: usize, mode: mode, out: out), |params, nx, nk, mode, out| {
    let mode = match mode { 0 => Mode::Full, 1 => Mode::Same, 2 => Mode::Valid,
        _ => return Err(fault_of(&Error::InvalidInput { name: "mode", reason: "must be 0, 1 or 2" }, params)), };
    let value = ricemath_conv::output_len(nx, nk, mode).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run has rejected null outputs and the caller guarantees writable storage.
    unsafe { put(out, value); }
    Ok(())
});
const TWO: usize = 2;
fn invalid(name: &'static str, reason: &'static str, params: &[&[&str]]) -> Fault {
    fault_of(&Error::InvalidInput { name, reason }, params)
}
fn method_of(value: i32, params: &[&[&str]]) -> Result<ricemath_conv::Method, Fault> {
    match value {
        0 => Ok(ricemath_conv::Method::Direct),
        1 => Ok(ricemath_conv::Method::Fft),
        2 => Ok(ricemath_conv::Method::OverlapAdd),
        _ => Err(invalid("method", "must be 0, 1 or 2", params)),
    }
}
fn flag_of(value: i32, name: &'static str, params: &[&[&str]]) -> Result<bool, Fault> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(invalid(name, "must be 0 or 1", params)),
    }
}
fn code_of(method: ricemath_conv::Method) -> i32 {
    match method {
        ricemath_conv::Method::Direct => 0,
        ricemath_conv::Method::Fft => 1,
        ricemath_conv::Method::OverlapAdd => 2,
    }
}
fn shape_of(values: &[usize]) -> [usize; 2] {
    match values {
        [rows, cols] => [*rows, *cols],
        _ => [0, 0],
    }
}
export!("Core `method_cost`; method 0/1/2 is direct/fft/overlap-add; returns the cost.", rm_conv_method_cost, rm_conv_method_cost_f32, (method: method, nx: usize, nk: usize, complex: flag, written: out), params, written, ricemath_conv::method::method_cost, (method_of(method, params)?, nx, nk, flag_of(complex, "complex", params)?));
export!("Core `choose_method`; returns the method code 0/1/2.", rm_conv_choose_method, rm_conv_choose_method_f32, (nx: usize, nk: usize, complex: flag, finite: flag, written: code), |params, nx, nk, complex, finite, written| {
    let value = ricemath_conv::method::choose_method(nx, nk, flag_of(complex, "complex", params)?, flag_of(finite, "finite", params)?).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked written and the caller provides writable storage.
    unsafe { put(written, code_of(value)); }
    Ok(())
});
export!("Core `oaconvolve`; returns the written sample count.", rm_conv_oaconvolve, rm_conv_oaconvolve_f32, (x: input, nx: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::overlap_add::oaconvolve, (read!(x, nx), read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `oacorrelate`; returns the written sample count.", rm_conv_oacorrelate, rm_conv_oacorrelate_f32, (x: input, nx: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::overlap_add::oacorrelate, (read!(x, nx), read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `convolve_auto`; returns the written sample count.", rm_conv_convolve_auto, rm_conv_convolve_auto_f32, (x: input, nx: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::auto::convolve_auto, (read!(x, nx), read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `correlate_auto`; returns the written sample count.", rm_conv_correlate_auto, rm_conv_correlate_auto_f32, (x: input, nx: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::auto::correlate_auto, (read!(x, nx), read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `convolve_batch`; `lens` holds the signal lengths; returns the written sample count.", rm_conv_convolve_batch, rm_conv_convolve_batch_f32, (x: input, nx: usize, lens: lens, nlens: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::auto::convolve_batch, (read!(x, nx), read!(lens, nlens), read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `correlate_batch`; `lens` holds the signal lengths; returns the written sample count.", rm_conv_correlate_batch, rm_conv_correlate_batch_f32, (x: input, nx: usize, lens: lens, nlens: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::auto::correlate_batch, (read!(x, nx), read!(lens, nlens), read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `convolve_axis`; `shape` points to two `size_t` values (rows, columns); returns the written sample count.", rm_conv_convolve_axis, rm_conv_convolve_axis_f32, (x: input, nx: usize, shape: lens, axis: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, lane: output, nlane: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::auto::convolve_axis, (read!(x, nx), shape_of(read!(shape, TWO)), axis, read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch), write!(lane, nlane)));
export!("Core `correlate_axis`; `shape` points to two `size_t` values (rows, columns); returns the written sample count.", rm_conv_correlate_axis, rm_conv_correlate_axis_f32, (x: input, nx: usize, shape: lens, axis: usize, k: input, nk: usize, mode: mode, scratch: scratch, nscratch: usize, lane: output, nlane: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::auto::correlate_axis, (read!(x, nx), shape_of(read!(shape, TWO)), axis, read!(k, nk), self::mode(mode, params)?, write!(out, nout), scratch!(scratch, nscratch), write!(lane, nlane)));
export!("Core `overlap_save`; `history` has `nk - 1` values; returns the written sample count.", rm_conv_overlap_save, rm_conv_overlap_save_f32, (x: input, nx: usize, k: input, nk: usize, block: usize, scratch: scratch, nscratch: usize, history: output, nhistory: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::stream::overlap_save, (read!(x, nx), read!(k, nk), block, write!(out, nout), scratch!(scratch, nscratch), write!(history, nhistory)));
export!("Core `direct_fir`; `history` has `nk - 1` values; returns the written sample count.", rm_conv_direct_fir, rm_conv_direct_fir_f32, (x: input, nx: usize, k: input, nk: usize, history: output, nhistory: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::stream::direct_fir, (read!(x, nx), read!(k, nk), write!(out, nout), write!(history, nhistory)));
export!("Core `wiener_deconvolve`; returns the written sample count.", rm_conv_wiener_deconvolve, rm_conv_wiener_deconvolve_f32, (y: input, ny: usize, k: input, nk: usize, snr: real, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::wiener::wiener_deconvolve, (read!(y, ny), read!(k, nk), snr, write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `wiener_deconvolve_nsr`; returns the written sample count.", rm_conv_wiener_deconvolve_nsr, rm_conv_wiener_deconvolve_nsr_f32, (y: input, ny: usize, k: input, nk: usize, nsr: input, nnsr: usize, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::wiener::wiener_deconvolve_nsr, (read!(y, ny), read!(k, nk), read!(nsr, nnsr), write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `tikhonov_gcv`; returns the generalized cross-validation value.", rm_conv_tikhonov_gcv, rm_conv_tikhonov_gcv_f32, (y: input, ny: usize, k: input, nk: usize, lambda: real, scratch: scratch, nscratch: usize, written: value), params, written, ricemath_conv::wiener::tikhonov_gcv, (read!(y, ny), read!(k, nk), lambda, scratch!(scratch, nscratch)));
export!("Core `richardson_lucy`; the scratch holds real values; returns the written sample count.", rm_conv_richardson_lucy, rm_conv_richardson_lucy_f32, (y: input, ny: usize, k: input, nk: usize, iterations: usize, scratch: output, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::wiener::richardson_lucy, (read!(y, ny), read!(k, nk), iterations, write!(out, nout), write!(scratch, nscratch)));
fn checked_sd<'a, T: ricemath_conv::Float>(
    values: &'a [T],
    expected: usize,
    name: &'static str,
    params: &[&[&str]],
) -> Result<&'a [T], Fault> {
    if values.len() != 1 && values.len() != expected {
        return Err(invalid(
            name,
            "must hold one value or one per sample",
            params,
        ));
    }
    if values.iter().any(|v| !v.is_finite() || *v < T::ZERO) {
        return Err(invalid(name, "must be finite and nonnegative", params));
    }
    Ok(values)
}
export!("Core `u_work_len`; independent sample errors, standard uncertainties in sample units.", rm_conv_u_work_len, rm_conv_u_work_len_f32, (nx: usize, nk: usize, mode: mode, written: out), params, written, ricemath_conv::uncertainty::u_work_len, (nx, nk, self::mode(mode, params)?));
export!("Core `convolve_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_convolve_u, rm_conv_convolve_u_f32, (x: input, nx: usize, k: input, nk: usize, std_dev: input, nstd_dev: usize, std_dev_k: input, nstd_dev_k: usize, mode: mode, out_std: output, nout_std: usize, work: output, nwork: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::convolve_u, (read!(x, nx), read!(k, nk), ricemath_conv::uncertainty::StdDevs { std_dev: checked_sd(read!(std_dev, nstd_dev), nx, "std_dev", params)?, std_dev_k: checked_sd(read!(std_dev_k, nstd_dev_k), nk, "std_dev_k", params)? }, self::mode(mode, params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork)));
export!("Core `correlate_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_correlate_u, rm_conv_correlate_u_f32, (x: input, nx: usize, k: input, nk: usize, std_dev: input, nstd_dev: usize, std_dev_k: input, nstd_dev_k: usize, mode: mode, out_std: output, nout_std: usize, work: output, nwork: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::correlate_u, (read!(x, nx), read!(k, nk), ricemath_conv::uncertainty::StdDevs { std_dev: checked_sd(read!(std_dev, nstd_dev), nx, "std_dev", params)?, std_dev_k: checked_sd(read!(std_dev_k, nstd_dev_k), nk, "std_dev_k", params)? }, self::mode(mode, params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork)));
export!("Core `fftconvolve_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_fftconvolve_u, rm_conv_fftconvolve_u_f32, (x: input, nx: usize, k: input, nk: usize, std_dev: input, nstd_dev: usize, std_dev_k: input, nstd_dev_k: usize, mode: mode, out_std: output, nout_std: usize, work: output, nwork: usize, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::fftconvolve_u, (read!(x, nx), read!(k, nk), ricemath_conv::uncertainty::StdDevs { std_dev: checked_sd(read!(std_dev, nstd_dev), nx, "std_dev", params)?, std_dev_k: checked_sd(read!(std_dev_k, nstd_dev_k), nk, "std_dev_k", params)? }, self::mode(mode, params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork), scratch!(scratch, nscratch)));
export!("Core `fftcorrelate_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_fftcorrelate_u, rm_conv_fftcorrelate_u_f32, (x: input, nx: usize, k: input, nk: usize, std_dev: input, nstd_dev: usize, std_dev_k: input, nstd_dev_k: usize, mode: mode, out_std: output, nout_std: usize, work: output, nwork: usize, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::fftcorrelate_u, (read!(x, nx), read!(k, nk), ricemath_conv::uncertainty::StdDevs { std_dev: checked_sd(read!(std_dev, nstd_dev), nx, "std_dev", params)?, std_dev_k: checked_sd(read!(std_dev_k, nstd_dev_k), nk, "std_dev_k", params)? }, self::mode(mode, params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork), scratch!(scratch, nscratch)));
export!("Core `oaconvolve_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_oaconvolve_u, rm_conv_oaconvolve_u_f32, (x: input, nx: usize, k: input, nk: usize, std_dev: input, nstd_dev: usize, std_dev_k: input, nstd_dev_k: usize, mode: mode, out_std: output, nout_std: usize, work: output, nwork: usize, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::oaconvolve_u, (read!(x, nx), read!(k, nk), ricemath_conv::uncertainty::StdDevs { std_dev: checked_sd(read!(std_dev, nstd_dev), nx, "std_dev", params)?, std_dev_k: checked_sd(read!(std_dev_k, nstd_dev_k), nk, "std_dev_k", params)? }, self::mode(mode, params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork), scratch!(scratch, nscratch)));
export!("Core `oacorrelate_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_oacorrelate_u, rm_conv_oacorrelate_u_f32, (x: input, nx: usize, k: input, nk: usize, std_dev: input, nstd_dev: usize, std_dev_k: input, nstd_dev_k: usize, mode: mode, out_std: output, nout_std: usize, work: output, nwork: usize, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::oacorrelate_u, (read!(x, nx), read!(k, nk), ricemath_conv::uncertainty::StdDevs { std_dev: checked_sd(read!(std_dev, nstd_dev), nx, "std_dev", params)?, std_dev_k: checked_sd(read!(std_dev_k, nstd_dev_k), nk, "std_dev_k", params)? }, self::mode(mode, params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork), scratch!(scratch, nscratch)));
export!("Core `circular_convolve_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_circular_convolve_u, rm_conv_circular_convolve_u_f32, (x: input, nx: usize, k: input, nk: usize, std_dev: input, nstd_dev: usize, std_dev_k: input, nstd_dev_k: usize, out_std: output, nout_std: usize, work: output, nwork: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::circular_convolve_u, (read!(x, nx), read!(k, nk), ricemath_conv::uncertainty::StdDevs { std_dev: checked_sd(read!(std_dev, nstd_dev), nx, "std_dev", params)?, std_dev_k: checked_sd(read!(std_dev_k, nstd_dev_k), nk, "std_dev_k", params)? }, write!(out, nout), write!(out_std, nout_std), write!(work, nwork)));
export!("Core `circular_correlate_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_circular_correlate_u, rm_conv_circular_correlate_u_f32, (x: input, nx: usize, k: input, nk: usize, std_dev: input, nstd_dev: usize, std_dev_k: input, nstd_dev_k: usize, out_std: output, nout_std: usize, work: output, nwork: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::circular_correlate_u, (read!(x, nx), read!(k, nk), ricemath_conv::uncertainty::StdDevs { std_dev: checked_sd(read!(std_dev, nstd_dev), nx, "std_dev", params)?, std_dev_k: checked_sd(read!(std_dev_k, nstd_dev_k), nk, "std_dev_k", params)? }, write!(out, nout), write!(out_std, nout_std), write!(work, nwork)));
export!("Core `wiener_deconvolve_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_wiener_deconvolve_u, rm_conv_wiener_deconvolve_u_f32, (y: input, ny: usize, k: input, nk: usize, snr: real, std_dev: input, nstd_dev: usize, out_std: output, nout_std: usize, work: output, nwork: usize, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::wiener_deconvolve_u, (read!(y, ny), read!(k, nk), snr, checked_sd(read!(std_dev, nstd_dev), ny, "std_dev", params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork), scratch!(scratch, nscratch)));
export!("Core `wiener_deconvolve_nsr_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_wiener_deconvolve_nsr_u, rm_conv_wiener_deconvolve_nsr_u_f32, (y: input, ny: usize, k: input, nk: usize, nsr: input, nnsr: usize, std_dev: input, nstd_dev: usize, out_std: output, nout_std: usize, work: output, nwork: usize, scratch: scratch, nscratch: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::uncertainty::wiener_deconvolve_nsr_u, (read!(y, ny), read!(k, nk), read!(nsr, nnsr), checked_sd(read!(std_dev, nstd_dev), ny, "std_dev", params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork), scratch!(scratch, nscratch)));
export!("Core `tikhonov_lcurve_u`; independent sample errors, standard uncertainties in sample units.", rm_conv_tikhonov_lcurve_u, rm_conv_tikhonov_lcurve_u_f32, (y: input, ny: usize, k: input, nk: usize, std_dev: input, nstd_dev: usize, out_std: output, nout_std: usize, work: output, nwork: usize, scratch: scratch, nscratch: usize, out: output, nout: usize, lambda: value), params, lambda, ricemath_conv::lcurve::tikhonov_lcurve_u, (read!(y, ny), read!(k, nk), checked_sd(read!(std_dev, nstd_dev), ny, "std_dev", params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork), scratch!(scratch, nscratch)));
export!("Core `tikhonov_lcurve`; independent sample errors, standard uncertainties in sample units.", rm_conv_tikhonov_lcurve, rm_conv_tikhonov_lcurve_f32, (y: input, ny: usize, k: input, nk: usize, scratch: scratch, nscratch: usize, out: output, nout: usize, lambda: value), params, lambda, ricemath_conv::lcurve::tikhonov_lcurve, (read!(y, ny), read!(k, nk), write!(out, nout), scratch!(scratch, nscratch)));
export!("Core `tikhonov_gcv_u`; first-derivative score uncertainty.", rm_conv_tikhonov_gcv_u, rm_conv_tikhonov_gcv_u_f32,
(y: input, ny: usize, k: input, nk: usize, lambda: real, std_dev: input, nstd_dev: usize, work: output, nwork: usize, scratch: scratch, nscratch: usize, score: value, score_std: value),
|params, y, ny, k, nk, lambda, std_dev, nstd_dev, work, nwork, scratch, nscratch, score, score_std| {
let (v, u) = ricemath_conv::uncertainty::tikhonov_gcv_u(read!(y, ny), read!(k, nk), lambda, checked_sd(read!(std_dev, nstd_dev), ny, "std_dev", params)?, write!(work, nwork), scratch!(scratch, nscratch)).map_err(|e| fault_of(&e, params))?;
// SAFETY: run checked both pointers; the caller guarantees disjoint writable storage.
unsafe { put(score, v); }
// SAFETY: run checked score_std; the caller guarantees writable storage.
unsafe { put(score_std, u); }
Ok(())
});

fn shape3(values: &[usize]) -> [usize; 3] {
    match values {
        [a, b, c] => [*a, *b, *c],
        _ => [0, 0, 0],
    }
}
export!("Core `output_len_3d`; each shape points to three `size_t` dimensions.", rm_conv_output_len_3d, rm_conv_output_len_3d_f32, (shape: lens, k_shape: lens, mode: mode, out: out), params, out, ricemath_conv::volume::output_len_3d, (shape3(read!(shape, THREE)), shape3(read!(k_shape, THREE)), self::mode(mode, params)?));
export!("Core `u3_work_len`; each shape points to three `size_t` dimensions.", rm_conv_u3_work_len, rm_conv_u3_work_len_f32, (shape: lens, k_shape: lens, mode: mode, out: out), params, out, ricemath_conv::volume::u3_work_len, (shape3(read!(shape, THREE)), shape3(read!(k_shape, THREE)), self::mode(mode, params)?));
export!("Core `circular_convolve_3d`; row-major samples, three dimensions per shape.", rm_conv_circular_convolve_3d, rm_conv_circular_convolve_3d_f32, (x: input, nx: usize, shape: lens, k: input, nk: usize, k_shape: lens, out: output, nout: usize, written: out), params, written, ricemath_conv::volume::circular_convolve_3d, (read!(x, nx), shape3(read!(shape, THREE)), read!(k, nk), shape3(read!(k_shape, THREE)), write!(out, nout)));
export!("Core `convolve_3d`; row-major samples, three dimensions per shape.", rm_conv_convolve_3d, rm_conv_convolve_3d_f32, (x: input, nx: usize, shape: lens, k: input, nk: usize, k_shape: lens, mode: mode, out: output, nout: usize, written: out), params, written, ricemath_conv::volume::convolve_3d, (read!(x, nx), shape3(read!(shape, THREE)), read!(k, nk), shape3(read!(k_shape, THREE)), self::mode(mode, params)?, write!(out, nout)));
export!("Core `convolve_3d_u`; independent standard uncertainties in sample units.", rm_conv_convolve_3d_u, rm_conv_convolve_3d_u_f32, (x: input, nx: usize, shape: lens, k: input, nk: usize, k_shape: lens, std_dev: input, nstd_dev: usize, std_dev_k: input, nstd_dev_k: usize, mode: mode, out_std: output, nout_std: usize, work: output, nwork: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::volume::convolve_3d_u, (read!(x, nx), shape3(read!(shape, THREE)), read!(k, nk), shape3(read!(k_shape, THREE)), ricemath_conv::uncertainty::StdDevs { std_dev: checked_sd(read!(std_dev, nstd_dev), nx, "std_dev", params)?, std_dev_k: checked_sd(read!(std_dev_k, nstd_dev_k), nk, "std_dev_k", params)? }, self::mode(mode, params)?, write!(out, nout), write!(out_std, nout_std), write!(work, nwork)));
const THREE: usize = 3;

fn edge_of(value: i32, params: &[&[&str]]) -> Result<ricemath_conv::smoothing::Edge, Fault> {
    use ricemath_conv::smoothing::Edge;
    match value {
        0 => Ok(Edge::Reflect),
        1 => Ok(Edge::Nearest),
        2 => Ok(Edge::Constant),
        3 => Ok(Edge::Periodic),
        4 => Ok(Edge::Polynomial),
        _ => Err(invalid("edge", "must be 0, 1, 2, 3 or 4", params)),
    }
}
fn axes<T: Copy, const N: usize>(values: &[T], params: &[&[&str]]) -> Result<[T; N], Fault> {
    <[T; N]>::try_from(values).map_err(|_| invalid("shape", "wrong number of axes", params))
}
fn savgol<T: ricemath_conv::Float>(
    window: usize,
    degree: usize,
    deriv: usize,
    delta: T,
) -> ricemath_conv::smoothing::SavgolSpec<T> {
    ricemath_conv::smoothing::SavgolSpec {
        window,
        degree,
        deriv,
        delta,
    }
}
fn gauss<T: ricemath_conv::Float, const N: usize>(
    sigma: [T; N],
    order: [usize; N],
    truncate: T,
) -> ricemath_conv::smoothing::GaussianSpec<T, N> {
    ricemath_conv::smoothing::GaussianSpec {
        sigma,
        order,
        truncate,
    }
}
export!("Core `upfirdn_len` length helper.", rm_conv_upfirdn_len, rm_conv_upfirdn_len_f32, (nx: usize, nh: usize, up: usize, down: usize, out: out), params, out, ricemath_conv::resample::upfirdn_len, (nx, nh, up, down));
export!("Core `resample_poly_len` length helper.", rm_conv_resample_poly_len, rm_conv_resample_poly_len_f32, (nx: usize, up: usize, down: usize, out: out), params, out, ricemath_conv::resample::resample_poly_len, (nx, up, down));
export!("Core `kaiser_filter_len` length helper.", rm_conv_kaiser_filter_len, rm_conv_kaiser_filter_len_f32, (up: usize, down: usize, half_width: usize, out: out), params, out, ricemath_conv::resample::kaiser_filter_len, (up, down, half_width));
export!("Core `upfirdn`; returns the written sample count.", rm_conv_upfirdn, rm_conv_upfirdn_f32, (x: input, nx: usize, h: input, nh: usize, up: usize, down: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::resample::upfirdn, (read!(x, nx), read!(h, nh), up, down, write!(out, nout)));
export!("Core `upfirdn_u`; independent standard uncertainties in sample units.", rm_conv_upfirdn_u, rm_conv_upfirdn_u_f32, (x: input, nx: usize, h: input, nh: usize, up: usize, down: usize, std_dev: input, nstd_dev: usize, out: output, nout: usize, out_std: output, nout_std: usize, written: out), params, written, ricemath_conv::resample::upfirdn_u, (read!(x, nx), read!(h, nh), up, down, read!(std_dev, nstd_dev), write!(out, nout), write!(out_std, nout_std)));
export!("Core `kaiser_lowpass`; returns the written filter length.", rm_conv_kaiser_lowpass, rm_conv_kaiser_lowpass_f32, (up: usize, down: usize, half_width: usize, beta: real, h: output, nh: usize, written: out), params, written, ricemath_conv::resample::kaiser_lowpass, (up, down, half_width, beta, write!(h, nh)));
export!("Core `resample_poly`; returns the written sample count.", rm_conv_resample_poly, rm_conv_resample_poly_f32, (x: input, nx: usize, up: usize, down: usize, h: input, nh: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::resample::resample_poly, (read!(x, nx), up, down, read!(h, nh), write!(out, nout)));
export!("Core `resample_poly_u`; independent standard uncertainties in sample units.", rm_conv_resample_poly_u, rm_conv_resample_poly_u_f32, (x: input, nx: usize, up: usize, down: usize, h: input, nh: usize, std_dev: input, nstd_dev: usize, out: output, nout: usize, out_std: output, nout_std: usize, written: out), params, written, ricemath_conv::resample::resample_poly_u, (read!(x, nx), up, down, read!(h, nh), read!(std_dev, nstd_dev), write!(out, nout), write!(out_std, nout_std)));
export!("Core `resample_poly_kaiser`; the filter buffer receives the designed filter.", rm_conv_resample_poly_kaiser, rm_conv_resample_poly_kaiser_f32, (x: input, nx: usize, up: usize, down: usize, half_width: usize, beta: real, out: output, nout: usize, filter: output, nfilter: usize, written: out), params, written, ricemath_conv::resample::resample_poly_kaiser, (read!(x, nx), up, down, half_width, beta, write!(out, nout), write!(filter, nfilter)));
export!("Core `resample_fourier`; returns the written sample count.", rm_conv_resample_fourier, rm_conv_resample_fourier_f32, (x: input, nx: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::resample::resample_fourier, (read!(x, nx), write!(out, nout)));
export!("Core `resample_fourier_u`; independent standard uncertainties in sample units.", rm_conv_resample_fourier_u, rm_conv_resample_fourier_u_f32, (x: input, nx: usize, std_dev: input, nstd_dev: usize, out: output, nout: usize, out_std: output, nout_std: usize, written: out), params, written, ricemath_conv::resample::resample_fourier_u, (read!(x, nx), read!(std_dev, nstd_dev), write!(out, nout), write!(out_std, nout_std)));
export!("Core `savgol_coeffs_work_len` length helper, in `double` words.", rm_conv_savgol_coeffs_work_len, rm_conv_savgol_coeffs_work_len_f32, (window: usize, degree: usize, out: out), params, out, ricemath_conv::smoothing::savgol_coeffs_work_len, (window, degree));
export!("Core `savgol_filter_work_len` length helper, in `double` words.", rm_conv_savgol_filter_work_len, rm_conv_savgol_filter_work_len_f32, (window: usize, degree: usize, out: out), params, out, ricemath_conv::smoothing::savgol_filter_work_len, (window, degree));
export!("Core `gaussian_kernel_len` length helper.", rm_conv_gaussian_kernel_len, rm_conv_gaussian_kernel_len_f32, (sigma: real, truncate: real, out: out), params, out, ricemath_conv::smoothing::gaussian_kernel_len, (sigma, truncate));
export!("Core `savgol_coeffs`; the work buffer holds `double` values; returns the written count.", rm_conv_savgol_coeffs, rm_conv_savgol_coeffs_f32, (window: usize, degree: usize, deriv: usize, delta: real, coeffs: output, ncoeffs: usize, work: work64, nwork: usize, written: out), params, written, ricemath_conv::smoothing::savgol_coeffs, (window, degree, deriv, delta, write!(coeffs, ncoeffs), write!(work, nwork)));
export!("Core `savgol_filter`; edge 0..4 is reflect, nearest, constant, periodic, polynomial; the work buffer holds `double` values.", rm_conv_savgol_filter, rm_conv_savgol_filter_f32, (x: input, nx: usize, window: usize, degree: usize, deriv: usize, delta: real, edge: mode, cval: real, out: output, nout: usize, work: work64, nwork: usize, written: out), params, written, ricemath_conv::smoothing::savgol_filter, (read!(x, nx), &savgol(window, degree, deriv, delta), edge_of(edge, params)?, cval, write!(out, nout), write!(work, nwork)));
export!("Core `savgol_filter_u`; independent standard uncertainties in sample units.", rm_conv_savgol_filter_u, rm_conv_savgol_filter_u_f32, (x: input, nx: usize, window: usize, degree: usize, deriv: usize, delta: real, edge: mode, cval: real, std_dev: input, nstd_dev: usize, out: output, nout: usize, out_std: output, nout_std: usize, work: work64, nwork: usize, written: out), params, written, ricemath_conv::smoothing::savgol_filter_u, (read!(x, nx), &savgol(window, degree, deriv, delta), edge_of(edge, params)?, cval, read!(std_dev, nstd_dev), write!(out, nout), write!(out_std, nout_std), write!(work, nwork)));
export!("Core `gaussian_kernel`; returns the written kernel length.", rm_conv_gaussian_kernel, rm_conv_gaussian_kernel_f32, (sigma: real, order: usize, truncate: real, kernel: output, nkernel: usize, written: out), params, written, ricemath_conv::smoothing::gaussian_kernel, (sigma, order, truncate, write!(kernel, nkernel)));
export!("Core `gaussian_filter_1d`; edge 0..3 is reflect, nearest, constant, periodic.", rm_conv_gaussian_filter_1d, rm_conv_gaussian_filter_1d_f32, (x: input, nx: usize, sigma: real, order: usize, truncate: real, edge: mode, cval: real, kernel: output, nkernel: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::smoothing::gaussian_filter_1d, (read!(x, nx), sigma, order, truncate, edge_of(edge, params)?, cval, write!(kernel, nkernel), write!(out, nout)));
export!("Core `gaussian_filter_1d_u`; independent standard uncertainties in sample units.", rm_conv_gaussian_filter_1d_u, rm_conv_gaussian_filter_1d_u_f32, (x: input, nx: usize, sigma: real, order: usize, truncate: real, edge: mode, cval: real, std_dev: input, nstd_dev: usize, kernel: output, nkernel: usize, out: output, nout: usize, out_std: output, nout_std: usize, written: out), params, written, ricemath_conv::smoothing::gaussian_filter_1d_u, (read!(x, nx), &gauss([sigma], [order], truncate), edge_of(edge, params)?, cval, read!(std_dev, nstd_dev), write!(kernel, nkernel), write!(out, nout), write!(out_std, nout_std)));
export!("Core `gaussian_filter_2d`; `shape` has two `size_t` values; `sigma` two reals; `order` two `size_t` values.", rm_conv_gaussian_filter_2d, rm_conv_gaussian_filter_2d_f32, (x: input, nx: usize, shape: lens, sigma: input, order: lens, truncate: real, edge: mode, cval: real, kernel: output, nkernel: usize, work: output, nwork: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::smoothing::gaussian_filter_2d, (read!(x, nx), axes::<usize, 2>(read!(shape, TWO), params)?, &gauss(axes::<_, 2>(read!(sigma, TWO), params)?, axes::<usize, 2>(read!(order, TWO), params)?, truncate), edge_of(edge, params)?, cval, write!(kernel, nkernel), write!(work, nwork), write!(out, nout)));
export!("Core `gaussian_filter_3d`; `shape` has three `size_t` values; `sigma` three reals; `order` three `size_t` values.", rm_conv_gaussian_filter_3d, rm_conv_gaussian_filter_3d_f32, (x: input, nx: usize, shape: lens, sigma: input, order: lens, truncate: real, edge: mode, cval: real, kernel: output, nkernel: usize, work: output, nwork: usize, out: output, nout: usize, written: out), params, written, ricemath_conv::smoothing::gaussian_filter_3d, (read!(x, nx), axes::<usize, 3>(read!(shape, THREE), params)?, &gauss(axes::<_, 3>(read!(sigma, THREE), params)?, axes::<usize, 3>(read!(order, THREE), params)?, truncate), edge_of(edge, params)?, cval, write!(kernel, nkernel), write!(work, nwork), write!(out, nout)));

const FIVE: usize = 5;
const MAX_PEAKS: usize = 512;
fn core_peak<T: ricemath_conv::Float>(p: &RmConvPeak<T>) -> ricemath_conv::peaks::Peak<T> {
    ricemath_conv::peaks::Peak {
        index: p.index,
        position: p.position,
        height: p.height,
        fit_height: p.fit_height,
        prominence: p.prominence,
        left_base: p.left_base,
        right_base: p.right_base,
        width: p.width,
        left_x: p.left_x,
        right_x: p.right_x,
    }
}
unsafe fn peak_of<T: ricemath_conv::Float>(
    p: *const RmConvPeak<T>,
) -> ricemath_conv::peaks::Peak<T> {
    // SAFETY: the caller checked non-null and guarantees an initialized peak.
    core_peak(unsafe { &*p })
}
fn c_peak<T: ricemath_conv::Float>(p: &ricemath_conv::peaks::Peak<T>) -> RmConvPeak<T> {
    RmConvPeak {
        index: p.index,
        position: p.position,
        height: p.height,
        fit_height: p.fit_height,
        prominence: p.prominence,
        left_base: p.left_base,
        right_base: p.right_base,
        width: p.width,
        left_x: p.left_x,
        right_x: p.right_x,
    }
}
fn optional<T: ricemath_conv::Float>(v: T) -> Option<T> {
    if v.is_finite() { Some(v) } else { None }
}
fn find_peaks_c<T: ricemath_conv::Float>(
    x: &[T],
    y: &[T],
    limits: &[T],
    peaks: &mut [RmConvPeak<T>],
    work: &mut [usize],
    params: &[&[&str]],
) -> Result<usize, Fault> {
    let [
        min_height,
        min_prominence,
        min_distance,
        min_width,
        width_fraction,
    ] = <[T; FIVE]>::try_from(limits)
        .map_err(|_| invalid("limits", "needs five values", params))?;
    let spec = ricemath_conv::peaks::PeakLimits {
        min_height: optional(min_height),
        min_prominence: optional(min_prominence),
        min_distance: optional(min_distance),
        min_width: optional(min_width),
        width_fraction,
    };
    let mut local = [ricemath_conv::peaks::Peak::<T>::default(); MAX_PEAKS];
    let room = local
        .get_mut(..peaks.len())
        .ok_or_else(|| invalid("npeaks", "at most 512", params))?;
    let n = ricemath_conv::peaks::find_peaks(x, y, &spec, room, work)
        .map_err(|e| fault_of(&e, params))?;
    for (dest, src) in peaks.iter_mut().zip(room.iter()).take(n) {
        *dest = c_peak(src);
    }
    Ok(n)
}
export!("Core `baseline_asls_work_len` length helper, in `double` words.", rm_conv_baseline_asls_work_len, rm_conv_baseline_asls_work_len_f32, (n: usize, out: out), params, out, ricemath_conv::baseline::baseline_asls_work_len, (n));
export!("Core `baseline_two_ranges`; `left` and `right` are [low, high] pairs; returns the sample count.", rm_conv_baseline_two_ranges, rm_conv_baseline_two_ranges_f32, (x: input, nx: usize, y: input, ny: usize, left: input, right: input, baseline: output, nbaseline: usize, corrected: output, ncorrected: usize, written: out), params, written, ricemath_conv::baseline::baseline_two_ranges, (read!(x, nx), read!(y, ny), axes::<_, 2>(read!(left, TWO), params)?, axes::<_, 2>(read!(right, TWO), params)?, write!(baseline, nbaseline), write!(corrected, ncorrected)));
export!("Core `baseline_polynomial`; degree 0 to 8; `clips` rounds of clipping; returns the sample count.", rm_conv_baseline_polynomial, rm_conv_baseline_polynomial_f32, (x: input, nx: usize, y: input, ny: usize, degree: usize, clips: usize, baseline: output, nbaseline: usize, corrected: output, ncorrected: usize, written: out), params, written, ricemath_conv::baseline::baseline_polynomial, (read!(x, nx), read!(y, ny), degree, clips, write!(baseline, nbaseline), write!(corrected, ncorrected)));
export!("Core `baseline_asls`; the work buffer holds `double` values; returns the number of solves.", rm_conv_baseline_asls, rm_conv_baseline_asls_f32, (y: input, ny: usize, lambda: real, p: real, max_iter: usize, tol: real, baseline: output, nbaseline: usize, corrected: output, ncorrected: usize, work: work64, nwork: usize, written: out), params, written, ricemath_conv::baseline::baseline_asls, (read!(y, ny), lambda, p, max_iter, tol, write!(baseline, nbaseline), write!(corrected, ncorrected), write!(work, nwork)));
export!("Core `baseline_blank`; baseline = scale * blank; returns the sample count.", rm_conv_baseline_blank, rm_conv_baseline_blank_f32, (y: input, ny: usize, blank: input, nblank: usize, scale: real, baseline: output, nbaseline: usize, corrected: output, ncorrected: usize, written: out), params, written, ricemath_conv::baseline::baseline_blank, (read!(y, ny), read!(blank, nblank), scale, write!(baseline, nbaseline), write!(corrected, ncorrected)));
export!("Core `baseline_blank_u`; independent standard uncertainties in sample units.", rm_conv_baseline_blank_u, rm_conv_baseline_blank_u_f32, (y: input, ny: usize, blank: input, nblank: usize, scale: real, std_y: input, nstd_y: usize, std_blank: input, nstd_blank: usize, baseline: output, nbaseline: usize, corrected: output, ncorrected: usize, out_std: output, nout_std: usize, written: out), params, written, ricemath_conv::baseline::baseline_blank_u, (read!(y, ny), read!(blank, nblank), scale, read!(std_y, nstd_y), read!(std_blank, nstd_blank), write!(baseline, nbaseline), write!(corrected, ncorrected), write!(out_std, nout_std)));
export!("Core `find_peaks_work_len` length helper, in `size_t` words.", rm_conv_find_peaks_work_len, rm_conv_find_peaks_work_len_f32, (n: usize, out: out), params, out, ricemath_conv::peaks::find_peaks_work_len, (n));
export!("Core `find_peaks`; `limits` holds `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction`, a value that is not finite means no limit; at most 512 peaks; returns the peak count.", rm_conv_find_peaks, rm_conv_find_peaks_f32, (x: input, nx: usize, y: input, ny: usize, limits: input, peaks: peaks, npeaks: usize, work: indices, nwork: usize, written: out), |params, x, nx, y, ny, limits, peaks, npeaks, work, nwork, written| {
    let n = find_peaks_c(read!(x, nx), read!(y, ny), read!(limits, FIVE), write!(peaks, npeaks), write!(work, nwork), params)?;
    // SAFETY: run checked written and the caller provides writable storage.
    unsafe { put(written, n); }
    Ok(())
});
export!("Core `peak_area`; area of the curve between `lo` and `hi`.", rm_conv_peak_area, rm_conv_peak_area_f32, (x: input, nx: usize, y: input, ny: usize, lo: real, hi: real, value: value), |params, x, nx, y, ny, lo, hi, value| {
    let v = ricemath_conv::peaks::peak_area(read!(x, nx), read!(y, ny), lo, hi).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked value and the caller provides writable storage.
    unsafe { put(value, v); }
    Ok(())
});
export!("Core `peak_area_baseline`; area above the chord between the curve values at `lo` and `hi`.", rm_conv_peak_area_baseline, rm_conv_peak_area_baseline_f32, (x: input, nx: usize, y: input, ny: usize, lo: real, hi: real, value: value), |params, x, nx, y, ny, lo, hi, value| {
    let v = ricemath_conv::peaks::peak_area_baseline(read!(x, nx), read!(y, ny), lo, hi).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked value and the caller provides writable storage.
    unsafe { put(value, v); }
    Ok(())
});
export!("Core `peak_area_u`; independent standard uncertainties of `y`.", rm_conv_peak_area_u, rm_conv_peak_area_u_f32, (x: input, nx: usize, y: input, ny: usize, std_y: input, nstd_y: usize, lo: real, hi: real, value: value, out_std: value), |params, x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std| {
    let (v, s) = ricemath_conv::peaks::peak_area_u(read!(x, nx), read!(y, ny), read!(std_y, nstd_y), lo, hi).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked both pointers and the caller provides writable storage.
    unsafe { put(value, v) };
    // SAFETY: run checked out_std and the caller provides writable storage.
    unsafe { put(out_std, s) };
    Ok(())
});
export!("Core `peak_area_baseline_u`; independent standard uncertainties of `y`.", rm_conv_peak_area_baseline_u, rm_conv_peak_area_baseline_u_f32, (x: input, nx: usize, y: input, ny: usize, std_y: input, nstd_y: usize, lo: real, hi: real, value: value, out_std: value), |params, x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std| {
    let (v, s) = ricemath_conv::peaks::peak_area_baseline_u(read!(x, nx), read!(y, ny), read!(std_y, nstd_y), lo, hi).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked both pointers and the caller provides writable storage.
    unsafe { put(value, v) };
    // SAFETY: run checked out_std and the caller provides writable storage.
    unsafe { put(out_std, s) };
    Ok(())
});
export!("Core `peak_resolution` of two peaks.", rm_conv_peak_resolution, rm_conv_peak_resolution_f32, (a: peak_in, b: peak_in, value: value), |params, a, b, value| {
    // SAFETY: run checked non-null; the caller guarantees initialized peaks.
    let (pa, pb) = (unsafe { peak_of(a) }, unsafe { peak_of(b) });
    let v = ricemath_conv::peaks::peak_resolution(&pa, &pb).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked value and the caller provides writable storage.
    unsafe { put(value, v); }
    Ok(())
});
export!("Core `peak_resolution_u`; `std_position` and `std_width` hold two values each.", rm_conv_peak_resolution_u, rm_conv_peak_resolution_u_f32, (a: peak_in, b: peak_in, std_position: input, std_width: input, value: value, out_std: value), |params, a, b, std_position, std_width, value, out_std| {
    // SAFETY: run checked non-null; the caller guarantees initialized peaks.
    let (pa, pb) = (unsafe { peak_of(a) }, unsafe { peak_of(b) });
    let (v, s) = ricemath_conv::peaks::peak_resolution_u(&pa, &pb, axes::<_, 2>(read!(std_position, TWO), params)?, axes::<_, 2>(read!(std_width, TWO), params)?).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked both pointers and the caller provides writable storage.
    unsafe { put(value, v) };
    // SAFETY: run checked out_std and the caller provides writable storage.
    unsafe { put(out_std, s) };
    Ok(())
});
export!("Core `noise_std` of a curve without a peak.", rm_conv_noise_std, rm_conv_noise_std_f32, (y: input, ny: usize, value: value), |params, y, ny, value| {
    let v = ricemath_conv::peaks::noise_std(read!(y, ny)).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked value and the caller provides writable storage.
    unsafe { put(value, v); }
    Ok(())
});
export!("Core `peak_snr`; prominence divided by `noise`.", rm_conv_peak_snr, rm_conv_peak_snr_f32, (peak: peak_in, noise: real, value: value), |params, peak, noise, value| {
    // SAFETY: run checked non-null; the caller guarantees an initialized peak.
    let p = unsafe { peak_of(peak) };
    let v = ricemath_conv::peaks::peak_snr(&p, noise).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked value and the caller provides writable storage.
    unsafe { put(value, v); }
    Ok(())
});
export!("Core `peak_snr_u`; independent standard uncertainties of the prominence and the noise.", rm_conv_peak_snr_u, rm_conv_peak_snr_u_f32, (peak: peak_in, noise: real, std_prominence: real, std_noise: real, value: value, out_std: value), |params, peak, noise, std_prominence, std_noise, value, out_std| {
    // SAFETY: run checked non-null; the caller guarantees an initialized peak.
    let p = unsafe { peak_of(peak) };
    let (v, s) = ricemath_conv::peaks::peak_snr_u(&p, noise, std_prominence, std_noise).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked both pointers and the caller provides writable storage.
    unsafe { put(value, v) };
    // SAFETY: run checked out_std and the caller provides writable storage.
    unsafe { put(out_std, s) };
    Ok(())
});

fn integer_workspace(nx: usize, nk: usize) -> Result<usize, Error> {
    let work = ricemath_conv::exact::exact_scratch_len(nx, nk)?;
    let n = ricemath_conv::output_len(nx, nk, Mode::Full)?;
    work.checked_add(n.checked_mul(2).ok_or(Error::NoValue {
        reason: "length overflow",
    })?)
    .and_then(|v| v.checked_add(1))
    .ok_or(Error::NoValue {
        reason: "length overflow",
    })
}
export!("Workspace in `uint64_t` words, including aligned result staging for `convolve_exact`.", rm_conv_exact_scratch_len, none, (nx: usize, nk: usize, out: out), params, out, integer_workspace, (nx, nk));
export!("Exact i64 convolution; result = `out_hi * 2^64 + out_lo`. No floating conversion.", rm_conv_convolve_exact, none,
(x: integers, nx: usize, k: integers, nk: usize, scratch: words, nscratch: usize, out_lo: words, out_hi: signed_words, nout: usize, written: out),
|params, x, nx, k, nk, scratch, nscratch, out_lo, out_hi, nout, written| {
    let need = integer_workspace(nx, nk).map_err(|e| fault_of(&e, params))?;
    if nscratch < need { return Err(invalid("scratch", "buffer too short", params)); }
    let n = ricemath_conv::output_len(nx, nk, Mode::Full).map_err(|e| fault_of(&e, params))?;
    if nout < n { return Err(invalid("out", "buffer too short", params)); }
    let core_need = ricemath_conv::exact::exact_scratch_len(nx, nk).map_err(|e| fault_of(&e, params))?;
    let (work, storage) = write!(scratch, nscratch).split_at_mut(core_need);
    // SAFETY: storage is exclusive initialized u64 memory, i128 accepts all bit patterns;
    // align_to_mut returns an aligned middle slice with no overlap with work.
    let (_, staged, _) = unsafe { storage.align_to_mut::<i128>() };
    let staged = staged.get_mut(..n).ok_or_else(|| invalid("scratch", "buffer too short", params))?;
    ricemath_conv::exact::convolve_exact(read!(x, nx), read!(k, nk), staged, work).map_err(|e| fault_of(&e, params))?;
    for ((value, lo), hi) in staged.iter().zip(write!(out_lo, nout)).zip(write!(out_hi, nout)) {
        let bytes = value.to_le_bytes();
        let (low, high) = bytes.split_at(8);
        *lo = u64::from_le_bytes(low.try_into().unwrap_or([0; 8]));
        *hi = i64::from_le_bytes(high.try_into().unwrap_or([0; 8]));
    }
    // SAFETY: run checked written; the caller guarantees exclusive valid storage.
    unsafe { put(written, n); }
    Ok(())
});

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem, ptr};
    macro_rules! boundary_test {
        ($test:ident, $function:ident) => {
            #[test]
            fn $test() {
                let line = include_str!("../../tests/fixtures/exact.tsv")
                    .lines()
                    .find(|line| line.starts_with("output_len\t"))
                    .unwrap();
                let args: std::vec::Vec<_> = line.split('\t').nth(1).unwrap().split(',').collect();
                let nx = args[0].parse::<usize>().unwrap();
                let nk = args[1].parse::<usize>().unwrap();
                assert_eq!(args[2], "full");
                let mut out = 73;
                let mut detail = fault_of(&Error::NoValue { reason: "sentinel" }, &[]).detail();
                // SAFETY: both pointers refer to live, distinct writable objects.
                let code = unsafe { $function(nx, nk, 0, &mut out, &mut detail) };
                let value = ricemath_conv::output_len(nx, nk, Mode::Full).unwrap();
                assert_eq!(code, 0);
                assert_eq!(detail, RmConvErrorDetail::default());
                assert_eq!(out.to_ne_bytes(), value.to_ne_bytes());
                out = 73;
                // SAFETY: both pointers refer to live, distinct writable objects.
                assert_eq!(unsafe { $function(0, 1, 0, &mut out, &mut detail) }, 257);
                assert_eq!(detail.field, text("nx"));
                assert_eq!(detail.reason, text("must not be 0"));
                // SAFETY: out is writable and detail may be null.
                let code = unsafe { $function(0, 1, 0, &mut out, ptr::null_mut()) };
                assert_eq!(code, 257);
                // SAFETY: null output is rejected before use; detail is writable.
                let code = unsafe { $function(0, 0, 99, ptr::null_mut(), &mut detail) };
                assert_eq!(code, 1027);
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: out is writable and detail may be null.
                let code = unsafe { $function(1, 1, 99, &mut out, ptr::null_mut()) };
                assert_eq!(code, 769);
                assert_eq!(out, 73);
            }
        };
    }
    boundary_test!(boundary_f64, rm_conv_output_len);
    boundary_test!(boundary_f32, rm_conv_output_len_f32);

    macro_rules! row_tests {
        ($test:ident, $real:ty, $fixture:literal,
         [$($len:ident => $core_len:ident($($arg:ident),*)),*],
         [$($c:ident => $module:ident::$core:ident : $kind:ident),*]) => {
            #[test]
            fn $test() {
                $(let args: std::vec::Vec<usize> = include_str!("../../tests/fixtures/exact.tsv").lines()
                    .map(|line| line.split('\t').collect::<std::vec::Vec<_>>())
                    .find(|row| row.first() == Some(&stringify!($core_len)) && row.get(2) == Some(&"-")).unwrap()[1]
                    .split(',').map(|v| v.parse().unwrap()).collect();
                let mut cargs = args.iter().copied();
                let mut core_args = args.iter().copied();
                let mut n = 73;
                let mut detail = RmConvErrorDetail::default();
                // SAFETY: output and detail are separate live objects.
                let code = unsafe { $len($({ let _ = stringify!($arg); cargs.next().unwrap() },)* &mut n, &mut detail) };
                assert_eq!(code, RM_CONV_OK);
                assert_eq!(n, ricemath_conv::mode::$core_len($({ let _ = stringify!($arg); core_args.next().unwrap() }),*).unwrap());
                assert_eq!(detail, RmConvErrorDetail::default());
                for null_detail in [false, true] {
                    n = 73;
                    let d = if null_detail { ptr::null_mut() } else { &mut detail };
                    let error = ricemath_conv::mode::$core_len($({ let _ = stringify!($arg); 0 }),*).unwrap_err();
                    let field = if stringify!($core_len) == "wiener_scratch_len" { "ny" }
                        else if stringify!($core_len) == "stream_scratch_len" { "nk" } else { "nx" };
                    let expected = fault_of(&error, &[&[field]]).detail();
                    // SAFETY: out is live and detail is writable or null.
                    let code = unsafe { $len($({ let _ = stringify!($arg); 0 },)* &mut n, d) };
                    assert_eq!(code, expected.code);
                    if !null_detail { assert_eq!(detail, expected); }
                    assert_eq!(n, 73);
                }
                // SAFETY: null output is rejected before use.
                let code = unsafe { $len($({ let _ = stringify!($arg); 0 },)* ptr::null_mut(), &mut detail) };
                assert_eq!(code, positioned(RM_CONV_NULL_POINTER, Some(args.len())));
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));)*
                $(let columns: std::vec::Vec<_> = include_str!($fixture).lines()
                    .map(|line| line.split('\t').collect::<std::vec::Vec<_>>())
                    .find(|row| row.first() == Some(&"circular_convolve") && row.get(2) == Some(&"r") && row.get(8) == Some(&"-")
                        && row[5].split(',').count() >= 3 && row[6].split(',').count() >= 2).unwrap();
                let parse = |column: usize| columns[column].split(',')
                    .map(|v| v.parse::<$real>().unwrap()).collect::<std::vec::Vec<_>>();
                let x = parse(5);
                let k = parse(6);
                let mut expected = std::vec![0.0; x.len() + k.len()];
                let mut actual = expected.clone();
                let mut scratch = std::vec![ricemath_conv::Complex::<$real>::ZERO;
                    ricemath_conv::fft_scratch_len(x.len(), k.len()).unwrap()];
                let mut c_scratch = std::vec![RmConvComplex::from(ricemath_conv::Complex::<$real>::ZERO); scratch.len()];
                let _ = (&mut scratch, &mut c_scratch);
                let mut n = 73;
                let mut detail = RmConvErrorDetail::default();
                let expected_n = core_call!($kind, ricemath_conv::$module::$core, x, k, expected, scratch).unwrap();
                // SAFETY: all buffers are live, aligned, nonoverlapping and correctly sized.
                let code = unsafe { c_call!($kind, $c, x, k, actual, c_scratch, actual.as_mut_ptr(), &mut n, &mut detail) };
                assert_eq!((code, n), (RM_CONV_OK, expected_n));
                assert_eq!(detail, RmConvErrorDetail::default());
                for (a, b) in actual.iter().zip(&expected) { assert_eq!(a.to_bits(), b.to_bits()); }
                for (null_out, null_detail, null_data) in [(false, false, false), (false, true, false), (true, false, false), (false, false, true)] {
                    actual.fill(73.0);
                    n = 73;
                    let out = if null_out { ptr::null_mut() } else { &mut n };
                    let d = if null_detail { ptr::null_mut() } else { &mut detail };
                    let data = if null_data { ptr::null_mut() } else { actual.as_mut_ptr() };
                    let empty = std::vec::Vec::<$real>::new();
                    // SAFETY: empty inputs remain non-null; null output/detail are supported.
                    let code = unsafe { c_call!($kind, $c, empty, k, actual, c_scratch, data, out, d) };
                    let (field, reason, position) = if null_out {
                        ("written", "the pointer is null", output_position!($kind))
                    } else if null_data { ("out", "the pointer is null", output_position!($kind) - 2) }
                    else { ("x", "must not be empty", 0) };
                    let want = positioned(if null_out || null_data { RM_CONV_NULL_POINTER } else { RM_CONV_INVALID_INPUT }, Some(position));
                    assert_eq!(code, want);
                    if !null_detail {
                        assert_eq!(detail.code, want);
                        assert_eq!(detail.field, text(field));
                        assert_eq!(detail.reason, text(reason));
                        assert_eq!(detail.set, 0);
                    }
                    assert_eq!(n, 73);
                    assert!(actual.iter().all(|v| v.to_bits() == <$real>::to_bits(73.0)));
                })*
                assert_eq!(size_of::<RmConvComplex<$real>>(), 2 * size_of::<$real>());
                assert_eq!(mem::offset_of!(RmConvComplex<$real>, re), 0);
                assert_eq!(mem::offset_of!(RmConvComplex<$real>, im), size_of::<$real>());
            }
        };
    }
    macro_rules! output_position {
        (circular) => {
            6
        };
        (two_d) => {
            8
        };
        (direct) => {
            7
        };
        (fft) => {
            9
        };
    }
    macro_rules! core_call {
        (circular, $f:path, $x:ident, $k:ident, $o:ident, $s:ident) => {
            $f(&$x, &$k, &mut $o)
        };
        (two_d, $f:path, $x:ident, $k:ident, $o:ident, $s:ident) => {
            $f(&$x, $x.len(), &$k, $k.len(), &mut $o)
        };
        (direct, $f:path, $x:ident, $k:ident, $o:ident, $s:ident) => {
            $f(&$x, &$k, Mode::Full, &mut $o)
        };
        (fft, $f:path, $x:ident, $k:ident, $o:ident, $s:ident) => {
            $f(&$x, &$k, Mode::Full, &mut $o, &mut $s)
        };
    }
    macro_rules! c_call {
        (circular, $f:ident, $x:ident, $k:ident, $o:ident, $s:ident, $data:expr, $n:expr, $d:expr) => {
            $f(
                $x.as_ptr(),
                $x.len(),
                $k.as_ptr(),
                $k.len(),
                $data,
                $o.len(),
                $n,
                $d,
            )
        };
        (two_d, $f:ident, $x:ident, $k:ident, $o:ident, $s:ident, $data:expr, $n:expr, $d:expr) => {
            $f(
                $x.as_ptr(),
                $x.len(),
                $x.len(),
                $k.as_ptr(),
                $k.len(),
                $k.len(),
                $data,
                $o.len(),
                $n,
                $d,
            )
        };
        (direct, $f:ident, $x:ident, $k:ident, $o:ident, $s:ident, $data:expr, $n:expr, $d:expr) => {
            $f(
                $x.as_ptr(),
                $x.len(),
                $k.as_ptr(),
                $k.len(),
                0,
                $data,
                $o.len(),
                $n,
                $d,
            )
        };
        (fft, $f:ident, $x:ident, $k:ident, $o:ident, $s:ident, $data:expr, $n:expr, $d:expr) => {
            $f(
                $x.as_ptr(),
                $x.len(),
                $k.as_ptr(),
                $k.len(),
                0,
                $s.as_mut_ptr(),
                $s.len(),
                $data,
                $o.len(),
                $n,
                $d,
            )
        };
    }
    row_tests!(row_f64, f64, "../../tests/fixtures/values.tsv",
        [rm_conv_fft_len => fft_len(a, b), rm_conv_fft_scratch_len => fft_scratch_len(a, b), rm_conv_oa_block_len => oa_block_len(a, b), rm_conv_oa_scratch_len => oa_scratch_len(a, b), rm_conv_stream_scratch_len => stream_scratch_len(a, b), rm_conv_wiener_scratch_len => wiener_scratch_len(a)],
        [rm_conv_circular_convolve => circular::circular_convolve: circular, rm_conv_circular_correlate => circular::circular_correlate: circular, rm_conv_circular_convolve_2d => circular::circular_convolve_2d: two_d, rm_conv_circular_correlate_2d => circular::circular_correlate_2d: two_d, rm_conv_convolve => direct::convolve: direct, rm_conv_correlate => direct::correlate: direct, rm_conv_fftconvolve => fftconv::fftconvolve: fft, rm_conv_fftcorrelate => fftconv::fftcorrelate: fft]);
    row_tests!(row_f32, f32, "../../tests/fixtures/values_f32.tsv",
        [rm_conv_fft_len_f32 => fft_len(a, b), rm_conv_fft_scratch_len_f32 => fft_scratch_len(a, b), rm_conv_oa_block_len_f32 => oa_block_len(a, b), rm_conv_oa_scratch_len_f32 => oa_scratch_len(a, b), rm_conv_stream_scratch_len_f32 => stream_scratch_len(a, b), rm_conv_wiener_scratch_len_f32 => wiener_scratch_len(a)],
        [rm_conv_circular_convolve_f32 => circular::circular_convolve: circular, rm_conv_circular_correlate_f32 => circular::circular_correlate: circular, rm_conv_circular_convolve_2d_f32 => circular::circular_convolve_2d: two_d, rm_conv_circular_correlate_2d_f32 => circular::circular_correlate_2d: two_d, rm_conv_convolve_f32 => direct::convolve: direct, rm_conv_correlate_f32 => direct::correlate: direct, rm_conv_fftconvolve_f32 => fftconv::fftconvolve: fft, rm_conv_fftcorrelate_f32 => fftconv::fftcorrelate: fft]);
    use ricemath_conv::Complex;
    type Rows<'a> = Vec<&'a str>;
    fn cols<'a>(text: &'a str, name: &str) -> Rows<'a> {
        text.lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.split('\t').collect::<Rows<'_>>())
            .find(|r| r.first() == Some(&name) && r.get(2) == Some(&"r") && r.get(8) == Some(&"-"))
            .unwrap()
    }
    fn nums<T: core::str::FromStr>(s: &str) -> Vec<T> {
        s.split(',').filter_map(|v| v.parse().ok()).collect()
    }
    fn mode_of(text: &str) -> i32 {
        ["full", "same", "valid"]
            .iter()
            .position(|m| *m == text)
            .and_then(|p| i32::try_from(p).ok())
            .unwrap()
    }
    fn core_mode(code: i32) -> Mode {
        mode(code, &[]).unwrap()
    }
    fn untouched<R: Copy + Into<f64>>(out: &[R], n: usize) -> bool {
        n == 73
            && out
                .iter()
                .all(|v| (*v).into().to_bits() == 73.0_f64.to_bits())
    }
    /// One valid call matches the core bits; an error, a null `out` and a null `detail` are coded.
    fn verify<R: Copy + Into<f64>>(
        names: &[&str],
        err: Error,
        want: (&[R], usize),
        mut run: impl FnMut(bool, bool, *mut RmConvErrorDetail) -> (i32, Vec<R>, usize),
    ) {
        let groups: Vec<[&str; 1]> = names.iter().map(|n| [*n]).collect();
        let params: Vec<&[&str]> = groups.iter().map(<[&str; 1]>::as_slice).collect();
        let fault = fault_of(&err, &params).detail();
        let mut d = RmConvErrorDetail::default();
        let (code, out, n) = run(false, false, &raw mut d);
        assert_eq!((code, n), (RM_CONV_OK, want.1));
        assert_eq!(d, RmConvErrorDetail::default());
        assert_eq!(out.len(), want.0.len());
        for (a, b) in out.iter().zip(want.0) {
            assert_eq!((*a).into().to_bits(), (*b).into().to_bits());
        }
        for null_detail in [false, true] {
            let det = if null_detail {
                ptr::null_mut()
            } else {
                &raw mut d
            };
            let (code, out, n) = run(true, false, det);
            assert_eq!(code, fault.code);
            assert!(untouched(&out, n));
            if !null_detail {
                assert_eq!(d, fault);
            }
        }
        let last = names.len() - 1;
        let null_code = positioned(RM_CONV_NULL_POINTER, Some(last));
        let (code, out, n) = run(false, true, &raw mut d);
        assert_eq!(code, null_code);
        assert_eq!(d.code, null_code);
        assert_eq!(d.field, text(names[last]));
        assert_eq!(d.reason, text("the pointer is null"));
        assert!(untouched(&out, n));
        assert_eq!(run(false, true, ptr::null_mut()).0, null_code);
    }
    macro_rules! suite {
        ($m:ident, $real:ty, $values:literal, $batch:literal, $axis:literal, $fir:literal, $nsr:literal, $rl:literal,
         [$cost:ident, $choose:ident, $oac:ident, $oacor:ident, $ca:ident, $cora:ident, $cb:ident, $corb:ident, $cax:ident, $corax:ident,
          $os:ident, $fir_fn:ident, $w:ident, $wn:ident, $t:ident, $rl_fn:ident]) => {
            mod $m {
                use super::*;
                const VALUES: &str = include_str!($values);
                fn scratch_len(nx: usize, nk: usize) -> usize {
                    let a = ricemath_conv::mode::fft_scratch_len(nx, nk).unwrap();
                    a.max(ricemath_conv::mode::oa_scratch_len(nx, nk).unwrap())
                }
                /// Runs `verify` over one C call; `$len` is the input length, zeroed when `bad`.
                macro_rules! probe {
                    ($names:expr, $err:expr, $want:expr, $nout:expr, $len:expr, |$l:ident, $o:ident, $p:ident, $d:ident| $call:expr) => {
                        verify(&$names, $err, $want, |bad, null_out, $d| {
                            let mut out: std::vec::Vec<$real> = std::vec![73.0; $nout];
                            let mut n = 73;
                            let $l = if bad { 0 } else { $len };
                            let $o = out.as_mut_ptr();
                            let $p = if null_out { ptr::null_mut() } else { &mut n };
                            // SAFETY: live distinct buffers; null pointers are rejected first.
                            let code = unsafe { $call };
                            (code, out, n)
                        })
                    };
                }
                macro_rules! conv_like {
                    ($c:ident, $core:path, $fx:literal, $text:expr) => {{
                        let r = cols($text, $fx);
                        let (x, k): (std::vec::Vec<$real>, std::vec::Vec<$real>) = (nums(r[5]), nums(r[6]));
                        let (m, nout) = (mode_of(r[3]), r[7].parse::<usize>().unwrap());
                        let ns = scratch_len(x.len(), k.len());
                        let mut want = std::vec![0.0; nout];
                        let mut ws = std::vec![Complex::<$real>::ZERO; ns];
                        let wn = $core(&x, &k, core_mode(m), &mut want, &mut ws).unwrap();
                        let err = $core(&[], &k, core_mode(m), &mut want, &mut ws).unwrap_err();
                        let mut cs = std::vec![RmConvComplex::from(Complex::<$real>::ZERO); ns];
                        let names = ["x", "nx", "k", "nk", "mode", "scratch", "nscratch", "out", "nout", "written"];
                        probe!(names, err, (&want, wn), nout, x.len(), |nx, o, w, d| $c(x.as_ptr(), nx, k.as_ptr(), k.len(), m, cs.as_mut_ptr(), ns, o, nout, w, d));
                    }};
                }
                #[test]
                fn overlap_add_and_auto() {
                    conv_like!($oac, ricemath_conv::overlap_add::oaconvolve, "oaconvolve", VALUES);
                    conv_like!($oacor, ricemath_conv::overlap_add::oacorrelate, "oacorrelate", VALUES);
                    conv_like!($ca, ricemath_conv::auto::convolve_auto, "convolve_auto", VALUES);
                    conv_like!($cora, ricemath_conv::auto::correlate_auto, "correlate_auto", VALUES);
                }
                macro_rules! batch_like {
                    ($c:ident, $core:path, $fx:literal) => {{
                        let r = cols(include_str!($batch), $fx);
                        let (x, k): (std::vec::Vec<$real>, std::vec::Vec<$real>) = (nums(r[5]), nums(r[6]));
                        let lens: std::vec::Vec<usize> = nums(r[13]);
                        let (m, nout) = (mode_of(r[3]), r[7].parse::<usize>().unwrap());
                        let ns = scratch_len(x.len(), k.len());
                        let mut want = std::vec![0.0; nout];
                        let mut ws = std::vec![Complex::<$real>::ZERO; ns];
                        let wn = $core(&x, &lens, &k, core_mode(m), &mut want, &mut ws).unwrap();
                        let err = $core(&[], &lens, &k, core_mode(m), &mut want, &mut ws).unwrap_err();
                        let mut cs = std::vec![RmConvComplex::from(Complex::<$real>::ZERO); ns];
                        let names = ["x", "nx", "lens", "nlens", "k", "nk", "mode", "scratch", "nscratch", "out", "nout", "written"];
                        probe!(names, err, (&want, wn), nout, x.len(), |nx, o, w, d| $c(x.as_ptr(), nx, lens.as_ptr(), lens.len(), k.as_ptr(), k.len(), m, cs.as_mut_ptr(), ns, o, nout, w, d));
                    }};
                }
                macro_rules! axis_like {
                    ($c:ident, $core:path, $fx:literal) => {{
                        let r = cols(include_str!($axis), $fx);
                        let (x, k): (std::vec::Vec<$real>, std::vec::Vec<$real>) = (nums(r[5]), nums(r[6]));
                        let shape: [usize; 2] = [r[13].parse().unwrap(), r[14].parse().unwrap()];
                        let axis: usize = r[15].parse().unwrap();
                        let (m, nout) = (mode_of(r[3]), r[7].parse::<usize>().unwrap());
                        let ns = scratch_len(x.len(), k.len());
                        let nl = x.len() + nout;
                        let mut want = std::vec![0.0; nout];
                        let mut ws = std::vec![Complex::<$real>::ZERO; ns];
                        let mut lane = std::vec![0.0; nl];
                        let wn = $core(&x, shape, axis, &k, core_mode(m), &mut want, &mut ws, &mut lane).unwrap();
                        let err = $core(&[], shape, axis, &k, core_mode(m), &mut want, &mut ws, &mut lane).unwrap_err();
                        let mut cs = std::vec![RmConvComplex::from(Complex::<$real>::ZERO); ns];
                        let names = ["x", "nx", "shape", "axis", "k", "nk", "mode", "scratch", "nscratch", "lane", "nlane", "out", "nout", "written"];
                        let mut lane_c: std::vec::Vec<$real> = std::vec![0.0; nl];
                        probe!(names, err, (&want, wn), nout, x.len(), |nx, o, w, d| $c(x.as_ptr(), nx, shape.as_ptr(), axis, k.as_ptr(), k.len(), m, cs.as_mut_ptr(), ns, lane_c.as_mut_ptr(), nl, o, nout, w, d));
                    }};
                }
                #[test]
                fn batch_and_axis() {
                    batch_like!($cb, ricemath_conv::auto::convolve_batch, "convolve_batch");
                    batch_like!($corb, ricemath_conv::auto::correlate_batch, "correlate_batch");
                    axis_like!($cax, ricemath_conv::auto::convolve_axis, "convolve_axis");
                    axis_like!($corax, ricemath_conv::auto::correlate_axis, "correlate_axis");
                }
                #[test]
                fn method_functions() {
                    let exact = include_str!("../../tests/fixtures/exact.tsv");
                    let args = |name: &str| -> std::vec::Vec<&str> {
                        let line = exact.lines().find(|l| l.starts_with(name) && l[name.len()..].starts_with('\t')).unwrap();
                        line.split('\t').nth(1).unwrap().split(',').collect()
                    };
                    let a = args("method_cost");
                    let code = ["direct", "fft", "overlap_add"].iter().position(|m| *m == a[0]).and_then(|p| i32::try_from(p).ok()).unwrap();
                    let (nx, nk, cx): (usize, usize, i32) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
                    let want = ricemath_conv::method::method_cost(method_of(code, &[]).unwrap(), nx, nk, cx == 1).unwrap();
                    let err = ricemath_conv::method::method_cost(method_of(code, &[]).unwrap(), 0, nk, cx == 1).unwrap_err();
                    let names = ["method", "nx", "nk", "complex", "written"];
                    verify::<f64>(&names, err, (&[], want), |bad, null_out, d| {
                        let mut n = 73;
                        let w = if null_out { ptr::null_mut() } else { &mut n };
                        // SAFETY: live output; null pointers are rejected first.
                        let c = unsafe { $cost(code, if bad { 0 } else { nx }, nk, cx, w, d) };
                        (c, std::vec::Vec::new(), n)
                    });
                    let a = args("choose_method");
                    let (nx, nk): (usize, usize) = (a[0].parse().unwrap(), a[1].parse().unwrap());
                    let (cx, fin): (i32, i32) = (a[2].parse().unwrap(), a[3].parse().unwrap());
                    let got = ricemath_conv::method::choose_method(nx, nk, cx == 1, fin == 1).unwrap();
                    let err = ricemath_conv::method::choose_method(0, nk, cx == 1, fin == 1).unwrap_err();
                    let names = ["nx", "nk", "complex", "finite", "written"];
                    verify::<f64>(&names, err, (&[], usize::try_from(code_of(got)).unwrap()), |bad, null_out, d| {
                        let mut v: i32 = 73;
                        let w = if null_out { ptr::null_mut() } else { &mut v };
                        // SAFETY: live output; null pointers are rejected first.
                        let c = unsafe { $choose(if bad { 0 } else { nx }, nk, cx, fin, w, d) };
                        (c, std::vec::Vec::new(), usize::try_from(v).unwrap())
                    });
                }
                #[test]
                fn stream_functions() {
                    let r = cols(VALUES, "overlap_save");
                    let (x, k): (std::vec::Vec<$real>, std::vec::Vec<$real>) = (nums(r[5]), nums(r[6]));
                    let (block, nout): (usize, usize) = (r[4].parse().unwrap(), r[7].parse().unwrap());
                    let ns = ricemath_conv::mode::stream_scratch_len(k.len(), block).unwrap();
                    let mut want = std::vec![0.0; nout];
                    let mut ws = std::vec![Complex::<$real>::ZERO; ns];
                    let mut hist = std::vec![0.0; k.len() - 1];
                    let wn = ricemath_conv::stream::overlap_save(&x, &k, block, &mut want, &mut ws, &mut hist).unwrap();
                    let err = ricemath_conv::stream::overlap_save(&[], &k, block, &mut want, &mut ws, &mut hist).unwrap_err();
                    let mut cs = std::vec![RmConvComplex::from(Complex::<$real>::ZERO); ns];
                    let names = ["x", "nx", "k", "nk", "block", "scratch", "nscratch", "history", "nhistory", "out", "nout", "written"];
                    let mut h: std::vec::Vec<$real> = std::vec![0.0; k.len() - 1];
                    probe!(names, err, (&want, wn), nout, x.len(), |nx, o, w, d| $os(x.as_ptr(), nx, k.as_ptr(), k.len(), block, cs.as_mut_ptr(), ns, h.as_mut_ptr(), h.len(), o, nout, w, d));
                    let r = cols(include_str!($fir), "direct_fir");
                    let (x, k): (std::vec::Vec<$real>, std::vec::Vec<$real>) = (nums(r[5]), nums(r[6]));
                    let nout: usize = r[7].parse().unwrap();
                    let mut want = std::vec![0.0; nout];
                    let mut hist = std::vec![0.0; k.len() - 1];
                    let wn = ricemath_conv::stream::direct_fir(&x, &k, &mut want, &mut hist).unwrap();
                    let err = ricemath_conv::stream::direct_fir(&[], &k, &mut want, &mut hist).unwrap_err();
                    let names = ["x", "nx", "k", "nk", "history", "nhistory", "out", "nout", "written"];
                    let mut h: std::vec::Vec<$real> = std::vec![0.0; k.len() - 1];
                    probe!(names, err, (&want, wn), nout, x.len(), |nx, o, w, d| $fir_fn(x.as_ptr(), nx, k.as_ptr(), k.len(), h.as_mut_ptr(), h.len(), o, nout, w, d));
                }
                #[test]
                fn wiener_functions() {
                    let r = cols(VALUES, "wiener_deconvolve");
                    let (y, k): (std::vec::Vec<$real>, std::vec::Vec<$real>) = (nums(r[5]), nums(r[6]));
                    let (snr, nout): ($real, usize) = (r[4].parse().unwrap(), r[7].parse().unwrap());
                    let ns = ricemath_conv::mode::wiener_scratch_len(y.len()).unwrap();
                    let mut want = std::vec![0.0; nout];
                    let mut ws = std::vec![Complex::<$real>::ZERO; ns];
                    let wn = ricemath_conv::wiener::wiener_deconvolve(&y, &k, snr, &mut want, &mut ws).unwrap();
                    let err = ricemath_conv::wiener::wiener_deconvolve(&[], &k, snr, &mut want, &mut ws).unwrap_err();
                    let mut cs = std::vec![RmConvComplex::from(Complex::<$real>::ZERO); ns];
                    let names = ["y", "ny", "k", "nk", "snr", "scratch", "nscratch", "out", "nout", "written"];
                    probe!(names, err, (&want, wn), nout, y.len(), |ny, o, w, d| $w(y.as_ptr(), ny, k.as_ptr(), k.len(), snr, cs.as_mut_ptr(), ns, o, nout, w, d));
                    let r = cols(include_str!($nsr), "wiener_deconvolve_nsr");
                    let (y, k): (std::vec::Vec<$real>, std::vec::Vec<$real>) = (nums(r[4]), nums(r[5]));
                    let (nsr, nout): (std::vec::Vec<$real>, usize) = (std::vec![r[3].parse().unwrap(); y.len()], r[6].parse().unwrap());
                    let ns = ricemath_conv::mode::wiener_scratch_len(y.len()).unwrap();
                    let mut want = std::vec![0.0; nout];
                    let mut ws = std::vec![Complex::<$real>::ZERO; ns];
                    let wn = ricemath_conv::wiener::wiener_deconvolve_nsr(&y, &k, &nsr, &mut want, &mut ws).unwrap();
                    let err = ricemath_conv::wiener::wiener_deconvolve_nsr(&[], &k, &nsr, &mut want, &mut ws).unwrap_err();
                    let mut cs = std::vec![RmConvComplex::from(Complex::<$real>::ZERO); ns];
                    let names = ["y", "ny", "k", "nk", "nsr", "nnsr", "scratch", "nscratch", "out", "nout", "written"];
                    probe!(names, err, (&want, wn), nout, y.len(), |ny, o, w, d| $wn(y.as_ptr(), ny, k.as_ptr(), k.len(), nsr.as_ptr(), nsr.len(), cs.as_mut_ptr(), ns, o, nout, w, d));
                    let r = cols(include_str!($nsr), "tikhonov_gcv");
                    let (y, k): (std::vec::Vec<$real>, std::vec::Vec<$real>) = (nums(r[4]), nums(r[5]));
                    let lambda: $real = r[3].parse().unwrap();
                    let value = ricemath_conv::wiener::tikhonov_gcv(&y, &k, lambda, &mut ws).unwrap();
                    let err = ricemath_conv::wiener::tikhonov_gcv(&[], &k, lambda, &mut ws).unwrap_err();
                    let names = ["y", "ny", "k", "nk", "lambda", "scratch", "nscratch", "written"];
                    verify(&names, err, (&[value], 73), |bad, null_out, d| {
                        let mut v: [$real; 1] = [73.0];
                        let ny = if bad { 0 } else { y.len() };
                        let w = if null_out { ptr::null_mut() } else { v.as_mut_ptr() };
                        // SAFETY: live distinct buffers; null pointers are rejected first.
                        let code = unsafe { $t(y.as_ptr(), ny, k.as_ptr(), k.len(), lambda, cs.as_mut_ptr(), ns, w, d) };
                        (code, v.to_vec(), 73)
                    });
                    let r = include_str!($rl).lines().map(|l| l.split('\t').collect::<Rows<'_>>()).find(|r| r.first() == Some(&"richardson_lucy") && r.get(7) == Some(&"-")).unwrap();
                    let (y, k): (std::vec::Vec<$real>, std::vec::Vec<$real>) = (nums(r[3]), nums(r[4]));
                    let (iters, nout, nscr): (usize, usize, usize) = (r[2].parse().unwrap(), r[5].parse().unwrap(), r[6].parse().unwrap());
                    let mut want = std::vec![0.0; nout];
                    let mut rs = std::vec![0.0; nscr];
                    let wn = ricemath_conv::wiener::richardson_lucy(&y, &k, iters, &mut want, &mut rs).unwrap();
                    let err = ricemath_conv::wiener::richardson_lucy(&[], &k, iters, &mut want, &mut rs).unwrap_err();
                    let names = ["y", "ny", "k", "nk", "iterations", "scratch", "nscratch", "out", "nout", "written"];
                    let mut s: std::vec::Vec<$real> = std::vec![0.0; nscr];
                    probe!(names, err, (&want, wn), nout, y.len(), |ny, o, w, d| $rl_fn(y.as_ptr(), ny, k.as_ptr(), k.len(), iters, s.as_mut_ptr(), nscr, o, nout, w, d));
                }
            }
        };
    }
    suite!(
        part3_f64,
        f64,
        "../../tests/fixtures/values.tsv",
        "../../tests/data/batch.tsv",
        "../../tests/data/axis.tsv",
        "../../tests/data/direct_fir.tsv",
        "../../tests/data/wiener_nsr.tsv",
        "../../tests/data/richardson_lucy.tsv",
        [
            rm_conv_method_cost,
            rm_conv_choose_method,
            rm_conv_oaconvolve,
            rm_conv_oacorrelate,
            rm_conv_convolve_auto,
            rm_conv_correlate_auto,
            rm_conv_convolve_batch,
            rm_conv_correlate_batch,
            rm_conv_convolve_axis,
            rm_conv_correlate_axis,
            rm_conv_overlap_save,
            rm_conv_direct_fir,
            rm_conv_wiener_deconvolve,
            rm_conv_wiener_deconvolve_nsr,
            rm_conv_tikhonov_gcv,
            rm_conv_richardson_lucy
        ]
    );
    suite!(
        part3_f32,
        f32,
        "../../tests/fixtures/values_f32.tsv",
        "../../tests/data/batch_f32.tsv",
        "../../tests/data/axis_f32.tsv",
        "../../tests/data/direct_fir_f32.tsv",
        "../../tests/data/wiener_nsr_f32.tsv",
        "../../tests/data/richardson_lucy_f32.tsv",
        [
            rm_conv_method_cost_f32,
            rm_conv_choose_method_f32,
            rm_conv_oaconvolve_f32,
            rm_conv_oacorrelate_f32,
            rm_conv_convolve_auto_f32,
            rm_conv_correlate_auto_f32,
            rm_conv_convolve_batch_f32,
            rm_conv_correlate_batch_f32,
            rm_conv_convolve_axis_f32,
            rm_conv_correlate_axis_f32,
            rm_conv_overlap_save_f32,
            rm_conv_direct_fir_f32,
            rm_conv_wiener_deconvolve_f32,
            rm_conv_wiener_deconvolve_nsr_f32,
            rm_conv_tikhonov_gcv_f32,
            rm_conv_richardson_lucy_f32
        ]
    );
    #[test]
    fn detail_layout_and_text() {
        assert_eq!(size_of::<RmConvErrorDetail>(), 208);
        macro_rules! offsets {
            ($($field:ident: $offset:literal),*) => { $(assert_eq!(mem::offset_of!(RmConvErrorDetail, $field), $offset);)* };
        }
        offsets!(code: 0, set: 4, expected: 8, found: 16, index: 24,
            expected_value: 32, found_value: 40, field: 48, reason: 80);
        let value: [c_char; 4] = text("ééé");
        assert_eq!(value.map(|c| c.to_ne_bytes()[0]), [0xc3, 0xa9, 0, 0]);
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
        for (code, name) in (0..=5).chain([255]).zip(
            "ok invalid_input no_value null_pointer panic unknown_error unknown".split_whitespace(),
        ) {
            assert_eq!(rm_conv_error_kind(code), code & 255);
            // SAFETY: the fixed function returns a static NUL-terminated string.
            let value = unsafe { CStr::from_ptr(rm_conv_error_kind_name(code)) };
            assert_eq!(value.to_str(), Ok(name));
        }
        assert_eq!(rm_conv_error_kind(257), 1);
        // SAFETY: version is a static NUL-terminated string.
        let version = unsafe { CStr::from_ptr(rm_conv_version()) };
        assert_eq!(version.to_str(), Ok(ricemath_conv::VERSION));
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_is_a_fault() {
        let result = run([], || -> Result<(), Fault> { panic!("test panic") });
        let fault = result.unwrap_err();
        assert_eq!(fault.code, RM_CONV_PANIC);
        assert_eq!(fault.reason, "the library had an internal error");
    }
}
