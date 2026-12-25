package conv

func filterVariance[T Float](k, sd []Real[T], n int, lambda func(int) T, outStd, work []Real[T], scratch []Complex[T]) (uint, error) {
	if err := checkSd("std_dev", sd, n); err != nil {
		return 0, err
	}
	if err := atLeast("out_std", len(outStd), n); err != nil {
		return 0, err
	}
	if err := atLeast("work", len(work), 2*n); err != nil {
		return 0, err
	}
	a, b, w, err := splitScratch(scratch, n)
	if err != nil {
		return 0, err
	}
	load[T](b, k, false)
	if err := fft(b, w, false); err != nil {
		return 0, err
	}
	for i, q := range b {
		d := T(q.Re*q.Re) + T(q.Im*q.Im) + lambda(i)
		a[i] = NewComplex(q.Re/d, -q.Im/d)
	}
	if err := fft(a, w, true); err != nil {
		return 0, err
	}
	inv := fromF64[T](1 / indexF64(n))
	s2, h2 := work[:n], work[n:2*n]
	for i, q := range a {
		s, h := sdAt(sd, i), T(q.Re*inv)
		s2[i].Value = T(s * s)
		h2[i].Value = T(h * h)
	}
	if _, err := CircularConvolve[T](s2, h2, outStd); err != nil {
		return 0, err
	}
	for i := range n {
		outStd[i].Value = clampSqrt(outStd[i].Value)
	}
	return uint(n), nil
}

func clampSqrt[T Float](v T) T {
	if v > 0 {
		return sqrt(v)
	}
	return 0
}

// WienerDeconvolveU adds uncertainty of y to WienerDeconvolve, preserving its
// value bits. The kernel and snr are fixed. Variance is the circular convolution
// of std_dev² with squared impulse response IDFT(conj(K)/(|K|²+1/snr))/n.
// stdDev holds one finite nonnegative value or len(y) values. outStd needs len(y),
// work needs 2*len(y), and scratch needs WienerScratchLen. Errors: ordinary
// function errors, then std_dev, out_std, work. Output tails are preserved.
func WienerDeconvolveU[T Float](y, k []Real[T], snr T, stdDev, out, outStd, work []Real[T], scratch []Complex[T]) (uint, error) {
	n, err := WienerDeconvolve(y, k, snr, out, scratch)
	if err != nil {
		return 0, err
	}
	lambda := T(1) / snr
	return filterVariance(k, stdDev, int(n), func(int) T { return lambda }, outStd, work, scratch)
}

// WienerDeconvolveNsrU is WienerDeconvolveU with fixed per-bin noise-to-signal
// ratios. It preserves WienerDeconvolveNsr value bits. Workspace, uncertainty
// input rules and error order are those of WienerDeconvolveU after NSR validation.
func WienerDeconvolveNsrU[T Float](y, k []Real[T], nsr []T, stdDev, out, outStd, work []Real[T], scratch []Complex[T]) (uint, error) {
	n, err := WienerDeconvolveNsr(y, k, nsr, out, scratch)
	if err != nil {
		return 0, err
	}
	return filterVariance(k, stdDev, int(n), func(i int) T { return nsr[i] }, outStd, work, scratch)
}

// TikhonovGcvU returns the GCV score and its first-derivative standard uncertainty.
// For independent errors of y, gradient=2*n*M*y/tr², where M has DFT symbol r²
// and r=lambda/(|K|²+lambda); variance=sum_i (gradient_i*stdDev_i)². This local
// approximation excludes higher-order noise terms; k and lambda are fixed.
// Score bits match TikhonovGcv. stdDev is scalar or per sample, finite and
// nonnegative. work needs 2*len(y), scratch WienerScratchLen. Errors: TikhonovGcv,
// std_dev, work. Score and uncertainty have units y².
func TikhonovGcvU[T Float](y, k []Real[T], lambda T, stdDev, work []Real[T], scratch []Complex[T]) (score, std T, err error) {
	score, err = TikhonovGcv(y, k, lambda, scratch)
	if err != nil {
		return 0, 0, err
	}
	n := len(y)
	if err := checkSd("std_dev", stdDev, n); err != nil {
		return 0, 0, err
	}
	if err := atLeast("work", len(work), 2*n); err != nil {
		return 0, 0, err
	}
	a, b, w, err := splitScratch(scratch, n)
	if err != nil {
		return 0, 0, err
	}
	load[T](b, k, false)
	if err := fft(b, w, false); err != nil {
		return 0, 0, err
	}
	var tr T
	for i, q := range b {
		d := T(q.Re*q.Re) + T(q.Im*q.Im) + lambda
		r := lambda / d
		tr += r
		a[i] = NewComplex(T(r*r), T(0))
	}
	if err := fft(a, w, true); err != nil {
		return 0, 0, err
	}
	inv := fromF64[T](1 / indexF64(n))
	m, g := work[:n], work[n:2*n]
	for i, q := range a {
		m[i].Value = T(q.Re * inv)
	}
	if _, err = CircularConvolve[T](y, m, g); err != nil {
		return 0, 0, err
	}
	var variance T
	for i, v := range g {
		d := T(T(fromF64[T](2*indexF64(n))*v.Value)*sdAt(stdDev, i)) / T(tr*tr)
		variance += T(d * d)
	}
	return score, clampSqrt(variance), nil
}
