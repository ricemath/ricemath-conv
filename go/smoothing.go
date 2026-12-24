package conv

import "math"

// Edge selects how a filter reads samples outside the signal.
type Edge int

const (
	// EdgeReflect mirrors the signal: d c b a | a b c d | d c b a.
	EdgeReflect Edge = iota
	// EdgeNearest repeats the end sample.
	EdgeNearest
	// EdgeConstant reads the value cval.
	EdgeConstant
	// EdgePeriodic repeats the signal.
	EdgePeriodic
	// EdgePolynomial fits a polynomial to the end windows (Savitzky-Golay only).
	EdgePolynomial
)

func modEuclid(i, n int) int {
	r := i % n
	if r < 0 {
		r += n
	}
	return r
}

// edgeSource returns the index read for position i, or -1 when the edge gives cval.
func edgeSource(i, n int, edge Edge) int {
	switch edge {
	case EdgeConstant, EdgePolynomial:
		if i < 0 || i >= n {
			return -1
		}
		return i
	case EdgeNearest:
		return min(max(i, 0), n-1)
	case EdgePeriodic:
		return modEuclid(i, n)
	case EdgeReflect:
		r := modEuclid(i, 2*n)
		if r >= n {
			return 2*n - 1 - r
		}
		return r
	}
	return -1
}

func checkSg(window, degree, deriv uint) error {
	if window == 0 || window%2 == 0 {
		return invalid("window", "must be odd and at least 1")
	}
	if degree >= window {
		return invalid("degree", "must be less than window")
	}
	if deriv > degree {
		return invalid("deriv", "must not exceed degree")
	}
	return nil
}

func checkDelta[T Float](delta T) error {
	if isFinite(delta) && delta > 0 {
		return nil
	}
	return invalid("delta", "must be finite and positive")
}

func sgPolyAt(beta []float64, k int, t float64) float64 {
	if k == 0 {
		return 1.0
	}
	p0, p1 := 1.0, t
	for i := 1; i < k && i < len(beta); i++ {
		p0, p1 = p1, t*p1-beta[i]*p0
	}
	return p1
}

func sgNorms(w int, beta, nrm []float64) {
	m := w / 2
	if len(nrm) > 0 {
		nrm[0] = float64(w)
	}
	for k := 1; k < len(nrm); k++ {
		s := 0.0
		for t := range w {
			v := sgPolyAt(beta, k, float64(t)-float64(m))
			s += v * v
		}
		prev := nrm[k-1]
		nrm[k] = s
		beta[k] = s / prev
	}
}

func sgNextRow(cur, prev []float64, b, q float64, out []float64) {
	below := 0.0
	for o := range out {
		out[o] = q*cur[o] + float64(o)*below - b*prev[o]
		below = cur[o]
	}
}

func sgDerivs(beta []float64, d int, q float64, dk, rows []float64) {
	r0, r1, r2 := rows[:d+1], rows[d+1:2*(d+1)], rows[2*(d+1):3*(d+1)]
	clear(r0)
	clear(r1)
	r1[0] = 1.0
	for k := range dk {
		dk[k] = r1[d]
		sgNextRow(r1, r0, beta[k], q, r2)
		copy(r0, r1)
		copy(r1, r2)
	}
}

func sgWeights(w, p, d int, delta, q float64, coef, work []float64) {
	beta, nrm, dk, rows := work[:p+1], work[p+1:2*(p+1)], work[2*(p+1):3*(p+1)], work[3*(p+1):]
	clear(beta)
	sgNorms(w, beta, nrm)
	sgDerivs(beta, d, q, dk, rows)
	scale := 1.0 / math.Pow(delta, float64(d))
	m := w / 2
	for t := range w {
		j := float64(t) - float64(m)
		p0, p1, acc := 0.0, 1.0, 0.0
		for k := range nrm {
			acc += p1 * dk[k] / nrm[k]
			p0, p1 = p1, j*p1-beta[k]*p0
		}
		coef[t] = acc * scale
	}
}

// SavgolCoeffsWorkLen returns the length of the float64 work slice that
// [SavgolCoeffs] needs: window + 6*(degree+1).
func SavgolCoeffsWorkLen(window, degree uint) (uint, error) {
	if err := checkSg(window, degree, 0); err != nil {
		return 0, err
	}
	p, ok := addUint(degree, 1)
	if ok {
		p, ok = mulUint(p, 6)
	}
	if ok {
		p, ok = addUint(p, window)
	}
	if !ok {
		return 0, tooLarge()
	}
	return p, nil
}

// SavgolFilterWorkLen returns the length of the float64 work slice that
// [SavgolFilter] needs: 2*window + 6*(degree+1).
func SavgolFilterWorkLen(window, degree uint) (uint, error) {
	n, err := SavgolCoeffsWorkLen(window, degree)
	if err != nil {
		return 0, err
	}
	p, ok := addUint(n, window)
	if !ok {
		return 0, tooLarge()
	}
	return p, nil
}

// SavgolCoeffs writes the Savitzky-Golay weights; coeffs[t] is the weight of
// offset t-window/2. It returns window.
func SavgolCoeffs[T Float](window, degree, deriv uint, delta T, coeffs []T, work []float64) (uint, error) {
	if err := checkSg(window, degree, deriv); err != nil {
		return 0, err
	}
	if err := checkDelta(delta); err != nil {
		return 0, err
	}
	if err := atLeast("coeffs", len(coeffs), int(window)); err != nil {
		return 0, err
	}
	need, err := SavgolCoeffsWorkLen(window, degree)
	if err != nil {
		return 0, err
	}
	if err := atLeast("work", len(work), int(need)); err != nil {
		return 0, err
	}
	w := int(window)
	wt, scratch := work[:w], work[w:]
	sgWeights(w, int(degree), int(deriv), float64(delta), 0.0, wt, scratch)
	for i, v := range wt {
		coeffs[i] = fromF64[T](v)
	}
	return window, nil
}

// SavgolSpec holds the window, polynomial degree, derivative order and sample
// spacing of a Savitzky-Golay filter.
type SavgolSpec[T Float] struct {
	Window, Degree, Deriv uint
	Delta                 T
}

func varTaps[T Float](taps int, weight func(int) float64, src func(int) int, stdDev []T) float64 {
	variance := 0.0
	for t := range taps {
		s := src(t)
		if s < 0 {
			continue
		}
		seen := false
		for u := range t {
			if src(u) == s {
				seen = true
				break
			}
		}
		if seen {
			continue
		}
		total := 0.0
		for u := t; u < taps; u++ {
			if src(u) == s {
				total += weight(u)
			}
		}
		e := total * float64(stdAtOf(stdDev, s))
		variance += e * e
	}
	return variance
}

func sgCheckAll[T Float](n int, spec SavgolSpec[T], edge Edge, outLen, workLen int) error {
	if err := checkSg(spec.Window, spec.Degree, spec.Deriv); err != nil {
		return err
	}
	if err := checkDelta(spec.Delta); err != nil {
		return err
	}
	if err := notEmpty("x", n); err != nil {
		return err
	}
	if edge == EdgePolynomial && n < int(spec.Window) {
		return invalid("x", "must have at least window samples for the polynomial edge")
	}
	if err := atLeast("out", outLen, n); err != nil {
		return err
	}
	need, err := SavgolFilterWorkLen(spec.Window, spec.Degree)
	if err != nil {
		return err
	}
	return atLeast("work", workLen, int(need))
}

func sgCore[T Float](x []T, spec SavgolSpec[T], edge Edge, cval T, stdDev, out, outStd []T, work []float64) (uint, error) {
	n := len(x)
	if err := sgCheckAll(n, spec, edge, len(out), len(work)); err != nil {
		return 0, err
	}
	w, p, d := int(spec.Window), int(spec.Degree), int(spec.Deriv)
	central, endW, scratch := work[:w], work[w:2*w], work[2*w:]
	dl := float64(spec.Delta)
	sgWeights(w, p, d, dl, 0.0, central, scratch)
	m := w / 2
	for i := range n {
		taps, first := central, i-m
		if edge == EdgePolynomial && (i < m || i+m >= n) {
			s0 := 0
			if i >= m {
				s0 = n - w
			}
			sgWeights(w, p, d, dl, float64(i)-float64(s0+m), endW, scratch)
			taps, first = endW, s0
		}
		src := func(t int) int { return edgeSource(first+t, n, edge) }
		acc := 0.0
		for t, c := range taps {
			v := float64(cval)
			if s := src(t); s >= 0 {
				v = float64(x[s])
			}
			acc += c * v
		}
		out[i] = fromF64[T](acc)
		if len(stdDev) > 0 {
			variance := varTaps(w, func(t int) float64 { return taps[t] }, src, stdDev)
			outStd[i] = fromF64[T](math.Sqrt(variance))
		}
	}
	return uint(n), nil
}

// SavgolFilter smooths x (or takes its derivative) with a Savitzky-Golay filter.
// work has [SavgolFilterWorkLen] values. It returns len(x).
func SavgolFilter[T Float](x []T, spec SavgolSpec[T], edge Edge, cval T, out []T, work []float64) (uint, error) {
	return sgCore(x, spec, edge, cval, nil, out, nil, work)
}

// SavgolFilterU is [SavgolFilter] with standard deviations of independent errors in x
// (stdDev has length 1 or len(x)).
func SavgolFilterU[T Float](x []T, spec SavgolSpec[T], edge Edge, cval T, stdDev, out, outStd []T, work []float64) (uint, error) {
	if err := checkStd(stdDev, len(x)); err != nil {
		return 0, err
	}
	if err := atLeast("out_std", len(outStd), len(x)); err != nil {
		return 0, err
	}
	return sgCore(x, spec, edge, cval, stdDev, out, outStd, work)
}

const gaussTapsMax = 1.0e7

func gaussRadius[T Float](sigma, truncate T) (int, error) {
	if !isFinite(sigma) || sigma <= 0 {
		return 0, invalid("sigma", "must be finite and positive")
	}
	if !isFinite(truncate) || truncate <= 0 {
		return 0, invalid("truncate", "must be finite and positive")
	}
	r := math.Ceil(float64(truncate) * float64(sigma))
	if r > gaussTapsMax {
		return 0, tooLarge()
	}
	return int(r), nil
}

// GaussianKernelLen returns 2*ceil(truncate*sigma)+1.
func GaussianKernelLen[T Float](sigma, truncate T) (uint, error) {
	r, err := gaussRadius(sigma, truncate)
	if err != nil {
		return 0, err
	}
	return uint(2*r + 1), nil
}

// GaussianKernel writes the sampled Gaussian kernel of order 0, 1 or 2. It returns its length.
func GaussianKernel[T Float](sigma T, order uint, truncate T, kernel []T) (uint, error) {
	r, err := gaussRadius(sigma, truncate)
	if err != nil {
		return 0, err
	}
	if order > 2 {
		return 0, invalid("order", "must be 0, 1 or 2")
	}
	n := 2*r + 1
	if err := atLeast("kernel", len(kernel), n); err != nil {
		return 0, err
	}
	s := float64(sigma)
	g := func(t int) float64 {
		i := float64(t) - float64(r)
		return math.Exp(-i * i / (2.0 * s * s))
	}
	total := 0.0
	for t := range n {
		total += g(t)
	}
	for t := range n {
		i := float64(t) - float64(r)
		var v float64
		switch order {
		case 0:
			v = 1.0
		case 1:
			v = -i / (s * s)
		default:
			v = i*i/(s*s*s*s) - 1.0/(s*s)
		}
		kernel[t] = fromF64[T](v * g(t) / total)
	}
	return uint(n), nil
}

func gaussRunAxis[T Float](src, dst []T, shape [3]int, dim int, sigma T, order uint, truncate T, edge Edge, cval T, kernel []T) error {
	n, err := GaussianKernelLen(sigma, truncate)
	if err != nil {
		return err
	}
	if int(n) > len(kernel) {
		return invalid("kernel", "the slice is too short (see the length helper)")
	}
	k := kernel[:n]
	if _, err := GaussianKernel(sigma, order, truncate, k); err != nil {
		return err
	}
	nAx := shape[dim]
	stride := 1
	for _, s := range shape[dim+1:] {
		stride *= s
	}
	r := int(n) / 2
	for o := range dst {
		coord := (o / stride) % nAx
		base := o - coord*stride
		var acc T
		for t, kv := range k {
			v := cval
			if s := edgeSource(coord+r-t, nAx, edge); s >= 0 {
				v = src[base+s*stride]
			}
			acc += T(kv * v)
		}
		dst[o] = acc
	}
	return nil
}

func checkGaussEdge(edge Edge) error {
	if edge == EdgePolynomial {
		return invalid("edge", "Polynomial is for Savitzky-Golay only")
	}
	return nil
}

// GaussianFilter1d filters x with a Gaussian kernel (order 0, 1 or 2). kernel has
// [GaussianKernelLen] values. It returns len(x).
func GaussianFilter1d[T Float](x []T, sigma T, order uint, truncate T, edge Edge, cval T, kernel, out []T) (uint, error) {
	n := len(x)
	if err := notEmpty("x", n); err != nil {
		return 0, err
	}
	if err := checkGaussEdge(edge); err != nil {
		return 0, err
	}
	if err := atLeast("out", len(out), n); err != nil {
		return 0, err
	}
	if err := gaussRunAxis(x, out[:n], [3]int{1, 1, n}, 2, sigma, order, truncate, edge, cval, kernel); err != nil {
		return 0, err
	}
	return uint(n), nil
}

// GaussianSpec holds the sigma, order and truncation of a Gaussian filter. Sigma and
// Order have one value for each axis (1, 2 or 3 as the function needs).
type GaussianSpec[T Float] struct {
	Sigma    []T
	Order    []uint
	Truncate T
}

func checkGaussSpec[T Float](spec GaussianSpec[T], dims int) error {
	if len(spec.Sigma) != dims {
		return invalid("spec", "sigma needs one value for each axis")
	}
	if len(spec.Order) != dims {
		return invalid("spec", "order needs one value for each axis")
	}
	return nil
}

// GaussianFilter1dU is [GaussianFilter1d] with standard deviations of independent
// errors in x. spec holds one sigma and one order.
func GaussianFilter1dU[T Float](x []T, spec GaussianSpec[T], edge Edge, cval T, stdDev, kernel, out, outStd []T) (uint, error) {
	if err := checkGaussSpec(spec, 1); err != nil {
		return 0, err
	}
	if err := checkStd(stdDev, len(x)); err != nil {
		return 0, err
	}
	if err := atLeast("out_std", len(outStd), len(x)); err != nil {
		return 0, err
	}
	n, err := GaussianFilter1d(x, spec.Sigma[0], spec.Order[0], spec.Truncate, edge, cval, kernel, out)
	if err != nil {
		return 0, err
	}
	kl, err := GaussianKernelLen(spec.Sigma[0], spec.Truncate)
	if err != nil {
		return 0, err
	}
	r, nn := int(kl)/2, int(n)
	for i := range nn {
		w := func(t int) float64 { return float64(kernel[t]) }
		src := func(t int) int { return edgeSource(i+r-t, nn, edge) }
		outStd[i] = fromF64[T](math.Sqrt(varTaps(int(kl), w, src, stdDev)))
	}
	return n, nil
}

func checkShape(shape []int, x int) (int, error) {
	total := 1
	for _, s := range shape {
		if err := notEmpty("shape", s); err != nil {
			return 0, err
		}
		hi, lo := bitsMul(total, s)
		if hi {
			return 0, tooLarge()
		}
		total = lo
	}
	if err := atLeast("x", x, total); err != nil {
		return 0, err
	}
	return total, nil
}

// bitsMul multiplies two non-negative ints and reports an overflow.
func bitsMul(a, b int) (overflow bool, product int) {
	p, ok := mulUint(uint(a), uint(b))
	return !ok || p > math.MaxInt, int(p)
}

// GaussianFilter2d filters row-major data of the given shape along the last axis,
// then along the first. work and out hold shape[0]*shape[1] values.
func GaussianFilter2d[T Float](x []T, shape [2]int, spec GaussianSpec[T], edge Edge, cval T, kernel, work, out []T) (uint, error) {
	total, err := checkShape(shape[:], len(x))
	if err != nil {
		return 0, err
	}
	if err := checkGaussSpec(spec, 2); err != nil {
		return 0, err
	}
	if err := checkGaussEdge(edge); err != nil {
		return 0, err
	}
	if err := atLeast("work", len(work), total); err != nil {
		return 0, err
	}
	if err := atLeast("out", len(out), total); err != nil {
		return 0, err
	}
	sh := [3]int{1, shape[0], shape[1]}
	w, o := work[:total], out[:total]
	if err := gaussRunAxis(x, w, sh, 2, spec.Sigma[1], spec.Order[1], spec.Truncate, edge, cval, kernel); err != nil {
		return 0, err
	}
	if err := gaussRunAxis(w, o, sh, 1, spec.Sigma[0], spec.Order[0], spec.Truncate, edge, cval, kernel); err != nil {
		return 0, err
	}
	return uint(total), nil
}

// GaussianFilter3d filters row-major data of the given shape along each axis, last first.
func GaussianFilter3d[T Float](x []T, shape [3]int, spec GaussianSpec[T], edge Edge, cval T, kernel, work, out []T) (uint, error) {
	total, err := checkShape(shape[:], len(x))
	if err != nil {
		return 0, err
	}
	if err := checkGaussSpec(spec, 3); err != nil {
		return 0, err
	}
	if err := checkGaussEdge(edge); err != nil {
		return 0, err
	}
	if err := atLeast("work", len(work), total); err != nil {
		return 0, err
	}
	if err := atLeast("out", len(out), total); err != nil {
		return 0, err
	}
	w, o := work[:total], out[:total]
	if err := gaussRunAxis(x, o, shape, 2, spec.Sigma[2], spec.Order[2], spec.Truncate, edge, cval, kernel); err != nil {
		return 0, err
	}
	if err := gaussRunAxis(o, w, shape, 1, spec.Sigma[1], spec.Order[1], spec.Truncate, edge, cval, kernel); err != nil {
		return 0, err
	}
	if err := gaussRunAxis(w, o, shape, 0, spec.Sigma[0], spec.Order[0], spec.Truncate, edge, cval, kernel); err != nil {
		return 0, err
	}
	return uint(total), nil
}
