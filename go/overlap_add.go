package conv

func oaRun[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T], correlate bool) (uint, error) {
	start, n, err := checkLinear(len(x), len(k), mode, len(out))
	if err != nil {
		return 0, err
	}
	block, err := OaBlockLen(uint(len(x)), uint(len(k)))
	if err != nil {
		return 0, err
	}
	a, b, w, err := splitScratch(scratch, int(block))
	if err != nil {
		return 0, err
	}
	var zero S
	if !allFinite(x) || !allFinite(k) {
		bad := zero.FromComplex(NewComplex(nan[T](), nan[T]()))
		for i := range n {
			out[i] = bad
		}
		return uint(n), nil
	}
	load[T](b, k, correlate)
	if err = fft(b, w, false); err != nil {
		return 0, err
	}
	for i := range n {
		out[i] = zero
	}
	p := int(block) - len(k) + 1
	inv := fromF64[T](1.0 / indexF64(int(block)))
	for s := 0; s < len(x); s += p {
		chunk := x[s:min(s+p, len(x))]
		load[T](a, chunk, false)
		if err = fft(a, w, false); err != nil {
			return 0, err
		}
		for i := range a {
			a[i] = a[i].Mul(b[i])
		}
		if err = fft(a, w, true); err != nil {
			return 0, err
		}
		for i, v := range a[:len(chunk)+len(k)-1] {
			t := s + i
			if t >= start && t-start < n {
				out[t-start] = addSample5[T](out[t-start], zero.FromComplex(v.Scale(inv)))
			}
		}
	}
	return uint(n), nil
}

func addSample5[T Float, S Sample[T, S]](a, b S) S {
	return a.FromComplex(a.ToComplex().Add(b.ToComplex()))
}

// Oaconvolve computes sum_j k[j]*x[t-j] by overlap-add with N=OaBlockLen
// and N-len(k)+1 input samples per block. It writes the mode window, returns
// its length in samples and preserves the tail. Units are x times k.
// Nonfinite input makes every output NaN. Errors, in order: InvalidInputError
// for empty x, empty k, longer k in valid mode, short out, short scratch;
// NoValueError for unavailable lengths. Scratch needs OaScratchLen values.
func Oaconvolve[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return oaRun(x, k, mode, out, scratch, false)
}

// Oacorrelate computes Oaconvolve(x,reverse(conj(k))) bit for bit, in x times
// k units. It returns the mode length in samples. Buffer requirements,
// nonfinite handling and ordered errors are those of Oaconvolve.
func Oacorrelate[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return oaRun(x, k, mode, out, scratch, true)
}
