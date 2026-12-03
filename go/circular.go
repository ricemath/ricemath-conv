package conv

func notEmpty(name string, n int) error {
	if n > 0 {
		return nil
	}
	return invalid(name, "must not be empty")
}

func atLeast(name string, n, need int) error {
	if n >= need {
		return nil
	}
	return invalid(name, "the slice is too short (see the length helper)")
}

// term returns k*x, or conj(k)*x when correlate, as complex values with IEEE
// products and no fused multiply-add.
func term[T Float, S Sample[T, S]](k, x S, correlate bool) Complex[T] {
	if correlate {
		k = k.Conj()
	}
	return k.ToComplex().Mul(x.ToComplex())
}

func circularRun[T Float, S Sample[T, S]](x, k, out []S, correlate bool) (uint, error) {
	if err := notEmpty("x", len(x)); err != nil {
		return 0, err
	}
	if err := notEmpty("k", len(k)); err != nil {
		return 0, err
	}
	if len(k) > len(x) {
		return 0, invalid("k", "must not be longer than x")
	}
	n := len(x)
	if err := atLeast("out", len(out), n); err != nil {
		return 0, err
	}
	var zero S
	for t := range n {
		acc := NewComplex(T(0), T(0))
		for j := range k {
			i := (t - j + n) % n
			if correlate {
				i = (t + j) % n
			}
			acc = acc.Add(term[T](k[j], x[i], correlate))
		}
		out[t] = zero.FromComplex(acc)
	}
	return uint(n), nil
}

// CircularConvolve writes the circular convolution of x with k, zero padded to
// n = len(x), into out[:n] and returns n, leaving any output tail unchanged.
// Formula: out[t] = sum_{j=0}^{nk-1} k[j] x[(t-j) mod n], j ascending from
// zero, one product and one sum per term; units are those of x times k.
// Errors: InvalidInputError, checked in this order: x empty (name "x"); k empty
// or longer than x (name "k"); out shorter than x (name "out"). Nothing is
// written when a check fails.
func CircularConvolve[T Float, S Sample[T, S]](x, k, out []S) (uint, error) {
	return circularRun[T](x, k, out, false)
}

// CircularCorrelate writes the circular correlation of x with k, zero padded
// to n = len(x), into out[:n] and returns n, leaving any output tail unchanged.
// Formula: out[t] = sum_{j=0}^{nk-1} conj(k[j]) x[(t+j) mod n], j ascending
// from zero; units are those of x times k.
// Errors: those of CircularConvolve, in the same order.
func CircularCorrelate[T Float, S Sample[T, S]](x, k, out []S) (uint, error) {
	return circularRun[T](x, k, out, true)
}

func wrap(pos, offset, n int, forward bool) int {
	shift := offset
	if forward {
		shift = n - offset
	}
	if pos >= shift {
		return pos - shift
	}
	return n - (shift - pos)
}

func check2d(nx, rows, nk, kRows, nout int) error {
	if err := notEmpty("x", nx); err != nil {
		return err
	}
	if rows == 0 || nx%rows != 0 {
		return invalid("rows", "must be positive and divide x.len()")
	}
	if err := notEmpty("k", nk); err != nil {
		return err
	}
	if kRows == 0 || nk%kRows != 0 {
		return invalid("k_rows", "must be positive and divide k.len()")
	}
	if kRows > rows || nk/kRows > nx/rows {
		return invalid("k", "kernel exceeds signal shape")
	}
	return atLeast("out", nout, nx)
}

func circularRun2d[T Float, S Sample[T, S]](x []S, rows int, k []S, kRows int, out []S, correlate bool) (uint, error) {
	if err := check2d(len(x), rows, len(k), kRows, len(out)); err != nil {
		return 0, err
	}
	cols, kCols := len(x)/rows, len(k)/kRows
	var zero S
	for t := range x {
		acc := NewComplex(T(0), T(0))
		for j := range k {
			r := wrap(t/cols, j/kCols, rows, correlate)
			c := wrap(t%cols, j%kCols, cols, correlate)
			acc = acc.Add(term[T](k[j], x[r*cols+c], correlate))
		}
		out[t] = zero.FromComplex(acc)
	}
	return uint(len(x)), nil
}

// CircularConvolve2d is the row-major circular convolution
// sum_i sum_j k[i,j] x[(r-i) mod rows, (c-j) mod cols], with cols = len(x)/rows;
// i, then j, ascend from zero in one sum. It returns len(x), preserves the
// output tail and keeps non-finite effects local; units are those of x times k.
// Errors: InvalidInputError without writes, checked in order: x empty ("x");
// rows not positive or not dividing len(x) ("rows"); k empty ("k"); kRows not
// positive or not dividing len(k) ("k_rows"); kernel larger than the signal
// ("k"); out too short ("out").
func CircularConvolve2d[T Float, S Sample[T, S]](x []S, rows int, k []S, kRows int, out []S) (uint, error) {
	return circularRun2d[T](x, rows, k, kRows, out, false)
}

// CircularCorrelate2d is the row-major circular correlation
// sum_i sum_j conj(k[i,j]) x[(r+i) mod rows, (c+j) mod cols]; the order,
// dimensions, result, units and locality are those of CircularConvolve2d.
// Errors: the ordered checks of CircularConvolve2d; nothing is written on error.
func CircularCorrelate2d[T Float, S Sample[T, S]](x []S, rows int, k []S, kRows int, out []S) (uint, error) {
	return circularRun2d[T](x, rows, k, kRows, out, true)
}
