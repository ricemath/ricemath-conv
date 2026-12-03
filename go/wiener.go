package conv

func wienerPrepare[T Float, S Sample[T, S]](y, k []S, name string, valid bool, no int, scratch []Complex[T]) (a, b, w []Complex[T], err error) {
	n := len(y)
	switch {
	case n == 0 || n&(n-1) != 0:
		err = invalid("y", "length must be a nonzero power of two")
	case len(k) == 0 || len(k) > n:
		err = invalid("k", "must be nonempty and no longer than y")
	case !valid:
		reason := "must be finite and greater than zero"
		if name == "nsr" {
			reason = "requires n finite positive values"
		}
		err = invalid(name, reason)
	case no >= 0 && no < n:
		err = atLeast("out", no, n)
	}
	if err != nil {
		return
	}
	need, e := WienerScratchLen(uint(n))
	if e != nil {
		return nil, nil, nil, e
	}
	if uint(len(scratch)) < need {
		return nil, nil, nil, invalid("scratch", "the slice is too short (see the length helper)")
	}
	a, b, w, err = splitScratch(scratch, n)
	if err != nil {
		return
	}
	load[T](a, y, false)
	load[T](b, k, false)
	if err = fft(a, w, false); err == nil {
		err = fft(b, w, false)
	}
	return
}

func wienerFilter[T Float, S Sample[T, S]](a, b, w []Complex[T], regularizer func(int) T, out []S, err error) (uint, error) {
	if err != nil {
		return 0, err
	}
	for i, q := range b {
		d := T(q.Re*q.Re) + T(q.Im*q.Im) + regularizer(i)
		a[i] = a[i].Mul(NewComplex(q.Re/d, -q.Im/d))
	}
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

// WienerDeconvolve writes IDFT(Y conj(K)/(|K|²+1/snr))/n with y/k units.
// Dimensionless snr must be finite and positive. Returns n, preserves the tail.
// InvalidInputError checks power-of-two nonempty y, nonempty k no longer than y,
// snr, short out, short scratch, in order. NoValueError: scratch length overflow.
// Scratch needs WienerScratchLen(n); samples and arithmetic overflow are unchecked.
func WienerDeconvolve[T Float, S Sample[T, S]](y, k []S, snr T, out []S, scratch []Complex[T]) (uint, error) {
	a, b, w, err := wienerPrepare(y, k, "snr", isFinite(snr) && snr > 0, len(out), scratch)
	return wienerFilter(a, b, w, func(int) T { return T(1) / snr }, out, err)
}

// WienerDeconvolveNsr replaces 1/snr in WienerDeconvolve by dimensionless nsr[f]
// in ascending DFT order; output has y/k units. The same ordered errors apply,
// with nsr requiring n finite positive entries. Output tail is preserved.
func WienerDeconvolveNsr[T Float, S Sample[T, S]](y, k []S, nsr []T, out []S, scratch []Complex[T]) (uint, error) {
	valid := len(nsr) == len(y)
	for _, v := range nsr {
		valid = valid && isFinite(v) && v > 0
	}
	a, b, w, err := wienerPrepare(y, k, "nsr", valid, len(out), scratch)
	return wienerFilter(a, b, w, func(i int) T { return nsr[i] }, out, err)
}

// TikhonovGcv returns num/(tr*tr), summing num += |Y|²*r*r, tr += r,
// r=lambda/(|K|²+lambda), in DFT order. Score units are y²; lambda units are k².
// InvalidInputError checks y, k, finite positive lambda, short scratch, in order,
// as in WienerDeconvolve. NoValueError reports scratch length overflow.
func TikhonovGcv[T Float, S Sample[T, S]](y, k []S, lambda T, scratch []Complex[T]) (T, error) {
	a, b, _, err := wienerPrepare(y, k, "lambda", isFinite(lambda) && lambda > 0, -1, scratch)
	if err != nil {
		return 0, err
	}
	var num, tr T
	for i, q := range b {
		d := T(q.Re*q.Re) + T(q.Im*q.Im) + lambda
		r, p := lambda/d, a[i]
		energy := T(p.Re*p.Re) + T(p.Im*p.Im)
		num += T(T(energy*r) * r)
		tr += r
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
		sum += x.Value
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

// RichardsonLucy starts u=y, iterates c=y/(k⊛u) (zero for nonpositive divisors),
// then u *= k⋆c. A normalized dimensionless k gives y units. Writes n=len(y)
// outputs, preserving the tail, using 2n real scratch samples without allocation.
// InvalidInputError checks y empty/nonfinite/negative, k empty/long/nonfinite/
// negative/zero-sum, iterations zero, short out, short scratch, in that order.
// NoValueError reports 2n overflow. All checks precede writes.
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
			u[i].Value *= s[i].Value
		}
	}
	return uint(n), nil
}
