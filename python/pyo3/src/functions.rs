//! The public functions of `pyrmathconv`, with the names, parameter names and f64 and f32 forms of
//! the ctypes layer (`python/pyrmathconv/_functions.py`).
//!
//! A sequence input (`x`, `k`, `y`, `nsr`, `lens`, `shape`) is any sized iterable of numbers. An
//! output, history, lane or scratch argument is a writable bytes-like buffer: its bytes are read as
//! native-endian samples (complex pairs for a complex scratch), the core runs with the GIL released,
//! and the samples are written back. The trailing bytes that do not make a full sample stay as they
//! are, as with `ctypes.from_buffer` in the ctypes layer.

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use ricemath_conv::{Complex, Error, Float, Method, Mode, Sample};

/// A real sample type of the C library: `f64` (`double`) or `f32` (`float`).
trait Real: Sample<Real = Self> + Float + Send + Sync + 'static {
    /// The size of one sample in bytes.
    const SIZE: usize;
    /// The sample of a Python number, as `ctypes.c_double` or `ctypes.c_float` converts it.
    fn number(value: &Bound<'_, PyAny>) -> PyResult<Self>;
    /// The sample of `SIZE` native-endian bytes.
    fn from_chunk(chunk: &[u8]) -> Self;
    /// Write the sample as `SIZE` native-endian bytes.
    fn put_chunk(self, chunk: &mut [u8]);
    /// The sample as a Python float.
    fn wide(self) -> f64;
}

/// Implement `Real` for one float type.
macro_rules! real {
    ($t:ty, $size:literal) => {
        impl Real for $t {
            const SIZE: usize = $size;
            fn number(value: &Bound<'_, PyAny>) -> PyResult<Self> {
                value.extract::<$t>()
            }
            fn from_chunk(chunk: &[u8]) -> Self {
                <[u8; $size]>::try_from(chunk).map_or(0.0, <$t>::from_ne_bytes)
            }
            fn put_chunk(self, chunk: &mut [u8]) {
                chunk.copy_from_slice(&self.to_ne_bytes());
            }
            fn wide(self) -> f64 {
                f64::from(self)
            }
        }
    };
}
real!(f64, 8);
real!(f32, 4);

/// The samples of a sized iterable, as `(c_double * len(value))(*value)` makes them.
fn values<T: Real>(value: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    let mut out = Vec::with_capacity(value.len()?);
    for item in value.try_iter()? {
        out.push(T::number(&item?)?);
    }
    Ok(out)
}

/// The sizes of a sized iterable, as `(c_size_t * len(value))(*value)` makes them.
fn sizes(value: &Bound<'_, PyAny>) -> PyResult<Vec<usize>> {
    let mut out = Vec::with_capacity(value.len()?);
    for item in value.try_iter()? {
        out.push(item?.extract::<usize>()?);
    }
    Ok(out)
}

/// A C `int32_t` argument: `ctypes.c_int32(int(value))`; a value out of range is invalid.
fn code(value: &Bound<'_, PyAny>) -> PyResult<i32> {
    let number: i64 = value
        .py()
        .import("builtins")?
        .getattr("int")?
        .call1((value,))?
        .extract()?;
    Ok(i32::try_from(number).unwrap_or(-1))
}

/// A writable bytes-like buffer and a copy of its bytes.
struct Bytes {
    /// The byte view of the buffer.
    buffer: PyBuffer<u8>,
    /// The bytes; written back by `store`.
    data: Vec<u8>,
}

impl Bytes {
    /// Open `value` as a writable byte buffer, as `ctypes.from_buffer` requires.
    fn open(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        let py = value.py();
        let view = py
            .import("builtins")?
            .getattr("memoryview")?
            .call1((value,))?
            .call_method1("cast", ("B",))?;
        let buffer = PyBuffer::<u8>::get(&view)?;
        if buffer.readonly() {
            return Err(PyTypeError::new_err("underlying buffer is not writable"));
        }
        let data = buffer.to_vec(py)?;
        Ok(Self { buffer, data })
    }

    /// The real samples of the buffer.
    fn reals<T: Real>(&self) -> Vec<T> {
        self.data.chunks_exact(T::SIZE).map(T::from_chunk).collect()
    }

    /// The complex samples of the buffer.
    fn complexes<T: Real>(&self) -> Vec<Complex<T>> {
        self.data
            .chunks_exact(2 * T::SIZE)
            .map(|chunk| {
                let (re, im) = chunk.split_at(T::SIZE);
                Complex {
                    re: T::from_chunk(re),
                    im: T::from_chunk(im),
                }
            })
            .collect()
    }

    /// Write real samples back into the buffer.
    fn store_reals<T: Real>(&mut self, py: Python<'_>, samples: &[T]) -> PyResult<()> {
        for (chunk, sample) in self.data.chunks_exact_mut(T::SIZE).zip(samples) {
            sample.put_chunk(chunk);
        }
        self.buffer.copy_from_slice(py, &self.data)
    }

    /// Write complex samples back into the buffer.
    fn store_complexes<T: Real>(&mut self, py: Python<'_>, samples: &[Complex<T>]) -> PyResult<()> {
        for (chunk, sample) in self.data.chunks_exact_mut(2 * T::SIZE).zip(samples) {
            let (re, im) = chunk.split_at_mut(T::SIZE);
            sample.re.put_chunk(re);
            sample.im.put_chunk(im);
        }
        self.buffer.copy_from_slice(py, &self.data)
    }
}

/// The parameters that are slices: in C each has a length argument after it.
const SLICES: [&str; 9] = [
    "x", "k", "y", "nsr", "lens", "out", "scratch", "lane", "history",
];

/// The exception of a core error, with the C position of the parameter that it names.
///
/// `params` are the C parameters in C order, with no length parameters; the length `n<name>` of
/// a slice is the C argument after the slice.
fn fail(py: Python<'_>, params: &[&str], error: &Error) -> PyErr {
    let module = match py.import(super::MODULE) {
        Ok(module) => module,
        Err(failure) => return failure,
    };
    let (name, reason) = super::text_of(error);
    let kind = super::status_of(error);
    // The C arguments: each slice is followed by its length `n<slice>`.
    let mut position = None;
    let mut index = 0_usize;
    for param in params {
        if !name.is_empty() && *param == name {
            position = Some(index);
        } else if SLICES.contains(param) && name.strip_prefix('n') == Some(*param) {
            position = Some(index + 1);
        }
        if position.is_some() {
            break;
        }
        index += if SLICES.contains(param) { 2 } else { 1 };
    }
    let status = position
        .and_then(|p| i64::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind);
    super::error_for(&module, status, name, reason).unwrap_or_else(|failure| failure)
}

/// The result of a core call, or its exception.
fn finish<R>(py: Python<'_>, params: &[&str], result: Result<R, Error>) -> PyResult<R> {
    result.map_err(|error| fail(py, params, &error))
}

/// The C mode code as a mode.
fn mode_of(value: i32) -> Result<Mode, Error> {
    match value {
        0 => Ok(Mode::Full),
        1 => Ok(Mode::Same),
        2 => Ok(Mode::Valid),
        _ => Err(Error::InvalidInput {
            name: "mode",
            reason: "must be 0, 1 or 2",
        }),
    }
}

/// The C flag code as a flag.
fn flag_of(value: i32, name: &'static str) -> Result<bool, Error> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Error::InvalidInput {
            name,
            reason: "must be 0 or 1",
        }),
    }
}

/// A length helper of `ricemath_conv::mode`.
type LengthHelper = fn(usize, usize) -> Result<usize, Error>;

/// Call a two-argument length helper.
fn length(
    py: Python<'_>,
    params: &[&str],
    helper: LengthHelper,
    a: usize,
    b: usize,
) -> PyResult<usize> {
    finish(py, params, helper(a, b))
}

/// A core function of the form `f(x, k, out)`.
type Plain<T> = fn(&[T], &[T], &mut [T]) -> Result<usize, Error>;
/// A core function of the form `f(x, k, mode, out)`.
type Moded<T> = fn(&[T], &[T], Mode, &mut [T]) -> Result<usize, Error>;
/// A core function of the form `f(x, k, mode, out, scratch)`.
type Scratched<T> = fn(&[T], &[T], Mode, &mut [T], &mut [Complex<T>]) -> Result<usize, Error>;
/// A core function of the form `f(x, rows, k, k_rows, out)`.
type Plane<T> = fn(&[T], usize, &[T], usize, &mut [T]) -> Result<usize, Error>;
/// A core function of the form `f(x, lens, k, mode, out, scratch)`.
type Batch<T> = fn(&[T], &[usize], &[T], Mode, &mut [T], &mut [Complex<T>]) -> Result<usize, Error>;
/// A core function of the form `f(x, shape, axis, k, mode, out, scratch, lane)`.
type Axis<T> = fn(
    &[T],
    [usize; 2],
    usize,
    &[T],
    Mode,
    &mut [T],
    &mut [Complex<T>],
    &mut [T],
) -> Result<usize, Error>;

/// `f(x, k, out)` with the GIL released.
fn plain<T: Real>(
    core: Plain<T>,
    x: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = x.py();
    let (x, k) = (values::<T>(x)?, values::<T>(k)?);
    let mut out = Bytes::open(out)?;
    let mut samples = out.reals::<T>();
    let result = py.detach(|| core(&x, &k, &mut samples));
    out.store_reals(py, &samples)?;
    finish(py, &["x", "k", "out"], result)
}

/// `f(x, rows, k, k_rows, out)` with the GIL released.
fn plane<T: Real>(
    core: Plane<T>,
    x: &Bound<'_, PyAny>,
    rows: usize,
    k: &Bound<'_, PyAny>,
    k_rows: usize,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = x.py();
    let (x, k) = (values::<T>(x)?, values::<T>(k)?);
    let mut out = Bytes::open(out)?;
    let mut samples = out.reals::<T>();
    let result = py.detach(|| core(&x, rows, &k, k_rows, &mut samples));
    out.store_reals(py, &samples)?;
    finish(py, &["x", "rows", "k", "k_rows", "out"], result)
}

/// `f(x, k, mode, out)` with the GIL released.
fn moded<T: Real>(
    core: Moded<T>,
    x: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    mode: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = x.py();
    let params = ["x", "k", "mode", "out"];
    let (x, k, mode) = (values::<T>(x)?, values::<T>(k)?, code(mode)?);
    let mut out = Bytes::open(out)?;
    let mut samples = out.reals::<T>();
    let result = py.detach(|| core(&x, &k, mode_of(mode)?, &mut samples));
    out.store_reals(py, &samples)?;
    finish(py, &params, result)
}

/// `f(x, k, mode, out, scratch)` with the GIL released.
fn scratched<T: Real>(
    core: Scratched<T>,
    x: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    mode: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    scratch: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = x.py();
    let params = ["x", "k", "mode", "scratch", "out"];
    let (x, k, mode) = (values::<T>(x)?, values::<T>(k)?, code(mode)?);
    let mut out = Bytes::open(out)?;
    let mut scratch = Bytes::open(scratch)?;
    let mut samples = out.reals::<T>();
    let mut work = scratch.complexes::<T>();
    let result = py.detach(|| core(&x, &k, mode_of(mode)?, &mut samples, &mut work));
    out.store_reals(py, &samples)?;
    scratch.store_complexes(py, &work)?;
    finish(py, &params, result)
}

/// `f(x, lens, k, mode, out, scratch)` with the GIL released.
fn batch<T: Real>(
    core: Batch<T>,
    x: &Bound<'_, PyAny>,
    lens: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    mode: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    scratch: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = x.py();
    let params = ["x", "lens", "k", "mode", "scratch", "out"];
    let (x, lens, k, mode) = (values::<T>(x)?, sizes(lens)?, values::<T>(k)?, code(mode)?);
    let mut out = Bytes::open(out)?;
    let mut scratch = Bytes::open(scratch)?;
    let mut samples = out.reals::<T>();
    let mut work = scratch.complexes::<T>();
    let result = py.detach(|| core(&x, &lens, &k, mode_of(mode)?, &mut samples, &mut work));
    out.store_reals(py, &samples)?;
    scratch.store_complexes(py, &work)?;
    finish(py, &params, result)
}

/// The parts of an axis call: the core function and the Python arguments after `x`.
type AxisArgs<'a, 'py, T> = (
    Axis<T>,
    &'a Bound<'py, PyAny>,
    usize,
    &'a Bound<'py, PyAny>,
    &'a Bound<'py, PyAny>,
    &'a Bound<'py, PyAny>,
    &'a Bound<'py, PyAny>,
    &'a Bound<'py, PyAny>,
);

/// `f(x, shape, axis, k, mode, out, scratch, lane)` with the GIL released.
fn axis<T: Real>(x: &Bound<'_, PyAny>, args: AxisArgs<'_, '_, T>) -> PyResult<usize> {
    let (core, shape, axis, k, mode, out, scratch, lane) = args;
    let py = x.py();
    let params = ["x", "shape", "axis", "k", "mode", "scratch", "lane", "out"];
    let shape = sizes(shape)?;
    let [rows, cols] = shape.as_slice() else {
        return Err(PyValueError::new_err(
            "shape must contain exactly two dimensions",
        ));
    };
    let shape = [*rows, *cols];
    let (x, k, mode) = (values::<T>(x)?, values::<T>(k)?, code(mode)?);
    let mut out = Bytes::open(out)?;
    let mut scratch = Bytes::open(scratch)?;
    let mut lane = Bytes::open(lane)?;
    let mut samples = out.reals::<T>();
    let mut work = scratch.complexes::<T>();
    let mut lanes = lane.reals::<T>();
    let result = py.detach(|| {
        core(
            &x,
            shape,
            axis,
            &k,
            mode_of(mode)?,
            &mut samples,
            &mut work,
            &mut lanes,
        )
    });
    out.store_reals(py, &samples)?;
    scratch.store_complexes(py, &work)?;
    lane.store_reals(py, &lanes)?;
    finish(py, &params, result)
}

/// `overlap_save(x, k, block, out, scratch, history)` with the GIL released.
fn overlap_save_of<T: Real>(
    x: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    block: usize,
    out: &Bound<'_, PyAny>,
    scratch: &Bound<'_, PyAny>,
    history: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = x.py();
    let params = ["x", "k", "block", "scratch", "history", "out"];
    let (x, k) = (values::<T>(x)?, values::<T>(k)?);
    let mut out = Bytes::open(out)?;
    let mut scratch = Bytes::open(scratch)?;
    let mut history = Bytes::open(history)?;
    let mut samples = out.reals::<T>();
    let mut work = scratch.complexes::<T>();
    let mut past = history.reals::<T>();
    let result = py.detach(|| {
        ricemath_conv::stream::overlap_save(&x, &k, block, &mut samples, &mut work, &mut past)
    });
    out.store_reals(py, &samples)?;
    scratch.store_complexes(py, &work)?;
    history.store_reals(py, &past)?;
    finish(py, &params, result)
}

/// `direct_fir(x, k, out, history)` with the GIL released.
fn direct_fir_of<T: Real>(
    x: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    history: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = x.py();
    let params = ["x", "k", "history", "out"];
    let (x, k) = (values::<T>(x)?, values::<T>(k)?);
    let mut out = Bytes::open(out)?;
    let mut history = Bytes::open(history)?;
    let mut samples = out.reals::<T>();
    let mut past = history.reals::<T>();
    let result = py.detach(|| ricemath_conv::stream::direct_fir(&x, &k, &mut samples, &mut past));
    out.store_reals(py, &samples)?;
    history.store_reals(py, &past)?;
    finish(py, &params, result)
}

/// `wiener_deconvolve(y, k, snr, out, scratch)` with the GIL released.
fn wiener_of<T: Real>(
    y: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    snr: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    scratch: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = y.py();
    let params = ["y", "k", "snr", "scratch", "out"];
    let (y, k, snr) = (values::<T>(y)?, values::<T>(k)?, T::number(snr)?);
    let mut out = Bytes::open(out)?;
    let mut scratch = Bytes::open(scratch)?;
    let mut samples = out.reals::<T>();
    let mut work = scratch.complexes::<T>();
    let result = py
        .detach(|| ricemath_conv::wiener::wiener_deconvolve(&y, &k, snr, &mut samples, &mut work));
    out.store_reals(py, &samples)?;
    scratch.store_complexes(py, &work)?;
    finish(py, &params, result)
}

/// `wiener_deconvolve_nsr(y, k, nsr, out, scratch)` with the GIL released.
fn wiener_nsr_of<T: Real>(
    y: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    nsr: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    scratch: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = y.py();
    let params = ["y", "k", "nsr", "scratch", "out"];
    let (y, k, nsr) = (values::<T>(y)?, values::<T>(k)?, values::<T>(nsr)?);
    let mut out = Bytes::open(out)?;
    let mut scratch = Bytes::open(scratch)?;
    let mut samples = out.reals::<T>();
    let mut work = scratch.complexes::<T>();
    let result = py.detach(|| {
        ricemath_conv::wiener::wiener_deconvolve_nsr(&y, &k, &nsr, &mut samples, &mut work)
    });
    out.store_reals(py, &samples)?;
    scratch.store_complexes(py, &work)?;
    finish(py, &params, result)
}

/// `tikhonov_gcv(y, k, lambda_, scratch)` with the GIL released.
fn tikhonov_of<T: Real>(
    y: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    lambda: &Bound<'_, PyAny>,
    scratch: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let py = y.py();
    let params = ["y", "k", "lambda", "scratch"];
    let (y, k, lambda) = (values::<T>(y)?, values::<T>(k)?, T::number(lambda)?);
    let mut scratch = Bytes::open(scratch)?;
    let mut work = scratch.complexes::<T>();
    let result = py.detach(|| ricemath_conv::wiener::tikhonov_gcv(&y, &k, lambda, &mut work));
    scratch.store_complexes(py, &work)?;
    finish(py, &params, result).map(Real::wide)
}

/// `richardson_lucy(y, k, iterations, out, scratch)` with the GIL released.
fn richardson_lucy_of<T: Real>(
    y: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    iterations: usize,
    out: &Bound<'_, PyAny>,
    scratch: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = y.py();
    let params = ["y", "k", "iterations", "scratch", "out"];
    let (y, k) = (values::<T>(y)?, values::<T>(k)?);
    let mut out = Bytes::open(out)?;
    let mut scratch = Bytes::open(scratch)?;
    let mut samples = out.reals::<T>();
    let mut work = scratch.reals::<T>();
    let result = py.detach(|| {
        ricemath_conv::wiener::richardson_lucy(&y, &k, iterations, &mut samples, &mut work)
    });
    out.store_reals(py, &samples)?;
    scratch.store_reals(py, &work)?;
    finish(py, &params, result)
}

/// The f64 and f32 public functions of one row: name, f32 name, parameters, result, body.
macro_rules! pair {
    ($(
        $name:ident / $name32:ident ($($p:ident : $t:ty),*) -> $r:ty = |$real:ident| $body:expr;
    )*) => {
        $(
            #[doc = concat!("`", stringify!($name), "` on f64 samples, as in the ctypes layer.")]
            #[pyfunction]
            #[pyo3(signature = ($($p),*))]
            fn $name($($p: $t),*) -> PyResult<$r> {
                type $real = f64;
                $body
            }

            #[doc = concat!("`", stringify!($name32), "` on f32 samples, as in the ctypes layer.")]
            #[pyfunction]
            #[pyo3(signature = ($($p),*))]
            fn $name32($($p: $t),*) -> PyResult<$r> {
                type $real = f32;
                $body
            }
        )*

        /// Add every public function to the module.
        pub(crate) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                module.add_function(wrap_pyfunction!($name, module)?)?;
                module.add_function(wrap_pyfunction!($name32, module)?)?;
            )*
            Ok(())
        }
    };
}

/// A shorthand for a Python argument.
type Arg<'a, 'py> = &'a Bound<'py, PyAny>;

pair! {
    output_len / output_len_f32 (nx: usize, nk: usize, mode: Arg<'_, '_>) -> usize = |_R| {
        let py = mode.py();
        let mode = code(mode)?;
        finish(py, &["nx", "nk", "mode"], mode_of(mode).and_then(|m| ricemath_conv::output_len(nx, nk, m)))
    };
    fft_len / fft_len_f32 (nx: usize, nk: usize) -> usize = |_R| {
        Python::attach(|py| length(py, &["nx", "nk"], ricemath_conv::mode::fft_len, nx, nk))
    };
    fft_scratch_len / fft_scratch_len_f32 (nx: usize, nk: usize) -> usize = |_R| {
        Python::attach(|py| length(py, &["nx", "nk"], ricemath_conv::mode::fft_scratch_len, nx, nk))
    };
    oa_block_len / oa_block_len_f32 (nx: usize, nk: usize) -> usize = |_R| {
        Python::attach(|py| length(py, &["nx", "nk"], ricemath_conv::mode::oa_block_len, nx, nk))
    };
    oa_scratch_len / oa_scratch_len_f32 (nx: usize, nk: usize) -> usize = |_R| {
        Python::attach(|py| length(py, &["nx", "nk"], ricemath_conv::mode::oa_scratch_len, nx, nk))
    };
    stream_scratch_len / stream_scratch_len_f32 (nk: usize, block: usize) -> usize = |_R| {
        Python::attach(|py| length(py, &["nk", "block"], ricemath_conv::mode::stream_scratch_len, nk, block))
    };
    wiener_scratch_len / wiener_scratch_len_f32 (ny: usize) -> usize = |_R| {
        Python::attach(|py| finish(py, &["ny"], ricemath_conv::mode::wiener_scratch_len(ny)))
    };
    circular_convolve / circular_convolve_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, out: Arg<'_, '_>) -> usize = |R| {
        plain::<R>(ricemath_conv::circular::circular_convolve, x, k, out)
    };
    circular_correlate / circular_correlate_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, out: Arg<'_, '_>) -> usize = |R| {
        plain::<R>(ricemath_conv::circular::circular_correlate, x, k, out)
    };
    circular_convolve_2d / circular_convolve_2d_f32 (x: Arg<'_, '_>, rows: usize, k: Arg<'_, '_>, k_rows: usize, out: Arg<'_, '_>) -> usize = |R| {
        plane::<R>(ricemath_conv::circular::circular_convolve_2d, x, rows, k, k_rows, out)
    };
    circular_correlate_2d / circular_correlate_2d_f32 (x: Arg<'_, '_>, rows: usize, k: Arg<'_, '_>, k_rows: usize, out: Arg<'_, '_>) -> usize = |R| {
        plane::<R>(ricemath_conv::circular::circular_correlate_2d, x, rows, k, k_rows, out)
    };
    convolve / convolve_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>) -> usize = |R| {
        moded::<R>(ricemath_conv::direct::convolve, x, k, mode, out)
    };
    correlate / correlate_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>) -> usize = |R| {
        moded::<R>(ricemath_conv::direct::correlate, x, k, mode, out)
    };
    fftconvolve / fftconvolve_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        scratched::<R>(ricemath_conv::fftconv::fftconvolve, x, k, mode, out, scratch)
    };
    fftcorrelate / fftcorrelate_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        scratched::<R>(ricemath_conv::fftconv::fftcorrelate, x, k, mode, out, scratch)
    };
    method_cost / method_cost_f32 (method: Arg<'_, '_>, nx: usize, nk: usize, complex: Arg<'_, '_>) -> usize = |_R| {
        let py = method.py();
        let (method, complex) = (code(method)?, code(complex)?);
        let method = match method {
            0 => Ok(Method::Direct),
            1 => Ok(Method::Fft),
            2 => Ok(Method::OverlapAdd),
            _ => Err(Error::InvalidInput { name: "method", reason: "must be 0, 1 or 2" }),
        };
        let result = method.and_then(|m| {
            ricemath_conv::method::method_cost(m, nx, nk, flag_of(complex, "complex")?)
        });
        finish(py, &["method", "nx", "nk", "complex"], result)
    };
    choose_method / choose_method_f32 (nx: usize, nk: usize, complex: Arg<'_, '_>, finite: Arg<'_, '_>) -> i32 = |_R| {
        let py = complex.py();
        let (complex, finite) = (code(complex)?, code(finite)?);
        let result = flag_of(complex, "complex").and_then(|c| {
            ricemath_conv::method::choose_method(nx, nk, c, flag_of(finite, "finite")?)
        });
        finish(py, &["nx", "nk", "complex", "finite"], result).map(|m| match m {
            Method::Direct => 0,
            Method::Fft => 1,
            Method::OverlapAdd => 2,
        })
    };
    oaconvolve / oaconvolve_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        scratched::<R>(ricemath_conv::overlap_add::oaconvolve, x, k, mode, out, scratch)
    };
    oacorrelate / oacorrelate_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        scratched::<R>(ricemath_conv::overlap_add::oacorrelate, x, k, mode, out, scratch)
    };
    convolve_auto / convolve_auto_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        scratched::<R>(ricemath_conv::auto::convolve_auto, x, k, mode, out, scratch)
    };
    correlate_auto / correlate_auto_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        scratched::<R>(ricemath_conv::auto::correlate_auto, x, k, mode, out, scratch)
    };
    convolve_batch / convolve_batch_f32 (x: Arg<'_, '_>, lens: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        batch::<R>(ricemath_conv::auto::convolve_batch, x, lens, k, mode, out, scratch)
    };
    correlate_batch / correlate_batch_f32 (x: Arg<'_, '_>, lens: Arg<'_, '_>, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        batch::<R>(ricemath_conv::auto::correlate_batch, x, lens, k, mode, out, scratch)
    };
    convolve_axis / convolve_axis_f32 (x: Arg<'_, '_>, shape: Arg<'_, '_>, axis: usize, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>, lane: Arg<'_, '_>) -> usize = |R| {
        self::axis::<R>(x, (ricemath_conv::auto::convolve_axis, shape, axis, k, mode, out, scratch, lane))
    };
    correlate_axis / correlate_axis_f32 (x: Arg<'_, '_>, shape: Arg<'_, '_>, axis: usize, k: Arg<'_, '_>, mode: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>, lane: Arg<'_, '_>) -> usize = |R| {
        self::axis::<R>(x, (ricemath_conv::auto::correlate_axis, shape, axis, k, mode, out, scratch, lane))
    };
    overlap_save / overlap_save_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, block: usize, out: Arg<'_, '_>, scratch: Arg<'_, '_>, history: Arg<'_, '_>) -> usize = |R| {
        overlap_save_of::<R>(x, k, block, out, scratch, history)
    };
    direct_fir / direct_fir_f32 (x: Arg<'_, '_>, k: Arg<'_, '_>, out: Arg<'_, '_>, history: Arg<'_, '_>) -> usize = |R| {
        direct_fir_of::<R>(x, k, out, history)
    };
    wiener_deconvolve / wiener_deconvolve_f32 (y: Arg<'_, '_>, k: Arg<'_, '_>, snr: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        wiener_of::<R>(y, k, snr, out, scratch)
    };
    wiener_deconvolve_nsr / wiener_deconvolve_nsr_f32 (y: Arg<'_, '_>, k: Arg<'_, '_>, nsr: Arg<'_, '_>, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        wiener_nsr_of::<R>(y, k, nsr, out, scratch)
    };
    tikhonov_gcv / tikhonov_gcv_f32 (y: Arg<'_, '_>, k: Arg<'_, '_>, lambda_: Arg<'_, '_>, scratch: Arg<'_, '_>) -> f64 = |R| {
        tikhonov_of::<R>(y, k, lambda_, scratch)
    };
    richardson_lucy / richardson_lucy_f32 (y: Arg<'_, '_>, k: Arg<'_, '_>, iterations: usize, out: Arg<'_, '_>, scratch: Arg<'_, '_>) -> usize = |R| {
        richardson_lucy_of::<R>(y, k, iterations, out, scratch)
    };
}
