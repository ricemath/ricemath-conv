package conv

import "math/bits"

func volumeSize(s [3]uint) (uint, error) {
	n := uint(1)
	for _, v := range s {
		hi, lo := bits.Mul(n, v)
		if hi != 0 {
			return 0, tooLarge()
		}
		n = lo
	}
	return n, nil
}

func checkVolumeShape(name string, s [3]uint, n int) error {
	size, err := volumeSize(s)
	if err != nil || size != uint(n) || s[0] == 0 || s[1] == 0 || s[2] == 0 {
		return invalid(name, "dimensions must multiply to the slice length")
	}
	return nil
}

func volumeWindow(s, ks [3]uint, m Mode) (start, out [3]uint, err error) {
	for a := range 3 {
		start[a], out[a], err = window(s[a], ks[a], m)
		if err != nil {
			return
		}
	}
	return
}

// OutputLen3d returns the row-major output size, applying OutputLen on each axis.
// Errors: OutputLen errors in axis order, then NoValueError on product overflow.
func OutputLen3d(shape, kShape [3]uint, mode Mode) (uint, error) {
	_, o, err := volumeWindow(shape, kShape, mode)
	if err != nil {
		return 0, err
	}
	return volumeSize(o)
}

// U3WorkLen returns 2*product(shape)+2*product(kShape)+OutputLen3d samples.
// Errors: OutputLen3d errors and NoValueError when the workspace size overflows.
func U3WorkLen(shape, kShape [3]uint, mode Mode) (uint, error) {
	n, err := OutputLen3d(shape, kShape, mode)
	if err != nil {
		return 0, err
	}
	nx, err := volumeSize(shape)
	if err != nil {
		return 0, err
	}
	nk, err := volumeSize(kShape)
	if err != nil {
		return 0, err
	}
	return uncertaintySize(nx, nk, n)
}

func uncertaintySize(nx, nk, n uint) (uint, error) {
	a, c := bits.Add(nx, nk, 0)
	if c != 0 || a > (^uint(0)-n)/2 {
		return 0, tooLarge()
	}
	return 2*a + n, nil
}

func volumeSource(t, j, n uint, circular bool) (uint, bool) {
	if circular {
		return (t + n - j%n) % n, true
	}
	if t >= j && t-j < n {
		return t - j, true
	}
	return 0, false
}

func volumePoint[T Float, S Sample[T, S]](x []S, s [3]uint, k []S, ks, t [3]uint, circular bool) S {
	sum := NewComplex(T(0), T(0))
	for a := uint(0); a < ks[0]; a++ {
		i, ok := volumeSource(t[0], a, s[0], circular)
		if !ok {
			continue
		}
		for b := uint(0); b < ks[1]; b++ {
			j, ok := volumeSource(t[1], b, s[1], circular)
			if !ok {
				continue
			}
			for c := uint(0); c < ks[2]; c++ {
				l, ok := volumeSource(t[2], c, s[2], circular)
				if ok {
					sum = sum.Add(term[T](k[(a*ks[1]+b)*ks[2]+c], x[(i*s[1]+j)*s[2]+l], false))
				}
			}
		}
	}
	var zero S
	return zero.FromComplex(sum)
}

func volumeRun[T Float, S Sample[T, S]](x []S, s [3]uint, k []S, ks [3]uint, m Mode, out []S, circular bool) (uint, error) {
	if err := notEmpty("x", len(x)); err != nil {
		return 0, err
	}
	if err := checkVolumeShape("shape", s, len(x)); err != nil {
		return 0, err
	}
	if err := notEmpty("k", len(k)); err != nil {
		return 0, err
	}
	if err := checkVolumeShape("k_shape", ks, len(k)); err != nil {
		return 0, err
	}
	var start, o [3]uint
	if circular {
		o = s
		for a := range 3 {
			if ks[a] > s[a] {
				return 0, invalid("k_shape", "must not be longer than shape on any axis")
			}
		}
	} else {
		var err error
		start, o, err = volumeWindow(s, ks, m)
		if err != nil {
			return 0, invalid("k", "mode valid needs kernel no longer than signal on every axis")
		}
	}
	n, err := volumeSize(o)
	if err != nil {
		return 0, err
	}
	if uint(len(out)) < n {
		return 0, invalid("out", "the slice is too short (see the length helper)")
	}
	for idx := uint(0); idx < n; idx++ {
		t := [3]uint{idx/(o[1]*o[2]) + start[0], idx/o[2]%o[1] + start[1], idx%o[2] + start[2]}
		out[idx] = volumePoint[T](x, s, k, ks, t, circular)
	}
	return n, nil
}

// Convolve3d convolves row-major arrays with the Full, Same or Valid rule on each axis.
// The last axis runs fastest. Returns OutputLen3d and preserves the output tail.
// Errors before writes: empty x, shape mismatch/zero/overflow, empty k, k_shape
// mismatch/zero/overflow, Valid kernel longer on any axis (k), short out.
// NoValueError reports output length overflow. Nonfinite inputs follow direct IEEE sums.
func Convolve3d[T Float, S Sample[T, S]](x []S, shape [3]uint, k []S, kShape [3]uint, mode Mode, out []S) (uint, error) {
	return volumeRun[T](x, shape, k, kShape, mode, out, false)
}

// CircularConvolve3d convolves row-major arrays, wrapping each axis independently.
// Returns len(x), preserving the tail. Errors as Convolve3d, with k_shape for a
// kernel longer than shape on any axis. The kernel is zero padded to shape.
func CircularConvolve3d[T Float, S Sample[T, S]](x []S, shape [3]uint, k []S, kShape [3]uint, out []S) (uint, error) {
	return volumeRun[T](x, shape, k, kShape, ModeSame, out, true)
}

// Convolve3dU adds independent real-sample uncertainty to Convolve3d, preserving
// its value bits. Variance is conv3(sx²,k²+sk²)+conv3(x²,sk²), including the product
// of variances. work needs U3WorkLen. Errors: Convolve3d, std_dev, std_dev_k,
// out_std, work. Each std_dev input has one value or one per sample.
func Convolve3dU[T Float](x []Real[T], shape [3]uint, k []Real[T], kShape [3]uint, sd StdDevs[T], mode Mode, out, outStd, work []Real[T]) (uint, error) {
	n, err := Convolve3d[T](x, shape, k, kShape, mode, out)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) { return Convolve3d[T](a, shape, b, kShape, mode, o) })
}

// CircularConvolve3dU adds the independent-error variance of Convolve3dU to
// CircularConvolve3d. work needs 3*len(x)+2*len(k), equivalently U3WorkLen with
// ModeSame. Errors: CircularConvolve3d, std_dev, std_dev_k, out_std, work.
func CircularConvolve3dU[T Float](x []Real[T], shape [3]uint, k []Real[T], kShape [3]uint, sd StdDevs[T], out, outStd, work []Real[T]) (uint, error) {
	n, err := CircularConvolve3d[T](x, shape, k, kShape, out)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) { return CircularConvolve3d[T](a, shape, b, kShape, o) })
}
