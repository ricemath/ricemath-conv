//! Smoothing: reference values from `tools/oracle/gen_smoothing.py`, polynomial reproduction,
//! the direct 2-D and 3-D sums, uncertainties and errors. Each test follows a Given / When / Then
//! comment.
use ricemath_conv::smoothing::{
    Edge, GaussianSpec, SavgolSpec, gaussian_filter_1d, gaussian_filter_1d_u, gaussian_filter_2d,
    gaussian_filter_3d, gaussian_kernel, gaussian_kernel_len, savgol_coeffs,
    savgol_coeffs_work_len, savgol_filter, savgol_filter_u, savgol_filter_work_len,
};
use ricemath_conv::{Error, Float};

fn whole(text: &str) -> usize {
    text.parse().unwrap()
}

fn list(text: &str) -> Vec<f64> {
    if text == "-" {
        Vec::new()
    } else {
        text.split(',').map(|v| v.parse().unwrap()).collect()
    }
}

fn rows(name: &str) -> Vec<Vec<String>> {
    let text = include_str!("data/smoothing.tsv");
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|c| c[0] == name)
        .collect()
}

fn edge(name: &str) -> Edge {
    match name {
        "reflect" => Edge::Reflect,
        "nearest" => Edge::Nearest,
        "constant" => Edge::Constant,
        _ => Edge::Periodic,
    }
}

fn invalid<T: core::fmt::Debug>(r: Result<T, Error>, arg: &str) {
    match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, arg),
        other => panic!("expected InvalidInput {arg}, got {other:?}"),
    }
}

fn close(a: &[f64], b: &[f64], tol: f64, what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (i, (p, q)) in a.iter().zip(b).enumerate() {
        assert!((p - q).abs() <= tol, "{what}[{i}]: {p} vs {q}");
    }
}

fn sg(window: usize, degree: usize, deriv: usize, delta: f64) -> SavgolSpec<f64> {
    SavgolSpec {
        window,
        degree,
        deriv,
        delta,
    }
}

fn sg_run(x: &[f64], spec: &SavgolSpec<f64>, e: Edge) -> Vec<f64> {
    let mut out = vec![0.0; x.len()];
    let mut work = vec![0.0; savgol_filter_work_len(spec.window, spec.degree).unwrap()];
    assert_eq!(
        savgol_filter(x, spec, e, 0.0, &mut out, &mut work),
        Ok(x.len())
    );
    out
}

// Given exact rational least-squares weights, when savgol_coeffs runs, then it agrees within 1e-13.
#[test]
fn savgol_coefficients_equal_exact_least_squares() {
    let cases = rows("savgol_coeffs");
    assert!(cases.len() >= 8);
    for c in cases {
        let (w, p, d) = (whole(&c[2]), whole(&c[3]), whole(&c[4]));
        let delta: f64 = c[5].parse().unwrap();
        let e = list(&c[9]);
        let mut got = vec![0.0; w];
        let mut work = vec![0.0; savgol_coeffs_work_len(w, p).unwrap()];
        assert_eq!(
            savgol_coeffs(w, p, d, delta, &mut got, &mut work),
            Ok(w),
            "{}",
            c[1]
        );
        close(&got, &e, 1e-13, &c[1]);
        let mut g32 = vec![0.0_f32; w];
        savgol_coeffs(w, p, d, f32::from_f64(delta), &mut g32, &mut work).unwrap();
        let g32: Vec<f64> = g32.iter().map(|v| f64::from(*v)).collect();
        close(&g32, &e, 1e-5, &c[1]);
    }
}

// Given the weights of a smoothing fit, when they are added, then the sum is 1 (derivative: 0).
#[test]
fn savgol_weights_sum_to_one_or_zero() {
    let mut work = vec![0.0; 64];
    for (w, p, d) in [(5, 2, 0), (9, 4, 0), (11, 3, 1), (7, 2, 2), (15, 6, 0)] {
        let mut c = vec![0.0; w];
        savgol_coeffs(w, p, d, 1.0, &mut c, &mut work).unwrap();
        let s: f64 = c.iter().sum();
        let want = if d == 0 { 1.0 } else { 0.0 };
        assert!((s - want).abs() < 1e-12, "{w} {p} {d}: {s}");
    }
}

// Given exact weights and an explicit edge rule, when savgol_filter runs, then it agrees.
#[test]
fn savgol_filter_equals_the_explicit_sum_in_each_edge_mode() {
    let cases = rows("savgol_filter");
    assert_eq!(cases.len(), 12);
    for c in cases {
        let spec = sg(
            whole(&c[2]),
            whole(&c[3]),
            whole(&c[4]),
            c[5].parse().unwrap(),
        );
        let (x, e) = (list(&c[7]), list(&c[9]));
        let out = sg_run(&x, &spec, edge(&c[6]));
        close(&out, &e, 1e-12, &c[1]);
        let x32: Vec<f32> = x.iter().map(|v| f32::from_f64(*v)).collect();
        let mut o32 = vec![0.0_f32; x.len()];
        let s32 = SavgolSpec {
            window: spec.window,
            degree: spec.degree,
            deriv: spec.deriv,
            delta: f32::from_f64(spec.delta),
        };
        let mut work = vec![0.0; 64];
        savgol_filter(&x32, &s32, edge(&c[6]), 0.0, &mut o32, &mut work).unwrap();
        let o32: Vec<f64> = o32.iter().map(|v| f64::from(*v)).collect();
        close(&o32, &e, 1e-4, &c[1]);
    }
}

fn f(s: f64) -> f64 {
    0.5 + 2.0 * s - 1.5 * s * s + 0.25 * s * s * s
}

fn df(s: f64) -> f64 {
    2.0 - 3.0 * s + 0.75 * s * s
}

fn ddf(s: f64) -> f64 {
    -3.0 + 1.5 * s
}

// Given a polynomial of the fit degree, when the filter runs, then value and derivative are exact.
#[test]
fn savgol_returns_a_polynomial_and_its_derivative() {
    let delta = 0.25;
    let t = |i: usize| delta * f64::from(u32::try_from(i).unwrap());
    let x: Vec<f64> = (0..20).map(|i| f(t(i))).collect();
    let table: [fn(f64) -> f64; 3] = [f, df, ddf];
    for (d, g) in table.into_iter().enumerate() {
        let out = sg_run(&x, &sg(7, 3, d, delta), Edge::Polynomial);
        let want: Vec<f64> = (0..20).map(|i| g(t(i))).collect();
        close(&out, &want, 1e-9, "polynomial");
    }
    // Inside the signal, any edge mode gives the same exact values.
    let out = sg_run(&x, &sg(7, 3, 1, delta), Edge::Reflect);
    let want: Vec<f64> = (0..20).map(|i| df(t(i))).collect();
    close(&out[3..17], &want[3..17], 1e-9, "interior");
}

// Given a signal shorter than the window, when the polynomial edge is chosen, then x is invalid.
#[test]
fn savgol_polynomial_edge_needs_a_full_window() {
    let mut out = [0.0; 4];
    let mut work = [0.0; 64];
    let r = savgol_filter(
        &[1.0, 2.0, 3.0, 4.0],
        &sg(5, 2, 0, 1.0),
        Edge::Polynomial,
        0.0,
        &mut out,
        &mut work,
    );
    invalid(r, "x");
    let r = savgol_filter(
        &[1.0, 2.0, 3.0, 4.0],
        &sg(5, 2, 0, 1.0),
        Edge::Reflect,
        0.0,
        &mut out,
        &mut work,
    );
    assert_eq!(r, Ok(4));
}

// Given one invalid value for each limited argument, when called, then the error names it.
#[test]
fn savgol_errors_name_the_argument() {
    let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let (mut out, mut work, mut c) = ([0.0; 6], [0.0; 64], [0.0; 5]);
    let run = |spec: SavgolSpec<f64>, out: &mut [f64], work: &mut [f64]| {
        savgol_filter(&x, &spec, Edge::Reflect, 0.0, out, work)
    };
    invalid(run(sg(4, 2, 0, 1.0), &mut out, &mut work), "window");
    invalid(run(sg(0, 0, 0, 1.0), &mut out, &mut work), "window");
    invalid(run(sg(5, 5, 0, 1.0), &mut out, &mut work), "degree");
    invalid(run(sg(5, 2, 3, 1.0), &mut out, &mut work), "deriv");
    invalid(run(sg(5, 2, 0, 0.0), &mut out, &mut work), "delta");
    invalid(run(sg(5, 2, 0, f64::NAN), &mut out, &mut work), "delta");
    invalid(run(sg(5, 2, 0, 1.0), &mut out[..3], &mut work), "out");
    invalid(run(sg(5, 2, 0, 1.0), &mut out, &mut work[..10]), "work");
    invalid(
        savgol_filter(
            &[],
            &sg(5, 2, 0, 1.0),
            Edge::Reflect,
            0.0,
            &mut out,
            &mut work,
        ),
        "x",
    );
    invalid(
        savgol_coeffs(5, 2, 0, 1.0, &mut c[..4], &mut work),
        "coeffs",
    );
    invalid(savgol_coeffs(5, 2, 0, 1.0, &mut c, &mut work[..5]), "work");
    invalid(savgol_coeffs_work_len(6, 2), "window");
    invalid(savgol_filter_work_len(5, 5), "degree");
    let mut sd = [0.0; 6];
    let r = savgol_filter_u(
        &x,
        &sg(5, 2, 0, 1.0),
        Edge::Reflect,
        0.0,
        &[0.1, 0.1],
        &mut out,
        &mut sd,
        &mut work,
    );
    invalid(r, "std_dev");
    let r = savgol_filter_u(
        &x,
        &sg(5, 2, 0, 1.0),
        Edge::Reflect,
        0.0,
        &[-0.1],
        &mut out,
        &mut sd,
        &mut work,
    );
    invalid(r, "std_dev");
    let r = savgol_filter_u(
        &x,
        &sg(5, 2, 0, 1.0),
        Edge::Reflect,
        0.0,
        &[0.1],
        &mut out,
        &mut sd[..2],
        &mut work,
    );
    invalid(r, "out_std");
}

// Given a unit impulse at each sample, when the filter runs, then the uncertainty equals the root
// of the sum of the squared effective weights (a sample that an edge uses twice counts once).
#[test]
fn savgol_uncertainty_equals_the_impulse_response_sum() {
    let x: Vec<f64> = (0..11).map(|i| f64::from(i * i % 7)).collect();
    let sd: Vec<f64> = (0..11).map(|i| 0.1 + 0.05 * f64::from(i)).collect();
    for e in [
        Edge::Reflect,
        Edge::Nearest,
        Edge::Constant,
        Edge::Periodic,
        Edge::Polynomial,
    ] {
        let spec = sg(5, 2, 1, 0.5);
        let (mut out, mut s, mut work) = ([0.0; 11], [0.0; 11], [0.0; 64]);
        savgol_filter_u(&x, &spec, e, 0.0, &sd, &mut out, &mut s, &mut work).unwrap();
        assert_eq!(out.to_vec(), sg_run(&x, &spec, e));
        let mut var = [0.0; 11];
        for j in 0..11 {
            let mut unit = [0.0; 11];
            unit[j] = 1.0;
            for (v, r) in var.iter_mut().zip(sg_run(&unit, &spec, e)) {
                *v += (r * sd[j]).powi(2);
            }
        }
        let want: Vec<f64> = var.iter().map(|v| v.sqrt()).collect();
        close(&s, &want, 1e-12, "std");
    }
}

fn kernel_of(sigma: f64, order: usize, truncate: f64) -> Vec<f64> {
    let len = gaussian_kernel_len(sigma, truncate).unwrap();
    let mut k = vec![0.0; len];
    assert_eq!(gaussian_kernel(sigma, order, truncate, &mut k), Ok(len));
    k
}

// Given mpmath kernels, when gaussian_kernel runs, then it agrees within 1e-14 and orders 0 sum to 1.
#[test]
fn gaussian_kernel_equals_mpmath() {
    for c in rows("gaussian_kernel") {
        let (sigma, order, truncate): (f64, usize, f64) =
            (c[2].parse().unwrap(), whole(&c[3]), c[4].parse().unwrap());
        let k = kernel_of(sigma, order, truncate);
        close(&k, &list(&c[9]), 1e-14, &c[1]);
        if order == 0 {
            assert!((k.iter().sum::<f64>() - 1.0).abs() < 1e-15, "{}", c[1]);
        }
    }
}

fn gauss_run(x: &[f64], sigma: f64, order: usize, truncate: f64, e: Edge) -> Vec<f64> {
    let mut k = vec![0.0; gaussian_kernel_len(sigma, truncate).unwrap()];
    let mut out = vec![0.0; x.len()];
    assert_eq!(
        gaussian_filter_1d(x, sigma, order, truncate, e, 0.0, &mut k, &mut out),
        Ok(x.len())
    );
    out
}

// Given mpmath filters in each edge mode, when gaussian_filter_1d runs, then it agrees within 1e-13.
#[test]
fn gaussian_filter_1d_equals_mpmath() {
    let cases = rows("gaussian_filter_1d");
    assert_eq!(cases.len(), 12);
    for c in cases {
        let (sigma, order, truncate): (f64, usize, f64) =
            (c[2].parse().unwrap(), whole(&c[3]), c[4].parse().unwrap());
        let out = gauss_run(&list(&c[7]), sigma, order, truncate, edge(&c[6]));
        close(&out, &list(&c[9]), 1e-13, &c[1]);
    }
}

// Given exact length formulas, when the length helpers run, then they return the same numbers.
#[test]
fn length_helpers_equal_the_reference() {
    for c in rows("savgol_coeffs_work_len") {
        let got = savgol_coeffs_work_len(whole(&c[2]), whole(&c[3])).unwrap();
        assert_eq!(
            f64::from(u32::try_from(got).unwrap()),
            list(&c[9])[0],
            "{}",
            c[1]
        );
    }
    for c in rows("savgol_filter_work_len") {
        let got = savgol_filter_work_len(whole(&c[2]), whole(&c[3])).unwrap();
        assert_eq!(
            f64::from(u32::try_from(got).unwrap()),
            list(&c[9])[0],
            "{}",
            c[1]
        );
    }
    let cases = rows("gaussian_kernel_len");
    assert!(cases.len() >= 6);
    for c in cases {
        let got = gaussian_kernel_len(c[2].parse::<f64>().unwrap(), c[4].parse().unwrap()).unwrap();
        assert_eq!(
            f64::from(u32::try_from(got).unwrap()),
            list(&c[9])[0],
            "{}",
            c[1]
        );
    }
}

// Given exact effective-weight variances, when the _u filters run, then they agree within 1e-13.
#[test]
fn uncertainty_filters_equal_the_reference() {
    let cases = rows("savgol_filter_u");
    assert_eq!(cases.len(), 12);
    for c in cases {
        let spec = sg(
            whole(&c[2]),
            whole(&c[3]),
            whole(&c[4]),
            c[5].parse().unwrap(),
        );
        let (x, sd) = (list(&c[7]), list(&c[8]));
        let (mut out, mut s, mut work) = (vec![0.0; x.len()], vec![0.0; x.len()], vec![0.0; 64]);
        savgol_filter_u(
            &x,
            &spec,
            edge(&c[6]),
            0.0,
            &sd,
            &mut out,
            &mut s,
            &mut work,
        )
        .unwrap();
        close(&s, &list(&c[9]), 1e-13, &c[1]);
    }
    let cases = rows("gaussian_filter_1d_u");
    assert_eq!(cases.len(), 12);
    for c in cases {
        let (sigma, order, truncate): (f64, usize, f64) =
            (c[2].parse().unwrap(), whole(&c[3]), c[4].parse().unwrap());
        let spec = GaussianSpec {
            sigma: [sigma],
            order: [order],
            truncate,
        };
        let (x, sd) = (list(&c[7]), list(&c[8]));
        let (mut k, mut out, mut s) = (vec![0.0; 21], vec![0.0; x.len()], vec![0.0; x.len()]);
        gaussian_filter_1d_u(&x, &spec, edge(&c[6]), 0.0, &sd, &mut k, &mut out, &mut s).unwrap();
        close(&s, &list(&c[9]), 1e-13, &c[1]);
        assert_eq!(
            out,
            gauss_run(&x, sigma, order, truncate, edge(&c[6])),
            "{}",
            c[1]
        );
    }
}

// Given mpmath direct sums with the product kernel, when the 2-D and 3-D filters run, then they agree.
#[test]
fn nd_filters_equal_the_direct_sum_reference() {
    let mut seen = 0;
    for c in rows("gaussian_filter_2d")
        .into_iter()
        .chain(rows("gaussian_filter_3d"))
    {
        let parts: Vec<&str> = c[8].split('|').collect();
        let shape: Vec<usize> = parts[0].split(',').map(whole).collect();
        let (sigma, order) = (
            list(parts[1]),
            parts[2].split(',').map(whole).collect::<Vec<_>>(),
        );
        let truncate: f64 = parts[3].parse().unwrap();
        let x = list(&c[7]);
        let (mut k, mut work, mut out) = (vec![0.0; 32], vec![0.0; x.len()], vec![0.0; x.len()]);
        if shape.len() == 2 {
            let spec = GaussianSpec {
                sigma: [sigma[0], sigma[1]],
                order: [order[0], order[1]],
                truncate,
            };
            gaussian_filter_2d(
                &x,
                [shape[0], shape[1]],
                &spec,
                edge(&c[6]),
                0.0,
                &mut k,
                &mut work,
                &mut out,
            )
            .unwrap();
        } else {
            let spec = GaussianSpec {
                sigma: [sigma[0], sigma[1], sigma[2]],
                order: [order[0], order[1], order[2]],
                truncate,
            };
            let sh = [shape[0], shape[1], shape[2]];
            gaussian_filter_3d(&x, sh, &spec, edge(&c[6]), 0.0, &mut k, &mut work, &mut out)
                .unwrap();
        }
        close(&out, &list(&c[9]), 1e-13, &c[1]);
        seen += 1;
    }
    assert_eq!(seen, 6);
}

// Given a ramp inside the signal, when the first derivative filter runs, then the slope is near 1;
// a constant gives 0 for orders 1 and 2.
#[test]
fn gaussian_derivatives_of_a_ramp_and_a_constant() {
    let ramp: Vec<f64> = (0..40).map(f64::from).collect();
    let d1 = gauss_run(&ramp, 2.0, 1, 6.0, Edge::Nearest);
    assert!(d1[12..28].iter().all(|v| (v - 1.0).abs() < 1e-6), "{d1:?}");
    let ones = vec![3.0; 20];
    for order in [1, 2] {
        let d = gauss_run(&ones, 1.5, order, 4.0, Edge::Reflect);
        assert!(d.iter().all(|v| v.abs() < 1e-3), "order {order}");
    }
    let flat = gauss_run(&ones, 1.5, 0, 4.0, Edge::Periodic);
    assert!(flat.iter().all(|v| (v - 3.0).abs() < 1e-14));
}

fn spec2(s: [f64; 2], o: [usize; 2]) -> GaussianSpec<f64, 2> {
    GaussianSpec {
        sigma: s,
        order: o,
        truncate: 3.0,
    }
}

fn image(rows: usize, cols: usize) -> Vec<f64> {
    (0..rows * cols)
        .map(|i| f64::from(u32::try_from((i * 37 + 11) % 23).unwrap()) / 4.0)
        .collect()
}

fn fold(i: isize, n: usize, e: Edge) -> Option<usize> {
    let n = isize::try_from(n).unwrap();
    let v = match e {
        Edge::Constant if !(0..n).contains(&i) => return None,
        Edge::Constant => i,
        Edge::Nearest => i.clamp(0, n - 1),
        Edge::Periodic => i.rem_euclid(n),
        _ => {
            let r = i.rem_euclid(2 * n);
            if r >= n { 2 * n - 1 - r } else { r }
        }
    };
    usize::try_from(v).ok()
}

// Given the product kernel, when summed directly in 2-D, then gaussian_filter_2d equals it.
#[test]
fn gaussian_2d_equals_the_direct_2d_sum() {
    let (rows, cols) = (5, 7);
    let x = image(rows, cols);
    for (e, o) in [
        (Edge::Reflect, [0, 0]),
        (Edge::Nearest, [1, 0]),
        (Edge::Periodic, [0, 2]),
        (Edge::Constant, [2, 1]),
    ] {
        let spec = spec2([1.0, 1.5], o);
        let (k0, k1) = (kernel_of(1.0, o[0], 3.0), kernel_of(1.5, o[1], 3.0));
        let (mut ker, mut work, mut out) = (
            vec![0.0; 16],
            vec![0.0; rows * cols],
            vec![0.0; rows * cols],
        );
        let n = gaussian_filter_2d(
            &x,
            [rows, cols],
            &spec,
            e,
            0.0,
            &mut ker,
            &mut work,
            &mut out,
        )
        .unwrap();
        assert_eq!(n, rows * cols);
        let (r0, r1) = (k0.len() / 2, k1.len() / 2);
        for i in 0..rows {
            for j in 0..cols {
                let mut s = 0.0;
                for (a, ka) in k0.iter().enumerate() {
                    for (b, kb) in k1.iter().enumerate() {
                        let ii = fold(
                            isize::try_from(i + r0).unwrap() - isize::try_from(a).unwrap(),
                            rows,
                            e,
                        );
                        let jj = fold(
                            isize::try_from(j + r1).unwrap() - isize::try_from(b).unwrap(),
                            cols,
                            e,
                        );
                        if let (Some(ii), Some(jj)) = (ii, jj) {
                            s += ka * kb * x[ii * cols + jj];
                        }
                    }
                }
                assert!((out[i * cols + j] - s).abs() < 1e-12, "{e:?} ({i},{j})");
            }
        }
    }
}

// Given the product kernel, when summed directly in 3-D, then gaussian_filter_3d equals it.
#[test]
fn gaussian_3d_equals_the_direct_3d_sum() {
    let sh = [3, 4, 5];
    let x = image(sh[0] * sh[1], sh[2]);
    let spec = GaussianSpec {
        sigma: [0.8, 1.0, 1.2],
        order: [1, 0, 2],
        truncate: 3.0,
    };
    let ks: Vec<Vec<f64>> = (0..3)
        .map(|a| kernel_of(spec.sigma[a], spec.order[a], 3.0))
        .collect();
    let total = x.len();
    let (mut ker, mut work, mut out) = (vec![0.0; 16], vec![0.0; total], vec![0.0; total]);
    gaussian_filter_3d(
        &x,
        sh,
        &spec,
        Edge::Reflect,
        0.0,
        &mut ker,
        &mut work,
        &mut out,
    )
    .unwrap();
    let at = |p: usize, i: usize, j: usize, k: &[usize; 3]| {
        let r: Vec<isize> = (0..3)
            .map(|a| {
                isize::try_from([p, i, j][a] + ks[a].len() / 2).unwrap()
                    - isize::try_from(k[a]).unwrap()
            })
            .collect();
        (fold(r[0], sh[0], Edge::Reflect).unwrap() * sh[1]
            + fold(r[1], sh[1], Edge::Reflect).unwrap())
            * sh[2]
            + fold(r[2], sh[2], Edge::Reflect).unwrap()
    };
    for p in 0..sh[0] {
        for i in 0..sh[1] {
            for j in 0..sh[2] {
                let mut s = 0.0;
                for a in 0..ks[0].len() {
                    for b in 0..ks[1].len() {
                        for c in 0..ks[2].len() {
                            s += ks[0][a] * ks[1][b] * ks[2][c] * x[at(p, i, j, &[a, b, c])];
                        }
                    }
                }
                assert!(
                    (out[(p * sh[1] + i) * sh[2] + j] - s).abs() < 1e-12,
                    "({p},{i},{j})"
                );
            }
        }
    }
}

// Given independent errors, when gaussian_filter_1d_u runs, then the uncertainty equals the
// impulse response sum and the values equal the plain filter by bits.
#[test]
fn gaussian_uncertainty_equals_the_impulse_response_sum() {
    let x: Vec<f64> = (0..9).map(|i| f64::from(i * 5 % 4)).collect();
    let sd: Vec<f64> = (0..9).map(|i| 0.2 + 0.1 * f64::from(i)).collect();
    for e in [Edge::Reflect, Edge::Nearest, Edge::Constant, Edge::Periodic] {
        let spec = GaussianSpec {
            sigma: [1.0],
            order: [1],
            truncate: 2.5,
        };
        let (mut k, mut out, mut s) = (vec![0.0; 7], [0.0; 9], [0.0; 9]);
        gaussian_filter_1d_u(&x, &spec, e, 0.0, &sd, &mut k, &mut out, &mut s).unwrap();
        assert_eq!(out.to_vec(), gauss_run(&x, 1.0, 1, 2.5, e));
        let mut var = [0.0; 9];
        for j in 0..9 {
            let mut unit = [0.0; 9];
            unit[j] = 1.0;
            for (v, r) in var.iter_mut().zip(gauss_run(&unit, 1.0, 1, 2.5, e)) {
                *v += (r * sd[j]).powi(2);
            }
        }
        let want: Vec<f64> = var.iter().map(|v| v.sqrt()).collect();
        close(&s, &want, 1e-12, "std");
    }
}

// Given one invalid value for each limited argument, when called, then the error names it.
#[test]
fn gaussian_errors_name_the_argument() {
    let x = [1.0_f64; 12];
    let (mut k, mut out) = ([0.0; 9], [0.0; 12]);
    invalid(
        gaussian_filter_1d(&[], 1.0, 0, 3.0, Edge::Reflect, 0.0, &mut k, &mut out),
        "x",
    );
    invalid(
        gaussian_filter_1d(&x, 0.0, 0, 3.0, Edge::Reflect, 0.0, &mut k, &mut out),
        "sigma",
    );
    invalid(
        gaussian_filter_1d(
            &x,
            f64::INFINITY,
            0,
            3.0,
            Edge::Reflect,
            0.0,
            &mut k,
            &mut out,
        ),
        "sigma",
    );
    invalid(
        gaussian_filter_1d(&x, 1.0, 3, 3.0, Edge::Reflect, 0.0, &mut k, &mut out),
        "order",
    );
    invalid(
        gaussian_filter_1d(&x, 1.0, 0, 0.0, Edge::Reflect, 0.0, &mut k, &mut out),
        "truncate",
    );
    invalid(
        gaussian_filter_1d(&x, 1.0, 0, 3.0, Edge::Polynomial, 0.0, &mut k, &mut out),
        "edge",
    );
    invalid(
        gaussian_filter_1d(&x, 1.0, 0, 3.0, Edge::Reflect, 0.0, &mut k[..6], &mut out),
        "kernel",
    );
    invalid(
        gaussian_filter_1d(&x, 1.0, 0, 3.0, Edge::Reflect, 0.0, &mut k, &mut out[..5]),
        "out",
    );
    invalid(gaussian_kernel_len(-1.0, 3.0), "sigma");
    assert!(matches!(
        gaussian_kernel_len(1.0e9, 100.0),
        Err(Error::NoValue { .. })
    ));
}

// Given one invalid value for each limited argument of the 2-D, 3-D and `_u` filters, when called,
// then the error names it.
#[test]
fn gaussian_nd_and_u_errors_name_the_argument() {
    let x = [1.0_f64; 12];
    let (mut k, mut out, mut work) = ([0.0; 9], [0.0; 12], [0.0; 12]);
    let spec = spec2([1.0, 1.0], [0, 0]);
    invalid(
        gaussian_filter_2d(
            &x,
            [0, 12],
            &spec,
            Edge::Reflect,
            0.0,
            &mut k,
            &mut work,
            &mut out,
        ),
        "shape",
    );
    invalid(
        gaussian_filter_2d(
            &x,
            [4, 4],
            &spec,
            Edge::Reflect,
            0.0,
            &mut k,
            &mut work,
            &mut out,
        ),
        "x",
    );
    invalid(
        gaussian_filter_2d(
            &x,
            [3, 4],
            &spec,
            Edge::Reflect,
            0.0,
            &mut k,
            &mut work[..5],
            &mut out,
        ),
        "work",
    );
    invalid(
        gaussian_filter_2d(
            &x,
            [3, 4],
            &spec,
            Edge::Reflect,
            0.0,
            &mut k,
            &mut work,
            &mut out[..5],
        ),
        "out",
    );
}

// Given a kernel that is too short or a negative sigma, when the 2-D or 3-D filter runs, then the
// error names the argument.
#[test]
fn gaussian_kernel_and_sigma_errors_in_2d_and_3d() {
    let x = [1.0_f64; 12];
    let (mut k, mut out, mut work) = ([0.0; 9], [0.0; 12], [0.0; 12]);
    let spec = spec2([1.0, 1.0], [0, 0]);
    invalid(
        gaussian_filter_2d(
            &x,
            [3, 4],
            &spec,
            Edge::Reflect,
            0.0,
            &mut k[..3],
            &mut work,
            &mut out,
        ),
        "kernel",
    );
    let spec3 = GaussianSpec {
        sigma: [1.0, 1.0, -1.0],
        order: [0; 3],
        truncate: 3.0,
    };
    invalid(
        gaussian_filter_3d(
            &x,
            [2, 2, 3],
            &spec3,
            Edge::Reflect,
            0.0,
            &mut k,
            &mut work,
            &mut out,
        ),
        "sigma",
    );
}

// Given one invalid value for each limited argument of the `_u` filter, when called, then the
// error names it.
#[test]
fn gaussian_u_errors_name_the_argument() {
    let x = [1.0_f64; 12];
    let (mut k, mut out) = ([0.0; 9], [0.0; 12]);
    let mut sd = [0.0; 12];
    let spec1 = GaussianSpec {
        sigma: [1.0],
        order: [0],
        truncate: 3.0,
    };
    invalid(
        gaussian_filter_1d_u(
            &x,
            &spec1,
            Edge::Reflect,
            0.0,
            &[0.1, 0.1],
            &mut k,
            &mut out,
            &mut sd,
        ),
        "std_dev",
    );
    invalid(
        gaussian_filter_1d_u(
            &x,
            &spec1,
            Edge::Reflect,
            0.0,
            &[0.1],
            &mut k,
            &mut out,
            &mut sd[..2],
        ),
        "out_std",
    );
}

// Given f32 data, when the Gaussian filters run, then the result is within 1e-5 of the f64 result.
#[test]
fn gaussian_f32_follows_f64() {
    let x: Vec<f64> = (0..16).map(|i| f64::from(i * 7 % 5)).collect();
    let want = gauss_run(&x, 1.5, 0, 3.0, Edge::Reflect);
    let x32: Vec<f32> = x.iter().map(|v| f32::from_f64(*v)).collect();
    let (mut k, mut out) = (vec![0.0_f32; 11], vec![0.0_f32; 16]);
    gaussian_filter_1d(&x32, 1.5_f32, 0, 3.0, Edge::Reflect, 0.0, &mut k, &mut out).unwrap();
    let got: Vec<f64> = out.iter().map(|v| f64::from(*v)).collect();
    close(&got, &want, 1e-5, "f32");
}
