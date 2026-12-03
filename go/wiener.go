package conv

func checkWienerInputs[T Float, S Sample[T, S]](y, k []S) error {
	n := len(y)
	if n == 0 || n&(n-1) != 0 {
		return invalid("y", "length must be a nonzero power of two")
	}
	if len(k) == 0 || len(k) > n {
		return invalid("k", "must be nonempty and no longer than y")
	}
	return nil
}

func wienerTransforms[T Float, S Sample[T, S]](y, k []S, scratch []Complex[T]) (a, b, w []Complex[T], err error) {
	need, err := WienerScratchLen(uint(len(y)))
	if err != nil {
		return nil, nil, nil, err
	}
	if uint(len(scratch)) < need {
		return nil, nil, nil, invalid("scratch", "the slice is too short (see the length helper)")
	}
	a, b, w, err = splitScratch(scratch, len(y))
	if err != nil {
		return nil, nil, nil, err
	}
	load[T](a, y, false)
	load[T](b, k, false)
	if err = fft(a, w, false); err != nil {
		return nil, nil, nil, err
	}
	if err = fft(b, w, false); err != nil {
		return nil, nil, nil, err
	}
	return a, b, w, nil
}

func wienerOutput[T Float, S Sample[T, S]](a, w []Complex[T], out []S) (uint, error) {
	if err := fft(a, w, true); err != nil {
		return 0, err
	}
	inv := fromF64[T](1.0 / indexF64(len(a)))
	var zero S
	for i, v := range a {
		out[i] = zero.FromComplex(v.Scale(inv))
	}
	return uint(len(a)), nil
}

// WienerDeconvolve estimates x from circular y = x*k by
// IDFT(Y conj(K) / (|K|² + 1/snr)) / n, n = len(y). The dimensionless snr
// is positive; output has y/k units. Real samples discard the imaginary part.
// Writes out[:n], returns n and preserves the tail; samples are not checked
// for finiteness. scratch needs WienerScratchLen(n) complex values.
// Errors: InvalidInputError checked before writes in order: nonzero power-of-two
// y length ("y"); nonempty k no longer than y ("k"); finite positive snr
// ("snr"); short out ("out"); short scratch ("scratch"). NoValueError reports
// scratch length overflow. Scratch contents on success are unspecified.
func WienerDeconvolve[T Float, S Sample[T, S]](y, k []S, snr T, out []S, scratch []Complex[T]) (uint, error) {
	if err := checkWienerInputs[T](y, k); err != nil {
		return 0, err
	}
	if !isFinite(snr) || snr <= T(0) {
		return 0, invalid("snr", "must be finite and greater than zero")
	}
	if err := atLeast("out", len(out), len(y)); err != nil {
		return 0, err
	}
	a, b, w, err := wienerTransforms(y, k, scratch)
	if err != nil {
		return 0, err
	}
	lambda := T(1) / snr
	for i, q := range b {
		d := T(q.Re*q.Re) + T(q.Im*q.Im) + lambda
		a[i] = a[i].Mul(NewComplex(q.Re/d, -q.Im/d))
	}
	return wienerOutput(a, w, out)
}

// WienerDeconvolveNsr computes IDFT(Y conj(K) / (|K|² + nsr[f])) / n,
// with positive dimensionless noise-to-signal ratios in ascending DFT order.
// Output has y/k units; real samples discard the imaginary part. It returns n,
// writes out[:n] and preserves the tail. Non-finite samples are unchecked.
// Errors: InvalidInputError checked before writes in order: nonzero power-of-two
// y length; nonempty k no longer than y; nsr length n and finite positive entries;
// short out; short scratch (WienerScratchLen(n)), naming y, k, nsr, out, scratch.
// NoValueError reports scratch length overflow; scratch contents are unspecified.
func WienerDeconvolveNsr[T Float, S Sample[T, S]](y, k []S, nsr []T, out []S, scratch []Complex[T]) (uint, error) {
	if err := checkWienerInputs[T](y, k); err != nil {
		return 0, err
	}
	if len(nsr) != len(y) || !positiveFinite(nsr) {
		return 0, invalid("nsr", "requires n finite positive values")
	}
	if err := atLeast("out", len(out), len(y)); err != nil {
		return 0, err
	}
	a, b, w, err := wienerTransforms(y, k, scratch)
	if err != nil {
		return 0, err
	}
	for i, q := range b {
		d := T(q.Re*q.Re) + T(q.Im*q.Im) + nsr[i]
		a[i] = a[i].Mul(NewComplex(q.Re/d, -q.Im/d))
	}
	return wienerOutput(a, w, out)
}

func positiveFinite[T Float](v []T) bool {
	for _, x := range v {
		if !isFinite(x) || x <= T(0) {
			return false
		}
	}
	return true
}

// TikhonovGcv returns n ||(I-A)y||² / trace(I-A)² for circular Tikhonov
// smoothing, A = C(C* C + lambda I)^-1 C*. In ascending DFT order it sums
// num += |Y|² r r and tr += r, r = lambda/(|K|²+lambda), returning num/(tr tr).
// The score has squared y units; lambda has squared kernel units. Samples and
// arithmetic overflow are unchecked; scratch contents on success are unspecified.
// Errors: InvalidInputError checked before writes in order: nonzero power-of-two
// y length; nonempty k no longer than y; finite positive lambda; scratch shorter
// than WienerScratchLen(n), naming y, k, lambda, scratch. NoValueError reports
// scratch length overflow.
func TikhonovGcv[T Float, S Sample[T, S]](y, k []S, lambda T, scratch []Complex[T]) (T, error) {
	if err := checkWienerInputs[T](y, k); err != nil {
		return T(0), err
	}
	if !isFinite(lambda) || lambda <= T(0) {
		return T(0), invalid("lambda", "must be finite and greater than zero")
	}
	a, b, _, err := wienerTransforms(y, k, scratch)
	if err != nil {
		return T(0), err
	}
	var num, tr T
	for i, q := range b {
		d := T(q.Re*q.Re) + T(q.Im*q.Im) + lambda
		r := lambda / d
		p := a[i]
		num = num + T(T(T(T(p.Re*p.Re)+T(p.Im*p.Im))*r)*r)
		tr = tr + r
	}
	return num / T(tr*tr), nil
}

func nonnegativeReal[T Float](v []Real[T]) bool {
	for _, x := range v {
		if !isFinite(x.Value) || x.Value < T(0) {
			return false
		}
	}
	return true
}

func checkRichardson[T Float](y, k []Real[T], iterations uint, no, ns int) error {
	if err := notEmpty("y", len(y)); err != nil {
		return err
	}
	if !nonnegativeReal(y) {
		return invalid("y", "samples must be finite and not negative")
	}
	if len(k) == 0 || len(k) > len(y) || !nonnegativeReal(k) {
		return invalid("k", "must be nonempty, no longer than y, finite, not negative")
	}
	var sum T
	for _, x := range k {
		sum = sum + x.Value
	}
	if sum <= T(0) {
		return invalid("k", "sum must be greater than zero")
	}
	if iterations == 0 {
		return invalid("iterations", "must be at least 1")
	}
	if err := atLeast("out", no, len(y)); err != nil {
		return err
	}
	n := uint(len(y))
	if n > ^uint(0)/2 {
		return tooLarge()
	}
	if uint(ns) < 2*n {
		return invalid("scratch", "the slice is too short (see the length helper)")
	}
	return nil
}

// RichardsonLucy deconvolves a real circular model using direct sums. Starting
// at u = y, each iteration sets c = y/(k ⊛ u), zero for nonpositive denominators,
// then u[i] *= (k ⋆ c)[i]. A normalized dimensionless kernel gives y units.
// It returns n = len(y), writes out[:n] and preserves the tail; scratch contains
// two n-sample halves with unspecified contents on success. No allocation.
// Errors: InvalidInputError checked before writes in order: empty, non-finite
// or negative y; empty, longer-than-y, non-finite, negative or zero-sum k;
// zero iterations; short out; scratch shorter than 2n, naming y, k, iterations,
// out, scratch. NoValueError reports overflow of 2n.
func RichardsonLucy[T Float](y, k []Real[T], iterations uint, out, scratch []Real[T]) (uint, error) {
	if err := checkRichardson(y, k, iterations, len(out), len(scratch)); err != nil {
		return 0, err
	}
	n := len(y)
	c, s, u := scratch[:n], scratch[n:2*n], out[:n]
	copy(u, y)
	for range iterations {
		if _, err := CircularConvolve[T](u, k, c); err != nil {
			return 0, err
		}
		for i, v := range c {
			c[i].Value = T(0)
			if v.Value > T(0) {
				c[i].Value = y[i].Value / v.Value
			}
		}
		if _, err := CircularCorrelate[T](c, k, s); err != nil {
			return 0, err
		}
		for i := range u {
			u[i].Value = u[i].Value * s[i].Value
		}
	}
	return uint(n), nil
}
