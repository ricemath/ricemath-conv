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
    (value, $real:ty) => { *mut $real };
    ($kind:ident, $real:ty) => { abi!($kind) };
    (lens) => { *const usize };
    (method) => { i32 };
    (flag) => { i32 };
    (code) => { *mut i32 };
    (usize) => { usize };
    (mode) => { i32 };
    (out) => { *mut usize };
}
macro_rules! null {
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
    ($value:ident, real) => {
        false
    };
    ($value:ident, method) => {
        false
    };
    ($value:ident, flag) => {
        false
    };
}
macro_rules! names {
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
        _ => 2,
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
