package conv

// checkLinear returns (start, n) of the outputs of mode, checking in this
// order: x and k not empty; k not longer than x for ModeValid (name "k"); the
// full length fits in uint (NoValueError); out holds n samples (name "out").
func checkLinear(nx, nk int, mode Mode, nout int) (start, n int, err error) {
	if xErr := notEmpty("x", nx); xErr != nil {
		return 0, 0, xErr
	}
	if kErr := notEmpty("k", nk); kErr != nil {
		return 0, 0, kErr
	}
	if mode == ModeValid && nk > nx {
		return 0, 0, invalid("k", "mode valid needs k.len() <= x.len()")
	}
	s, l, err := window(uint(nx), uint(nk), mode)
	if err != nil {
		return 0, 0, err
	}
	if outErr := atLeast("out", nout, int(l)); outErr != nil {
		return 0, 0, outErr
	}
	return int(s), int(l), nil
}

// directSum is the direct sum of full output t; correlate uses the kernel
// conj(k[nk-1-j]). Terms j run from max(0, t-nx+1) to min(t, nk-1), ascending.
func directSum[T Float, S Sample[T, S]](x, k []S, t int, correlate bool) S {
	nx, nk := len(x), len(k)
	jlo := max(t-(nx-1), 0)
	jhi := min(t, nk-1)
	acc := NewComplex(T(0), T(0))
	for j := jlo; j <= jhi; j++ {
		kj := k[j]
		if correlate {
			kj = k[nk-1-j]
		}
		acc = acc.Add(term[T](kj, x[t-j], correlate))
	}
	var zero S
	return zero.FromComplex(acc)
}

func directRun[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, correlate bool) (uint, error) {
	start, n, err := checkLinear(len(x), len(k), mode, len(out))
	if err != nil {
		return 0, err
	}
	if !allFinite(x) || !allFinite(k) {
		for i := range n {
			out[i] = directSum[T](x, k, start+i, correlate)
		}
		return uint(n), nil
	}
	headLen := min(max(len(k)-1-start, 0), n)
	for i := range headLen {
		out[i] = directSum[T](x, k, start+i, correlate)
	}
	middleStart := start + headLen
	middleLen := min(max(len(x)-middleStart, 0), n-headLen)
	fullBlocks := middleLen / 16
	for block := range fullBlocks {
		t := middleStart + block*16
		var sums [16]S
		if correlate {
			for j := range k {
				a := k[len(k)-1-j].Conj()
				for lane := range sums {
					sums[lane] = sums[lane].FromComplex(sums[lane].ToComplex().Add(a.ToComplex().Mul(x[t+lane-j].ToComplex())))
				}
			}
		} else {
			for j, a := range k {
				for lane := range sums {
					sums[lane] = sums[lane].FromComplex(sums[lane].ToComplex().Add(a.ToComplex().Mul(x[t+lane-j].ToComplex())))
				}
			}
		}
		copy(out[headLen+block*16:headLen+(block+1)*16], sums[:])
	}
	covered := fullBlocks * 16
	for i := covered; i < middleLen; i++ {
		out[headLen+i] = directSum[T](x, k, middleStart+i, correlate)
	}
	for i := headLen + middleLen; i < n; i++ {
		out[i] = directSum[T](x, k, start+i, correlate)
	}
	return uint(n), nil
}

// Convolve is the linear convolution of the signal x with the kernel k by
// direct sums; it writes the outputs of mode into out[:n] and returns n
// (OutputLen). out[i] is full output start+i, with start 0 (ModeFull),
// (len(k)-1)/2 (ModeSame) or len(k)-1 (ModeValid); full output t is
// sum_j k[j] x[t-j] over j = max(0, t-nx+1)..min(t, nk-1), summed in
// increasing j from 0; units are those of x times k.
// Errors: InvalidInputError, checked in this order: x or k empty; k longer
// than x with ModeValid (name "k"); out shorter than n (name "out").
// NoValueError when len(x)+len(k)-1 does not fit in uint.
func Convolve[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S) (uint, error) {
	return directRun[T](x, k, mode, out, false)
}

// Correlate is the linear correlation of x with k by direct sums, equal to
// Convolve(x, reverse(conj(k))). Full output t is
// sum_j conj(k[nk-1-j]) x[t-j]; in ModeFull, output nk-1+s is
// sum_m conj(k[m]) x[m+s] (lag s); units are those of x times k.
// Errors: those of Convolve.
func Correlate[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S) (uint, error) {
	return directRun[T](x, k, mode, out, true)
}
