//! WebAssembly module with a plain C ABI: one numbered call export for `f64`, one for `f32`.
//! The argument list, the result list and the error detail live in one thread-local state;
//! the host writes the argument list through `rm_conv_wasm_args` and reads the result list.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_conv::mode::{
    fft_len, fft_scratch_len, oa_block_len, oa_scratch_len, output_len, stream_scratch_len,
    wiener_scratch_len,
};
use ricemath_conv::{Complex, Error, Float, Method, Mode, Sample};
use ricemath_conv_capi::{RmConvErrorDetail, fault_of};

/// Status of a call with a wrong argument count, an unknown function or a bad value.
pub const RM_CONV_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;

/// Function names; the index is the function number (the order of the C export lines).
pub const FUNCTION_NAMES: [&CStr; 91] = [
    c"fft_len",
    c"fft_scratch_len",
    c"oa_block_len",
    c"oa_scratch_len",
    c"stream_scratch_len",
    c"wiener_scratch_len",
    c"circular_convolve",
    c"circular_correlate",
    c"circular_convolve_2d",
    c"circular_correlate_2d",
    c"convolve",
    c"correlate",
    c"fftconvolve",
    c"fftcorrelate",
    c"output_len",
    c"method_cost",
    c"choose_method",
    c"oaconvolve",
    c"oacorrelate",
    c"convolve_auto",
    c"correlate_auto",
    c"convolve_batch",
    c"correlate_batch",
    c"convolve_axis",
    c"correlate_axis",
    c"overlap_save",
    c"direct_fir",
    c"wiener_deconvolve",
    c"wiener_deconvolve_nsr",
    c"tikhonov_gcv",
    c"richardson_lucy",
    c"convolve_u",
    c"correlate_u",
    c"fftconvolve_u",
    c"fftcorrelate_u",
    c"oaconvolve_u",
    c"oacorrelate_u",
    c"circular_convolve_u",
    c"circular_correlate_u",
    c"wiener_deconvolve_u",
    c"wiener_deconvolve_nsr_u",
    c"tikhonov_gcv_u",
    c"tikhonov_lcurve",
    c"tikhonov_lcurve_u",
    c"convolve_3d",
    c"circular_convolve_3d",
    c"convolve_3d_u",
    c"exact_scratch_len",
    c"convolve_exact",
    c"output_len_3d",
    c"u_work_len",
    c"u3_work_len",
    c"upfirdn_len",
    c"upfirdn",
    c"upfirdn_u",
    c"resample_poly_len",
    c"kaiser_filter_len",
    c"kaiser_lowpass",
    c"resample_poly",
    c"resample_poly_u",
    c"resample_poly_kaiser",
    c"resample_fourier",
    c"resample_fourier_u",
    c"savgol_coeffs_work_len",
    c"savgol_filter_work_len",
    c"savgol_coeffs",
    c"savgol_filter",
    c"savgol_filter_u",
    c"gaussian_kernel_len",
    c"gaussian_kernel",
    c"gaussian_filter_1d",
    c"gaussian_filter_1d_u",
    c"gaussian_filter_2d",
    c"gaussian_filter_3d",
    c"baseline_two_ranges",
    c"baseline_polynomial",
    c"baseline_asls_work_len",
    c"baseline_asls",
    c"baseline_blank",
    c"baseline_blank_u",
    c"find_peaks_work_len",
    c"find_peaks",
    c"peak_area",
    c"peak_area_baseline",
    c"peak_area_u",
    c"peak_area_baseline_u",
    c"peak_resolution",
    c"peak_resolution_u",
    c"noise_std",
    c"peak_snr",
    c"peak_snr_u",
];

mod extra;
mod peaks;
mod smooth;

/// A float type the calls run on: `f32` or `f64`.
pub trait Num: Float + Sample<Real = Self> {}
impl<T: Float + Sample<Real = T>> Num for T {}

/// Why a call failed.
#[derive(Debug)]
pub enum Fault {
    /// The call itself is wrong (count, number or value).
    BadCall(&'static str),
    /// The core function returned an error.
    Core(Error),
}

type Res<V> = Result<V, Fault>;
fn bad<V>(why: &'static str) -> Res<V> {
    Err(Fault::BadCall(why))
}
fn core<V>(r: Result<V, Error>) -> Res<V> {
    r.map_err(Fault::Core)
}

/// An exact integer from an f64 slot (0 up to 2^53).
fn to_usize(v: f64) -> Option<usize> {
    let bits = v.to_bits();
    if v == 0.0 {
        return Some(0);
    }
    let exp = i32::try_from((bits >> 52) & 0x7ff).ok()? - 1075;
    let man = (bits & ((1 << 52) - 1)) | (1 << 52);
    if bits >> 63 == 1 || !(-52..=0).contains(&exp) {
        return None;
    }
    let shift = u32::try_from(-exp).ok()?;
    if man & ((1 << shift) - 1) != 0 {
        return None;
    }
    usize::try_from(man >> shift).ok()
}

struct Rd<'a> {
    v: &'a [f64],
    i: usize,
}
impl Rd<'_> {
    fn num(&mut self) -> Res<f64> {
        let Some(&x) = self.v.get(self.i) else {
            return bad("too few values");
        };
        self.i += 1;
        Ok(x)
    }
    fn us(&mut self) -> Res<usize> {
        to_usize(self.num()?).map_or_else(|| bad("not an index"), Ok)
    }
    fn mode(&mut self) -> Res<Mode> {
        match self.us()? {
            0 => Ok(Mode::Full),
            1 => Ok(Mode::Same),
            2 => Ok(Mode::Valid),
            _ => bad("mode must be 0, 1 or 2"),
        }
    }
    fn flag(&mut self) -> Res<bool> {
        match self.us()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => bad("flag must be 0 or 1"),
        }
    }
    fn slice(&mut self, n: usize) -> Res<&[f64]> {
        let end = self.i.saturating_add(n);
        let s = self
            .v
            .get(self.i..end)
            .map_or_else(|| bad("too few values"), Ok)?;
        self.i = end;
        Ok(s)
    }
    fn vec<T: Num>(&mut self, n: usize) -> Res<Vec<T>> {
        Ok(self.slice(n)?.iter().map(|&v| T::from_f64(v)).collect())
    }
    fn rest<T: Num>(&mut self) -> Res<Vec<T>> {
        self.vec(self.v.len().saturating_sub(self.i))
    }
    fn lens(&mut self, n: usize) -> Res<Vec<usize>> {
        let all = self.slice(n)?.iter().map(|&v| to_usize(v));
        all.collect::<Option<Vec<_>>>()
            .map_or_else(|| bad("not an index"), Ok)
    }
    fn done(&self) -> Res<()> {
        if self.i == self.v.len() {
            Ok(())
        } else {
            bad("too many values")
        }
    }
}

fn emit<T: Num>(out: &mut Vec<f64>, v: &[T]) {
    out.extend(v.iter().map(|x| x.to_f64()));
}
fn put(out: &mut Vec<f64>, v: usize) -> Res<()> {
    // Exact up to 2^53: the high and the low 32 bits each fit an f64 on their own.
    let v = u64::try_from(v).or_else(|_| bad("size too large"))?;
    if v > 1 << 53 {
        return bad("size too large");
    }
    let (hi, lo) = (v >> 32, v & 0xffff_ffff);
    let (hi, lo) = (u32::try_from(hi), u32::try_from(lo));
    let (Ok(hi), Ok(lo)) = (hi, lo) else {
        return bad("size too large");
    };
    out.push(f64::from(hi) * 4_294_967_296.0 + f64::from(lo));
    Ok(())
}
fn zeros<T: Num>(n: usize) -> Res<Vec<T>> {
    if n > LIMIT {
        bad("buffer too large")
    } else {
        Ok(vec![<T as Float>::ZERO; n])
    }
}
fn czeros<T: Num>(n: usize) -> Res<Vec<Complex<T>>> {
    if n > LIMIT {
        bad("buffer too large")
    } else {
        Ok(vec![Complex::ZERO; n])
    }
}
fn written<T: Num>(out: &mut Vec<f64>, buf: &[T], n: usize) {
    emit(out, buf.get(..n).unwrap_or(&[]));
}

fn lengths(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let v = match function {
        5 => core(wiener_scratch_len(r.us()?))?,
        4 => core(stream_scratch_len(r.us()?, r.us()?))?,
        14 => core(output_len(r.us()?, r.us()?, r.mode()?))?,
        _ => {
            let (a, b) = (r.us()?, r.us()?);
            core(match function {
                0 => fft_len(a, b),
                1 => fft_scratch_len(a, b),
                2 => oa_block_len(a, b),
                _ => oa_scratch_len(a, b),
            })?
        }
    };
    put(out, v)
}

fn method_code(m: Method) -> usize {
    match m {
        Method::Direct => 0,
        Method::Fft => 1,
        Method::OverlapAdd => 2,
    }
}
fn methods(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    if function == 15 {
        let method = match r.us()? {
            0 => Method::Direct,
            1 => Method::Fft,
            2 => Method::OverlapAdd,
            _ => return bad("method must be 0, 1 or 2"),
        };
        put(
            out,
            core(ricemath_conv::method_cost(
                method,
                r.us()?,
                r.us()?,
                r.flag()?,
            ))?,
        )
    } else {
        let m = ricemath_conv::choose_method(r.us()?, r.us()?, r.flag()?, r.flag()?);
        put(out, method_code(core(m)?))
    }
}

fn circular<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let two_d = function > 7;
    let (rows, k_rows) = if two_d { (r.us()?, r.us()?) } else { (0, 0) };
    let nx = r.us()?;
    let (x, k) = (r.vec::<T>(nx)?, r.rest::<T>()?);
    let mut buf = zeros::<T>(nx)?;
    let n = core(match function {
        6 => ricemath_conv::circular_convolve(&x, &k, &mut buf),
        7 => ricemath_conv::circular_correlate(&x, &k, &mut buf),
        8 => ricemath_conv::circular::circular_convolve_2d(&x, rows, &k, k_rows, &mut buf),
        _ => ricemath_conv::circular::circular_correlate_2d(&x, rows, &k, k_rows, &mut buf),
    })?;
    written(out, &buf, n);
    Ok(())
}

type Conv<T> = fn(&[T], &[T], Mode, &mut [T], &mut [Complex<T>]) -> Result<usize, Error>;
fn scratch_len(nx: usize, nk: usize) -> Res<usize> {
    Ok(core(fft_scratch_len(nx, nk))?.max(core(oa_scratch_len(nx, nk))?))
}
fn conv<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    use ricemath_conv as c;
    let f: Conv<T> = match function {
        10 => |x, k, m, o, _| c::convolve(x, k, m, o),
        11 => |x, k, m, o, _| c::correlate(x, k, m, o),
        12 => c::fftconvolve,
        13 => c::fftcorrelate,
        17 => c::oaconvolve,
        18 => c::oacorrelate,
        19 => c::convolve_auto,
        _ => c::correlate_auto,
    };
    let (mode, nx) = (r.mode()?, r.us()?);
    let (x, k) = (r.vec::<T>(nx)?, r.rest::<T>()?);
    let n = core(output_len(nx, k.len(), mode))?;
    let s = match function {
        10 | 11 => 0,
        12 | 13 => core(fft_scratch_len(nx, k.len()))?,
        17 | 18 => core(oa_scratch_len(nx, k.len()))?,
        _ => scratch_len(nx, k.len())?,
    };
    let (mut buf, mut scratch) = (zeros::<T>(n)?, czeros::<T>(s)?);
    let w = core(f(&x, &k, mode, &mut buf, &mut scratch))?;
    written(out, &buf, w);
    Ok(())
}

fn batch<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let (mode, nx, nl) = (r.mode()?, r.us()?, r.us()?);
    let (x, lens, k) = (r.vec::<T>(nx)?, r.lens(nl)?, r.rest::<T>()?);
    let (mut n, mut s) = (0_usize, 0_usize);
    for &len in &lens {
        n = n.saturating_add(core(output_len(len, k.len(), mode))?);
        s = s.max(scratch_len(len, k.len())?);
    }
    let (mut buf, mut scratch) = (zeros::<T>(n)?, czeros::<T>(s)?);
    let f = if function == 21 {
        ricemath_conv::auto::convolve_batch
    } else {
        ricemath_conv::auto::correlate_batch
    };
    let w = core(f(&x, &lens, &k, mode, &mut buf, &mut scratch))?;
    written(out, &buf, w);
    Ok(())
}

fn axis<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let (rows, cols, axis, mode, nx) = (r.us()?, r.us()?, r.us()?, r.mode()?, r.us()?);
    let (x, k) = (r.vec::<T>(nx)?, r.rest::<T>()?);
    let len = [rows, cols].get(axis).copied().unwrap_or(0);
    let m = core(output_len(len, k.len(), mode))?;
    let n = if axis == 0 {
        m.saturating_mul(cols)
    } else {
        rows.saturating_mul(m)
    };
    let s = scratch_len(len, k.len())?;
    let (mut buf, mut scratch) = (zeros::<T>(n)?, czeros::<T>(s)?);
    let mut lane = zeros::<T>(rows.saturating_add(m))?;
    let f = if function == 23 {
        ricemath_conv::auto::convolve_axis
    } else {
        ricemath_conv::auto::correlate_axis
    };
    let w = core(f(
        &x,
        [rows, cols],
        axis,
        &k,
        mode,
        &mut buf,
        &mut scratch,
        &mut lane,
    ))?;
    written(out, &buf, w);
    Ok(())
}

fn stream<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let block = if function == 25 { r.us()? } else { 0 };
    let nx = r.us()?;
    let (x, k) = (r.vec::<T>(nx)?, r.rest::<T>()?);
    let n = nx.saturating_add(k.len()).saturating_sub(1);
    let mut buf = zeros::<T>(n)?;
    let mut history = zeros::<T>(k.len().saturating_sub(1))?;
    let w = if function == 25 {
        let mut scratch = czeros::<T>(core(stream_scratch_len(k.len(), block))?)?;
        core(ricemath_conv::overlap_save(
            &x,
            &k,
            block,
            &mut buf,
            &mut scratch,
            &mut history,
        ))?
    } else {
        core(ricemath_conv::stream::direct_fir(
            &x,
            &k,
            &mut buf,
            &mut history,
        ))?
    };
    written(out, &buf, w);
    Ok(())
}

fn wiener<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    use ricemath_conv::wiener as w;
    let (scalar, iterations) = if function == 28 {
        (<T as Float>::ZERO, 0)
    } else {
        (T::from_f64(r.num()?), 0)
    };
    let _ = iterations;
    let ny = r.us()?;
    let nk = if function == 28 { r.us()? } else { 0 };
    let y = r.vec::<T>(ny)?;
    let k = if function == 28 {
        r.vec::<T>(nk)?
    } else {
        r.rest::<T>()?
    };
    let mut buf = zeros::<T>(ny)?;
    let mut scratch = czeros::<T>(core(wiener_scratch_len(ny))?)?;
    let n = match function {
        27 => core(w::wiener_deconvolve(&y, &k, scalar, &mut buf, &mut scratch))?,
        28 => core(w::wiener_deconvolve_nsr(
            &y,
            &k,
            &r.rest::<T>()?,
            &mut buf,
            &mut scratch,
        ))?,
        29 => {
            let g = core(w::tikhonov_gcv(&y, &k, scalar, &mut scratch))?;
            emit(out, &[g]);
            return Ok(());
        }
        _ => {
            let mut real = zeros::<T>(ny.saturating_mul(4))?;
            let rounds = to_usize(scalar.to_f64()).map_or_else(|| bad("not an index"), Ok)?;
            core(w::richardson_lucy(&y, &k, rounds, &mut buf, &mut real))?
        }
    };
    written(out, &buf, n);
    Ok(())
}

/// Run function number `function` on the argument list `args`; the result list is `out`.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or more than 16777216 values;
/// [`Fault::Core`] for an error of the core function.
pub fn call<T: Num>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT {
        return bad("argument list too long");
    }
    let r = &mut Rd { v: args, i: 0 };
    let res = match function {
        0..=5 | 14 => lengths(function, r, out),
        15 | 16 => methods(function, r, out),
        6..=9 => circular::<T>(function, r, out),
        10 | 11 | 12 | 13 | 17..=20 => conv::<T>(function, r, out),
        21 | 22 => batch::<T>(function, r, out),
        23 | 24 => axis::<T>(function, r, out),
        25 | 26 => stream::<T>(function, r, out),
        27..=30 => wiener::<T>(function, r, out),
        31..=51 => extra::dispatch::<T>(function, r, out),
        52..=73 => smooth::dispatch::<T>(function, r, out),
        74..=90 => peaks::dispatch::<T>(function, r, out),
        _ => bad("unknown function"),
    };
    let res = res.and_then(|()| r.done());
    if res.is_err() {
        out.clear();
    }
    res
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: Box<RmConvErrorDetail>,
}
thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        args: Vec::new(),
        result: Vec::new(),
        detail: Box::default(),
    });
}
fn with<V>(f: impl FnOnce(&mut State) -> V) -> V {
    STATE.with(|s| f(&mut s.borrow_mut()))
}
fn addr<V>(p: *const V) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn run<T: Num>(function: u32) -> i32 {
    with(|s| match call::<T>(function, &s.args, &mut s.result) {
        Ok(()) => {
            *s.detail = RmConvErrorDetail::default();
            0
        }
        Err(Fault::BadCall(why)) => {
            let e = Error::InvalidInput {
                name: "call",
                reason: why,
            };
            *s.detail = fault_of(&e, &[]).detail();
            s.detail.code = RM_CONV_WASM_BAD_CALL;
            RM_CONV_WASM_BAD_CALL
        }
        Err(Fault::Core(e)) => {
            *s.detail = fault_of(&e, &[]).detail();
            s.detail.code
        }
    })
}

/// Size the argument list to `count` values and return its address (0 above the limit).
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_args(count: u32) -> u32 {
    with(|s| match usize::try_from(count) {
        Ok(n) if n <= LIMIT => {
            s.args.resize(n, 0.0);
            addr(s.args.as_ptr())
        }
        _ => 0,
    })
}
/// Call function `function` with the argument list rounded as `f64`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Call function `function` with each float argument rounded to `f32`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_result_ptr() -> u32 {
    with(|s| addr(s.result.as_ptr()))
}
/// Number of values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_result_len() -> u32 {
    with(|s| u32::try_from(s.result.len()).unwrap_or(0))
}
/// Address of the error detail record (`RmConvErrorDetail` of the C library).
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_error_ptr() -> u32 {
    with(|s| addr(core::ptr::from_ref(&*s.detail)))
}
/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the NUL-terminated name of function `function` (0 when unknown).
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |n| addr(n.as_ptr()))
}
/// Address of the NUL-terminated name of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_status_name(status: i32) -> u32 {
    let p: *const c_char = if status == RM_CONV_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        ricemath_conv_capi::rm_conv_error_kind_name(status)
    };
    addr(p)
}
/// Address of the NUL-terminated crate version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conv_wasm_version() -> u32 {
    addr(ricemath_conv_capi::rm_conv_version())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_conv as c;

    fn go<T: Num>(f: u32, args: &[f64]) -> Vec<f64> {
        let mut out = Vec::new();
        call::<T>(f, args, &mut out).unwrap();
        out
    }
    fn bits<T: Num>(v: &[T]) -> Vec<u64> {
        v.iter().map(|x| x.to_f64().to_bits()).collect()
    }
    fn same<T: Num>(f: u32, args: &[f64], want: &[T]) {
        assert_eq!(
            bits(
                &go::<T>(f, args)
                    .iter()
                    .map(|&v| T::from_f64(v))
                    .collect::<Vec<_>>()
            ),
            bits(want),
            "function {f}"
        );
    }
    struct Fx<T> {
        x: Vec<T>,
        k: Vec<T>,
        xs: Vec<f64>,
        ks: Vec<f64>,
    }
    fn fx<T: Num>() -> Fx<T> {
        let x: Vec<T> = (0..8)
            .map(|i| T::from_f64(f64::from(i) * 0.5 + 1.0))
            .collect();
        let k: Vec<T> = (0..3)
            .map(|i| T::from_f64(1.0 / f64::from(i + 2)))
            .collect();
        let xs: Vec<f64> = x.iter().map(|v| v.to_f64()).collect();
        let ks: Vec<f64> = k.iter().map(|v| v.to_f64()).collect();
        Fx { x, k, xs, ks }
    }
    fn cat(head: &[f64], parts: &[&[f64]]) -> Vec<f64> {
        [head, &parts.concat()].concat()
    }
    fn part_a<T: Num>() {
        let Fx { x, k, xs, ks } = fx::<T>();
        let n = |v: usize| u32::try_from(v).map(f64::from).unwrap();
        let usz = |v: Result<usize, Error>| vec![T::from_f64(n(v.unwrap()))];
        same::<T>(0, &[8.0, 3.0], &usz(fft_len(8, 3)));
        same::<T>(1, &[8.0, 3.0], &usz(fft_scratch_len(8, 3)));
        same::<T>(2, &[8.0, 3.0], &usz(oa_block_len(8, 3)));
        same::<T>(3, &[8.0, 3.0], &usz(oa_scratch_len(8, 3)));
        same::<T>(4, &[3.0, 4.0], &usz(stream_scratch_len(3, 4)));
        same::<T>(5, &[8.0], &usz(wiener_scratch_len(8)));
        same::<T>(14, &[8.0, 3.0, 1.0], &usz(output_len(8, 3, Mode::Same)));
        same::<T>(
            15,
            &[1.0, 8.0, 3.0, 0.0],
            &usz(c::method_cost(Method::Fft, 8, 3, false)),
        );
        same::<T>(
            16,
            &[8.0, 3.0, 0.0, 1.0],
            &[T::from_f64(f64::from(
                u8::try_from(method_code(c::choose_method(8, 3, false, true).unwrap())).unwrap(),
            ))],
        );
        let m = Mode::Full;
        let mut o = vec![<T as Float>::ZERO; 8];
        c::circular_convolve(&x, &k, &mut o).unwrap();
        same::<T>(6, &cat(&[8.0], &[&xs, &ks]), &o);
        c::circular_correlate(&x, &k, &mut o).unwrap();
        same::<T>(7, &cat(&[8.0], &[&xs, &ks]), &o);
        c::circular::circular_convolve_2d(&x, 2, &k[..2], 1, &mut o).unwrap();
        same::<T>(8, &cat(&[2.0, 1.0, 8.0], &[&xs, &ks[..2]]), &o);
        c::circular::circular_correlate_2d(&x, 2, &k[..2], 1, &mut o).unwrap();
        same::<T>(9, &cat(&[2.0, 1.0, 8.0], &[&xs, &ks[..2]]), &o);
        let mut o = vec![<T as Float>::ZERO; 10];
        let mut s = vec![
            Complex::ZERO;
            fft_scratch_len(8, 3)
                .unwrap()
                .max(oa_scratch_len(8, 3).unwrap())
        ];
        let a = cat(&[0.0, 8.0], &[&xs, &ks]);
        let w = c::convolve(&x, &k, m, &mut o).unwrap();
        same::<T>(10, &a, &o[..w]);
        let w = c::correlate(&x, &k, m, &mut o).unwrap();
        same::<T>(11, &a, &o[..w]);
        let w = c::fftconvolve(&x, &k, m, &mut o, &mut s).unwrap();
        same::<T>(12, &a, &o[..w]);
        let w = c::fftcorrelate(&x, &k, m, &mut o, &mut s).unwrap();
        same::<T>(13, &a, &o[..w]);
        let w = c::oaconvolve(&x, &k, m, &mut o, &mut s).unwrap();
        same::<T>(17, &a, &o[..w]);
        let w = c::oacorrelate(&x, &k, m, &mut o, &mut s).unwrap();
        same::<T>(18, &a, &o[..w]);
        let w = c::convolve_auto(&x, &k, m, &mut o, &mut s).unwrap();
        same::<T>(19, &a, &o[..w]);
        let w = c::correlate_auto(&x, &k, m, &mut o, &mut s).unwrap();
        same::<T>(20, &a, &o[..w]);
    }
    fn part_b<T: Num>() {
        let Fx { x, k, xs, ks } = fx::<T>();
        let mut s = vec![
            Complex::ZERO;
            fft_scratch_len(8, 3)
                .unwrap()
                .max(oa_scratch_len(8, 3).unwrap())
        ];
        let mut o = vec![<T as Float>::ZERO; 8 + 4 + 2];
        let w = c::auto::convolve_batch(&x, &[5, 3], &k, Mode::Same, &mut o, &mut s).unwrap();
        same::<T>(
            21,
            &cat(&[1.0, 8.0, 2.0], &[&xs, &[5.0, 3.0], &ks]),
            &o[..w],
        );
        let w = c::auto::correlate_batch(&x, &[5, 3], &k, Mode::Same, &mut o, &mut s).unwrap();
        same::<T>(
            22,
            &cat(&[1.0, 8.0, 2.0], &[&xs, &[5.0, 3.0], &ks]),
            &o[..w],
        );
        let mut lane = vec![<T as Float>::ZERO; 2 + 2];
        let mut o = vec![<T as Float>::ZERO; 8];
        let w = c::auto::convolve_axis(
            &x,
            [2, 4],
            1,
            &k[..1],
            Mode::Same,
            &mut o,
            &mut s,
            &mut lane,
        )
        .unwrap();
        same::<T>(
            23,
            &cat(&[2.0, 4.0, 1.0, 1.0, 8.0], &[&xs, &ks[..1]]),
            &o[..w],
        );
        let w = c::auto::correlate_axis(
            &x,
            [2, 4],
            1,
            &k[..1],
            Mode::Same,
            &mut o,
            &mut s,
            &mut lane,
        )
        .unwrap();
        same::<T>(
            24,
            &cat(&[2.0, 4.0, 1.0, 1.0, 8.0], &[&xs, &ks[..1]]),
            &o[..w],
        );
        let (mut o, mut h) = (vec![<T as Float>::ZERO; 10], vec![<T as Float>::ZERO; 2]);
        let mut s = vec![Complex::ZERO; stream_scratch_len(3, 4).unwrap()];
        let w = c::overlap_save(&x, &k, 4, &mut o, &mut s, &mut h).unwrap();
        same::<T>(25, &cat(&[4.0, 8.0], &[&xs, &ks]), &o[..w]);
        let w = c::stream::direct_fir(&x, &k, &mut o, &mut h).unwrap();
        same::<T>(26, &cat(&[8.0], &[&xs, &ks]), &o[..w]);
    }
    fn part_c<T: Num>() {
        let Fx { x, k, xs, ks } = fx::<T>();
        let mut o = vec![<T as Float>::ZERO; 8];
        let mut s = vec![Complex::ZERO; wiener_scratch_len(8).unwrap()];
        let w = c::wiener_deconvolve(&x, &k, T::from_f64(100.0), &mut o, &mut s).unwrap();
        same::<T>(27, &cat(&[100.0, 8.0], &[&xs, &ks]), &o[..w]);
        let nsr = vec![T::from_f64(0.01); 8];
        let nsrs: Vec<f64> = nsr.iter().map(|v| v.to_f64()).collect();
        let w = c::wiener::wiener_deconvolve_nsr(&x, &k, &nsr, &mut o, &mut s).unwrap();
        same::<T>(28, &cat(&[8.0, 3.0], &[&xs, &ks, &nsrs]), &o[..w]);
        let g = c::wiener::tikhonov_gcv(&x, &k, T::from_f64(0.5), &mut s).unwrap();
        same::<T>(29, &cat(&[0.5, 8.0], &[&xs, &ks]), &[g]);
        let mut real = vec![<T as Float>::ZERO; 32];
        let w = c::wiener::richardson_lucy(&x, &k, 3, &mut o, &mut real).unwrap();
        same::<T>(30, &cat(&[3.0, 8.0], &[&xs, &ks]), &o[..w]);
    }

    #[test]
    fn every_function_gives_the_core_bits_f64() {
        part_a::<f64>();
        part_b::<f64>();
        part_c::<f64>();
    }
    #[test]
    fn every_function_gives_the_core_bits_f32() {
        part_a::<f32>();
        part_b::<f32>();
        part_c::<f32>();
    }
    #[test]
    fn core_error_gives_its_code_and_field() {
        let mut out = Vec::new();
        let Err(Fault::Core(e)) = call::<f64>(10, &[0.0, 0.0], &mut out) else {
            panic!("no error")
        };
        let d = fault_of(&e, &[]).detail();
        assert_eq!(d.code, 1);
        assert_ne!(d.field[0], 0);
        let Err(Fault::Core(e)) = call::<f64>(29, &[0.5, 3.0, 1.0, 2.0, 3.0, 1.0], &mut out) else {
            panic!("no error")
        };
        assert_eq!(fault_of(&e, &[]).detail().code, 1);
    }
    #[test]
    fn wrong_count_or_number_is_bad_call() {
        let mut out = vec![1.0];
        for (f, a) in [
            (0_u32, &[1.0][..]),
            (0, &[1.0, 2.0, 3.0]),
            (99, &[]),
            (10, &[7.0, 1.0, 1.0, 1.0]),
            (0, &[1.5, 2.0]),
        ] {
            assert!(
                matches!(call::<f64>(f, a, &mut out), Err(Fault::BadCall(_))),
                "{f}"
            );
            assert_eq!(out.len(), 0);
        }
        assert_eq!(rm_conv_wasm_call(99), RM_CONV_WASM_BAD_CALL);
        assert_eq!(rm_conv_wasm_result_len(), 0);
        rm_conv_wasm_args(2);
        assert_eq!(rm_conv_wasm_call_f32(0), 1);
        assert_eq!(rm_conv_wasm_result_len(), 0);
    }
    #[test]
    fn function_names_count() {
        // 91 numbered calls; no core function lacks one.
        assert_eq!(FUNCTION_NAMES.len(), 91);
        assert_eq!(rm_conv_wasm_function_count(), 91);
        assert_eq!(rm_conv_wasm_function_name(91), 0);
    }
}
