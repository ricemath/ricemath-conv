//! dump
use std::cell::RefCell;
use std::fs;
thread_local! { static PRINTED: RefCell<String> = const { RefCell::new(String::new()) }; }

macro_rules! println { ($($t:tt)*) => { PRINTED.with(|p| { use std::fmt::Write as _; let _ = writeln!(p.borrow_mut(), $($t)*); }) }; }

#[test]
fn dump_0() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Mode, convolve};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let n = convolve(&x, &k, Mode::Same, &mut out)?;
    println!("{n} {out:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/0.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_1() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Mode, correlate};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let n = correlate(&x, &k, Mode::Same, &mut out)?;
    println!("{n} {out:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/1.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_2() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Mode, fftconvolve, fft_scratch_len};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
    let n = fftconvolve(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/2.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_3() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Mode, fftcorrelate, fft_scratch_len};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
    let n = fftcorrelate(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/3.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_4() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Mode, oaconvolve, oa_scratch_len};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len())?];
    let n = oaconvolve(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/4.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_5() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Mode, oacorrelate, oa_scratch_len};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len())?];
    let n = oacorrelate(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/5.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_6() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Mode, convolve_auto, fft_scratch_len};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
    let n = convolve_auto(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/6.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_7() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Mode, correlate_auto, fft_scratch_len};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
    let n = correlate_auto(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/7.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_8() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::circular_convolve;
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let k = [1.0_f64, 1.0];
    let mut out = [0.0_f64; 4];
    let n = circular_convolve(&x, &k, &mut out)?;
    println!("{n} {out:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/8.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_9() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::circular_correlate;
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let k = [1.0_f64, 1.0];
    let mut out = [0.0_f64; 4];
    let n = circular_correlate(&x, &k, &mut out)?;
    println!("{n} {out:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/9.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_10() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::circular::circular_convolve_2d;
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [1.0_f64, 1.0];
    let mut out = [0.0_f64; 6];
    let n = circular_convolve_2d(&x, 2, &k, 1, &mut out)?;
    println!("{n} {out:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/10.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_11() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::circular::circular_correlate_2d;
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [1.0_f64, 1.0];
    let mut out = [0.0_f64; 6];
    let n = circular_correlate_2d(&x, 2, &k, 1, &mut out)?;
    println!("{n} {out:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/11.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_12() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::auto::convolve_batch;
    use ricemath_conv::{Complex, Mode, fft_scratch_len};
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [0.5_f64, 0.5];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
    let n = convolve_batch(&x, &[3, 3], &k, Mode::Full, &mut out, &mut scratch)?;
    println!("{n} {out:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/12.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_13() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::auto::correlate_batch;
    use ricemath_conv::{Complex, Mode, fft_scratch_len};
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [0.5_f64, 0.5];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
    let n = correlate_batch(&x, &[3, 3], &k, Mode::Full, &mut out, &mut scratch)?;
    println!("{n} {out:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/13.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_14() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::auto::convolve_axis;
    use ricemath_conv::{Complex, Mode, fft_scratch_len};
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [0.5_f64, 0.5];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
    let n = convolve_axis(&x, [2, 3], 1, &k, Mode::Full, &mut out, &mut scratch, &mut [])?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/14.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_15() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::auto::correlate_axis;
    use ricemath_conv::{Complex, Mode, fft_scratch_len};
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [0.5_f64, 0.5];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
    let n = correlate_axis(&x, [2, 3], 1, &k, Mode::Full, &mut out, &mut scratch, &mut [])?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/15.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_16() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
    let k = [0.5_f64, 0.5];
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
    let mut history = [0.0_f64; 1];
    let os = OverlapSave::new(&k, 4, &mut scratch, &mut history)?;
    drop(os);
    println!("filter ready, history length {}", history.len());
    
    PRINTED.with(|p| fs::write("/tmp/dump/16.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_17() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
    let mut history = [0.0_f64; 1];
    let mut os = OverlapSave::new(&k, 4, &mut scratch, &mut history)?;
    let mut y = [0.0_f64; 9];
    let n = os.process(&x[..4], &mut y)?;
    let shown: Vec<f64> = y.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/17.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_18() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
    let mut history = [0.0_f64; 1];
    let mut os = OverlapSave::new(&k, 4, &mut scratch, &mut history)?;
    let mut y = [0.0_f64; 9];
    let mut n = os.process(&x[..4], &mut y)?;
    n += os.flush(&mut y[n..])?;
    let shown: Vec<f64> = y.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/18.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_19() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::stream::DirectFir;
    let k = [0.5_f64, 0.5];
    let mut history = [0.0_f64; 1];
    let fir = DirectFir::new(&k, &mut history)?;
    drop(fir);
    println!("filter ready, history length {}", history.len());
    
    PRINTED.with(|p| fs::write("/tmp/dump/19.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_20() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::stream::DirectFir;
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let mut history = [0.0_f64; 1];
    let mut fir = DirectFir::new(&k, &mut history)?;
    let mut y = [0.0_f64; 5];
    let n = fir.process(&x, &mut y)?;
    println!("{n} {y:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/20.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_21() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::stream::DirectFir;
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let mut history = [0.0_f64; 1];
    let mut fir = DirectFir::new(&k, &mut history)?;
    let mut y = [0.0_f64; 5];
    let mut n = fir.process(&x, &mut y)?;
    n += fir.flush(&mut y[n..])?;
    println!("{n} {y:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/21.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_22() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, overlap_save, stream_scratch_len};
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
    let mut history = [0.0_f64; 1];
    let mut y = [0.0_f64; 9];
    let n = overlap_save(&x, &k, 4, &mut y, &mut scratch, &mut history)?;
    let shown: Vec<f64> = y.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/22.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_23() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::stream::direct_fir;
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let mut history = [0.0_f64; 1];
    let mut y = [0.0_f64; 5];
    let n = direct_fir(&x, &k, &mut y, &mut history)?;
    println!("{n} {y:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/23.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_24() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, wiener_deconvolve, wiener_scratch_len};
    let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
    let k = [0.75_f64, 0.25];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
    let n = wiener_deconvolve(&y, &k, 1.0e6, &mut out, &mut scratch)?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e3).round() / 1e3).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/24.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_25() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::wiener::wiener_deconvolve_nsr;
    use ricemath_conv::{Complex, wiener_scratch_len};
    let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
    let k = [0.75_f64, 0.25];
    let mut out = [0.0_f64; 8];
    let nsr = [1.0e-6_f64; 8];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
    let n = wiener_deconvolve_nsr(&y, &k, &nsr, &mut out, &mut scratch)?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e3).round() / 1e3).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/25.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_26() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::wiener::tikhonov_gcv;
    use ricemath_conv::{Complex, wiener_scratch_len};
    let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
    let k = [0.75_f64, 0.25];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
    let score = tikhonov_gcv(&y, &k, 0.01, &mut scratch)?;
    println!("{:.4}", score);
    
    PRINTED.with(|p| fs::write("/tmp/dump/26.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_27() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::wiener::richardson_lucy;
    let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
    let k = [0.75_f64, 0.25];
    let mut out = [0.0_f64; 8];
    let mut scratch = [0.0_f64; 16];
    let n = richardson_lucy(&y, &k, 20, &mut out, &mut scratch)?;
    let shown: Vec<f64> = out.iter().map(|v| (v * 1e3).round() / 1e3).collect();
    println!("{n} {shown:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/27.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_28() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Method, method_cost};
    let direct = method_cost(Method::Direct, 1000, 50, false)?;
    let fft = method_cost(Method::Fft, 1000, 50, false)?;
    println!("direct {direct}, fft {fft}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/28.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_29() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::choose_method;
    let small = choose_method(6, 3, false, true)?;
    let large = choose_method(100_000, 5_000, false, true)?;
    println!("{small:?} {large:?}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/29.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_30() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Mode, output_len};
    let full = output_len(10, 4, Mode::Full)?;
    let same = output_len(10, 4, Mode::Same)?;
    let valid = output_len(10, 4, Mode::Valid)?;
    println!("{full} {same} {valid}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/30.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_31() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::fft_len;
    let n = fft_len(10, 4)?;
    println!("{n}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/31.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_32() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::fft_scratch_len;
    let n = fft_scratch_len(10, 4)?;
    println!("{n}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/32.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_33() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::oa_block_len;
    let n = oa_block_len(10, 4)?;
    println!("{n}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/33.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_34() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::oa_scratch_len;
    let n = oa_scratch_len(10, 4)?;
    println!("{n}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/34.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_35() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::stream_scratch_len;
    let n = stream_scratch_len(4, 8)?;
    println!("{n}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/35.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_36() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::wiener_scratch_len;
    let n = wiener_scratch_len(8)?;
    println!("{n}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/36.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_37() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    println!("{} {}", z.re, z.im);
    
    PRINTED.with(|p| fs::write("/tmp/dump/37.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_38() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    let c = z.conj();
    println!("{} {}", c.re, c.im);
    
    PRINTED.with(|p| fs::write("/tmp/dump/38.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_39() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    let s = z.scale(2.0);
    println!("{} {}", s.re, s.im);
    
    PRINTED.with(|p| fs::write("/tmp/dump/39.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_40() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    println!("{}", z.norm_sqr());
    
    PRINTED.with(|p| fs::write("/tmp/dump/40.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_41() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    println!("{}", z.abs());
    
    PRINTED.with(|p| fs::write("/tmp/dump/41.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_42() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    println!("{} {}", z.is_finite(), Complex::new(f64::NAN, 0.0).is_finite());
    
    PRINTED.with(|p| fs::write("/tmp/dump/42.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_43() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Float;
    let v = <f32 as Float>::from_f64(0.1);
    println!("{v}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/43.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_44() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Float;
    let v = Float::to_f64(0.5_f32);
    println!("{v}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/44.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_45() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Float;
    let v = Float::abs(-2.5_f64);
    println!("{v}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/45.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_46() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Float;
    let v = Float::sqrt(2.25_f64);
    println!("{v}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/46.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_47() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Float;
    let v = Float::hypot(3.0_f64, 4.0);
    println!("{v}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/47.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_48() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::Float;
    println!("{} {}", Float::is_finite(1.0_f64), Float::is_finite(f64::INFINITY));
    
    PRINTED.with(|p| fs::write("/tmp/dump/48.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_49() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Sample};
    let r = Sample::conj(2.0_f64);
    let c = Sample::conj(Complex::new(1.0_f64, 2.0));
    println!("{r} {} {}", c.re, c.im);
    
    PRINTED.with(|p| fs::write("/tmp/dump/49.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_50() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Sample};
    let c = Sample::to_complex(2.0_f64);
    println!("{} {}", c.re, c.im);
    
    PRINTED.with(|p| fs::write("/tmp/dump/50.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_51() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Sample};
    let r = <f64 as Sample>::from_complex(Complex::new(1.0, 2.0));
    println!("{r}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/51.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_52() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Sample};
    let c = Sample::scale(Complex::new(1.0_f64, 2.0), 3.0);
    println!("{} {}", c.re, c.im);
    
    PRINTED.with(|p| fs::write("/tmp/dump/52.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_53() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Sample};
    let m = Sample::modulus(Complex::new(3.0_f64, 4.0));
    println!("{m}");
    
    PRINTED.with(|p| fs::write("/tmp/dump/53.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_54() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Complex, Sample};
    println!("{} {}", Sample::is_finite(1.0_f64), Sample::is_finite(Complex::new(f64::NAN, 0.0)));
    
    PRINTED.with(|p| fs::write("/tmp/dump/54.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_55() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Mode, convolve, output_len};

    fn main() -> Result<(), Box<dyn std::error::Error>> {
        let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
        let k = [0.25, 0.5, 0.25];
        let mut out = [0.0; 6];
        let n = output_len(x.len(), k.len(), Mode::Same)?;
        let written = convolve(&x, &k, Mode::Same, &mut out)?;
        assert_eq!(written, n);
        println!("{n} {out:?}");
        Ok(())
    }
    main()?;
    PRINTED.with(|p| fs::write("/tmp/dump/55.txt", &*p.borrow()))?;
    Ok(())
}

#[test]
fn dump_56() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_conv::{Mode, convolve};

    fn main() {
        let x: [f64; 0] = [];
        let k = [0.25_f64, 0.5, 0.25];
        let mut out = [0.0; 6];
        match convolve(&x, &k, Mode::Same, &mut out) {
            Ok(n) => println!("wrote {n} samples"),
            Err(error) => println!("error: {error}"),
        }
    }
    main();
    PRINTED.with(|p| fs::write("/tmp/dump/56.txt", &*p.borrow()))?;
    Ok(())
}
