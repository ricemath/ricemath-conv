//! Calls 74 to 90: baseline correction, peak finding, peak areas and peak measures. Each argument
//! list is the scalars, then the length of every array but the last, then the arrays. A baseline
//! result is the baseline, then the corrected curve (equal lengths). A `NaN` limit of `find_peaks`
//! sets no limit. `find_peaks` gives the count, then ten values for each peak.
use super::{Fault, Num, Rd, Res, bad, core, put, zeros};
use ricemath_conv::Float;
use ricemath_conv::baseline as bl;
use ricemath_conv::peaks as pk;

fn num<T: Num>(r: &mut Rd<'_>) -> Res<T> {
    Ok(T::from_f64(r.num()?))
}

fn emit<T: Num>(out: &mut Vec<f64>, v: &[T], n: usize) {
    out.extend(v.iter().take(n).map(|x| x.to_f64()));
}

fn limit<T: Num>(r: &mut Rd<'_>) -> Res<Option<T>> {
    let v = r.num()?;
    Ok(if v.is_nan() {
        None
    } else {
        Some(T::from_f64(v))
    })
}

fn ends<T: Num>(r: &mut Rd<'_>) -> Res<[T; 2]> {
    Ok([num::<T>(r)?, num::<T>(r)?])
}

/// Calls 74 to 79: the baseline functions.
fn baseline<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    if function == 76 {
        return put(out, core(bl::baseline_asls_work_len(r.us()?))?);
    }
    let mut extra = Vec::new();
    let (b, cr, count) = match function {
        74 => {
            let (left, right) = (ends::<T>(r)?, ends::<T>(r)?);
            let nx = r.us()?;
            let x = r.vec::<T>(nx)?;
            let y = r.rest::<T>()?;
            let (mut b, mut cr) = (zeros::<T>(x.len())?, zeros::<T>(x.len())?);
            let n = core(bl::baseline_two_ranges(
                &x, &y, left, right, &mut b, &mut cr,
            ))?;
            (b, cr, n)
        }
        75 => {
            let (degree, clips, nx) = (r.us()?, r.us()?, r.us()?);
            let x = r.vec::<T>(nx)?;
            let y = r.rest::<T>()?;
            let (mut b, mut cr) = (zeros::<T>(x.len())?, zeros::<T>(x.len())?);
            let n = core(bl::baseline_polynomial(
                &x, &y, degree, clips, &mut b, &mut cr,
            ))?;
            (b, cr, n)
        }
        77 => {
            let (lambda, p, max_iter, tol) = (num::<T>(r)?, num::<T>(r)?, r.us()?, num::<T>(r)?);
            let y = r.rest::<T>()?;
            let (mut b, mut cr) = (zeros::<T>(y.len())?, zeros::<T>(y.len())?);
            let mut work = vec![0.0_f64; core(bl::baseline_asls_work_len(y.len()))?];
            let solves = core(bl::baseline_asls(
                &y, lambda, p, max_iter, tol, &mut b, &mut cr, &mut work,
            ))?;
            put(&mut extra, solves)?;
            (b, cr, y.len())
        }
        78 => {
            let scale = num::<T>(r)?;
            let ny = r.us()?;
            let y = r.vec::<T>(ny)?;
            let blank = r.rest::<T>()?;
            let (mut b, mut cr) = (zeros::<T>(y.len())?, zeros::<T>(y.len())?);
            let n = core(bl::baseline_blank(&y, &blank, scale, &mut b, &mut cr))?;
            (b, cr, n)
        }
        79 => {
            let scale = num::<T>(r)?;
            let (ny, nb, nsy) = (r.us()?, r.us()?, r.us()?);
            let y = r.vec::<T>(ny)?;
            let blank = r.vec::<T>(nb)?;
            let sy = r.vec::<T>(nsy)?;
            let sb = r.rest::<T>()?;
            let (mut b, mut cr) = (zeros::<T>(y.len())?, zeros::<T>(y.len())?);
            let mut std = zeros::<T>(y.len())?;
            let count = core(bl::baseline_blank_u(
                &y, &blank, scale, &sy, &sb, &mut b, &mut cr, &mut std,
            ))?;
            emit(out, &b, count);
            emit(out, &cr, count);
            emit(out, &std, count);
            return Ok(());
        }
        _ => return Err(Fault::BadCall("unknown function")),
    };
    out.extend(extra);
    emit(out, &b, count);
    emit(out, &cr, count);
    Ok(())
}

fn peak_of<T: Num>(position: T, width: T, prominence: T) -> pk::Peak<T> {
    pk::Peak {
        position,
        width,
        prominence,
        ..pk::Peak::default()
    }
}

/// Call 81: `find_peaks`.
fn find<T: Num>(r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let limits = pk::PeakLimits {
        min_height: limit::<T>(r)?,
        min_prominence: limit::<T>(r)?,
        min_distance: limit::<T>(r)?,
        min_width: limit::<T>(r)?,
        width_fraction: num::<T>(r)?,
    };
    let nx = r.us()?;
    let x = r.vec::<T>(nx)?;
    let y = r.rest::<T>()?;
    if y.len() != x.len() {
        return bad("y must have the length of x");
    }
    let mut peaks = vec![pk::Peak::<T>::default(); x.len()];
    let mut work = vec![0_usize; core(pk::find_peaks_work_len(x.len()))?];
    let n = core(pk::find_peaks(&x, &y, &limits, &mut peaks, &mut work))?;
    put(out, n)?;
    for p in peaks.iter().take(n) {
        put(out, p.index)?;
        out.extend([p.position, p.height, p.fit_height, p.prominence].map(Float::to_f64));
        put(out, p.left_base)?;
        put(out, p.right_base)?;
        out.extend([p.width, p.left_x, p.right_x].map(Float::to_f64));
    }
    Ok(())
}

/// Calls 82 to 85: the areas.
fn area<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    let (lo, hi) = (num::<T>(r)?, num::<T>(r)?);
    let with_std = function >= 84;
    let nx = r.us()?;
    let ny = if with_std { r.us()? } else { nx };
    let x = r.vec::<T>(nx)?;
    let (y, sd) = if with_std {
        (r.vec::<T>(ny)?, r.rest::<T>()?)
    } else {
        (r.rest::<T>()?, Vec::new())
    };
    match function {
        82 => out.push(core(pk::peak_area(&x, &y, lo, hi))?.to_f64()),
        83 => out.push(core(pk::peak_area_baseline(&x, &y, lo, hi))?.to_f64()),
        _ => {
            let (v, s) = core(if function == 84 {
                pk::peak_area_u(&x, &y, &sd, lo, hi)
            } else {
                pk::peak_area_baseline_u(&x, &y, &sd, lo, hi)
            })?;
            out.extend([v.to_f64(), s.to_f64()]);
        }
    }
    Ok(())
}

/// Calls 86 to 90: resolution, noise and signal-to-noise ratio.
fn measures<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    match function {
        86 | 87 => {
            let zero = <T as Float>::ZERO;
            let a = peak_of(num::<T>(r)?, num::<T>(r)?, zero);
            let b = peak_of(num::<T>(r)?, num::<T>(r)?, zero);
            if function == 86 {
                out.push(core(pk::peak_resolution(&a, &b))?.to_f64());
            } else {
                let (sp, sw) = (ends::<T>(r)?, ends::<T>(r)?);
                let (v, s) = core(pk::peak_resolution_u(&a, &b, sp, sw))?;
                out.extend([v.to_f64(), s.to_f64()]);
            }
        }
        88 => {
            let y = r.rest::<T>()?;
            out.push(core(pk::noise_std(&y))?.to_f64());
        }
        89 => {
            let zero = <T as Float>::ZERO;
            let p = peak_of(zero, zero, num::<T>(r)?);
            out.push(core(pk::peak_snr(&p, num::<T>(r)?))?.to_f64());
        }
        _ => {
            let zero = <T as Float>::ZERO;
            let p = peak_of(zero, zero, num::<T>(r)?);
            let (noise, sp, sn) = (num::<T>(r)?, num::<T>(r)?, num::<T>(r)?);
            let (v, s) = core(pk::peak_snr_u(&p, noise, sp, sn))?;
            out.extend([v.to_f64(), s.to_f64()]);
        }
    }
    Ok(())
}

pub(super) fn dispatch<T: Num>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Res<()> {
    match function {
        74..=79 => baseline::<T>(function, r, out),
        80 => put(out, core(pk::find_peaks_work_len(r.us()?))?),
        81 => find::<T>(r, out),
        82..=85 => area::<T>(function, r, out),
        86..=90 => measures::<T>(function, r, out),
        _ => Err(Fault::BadCall("unknown function")),
    }
}
