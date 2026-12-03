package conv

// splitScratch splits scratch into (a, b, w) of lengths n, n and n/2 and fills
// w with the twiddles of n. Errors: InvalidInputError "scratch" when it is
// shorter than 2n + n/2.
func splitScratch[T Float](scratch []Complex[T], n int) (a, b, w []Complex[T], err error) {
	if err := atLeast("scratch", len(scratch), 2*n+n/2); err != nil {
		return nil, nil, nil, err
	}
	a, b, w = scratch[:n], scratch[n:2*n], scratch[2*n:2*n+n/2]
	twiddles(w)
	return a, b, w, nil
}

// load writes src as complex values into dst and zeros after it; with
// reverseConj the values conj(src[len-1-j]) (the kernel of a correlation).
func load[T Float, S Sample[T, S]](dst []Complex[T], src []S, reverseConj bool) {
	for i := range dst {
		dst[i] = NewComplex(T(0), T(0))
	}
	for j, s := range src {
		if reverseConj {
			dst[j] = src[len(src)-1-j].Conj().ToComplex()
		} else {
			dst[j] = s.ToComplex()
		}
	}
}

func fftRun[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T], correlate bool) (uint, error) {
	start, n, err := checkLinear(len(x), len(k), mode, len(out))
	if err != nil {
		return 0, err
	}
	l, err := FftLen(uint(len(x)), uint(len(k)))
	if err != nil {
		return 0, err
	}
	a, b, w, err := splitScratch(scratch, int(l))
	if err != nil {
		return 0, err
	}
	if !allFinite(x) || !allFinite(k) {
		var zero S
		bad := zero.FromComplex(NewComplex(nan[T](), nan[T]()))
		for i := range n {
			out[i] = bad
		}
		return uint(n), nil
	}
	load[T](a, x, false)
	load[T](b, k, correlate)
	if err := fftProduct(a, b, w); err != nil {
		return 0, err
	}
	inv := fromF64[T](1.0 / indexF64(int(l)))
	var zero S
	for i := range n {
		out[i] = zero.FromComplex(a[start+i].Scale(inv))
	}
	return uint(n), nil
}

func fftProduct[T Float](a, b, w []Complex[T]) error {
	if err := fft(a, w, false); err != nil {
		return err
	}
	if err := fft(b, w, false); err != nil {
		return err
	}
	for i := range a {
		a[i] = a[i].Mul(b[i])
	}
	return fft(a, w, true)
}

// Fftconvolve is the linear convolution of x with k by one FFT of length
// L = FftLen(len(x), len(k)); it writes the outputs of mode into out[:n] and
// returns n. Zero padded a and b are transformed, multiplied, inverse
// transformed and scaled by 1/L: out[i] = a[start+i]/L. The result equals that
// of Convolve within a norm bound; units are those of x times k. A non-finite
// sample in x or k makes every output NaN. scratch holds at least
// FftScratchLen(len(x), len(k)) complex values; its contents on return are
// not specified.
// Errors: InvalidInputError, checked in this order: x or k empty; k longer
// than x with ModeValid (name "k"); out shorter than n ("out"); scratch too
// short ("scratch"). NoValueError when L does not fit in uint.
func Fftconvolve[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return fftRun(x, k, mode, out, scratch, false)
}

// Fftcorrelate is the linear correlation of x with k by one FFT:
// Fftconvolve(x, reverse(conj(k))); units, results and errors are those of
// Fftconvolve.
func Fftcorrelate[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return fftRun(x, k, mode, out, scratch, true)
}
