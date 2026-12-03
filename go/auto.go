package conv

func isComplex5[T Float, S Sample[T, S]]() bool {
	var zero S
	_, ok := any(zero).(Complex[T])
	return ok
}

func autoRun[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T], corr bool) (uint, error) {
	if _, _, e := checkLinear(len(x), len(k), mode, len(out)); e != nil {
		return 0, e
	}
	need, e := FftScratchLen(uint(len(x)), uint(len(k)))
	if e != nil {
		return 0, e
	}
	if uint(len(scratch)) < need {
		return 0, invalid("scratch", "slice is too short")
	}
	m, e := ChooseMethod(uint(len(x)), uint(len(k)), isComplex5[T, S](), allFinite(x) && allFinite(k))
	if e != nil {
		return 0, e
	}
	return dispatchRun5(x, k, mode, out, scratch, m, corr)
}

func dispatchRun5[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T], m Method, corr bool) (uint, error) {
	switch m {
	case MethodDirect:
		return directRun[T](x, k, mode, out, corr)
	case MethodFft:
		return fftRun(x, k, mode, out, scratch, corr)
	case MethodOverlapAdd:
		return oaRun(x, k, mode, out, scratch, corr)
	}
	return 0, invalid("method", "unknown method")
}

// ConvolveAuto computes sum_j k[j]*x[t-j] using ChooseMethod and returns the
// mode window length in samples. Units are x times k. Nonfinite input uses
// direct sums. Scratch always needs FftScratchLen values. Errors, before
// writes: InvalidInputError for empty x, empty k, longer k in valid mode,
// short out, short scratch, in that order; NoValueError for length overflow.
func ConvolveAuto[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return autoRun(x, k, mode, out, scratch, false)
}

// CorrelateAuto computes ConvolveAuto(x,reverse(conj(k))) with the chosen
// method's exact bits. Units, sample count and ordered errors are those of
// ConvolveAuto, including the full FFT scratch requirement.
func CorrelateAuto[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return autoRun(x, k, mode, out, scratch, true)
}

func checkBatch5(nx int, lens []int, nk int, mode Mode, out, scratch int) (int, error) {
	if e := notEmpty("x", nx); e != nil {
		return 0, e
	}
	if e := notEmpty("lens", len(lens)); e != nil {
		return 0, e
	}
	sum, maxLen := 0, 1
	for _, n := range lens {
		if n <= 0 {
			return 0, invalid("lens", "must not be 0")
		}
		if n > int(^uint(0)>>1)-sum {
			return 0, invalid("lens", "sum overflows int")
		}
		sum += n
		maxLen = max(maxLen, n)
	}
	if sum != nx {
		return 0, invalid("lens", "sum must equal x.len()")
	}
	if e := notEmpty("k", nk); e != nil {
		return 0, e
	}
	for _, n := range lens {
		if mode == ModeValid && n < nk {
			return 0, invalid("k", "mode valid needs k no longer than every signal")
		}
	}
	total := uint(0)
	for _, n := range lens {
		m, e := OutputLen(uint(n), uint(nk), mode)
		if e != nil {
			return 0, e
		}
		v, carry := addLength5(total, m)
		if carry {
			return 0, tooLarge()
		}
		total = v
	}
	if uint(out) < total {
		return 0, invalid("out", "slice is too short")
	}
	need, e := FftScratchLen(uint(maxLen), uint(nk))
	if e != nil {
		return 0, e
	}
	if uint(scratch) < need {
		return 0, invalid("scratch", "slice is too short")
	}
	return int(total), nil
}

func addLength5(a, b uint) (uint, bool) { v := a + b; return v, v < a }

func batchRun5[T Float, S Sample[T, S]](x []S, lens []int, k []S, mode Mode, out []S, scratch []Complex[T], corr bool) (uint, error) {
	total, e := checkBatch5(len(x), lens, len(k), mode, len(out), len(scratch))
	if e != nil {
		return 0, e
	}
	for _, n := range lens {
		m, e := OutputLen(uint(n), uint(len(k)), mode)
		if e != nil {
			return 0, e
		}
		if _, e = autoRun(x[:n], k, mode, out[:m], scratch, corr); e != nil {
			return 0, e
		}
		x = x[n:]
		out = out[m:]
	}
	return uint(total), nil
}

// ConvolveBatch concatenates ConvolveAuto windows of x partitioned by lens,
// preserving the output tail. Returns total samples, in x times k units.
// Scratch needs FftScratchLen(max(lens),len(k)). Errors before writes:
// InvalidInputError for x, lens (nonempty, positive, checked sum equal to
// len(x)), k (nonempty, no longer than any valid-mode signal), out, scratch,
// in that order; NoValueError for output or scratch length overflow.
func ConvolveBatch[T Float, S Sample[T, S]](x []S, lens []int, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return batchRun5(x, lens, k, mode, out, scratch, false)
}

// CorrelateBatch concatenates CorrelateAuto windows of x partitioned by lens.
// Its units, returned sample count, buffers and errors follow ConvolveBatch.
func CorrelateBatch[T Float, S Sample[T, S]](x []S, lens []int, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return batchRun5(x, lens, k, mode, out, scratch, true)
}

func checkAxis5(nx int, shape [2]int, axis, nk int, mode Mode, out, scratch, lane int) (int, int, error) {
	if e := notEmpty("x", nx); e != nil {
		return 0, 0, e
	}
	rows, cols := shape[0], shape[1]
	if rows <= 0 || cols <= 0 || rows > nx/cols || rows*cols != nx {
		return 0, 0, invalid("shape", "dimensions must multiply to x.len()")
	}
	if axis < 0 || axis > 1 {
		return 0, 0, invalid("axis", "must be 0 or 1")
	}
	n, other := shape[axis], shape[1-axis]
	if e := notEmpty("k", nk); e != nil {
		return 0, 0, e
	}
	if mode == ModeValid && nk > n {
		return 0, 0, invalid("k", "mode valid needs k no longer than the axis")
	}
	m, e := OutputLen(uint(n), uint(nk), mode)
	if e != nil {
		return 0, 0, e
	}
	if m > ^uint(0)/uint(other) {
		return 0, 0, tooLarge()
	}
	total := m * uint(other)
	if uint(out) < total {
		return 0, 0, invalid("out", "slice is too short")
	}
	need, e := FftScratchLen(uint(n), uint(nk))
	if e != nil {
		return 0, 0, e
	}
	if uint(scratch) < need {
		return 0, 0, invalid("scratch", "slice is too short")
	}
	if axis == 0 {
		want, overflow := addLength5(uint(n), m)
		if overflow {
			return 0, 0, tooLarge()
		}
		if uint(lane) < want {
			return 0, 0, invalid("lane", "slice is too short")
		}
	}
	return int(m), int(total), nil
}

func axisRun5[T Float, S Sample[T, S]](x []S, shape [2]int, axis int, k []S, mode Mode, out []S, scratch []Complex[T], lane []S, corr bool) (uint, error) {
	m, total, e := checkAxis5(len(x), shape, axis, len(k), mode, len(out), len(scratch), len(lane))
	if e != nil {
		return 0, e
	}
	n, other := shape[axis], shape[1-axis]
	for j := 0; j < other; j++ {
		if axis == 0 {
			input, output := lane[:n], lane[n:n+m]
			for i := range input {
				input[i] = x[i*other+j]
			}
			if _, e = autoRun(input, k, mode, output, scratch, corr); e != nil {
				return 0, e
			}
			for i, v := range output {
				out[i*other+j] = v
			}
		} else {
			if _, e = autoRun(x[j*n:(j+1)*n], k, mode, out[j*m:(j+1)*m], scratch, corr); e != nil {
				return 0, e
			}
		}
	}
	return uint(total), nil
}

// ConvolveAxis applies ConvolveAuto to row-major shape lanes. Output shape
// is [m,cols] for axis 0 or [rows,m] for axis 1, m=OutputLen(shape[axis],nk).
// Returns total samples in x times k units and preserves the tail. Scratch
// needs FftScratchLen(shape[axis],nk), and axis 0 needs lane length rows+m.
// Errors before writes: InvalidInputError for x, shape (positive, product
// len(x)), axis (0 or 1), k, out, scratch, lane, in order; NoValueError for
// buffer length overflow. k obeys ConvolveAuto's valid-mode rule.
func ConvolveAxis[T Float, S Sample[T, S]](x []S, shape [2]int, axis int, k []S, mode Mode, out []S, scratch []Complex[T], lane []S) (uint, error) {
	return axisRun5(x, shape, axis, k, mode, out, scratch, lane, false)
}

// CorrelateAxis applies CorrelateAuto to each lane with ConvolveAxis's layout,
// units, returned sample count, buffer rules and ordered errors.
func CorrelateAxis[T Float, S Sample[T, S]](x []S, shape [2]int, axis int, k []S, mode Mode, out []S, scratch []Complex[T], lane []S) (uint, error) {
	return axisRun5(x, shape, axis, k, mode, out, scratch, lane, true)
}
