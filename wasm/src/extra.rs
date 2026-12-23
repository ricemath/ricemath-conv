//! Calls 31 to 51: the uncertainty (`_u`) functions, the L-curve, the 3-D functions, the exact
//! integer convolution and the length helpers of those. The result list of a `_u` call is the
//! values, then the standard uncertainties (equal lengths); see `wasm/README.md`.
use super::{Fault, Num, Rd, Res, bad, core, czeros, emit, put, written, zeros};
use ricemath_conv as c;
use ricemath_conv::mode::{fft_scratch_len, oa_scratch_len, output_len, wiener_scratch_len};
use ricemath_conv::uncertainty::{StdDevs, u_work_len};
use ricemath_conv::volume::{output_len_3d, u3_work_len};
use ricemath_conv::{Complex, Mode};

fn scratch_for(nx: usize, nk: usize) -> Res<usize> {
    Ok(core(fft_scratch_len(nx, nk))?.max(core(oa_scratch_len(nx, nk))?))
}

/// Calls 31 to 38: `[mode,] nx, nk, n_sd, n_sd_k, x, k, std_dev, std_dev_k`.
fn linear_u<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let circular = function > 36;
    let mode = if circular { Mode::Full } else { r.mode()? };
    let (nx, nk, nsd, nsdk) = (r.us()?, r.us()?, r.us()?, r.us()?);
    let (x, k) = (r.vec::<T>(nx)?, r.vec::<T>(nk)?);
    let (sd, sdk) = (r.vec::<T>(nsd)?, r.vec::<T>(nsdk)?);
    let n = if circular {
        nx
    } else {
        core(output_len(nx, nk, mode))?
    };
    let work_len = core(u_work_len(nx, nk, Mode::Full))?;
    let (mut buf, mut std, mut work) = (zeros::<T>(n)?, zeros::<T>(n)?, zeros::<T>(work_len)?);
    let mut scratch = czeros::<T>(scratch_for(nx, nk)?)?;
    let s = StdDevs {
        std_dev: &sd,
        std_dev_k: &sdk,
    };
    let (b, o, w) = (&mut buf[..], &mut std[..], &mut work[..]);
    let sc = &mut scratch[..];
    let n = core(match function {
        31 => c::uncertainty::convolve_u(&x, &k, s, mode, b, o, w),
        32 => c::uncertainty::correlate_u(&x, &k, s, mode, b, o, w),
        33 => c::uncertainty::fftconvolve_u(&x, &k, s, mode, b, o, w, sc),
        34 => c::uncertainty::fftcorrelate_u(&x, &k, s, mode, b, o, w, sc),
        35 => c::uncertainty::oaconvolve_u(&x, &k, s, mode, b, o, w, sc),
        36 => c::uncertainty::oacorrelate_u(&x, &k, s, mode, b, o, w, sc),
        37 => c::uncertainty::circular_convolve_u(&x, &k, s, b, o, w),
        _ => c::uncertainty::circular_correlate_u(&x, &k, s, b, o, w),
    })?;
    written(out, &buf, n);
    written(out, &std, n);
    Ok(())
}

/// Calls 39 to 43: the deconvolution functions with uncertainty and the L-curve.
fn deconv_u<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    use c::uncertainty as u;
    let scalar = if matches!(function, 39 | 41) {
        T::from_f64(r.num()?)
    } else {
        <T as c::Float>::ZERO
    };
    let ny = r.us()?;
    let nk = r.us()?;
    let nsr_len = if function == 40 { r.us()? } else { 0 };
    let nsd = if function == 42 { 0 } else { r.us()? };
    let y = r.vec::<T>(ny)?;
    let k = r.vec::<T>(nk)?;
    let nsr = r.vec::<T>(nsr_len)?;
    let sd = r.vec::<T>(nsd)?;
    let wl = core(wiener_scratch_len(ny))?.saturating_add(ny.saturating_mul(4));
    let mut scratch: Vec<Complex<T>> = czeros(wl)?;
    let (mut buf, mut std, mut work) = (
        zeros::<T>(ny)?,
        zeros::<T>(ny)?,
        zeros::<T>(ny.saturating_mul(4))?,
    );
    match function {
        39 => {
            let n = core(u::wiener_deconvolve_u(
                &y,
                &k,
                scalar,
                &sd,
                &mut buf,
                &mut std,
                &mut work,
                &mut scratch,
            ))?;
            written(out, &buf, n);
            written(out, &std, n);
        }
        40 => {
            let n = core(u::wiener_deconvolve_nsr_u(
                &y,
                &k,
                &nsr,
                &sd,
                &mut buf,
                &mut std,
                &mut work,
                &mut scratch,
            ))?;
            written(out, &buf, n);
            written(out, &std, n);
        }
        41 => {
            let (score, s) = core(u::tikhonov_gcv_u(
                &y,
                &k,
                scalar,
                &sd,
                &mut work,
                &mut scratch,
            ))?;
            emit(out, &[score, s]);
        }
        _ => {
            let lambda = if function == 42 {
                core(c::lcurve::tikhonov_lcurve(&y, &k, &mut buf, &mut scratch))?
            } else {
                core(c::lcurve::tikhonov_lcurve_u(
                    &y,
                    &k,
                    &sd,
                    &mut buf,
                    &mut std,
                    &mut work,
                    &mut scratch,
                ))?
            };
            emit(out, &[lambda]);
            written(out, &buf, ny);
            if function != 42 {
                written(out, &std, ny);
            }
        }
    }
    Ok(())
}

fn dims(r: &mut Rd<'_>) -> Res<[usize; 3]> {
    Ok([r.us()?, r.us()?, r.us()?])
}
fn volume(d: [usize; 3]) -> Res<usize> {
    d.iter()
        .try_fold(1_usize, |a, &b| a.checked_mul(b))
        .map_or_else(|| bad("size too large"), Ok)
}

/// Calls 44 to 46: `[mode,] shape(3), k_shape(3), [n_sd, n_sd_k,] x, k, [std_dev, std_dev_k]`.
fn volume_call<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    use c::volume as v;
    let mode = if function == 45 {
        Mode::Full
    } else {
        r.mode()?
    };
    let (shape, kshape) = (dims(r)?, dims(r)?);
    let (nsd, nsdk) = if function == 46 {
        (r.us()?, r.us()?)
    } else {
        (0, 0)
    };
    let (x, k) = (r.vec::<T>(volume(shape)?)?, r.vec::<T>(volume(kshape)?)?);
    let (sd, sdk) = (r.vec::<T>(nsd)?, r.vec::<T>(nsdk)?);
    let n = if function == 45 {
        volume(shape)?
    } else {
        core(output_len_3d(shape, kshape, mode))?
    };
    let mut buf = zeros::<T>(n)?;
    let w = if function == 46 {
        let mut std = zeros::<T>(n)?;
        let mut work = zeros::<T>(core(u3_work_len(shape, kshape, mode))?)?;
        let s = StdDevs {
            std_dev: &sd,
            std_dev_k: &sdk,
        };
        let w = core(v::convolve_3d_u(
            &x, shape, &k, kshape, s, mode, &mut buf, &mut std, &mut work,
        ))?;
        written(out, &buf, w);
        written(out, &std, w);
        return Ok(());
    } else if function == 45 {
        core(v::circular_convolve_3d(&x, shape, &k, kshape, &mut buf))?
    } else {
        core(v::convolve_3d(&x, shape, &k, kshape, mode, &mut buf))?
    };
    written(out, &buf, w);
    Ok(())
}

/// Call 47 to 51: length helpers; 48 is the exact convolution.
fn exact_and_lengths(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    match function {
        47 => put(out, core(c::exact::exact_scratch_len(r.us()?, r.us()?))?),
        49 => {
            let (a, b) = (dims(r)?, dims(r)?);
            put(out, core(output_len_3d(a, b, r.mode()?))?)
        }
        50 => put(out, core(u_work_len(r.us()?, r.us()?, r.mode()?))?),
        51 => {
            let (a, b) = (dims(r)?, dims(r)?);
            put(out, core(u3_work_len(a, b, r.mode()?))?)
        }
        _ => exact(r, out),
    }
}

/// An i64 from an f64 slot: an integer with magnitude up to 2^53.
fn to_i64(v: f64) -> Res<i64> {
    // Not `to_usize`: on wasm32 a usize holds only 32 bits.
    let why = "not an exact integer up to 2^53";
    if v == 0.0 {
        return Ok(0);
    }
    let bits = v.abs().to_bits();
    let exp = i32::try_from((bits >> 52) & 0x7ff).or_else(|_| bad(why))? - 1075;
    let man = (bits & ((1 << 52) - 1)) | (1 << 52);
    if !v.is_finite() || !(-52..=0).contains(&exp) {
        return bad(why);
    }
    let shift = u32::try_from(-exp).or_else(|_| bad(why))?;
    if man & ((1 << shift) - 1) != 0 {
        return bad(why);
    }
    let m = i64::try_from(man >> shift).or_else(|_| bad(why))?;
    Ok(if v < 0.0 { -m } else { m })
}

/// Call 48: `nx, x, k` (the rest); the result is four 32-bit limbs (least first) per output,
/// each limb an exact f64, of the two's complement 128-bit value.
fn exact(r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let nx = r.us()?;
    let x = r
        .slice(nx)?
        .iter()
        .map(|&v| to_i64(v))
        .collect::<Res<Vec<_>>>()?;
    let rest = r.slice(r.v.len().saturating_sub(r.i))?;
    let k = rest.iter().map(|&v| to_i64(v)).collect::<Res<Vec<_>>>()?;
    let n = nx.saturating_add(k.len()).saturating_sub(1);
    if n > super::LIMIT / 4 {
        return bad("buffer too large");
    }
    let mut buf = vec![0_i128; n];
    let words = core(c::exact::exact_scratch_len(x.len(), k.len()))?;
    let mut scratch = vec![0_u64; words];
    let w = core(c::exact::convolve_exact(&x, &k, &mut buf, &mut scratch))?;
    for &v in buf.iter().take(w) {
        let u = u128::from_le_bytes(v.to_le_bytes());
        for shift in [0_u32, 32, 64, 96] {
            let limb = u32::try_from((u >> shift) & 0xffff_ffff).or_else(|_| bad("limb"))?;
            out.push(f64::from(limb));
        }
    }
    Ok(())
}

pub(super) fn dispatch<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    match function {
        31..=38 => linear_u::<T>(function, r, out),
        39..=43 => deconv_u::<T>(function, r, out),
        44..=46 => volume_call::<T>(function, r, out),
        47..=51 => exact_and_lengths(function, r, out),
        _ => Err(Fault::BadCall("unknown function")),
    }
}
