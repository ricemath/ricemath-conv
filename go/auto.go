package conv

func isComplex5[T Float, S Sample[T, S]]() bool {
	var zero S
	_, ok := any(zero).(Complex[T])
	return ok
}

func buffers5(n, nk, total uint, out, scratch int) error {
	if uint(out) < total {
		return invalid("out", "slice is too short")
	}
	need, e := FftScratchLen(n, nk)
	if e != nil {
		return e
	}
	if uint(scratch) < need {
		return invalid("scratch", "slice is too short")
	}
	return nil
}

func autoRun[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T], corr bool) (uint, error) {
	if _, _, e := checkLinear(len(x), len(k), mode, len(out)); e != nil {
		return 0, e
	}
	if err := buffers5(uint(len(x)), uint(len(k)), 0, len(out), len(scratch)); err != nil {
		return 0, err
	}
	m, e := ChooseMethod(uint(len(x)), uint(len(k)), isComplex5[T, S](), allFinite(x) && allFinite(k))
	if e != nil {
		return 0, e
	}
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

// ConvolveAuto computes sum_j k[j]*x[t-j] via ChooseMethod in x times k units,
// returning OutputLen samples; nonfinite uses direct sums. Scratch: FftScratchLen.
// Errors in order: InvalidInputError for x, k, valid-mode k, out, scratch; NoValueError on overflow.
func ConvolveAuto[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return autoRun(x, k, mode, out, scratch, false)
}

// CorrelateAuto computes ConvolveAuto(x,reverse(conj(k))); units and errors follow ConvolveAuto.
func CorrelateAuto[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return autoRun(x, k, mode, out, scratch, true)
}

func checkBatch5(nx int, lens []int, nk int, mode Mode, out, scratch int) (uint, error) {
	if e := notEmpty("x", nx); e != nil {
		return 0, e
	}
	sum, maxLen, minLen := 0, 1, nx
	for _, n := range lens {
		if n <= 0 || n > int(^uint(0)>>1)-sum {
			return 0, invalid("lens", "length must be positive and sum must fit in int")
		}
		sum, maxLen, minLen = sum+n, max(maxLen, n), min(minLen, n)
	}
	if sum != nx {
		return 0, invalid("lens", "sum must equal x.len()")
	}
	if e := notEmpty("k", nk); e != nil {
		return 0, e
	}
	if mode == ModeValid && minLen < nk {
		return 0, invalid("k", "mode valid needs k no longer than every signal")
	}
	total := uint(nx)
	switch mode {
	case ModeFull:
		extra := satMul5(uint(len(lens)), uint(nk-1))
		if extra > ^uint(0)-total {
			return 0, tooLarge()
		}
		total += extra
	case ModeValid:
		total -= uint(len(lens)) * uint(nk-1)
	case ModeSame:
	}
	return total, buffers5(uint(maxLen), uint(nk), total, out, scratch)
}

func batchRun5[T Float, S Sample[T, S]](x []S, lens []int, k []S, mode Mode, out []S, scratch []Complex[T], corr bool) (uint, error) {
	total, e := checkBatch5(len(x), lens, len(k), mode, len(out), len(scratch))
	if e != nil {
		return 0, e
	}
	for _, n := range lens {
		m, oe := OutputLen(uint(n), uint(len(k)), mode)
		if oe != nil {
			return 0, oe
		}
		if _, e = autoRun(x[:n], k, mode, out[:m], scratch, corr); e != nil {
			return 0, e
		}
		x, out = x[n:], out[m:]
	}
	return total, nil
}

// ConvolveBatch concatenates ConvolveAuto(x lane,k), returning samples in x times k units.
// Scratch: FftScratchLen(max(lens),len(k)). Errors before writes, in order:
// InvalidInputError for x, lens (positive, checked sum len(x)), k (including valid mode), out, scratch; NoValueError on overflow.
func ConvolveBatch[T Float, S Sample[T, S]](x []S, lens []int, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return batchRun5(x, lens, k, mode, out, scratch, false)
}

// CorrelateBatch concatenates CorrelateAuto(x lane,k); units and errors follow ConvolveBatch.
func CorrelateBatch[T Float, S Sample[T, S]](x []S, lens []int, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error) {
	return batchRun5(x, lens, k, mode, out, scratch, true)
}

func axisRun5[T Float, S Sample[T, S]](x []S, shape [2]int, axis int, k []S, mode Mode, out []S, scratch []Complex[T], lane []S, corr bool) (uint, error) {
	if e := notEmpty("x", len(x)); e != nil {
		return 0, e
	}
	rows, cols := shape[0], shape[1]
	if rows <= 0 || cols <= 0 || rows > len(x)/cols || rows*cols != len(x) {
		return 0, invalid("shape", "dimensions must multiply to x.len()")
	}
	if axis < 0 || axis > 1 {
		return 0, invalid("axis", "must be 0 or 1")
	}
	n, other := shape[axis], shape[1-axis]
	_, m, e := checkLinear(n, len(k), mode, int(^uint(0)>>1))
	if e != nil {
		return 0, e
	}
	if uint(m) > ^uint(0)/uint(other) {
		return 0, tooLarge()
	}
	total := uint(m) * uint(other)
	if be := buffers5(uint(n), uint(len(k)), total, len(out), len(scratch)); be != nil {
		return 0, be
	}
	if axis == 0 && uint(len(lane)) < uint(n)+uint(m) {
		return 0, invalid("lane", "slice is too short")
	}
	for j := 0; j < other; j++ {
		input, output := x[j*n:(j+1)*n], out[j*m:(j+1)*m]
		if axis == 0 {
			input, output = lane[:n], lane[n:n+m]
			for i := range input {
				input[i] = x[i*other+j]
			}
		}
		if _, e = autoRun(input, k, mode, output, scratch, corr); e != nil {
			return 0, e
		}
		if axis == 0 {
			for i, v := range output {
				out[i*other+j] = v
			}
		}
	}
	return total, nil
}

// ConvolveAxis applies ConvolveAuto to row-major lanes in x times k units, returning total samples;
// output axis length is m=OutputLen(shape[axis],len(k)). Scratch: FftScratchLen(shape[axis],len(k)); axis 0 needs lane length shape[0]+m.
// Errors before writes, in order: InvalidInputError for x, shape, axis, k (including valid mode), out, scratch, lane; NoValueError on overflow.
func ConvolveAxis[T Float, S Sample[T, S]](x []S, shape [2]int, axis int, k []S, mode Mode, out []S, scratch []Complex[T], lane []S) (uint, error) {
	return axisRun5(x, shape, axis, k, mode, out, scratch, lane, false)
}

// CorrelateAxis applies CorrelateAuto to each lane; units and errors follow ConvolveAxis.
func CorrelateAxis[T Float, S Sample[T, S]](x []S, shape [2]int, axis int, k []S, mode Mode, out []S, scratch []Complex[T], lane []S) (uint, error) {
	return axisRun5(x, shape, axis, k, mode, out, scratch, lane, true)
}
