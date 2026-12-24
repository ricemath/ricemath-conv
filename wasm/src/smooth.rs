//! Calls 52 to 73: resampling, Savitzky-Golay smoothing and Gaussian filters. Each argument list
//! is the scalars, then the length of every array but the last, then the arrays; a `_u` result
//! is the values, then the standard uncertainties (equal lengths).
use super::{Fault, Num, Rd, Res, bad, core, put, written, zeros};
use ricemath_conv as c;
use ricemath_conv::resample as rs;
use ricemath_conv::smoothing as sm;

fn fzeros(n: usize) -> Res<Vec<f64>> {
    if n > super::LIMIT {
        return bad("buffer too large");
    }
    Ok(vec![0.0; n])
}

fn edge(r: &mut Rd<'_>) -> Res<sm::Edge> {
    Ok(match r.us()? {
        0 => sm::Edge::Reflect,
        1 => sm::Edge::Nearest,
        2 => sm::Edge::Constant,
        3 => sm::Edge::Periodic,
        4 => sm::Edge::Polynomial,
        _ => return bad("edge must be 0 to 4"),
    })
}

fn num<T: Num>(r: &mut Rd<'_>) -> Res<T> {
    Ok(T::from_f64(r.num()?))
}

fn lengths(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let v = match function {
        52 => {
            let (nx, nh, up, down) = (r.us()?, r.us()?, r.us()?, r.us()?);
            core(rs::upfirdn_len(nx, nh, up, down))?
        }
        55 => core(rs::resample_poly_len(r.us()?, r.us()?, r.us()?))?,
        56 => core(rs::kaiser_filter_len(r.us()?, r.us()?, r.us()?))?,
        63 => core(sm::savgol_coeffs_work_len(r.us()?, r.us()?))?,
        64 => core(sm::savgol_filter_work_len(r.us()?, r.us()?))?,
        _ => {
            let (sigma, truncate) = (r.num()?, r.num()?);
            core(sm::gaussian_kernel_len(sigma, truncate))?
        }
    };
    put(out, v)
}

/// Calls 53, 54, 58, 59: `up, down, nx [, nh], x, h [, std_dev]`.
fn polyphase<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let (up, down, nx) = (r.us()?, r.us()?, r.us()?);
    let with_std = matches!(function, 54 | 59);
    let nh = if with_std { r.us()? } else { 0 };
    let x = r.vec::<T>(nx)?;
    let (h, sd) = if with_std {
        let h = r.vec::<T>(nh)?;
        (h, r.rest::<T>()?)
    } else {
        (r.rest::<T>()?, Vec::new())
    };
    let n = if matches!(function, 53 | 54) {
        core(rs::upfirdn_len(x.len(), h.len(), up, down))?
    } else {
        core(rs::resample_poly_len(x.len(), up, down))?
    };
    let (mut buf, mut std) = (zeros::<T>(n)?, zeros::<T>(n)?);
    let n = core(match function {
        53 => rs::upfirdn(&x, &h, up, down, &mut buf),
        54 => rs::upfirdn_u(&x, &h, up, down, &sd, &mut buf, &mut std),
        58 => rs::resample_poly(&x, up, down, &h, &mut buf),
        _ => rs::resample_poly_u(&x, up, down, &h, &sd, &mut buf, &mut std),
    })?;
    written(out, &buf, n);
    if with_std {
        written(out, &std, n);
    }
    Ok(())
}

/// Calls 57 and 60: the Kaiser design, and the resampler that uses it.
fn kaiser<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let (up, down, half) = (r.us()?, r.us()?, r.us()?);
    let beta = num::<T>(r)?;
    let len = core(rs::kaiser_filter_len(up, down, half))?;
    let mut h = zeros::<T>(len)?;
    if function == 57 {
        let n = core(rs::kaiser_lowpass(up, down, half, beta, &mut h))?;
        written(out, &h, n);
        return Ok(());
    }
    let x = r.rest::<T>()?;
    let n = core(rs::resample_poly_len(x.len(), up, down))?;
    let mut buf = zeros::<T>(n)?;
    let n = core(rs::resample_poly_kaiser(
        &x, up, down, half, beta, &mut buf, &mut h,
    ))?;
    written(out, &buf, n);
    Ok(())
}

/// Calls 61 and 62: `m, nx [, ...], x [, std_dev]`.
fn fourier<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let m = r.us()?;
    let with_std = function == 62;
    let nx = if with_std { r.us()? } else { 0 };
    let (x, sd) = if with_std {
        let x = r.vec::<T>(nx)?;
        (x, r.rest::<T>()?)
    } else {
        (r.rest::<T>()?, Vec::new())
    };
    let (mut buf, mut std) = (zeros::<T>(m)?, zeros::<T>(m)?);
    let n = if with_std {
        core(rs::resample_fourier_u(&x, &sd, &mut buf, &mut std))?
    } else {
        core(rs::resample_fourier(&x, &mut buf))?
    };
    written(out, &buf, n);
    if with_std {
        written(out, &std, n);
    }
    Ok(())
}

fn savgol<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let (window, degree) = (r.us()?, r.us()?);
    let deriv = r.us()?;
    let delta = num::<T>(r)?;
    if function == 65 {
        let mut work = fzeros(core(sm::savgol_coeffs_work_len(window, degree))?)?;
        let mut coeffs = zeros::<T>(window)?;
        let n = core(sm::savgol_coeffs(
            window,
            degree,
            deriv,
            delta,
            &mut coeffs,
            &mut work,
        ))?;
        written(out, &coeffs, n);
        return Ok(());
    }
    let mode = edge(r)?;
    let cval = num::<T>(r)?;
    let with_std = function == 67;
    let nx = if with_std { r.us()? } else { 0 };
    let (x, sd) = if with_std {
        let x = r.vec::<T>(nx)?;
        (x, r.rest::<T>()?)
    } else {
        (r.rest::<T>()?, Vec::new())
    };
    let spec = sm::SavgolSpec {
        window,
        degree,
        deriv,
        delta,
    };
    let mut work = fzeros(core(sm::savgol_filter_work_len(window, degree))?)?;
    let (mut buf, mut std) = (zeros::<T>(x.len())?, zeros::<T>(x.len())?);
    let n = if with_std {
        core(sm::savgol_filter_u(
            &x, &spec, mode, cval, &sd, &mut buf, &mut std, &mut work,
        ))?
    } else {
        core(sm::savgol_filter(
            &x, &spec, mode, cval, &mut buf, &mut work,
        ))?
    };
    written(out, &buf, n);
    if with_std {
        written(out, &std, n);
    }
    Ok(())
}

fn gaussian_1d<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let sigma = num::<T>(r)?;
    let order = r.us()?;
    let truncate = num::<T>(r)?;
    let klen = core(sm::gaussian_kernel_len(sigma, truncate))?;
    let mut kernel = zeros::<T>(klen)?;
    if function == 69 {
        let n = core(sm::gaussian_kernel(sigma, order, truncate, &mut kernel))?;
        written(out, &kernel, n);
        return Ok(());
    }
    let mode = edge(r)?;
    let cval = num::<T>(r)?;
    let with_std = function == 71;
    let nx = if with_std { r.us()? } else { 0 };
    let (x, sd) = if with_std {
        let x = r.vec::<T>(nx)?;
        (x, r.rest::<T>()?)
    } else {
        (r.rest::<T>()?, Vec::new())
    };
    let (mut buf, mut std) = (zeros::<T>(x.len())?, zeros::<T>(x.len())?);
    let n = if with_std {
        let spec = sm::GaussianSpec {
            sigma: [sigma],
            order: [order],
            truncate,
        };
        core(sm::gaussian_filter_1d_u(
            &x,
            &spec,
            mode,
            cval,
            &sd,
            &mut kernel,
            &mut buf,
            &mut std,
        ))?
    } else {
        core(sm::gaussian_filter_1d(
            &x,
            sigma,
            order,
            truncate,
            mode,
            cval,
            &mut kernel,
            &mut buf,
        ))?
    };
    written(out, &buf, n);
    if with_std {
        written(out, &std, n);
    }
    Ok(())
}

/// Calls 72 and 73: `shape, sigma (each axis), order (each axis), truncate, edge, cval, x`.
fn gaussian_nd<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let dims = if function == 72 { 2 } else { 3 };
    let mut shape = [1_usize; 3];
    let mut sigma = [<T as c::Float>::ZERO; 3];
    let mut order = [0_usize; 3];
    for s in shape.iter_mut().take(dims) {
        *s = r.us()?;
    }
    for s in sigma.iter_mut().take(dims) {
        *s = num::<T>(r)?;
    }
    for o in order.iter_mut().take(dims) {
        *o = r.us()?;
    }
    let truncate = num::<T>(r)?;
    let mode = edge(r)?;
    let cval = num::<T>(r)?;
    let x = r.rest::<T>()?;
    let total = shape.iter().try_fold(1_usize, |a, &b| a.checked_mul(b));
    let total = total.ok_or(Fault::BadCall("shape too large"))?;
    let klen = core(sm::gaussian_kernel_len(
        sigma
            .iter()
            .copied()
            .fold(<T as c::Float>::ZERO, |a, b| if b > a { b } else { a }),
        truncate,
    ))?;
    let (mut kernel, mut work, mut buf) =
        (zeros::<T>(klen)?, zeros::<T>(total)?, zeros::<T>(total)?);
    let n = if function == 72 {
        let spec = sm::GaussianSpec {
            sigma: [sigma[0], sigma[1]],
            order: [order[0], order[1]],
            truncate,
        };
        core(sm::gaussian_filter_2d(
            &x,
            [shape[0], shape[1]],
            &spec,
            mode,
            cval,
            &mut kernel,
            &mut work,
            &mut buf,
        ))?
    } else {
        let spec = sm::GaussianSpec {
            sigma,
            order,
            truncate,
        };
        core(sm::gaussian_filter_3d(
            &x,
            shape,
            &spec,
            mode,
            cval,
            &mut kernel,
            &mut work,
            &mut buf,
        ))?
    };
    written(out, &buf, n);
    Ok(())
}

pub(super) fn dispatch<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    match function {
        52 | 55 | 56 | 63 | 64 | 68 => lengths(function, r, out),
        53 | 54 | 58 | 59 => polyphase::<T>(function, r, out),
        57 | 60 => kaiser::<T>(function, r, out),
        61 | 62 => fourier::<T>(function, r, out),
        65..=67 => savgol::<T>(function, r, out),
        69..=71 => gaussian_1d::<T>(function, r, out),
        72 | 73 => gaussian_nd::<T>(function, r, out),
        _ => Err(Fault::BadCall("unknown function")),
    }
}
