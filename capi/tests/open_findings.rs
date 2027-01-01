//! Additional binding equality evidence, paired with independent fresh oracle values.
#![cfg(test)]
use ricemath_conv::Float;
use ricemath_conv_capi::*;

fn rows(name: &str) -> Vec<Vec<&'static str>> {
    include_str!("../../tests/sverif/generated/fresh_families.tsv")
        .lines()
        .filter(|l| l.split('\t').next() == Some(name))
        .map(|l| l.split('\t').collect())
        .collect()
}

fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn same<T: Float>(a: &[T], b: &[T]) {
    assert_eq!(a.len(), b.len());
    for (a, b) in a.iter().zip(b) {
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
}

macro_rules! binding_tests {
    ($module:ident, $real:ty, $fourier:ident, $circular:ident, $blank:ident, $area:ident, $resolution:ident, $snr:ident) => {
        mod $module {
            use super::*;
            type Real = $real;

            // Given independent fresh Fourier points, when the C binding runs, then value/std bits equal core.
            #[test]
            fn fourier_uncertainty() {
                let cases = rows("resample_fourier_u");
                assert_eq!(cases.len(), 4);
                for r in cases {
                    let (x, sd, oracle) = (
                        numbers::<Real>(r[1]),
                        numbers::<Real>(r[3]),
                        numbers::<Real>(r[5]),
                    );
                    let n = oracle.len();
                    let (mut want, mut ws, mut got, mut gs) =
                        (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
                    ricemath_conv::resample::resample_fourier_u(&x, &sd, &mut want, &mut ws)
                        .unwrap();
                    let (mut written, mut detail) = (usize::MAX, RmConvErrorDetail::default());
                    // SAFETY: live disjoint output buffers have exactly n elements; inputs match their lengths.
                    let code = unsafe {
                        $fourier(
                            x.as_ptr(),
                            x.len(),
                            sd.as_ptr(),
                            sd.len(),
                            got.as_mut_ptr(),
                            n,
                            gs.as_mut_ptr(),
                            n,
                            &raw mut written,
                            &raw mut detail,
                        )
                    };
                    assert_eq!((code, written, detail.code), (0, n, 0));
                    same(&want, &got);
                    same(&ws, &gs);
                }
            }

            // Given fresh spatial points, when the C binding runs, then circular sums equal core bits.
            #[test]
            fn circular_volume() {
                let cases = rows("circular_convolve_3d");
                assert_eq!(cases.len(), 3);
                for r in cases {
                    let (x, k) = (numbers::<Real>(r[1]), numbers::<Real>(r[2]));
                    let dims: Vec<usize> = r[3]
                        .split(',')
                        .map(|v| v.parse::<f64>().unwrap().to_string().parse().unwrap())
                        .collect();
                    let shape = [dims[0], dims[1], dims[2]];
                    let (mut want, mut got) = (vec![0.0; x.len()], vec![0.0; x.len()]);
                    ricemath_conv::volume::circular_convolve_3d(&x, shape, &k, [2; 3], &mut want)
                        .unwrap();
                    let (mut written, mut detail) = (usize::MAX, RmConvErrorDetail::default());
                    // SAFETY: both shape arrays have three entries and all sample buffers match their lengths.
                    let code = unsafe {
                        $circular(
                            x.as_ptr(),
                            x.len(),
                            shape.as_ptr(),
                            k.as_ptr(),
                            k.len(),
                            [2usize; 3].as_ptr(),
                            got.as_mut_ptr(),
                            got.len(),
                            &raw mut written,
                            &raw mut detail,
                        )
                    };
                    assert_eq!((code, written), (0, x.len()));
                    same(&want, &got);
                }
            }

            // Given blank subtraction with broadcast std, when the binding runs, then all three outputs equal core.
            #[test]
            fn blank_uncertainty() {
                let (y, blank, sy, sb) = (
                    [Real::from_f64(1.25), -0.5, 2.0],
                    [Real::from_f64(0.5), 0.25, -0.75],
                    [Real::from_f64(0.125)],
                    [Real::from_f64(0.0625)],
                );
                let (mut wb, mut wc, mut ws) = ([0.0; 3], [0.0; 3], [0.0; 3]);
                ricemath_conv::baseline::baseline_blank_u(
                    &y, &blank, 0.75, &sy, &sb, &mut wb, &mut wc, &mut ws,
                )
                .unwrap();
                let (mut b, mut c, mut s) = ([0.0; 3], [0.0; 3], [0.0; 3]);
                let (mut written, mut detail) = (usize::MAX, RmConvErrorDetail::default());
                // SAFETY: live disjoint buffers match the supplied sample and broadcast lengths.
                let code = unsafe {
                    $blank(
                        y.as_ptr(),
                        3,
                        blank.as_ptr(),
                        3,
                        0.75,
                        sy.as_ptr(),
                        1,
                        sb.as_ptr(),
                        1,
                        b.as_mut_ptr(),
                        3,
                        c.as_mut_ptr(),
                        3,
                        s.as_mut_ptr(),
                        3,
                        &raw mut written,
                        &raw mut detail,
                    )
                };
                assert_eq!((code, written), (0, 3));
                same(&wb, &b);
                same(&wc, &c);
                same(&ws, &s);
            }

            // Given fresh baseline areas, when the binding runs, then area and std equal core bits.
            #[test]
            fn baseline_area_uncertainty() {
                let cases = rows("peak_area_baseline_u");
                assert_eq!(cases.len(), 3);
                for r in cases {
                    let (x, y, sd) = (
                        numbers::<Real>(r[1]),
                        numbers::<Real>(r[2]),
                        numbers::<Real>(r[3]),
                    );
                    let hi = x[x.len() - 1];
                    let want =
                        ricemath_conv::peaks::peak_area_baseline_u(&x, &y, &sd, x[0], hi).unwrap();
                    let (mut v, mut s, mut detail) = (0.0, 0.0, RmConvErrorDetail::default());
                    // SAFETY: inputs are live and correctly sized; the two scalar outputs are distinct.
                    let code = unsafe {
                        $area(
                            x.as_ptr(),
                            x.len(),
                            y.as_ptr(),
                            y.len(),
                            sd.as_ptr(),
                            sd.len(),
                            x[0],
                            hi,
                            &raw mut v,
                            &raw mut s,
                            &raw mut detail,
                        )
                    };
                    assert_eq!(code, 0);
                    same(&[want.0, want.1], &[v, s]);
                }
            }

            // Given unequal peak positions and widths, when resolution crosses the ABI, then both outputs equal core.
            #[test]
            fn resolution_uncertainty() {
                let a = ricemath_conv::peaks::Peak {
                    position: Real::from_f64(0.25),
                    width: 0.5,
                    ..Default::default()
                };
                let b = ricemath_conv::peaks::Peak {
                    position: Real::from_f64(2.25),
                    width: 0.75,
                    ..Default::default()
                };
                let to_c = |p: ricemath_conv::peaks::Peak<Real>| RmConvPeak {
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
                };
                let (sp, sw) = (
                    [Real::from_f64(0.125), 0.0625],
                    [Real::from_f64(0.03125), 0.125],
                );
                let want = ricemath_conv::peaks::peak_resolution_u(&a, &b, sp, sw).unwrap();
                let (ca, cb) = (to_c(a), to_c(b));
                let (mut v, mut s, mut detail) = (0.0, 0.0, RmConvErrorDetail::default());
                // SAFETY: peak objects and two-element std arrays are live; scalar outputs are distinct.
                let code = unsafe {
                    $resolution(
                        &raw const ca,
                        &raw const cb,
                        sp.as_ptr(),
                        sw.as_ptr(),
                        &raw mut v,
                        &raw mut s,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 0);
                same(&[want.0, want.1], &[v, s]);
            }

            // Given nonzero peak noise, when SNR crosses the ABI, then both scalar results equal core.
            #[test]
            fn snr_uncertainty() {
                let p = ricemath_conv::peaks::Peak {
                    prominence: Real::from_f64(1.75),
                    ..Default::default()
                };
                let cp = RmConvPeak {
                    index: 0,
                    position: 0.0,
                    height: 0.0,
                    fit_height: 0.0,
                    prominence: p.prominence,
                    left_base: 0,
                    right_base: 0,
                    width: 0.0,
                    left_x: 0.0,
                    right_x: 0.0,
                };
                let want = ricemath_conv::peaks::peak_snr_u(&p, 0.5, 0.125, 0.0625).unwrap();
                let (mut v, mut s, mut detail) = (0.0, 0.0, RmConvErrorDetail::default());
                // SAFETY: peak and scalar outputs are live and disjoint.
                let code = unsafe {
                    $snr(
                        &raw const cp,
                        0.5,
                        0.125,
                        0.0625,
                        &raw mut v,
                        &raw mut s,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 0);
                same(&[want.0, want.1], &[v, s]);
            }
        }
    };
}

binding_tests!(
    double,
    f64,
    rm_conv_resample_fourier_u,
    rm_conv_circular_convolve_3d,
    rm_conv_baseline_blank_u,
    rm_conv_peak_area_baseline_u,
    rm_conv_peak_resolution_u,
    rm_conv_peak_snr_u
);
binding_tests!(
    single,
    f32,
    rm_conv_resample_fourier_u_f32,
    rm_conv_circular_convolve_3d_f32,
    rm_conv_baseline_blank_u_f32,
    rm_conv_peak_area_baseline_u_f32,
    rm_conv_peak_resolution_u_f32,
    rm_conv_peak_snr_u_f32
);
