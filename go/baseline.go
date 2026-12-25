package conv

import "math"

// MaxDegree is the largest polynomial degree of BaselinePolynomial.
const MaxDegree = 8

const (
	chebM      = MaxDegree + 1
	chebStride = chebM + 1
)

func allFiniteIn[T Float](v []T, name string) error {
	for _, s := range v {
		if !isFinite(s) {
			return invalid(name, "must be finite")
		}
	}
	return nil
}

func checkBaselineXY[T Float](x, y, baseline, corrected []T) (int, error) {
	if err := notEmpty("x", len(x)); err != nil {
		return 0, err
	}
	if len(y) != len(x) {
		return 0, invalid("y", "must have the length of x")
	}
	if err := allFiniteIn(x, "x"); err != nil {
		return 0, err
	}
	if err := allFiniteIn(y, "y"); err != nil {
		return 0, err
	}
	if err := atLeast("baseline", len(baseline), len(x)); err != nil {
		return 0, err
	}
	if err := atLeast("corrected", len(corrected), len(x)); err != nil {
		return 0, err
	}
	return len(x), nil
}

func baselineFinish[T Float](y, baseline, corrected []T) {
	for i := range y {
		corrected[i] = y[i] - baseline[i]
	}
}

// BaselineTwoRanges subtracts the least-squares line through the points whose x lies in left or
// right (each range is [low, high], ends included). It returns the number of samples written.
// The baseline choice changes the peak area.
func BaselineTwoRanges[T Float](x, y []T, left, right [2]T, baseline, corrected []T) (uint, error) {
	n, err := checkBaselineXY(x, y, baseline, corrected)
	if err != nil {
		return 0, err
	}
	for k, r := range [2][2]T{left, right} {
		if !isFinite(r[0]) || !isFinite(r[1]) || r[0] > r[1] {
			return 0, invalid([2]string{"left", "right"}[k], "must be finite with low <= high")
		}
	}
	inside := func(v T) bool { return (v >= left[0] && v <= left[1]) || (v >= right[0] && v <= right[1]) }
	var count, sx, sy float64
	for i, xv := range x {
		if inside(xv) {
			count++
			sx += float64(xv)
			sy += float64(y[i])
		}
	}
	if count < 2 {
		return 0, invalid("x", "needs at least 2 points in the two ranges")
	}
	mx, my := sx/count, sy/count
	var sxx, sxy float64
	for i, xv := range x {
		if inside(xv) {
			dx := float64(xv) - mx
			sxx += float64(dx * dx)
			sxy += float64(dx * (float64(y[i]) - my))
		}
	}
	if sxx <= 0 {
		return 0, invalid("x", "needs two different x values in the ranges")
	}
	slope := sxy / sxx
	for i, xv := range x {
		baseline[i] = T(my + float64(slope*(float64(xv)-mx)))
	}
	baselineFinish(y, baseline, corrected)
	return uint(n), nil
}

func chebValues(t float64, degree int, out *[chebM]float64) {
	p0, p1 := 1.0, t
	for k := 0; k <= degree; k++ {
		switch k {
		case 0:
			out[k] = 1.0
		case 1:
			out[k] = t
		default:
			next := float64(2.0*t*p1) - p0
			p0, p1 = p1, next
			out[k] = next
		}
	}
}

func baselineNormalEquations[T Float](x, y, clip []T, degree int, lo, hi float64) [chebM * chebStride]float64 {
	m := degree + 1
	var g [chebM * chebStride]float64
	var tk [chebM]float64
	for i, xv := range x {
		t := (2.0*float64(xv) - lo - hi) / (hi - lo)
		v := float64(y[i])
		if clip != nil {
			v = min(v, float64(clip[i]))
		}
		chebValues(t, degree, &tk)
		for k := 0; k < m; k++ {
			row := g[k*chebStride : (k+1)*chebStride]
			for l := 0; l < m; l++ {
				row[l] += float64(tk[k] * tk[l])
			}
			row[m] += float64(tk[k] * v)
		}
	}
	return g
}

func baselineSolveNormal(g *[chebM * chebStride]float64, m, nPoints int) ([chebM]float64, error) {
	var coef [chebM]float64
	floor := 1e-12 * indexF64(nPoints)
	abs64 := func(v float64) float64 {
		if v < 0 {
			return -v
		}
		return v
	}
	for col := 0; col < m; col++ {
		piv := col
		for r := col + 1; r < m; r++ {
			if abs64(g[r*chebStride+col]) > abs64(g[piv*chebStride+col]) {
				piv = r
			}
		}
		if abs64(g[piv*chebStride+col]) <= floor {
			return coef, invalid("x", "too few different x values for the degree")
		}
		for c := 0; c <= m; c++ {
			g[col*chebStride+c], g[piv*chebStride+c] = g[piv*chebStride+c], g[col*chebStride+c]
		}
		for r := col + 1; r < m; r++ {
			f := g[r*chebStride+col] / g[col*chebStride+col]
			for c := col; c <= m; c++ {
				g[r*chebStride+c] += -float64(f * g[col*chebStride+c])
			}
		}
	}
	for k := m - 1; k >= 0; k-- {
		s := g[k*chebStride+m]
		for l := k + 1; l < m; l++ {
			s -= float64(g[k*chebStride+l] * coef[l])
		}
		coef[k] = s / g[k*chebStride+k]
	}
	return coef, nil
}

// BaselinePolynomial subtracts a polynomial of the given degree (0 to MaxDegree) in the Chebyshev
// basis; each of the clips further fits uses min(y, baseline) of the previous fit. It returns the
// number of samples written. The baseline choice changes the peak area.
func BaselinePolynomial[T Float](x, y []T, degree, clips uint, baseline, corrected []T) (uint, error) {
	n, err := checkBaselineXY(x, y, baseline, corrected)
	if err != nil {
		return 0, err
	}
	if degree > MaxDegree || int(degree) >= n {
		return 0, invalid("degree", "must be at most 8 and less than x.len()")
	}
	lo, hi := float64(x[0]), float64(x[0])
	for _, v := range x {
		lo, hi = min(lo, float64(v)), max(hi, float64(v))
	}
	if hi <= lo {
		return 0, invalid("x", "needs at least two different values")
	}
	d := int(degree)
	var tk [chebM]float64
	for round := uint(0); round <= clips; round++ {
		var clip []T
		if round > 0 {
			clip = baseline
		}
		g := baselineNormalEquations(x, y, clip, d, lo, hi)
		coef, err := baselineSolveNormal(&g, d+1, n)
		if err != nil {
			return 0, err
		}
		for i, xv := range x {
			chebValues((2.0*float64(xv)-lo-hi)/(hi-lo), d, &tk)
			s := 0.0
			for k := 0; k <= d; k++ {
				s += float64(coef[k] * tk[k])
			}
			baseline[i] = T(s)
		}
	}
	baselineFinish(y, baseline, corrected)
	return uint(n), nil
}

// BaselineAslsWorkLen returns the float64 work length of BaselineAsls for n points (6 n).
func BaselineAslsWorkLen(n uint) (uint, error) {
	if n > ^uint(0)/6 {
		return 0, tooLarge()
	}
	return n * 6, nil
}

type baselineBands struct{ dg, m1, m2, z []float64 }

func baselineAslsSystem[T Float](lam float64, w []float64, y []T, b *baselineBands) {
	clear(b.dg)
	clear(b.m1)
	clear(b.m2)
	for r := 0; r+2 < len(y); r++ {
		b.dg[r]++
		b.dg[r+1] += 4
		b.dg[r+2]++
		b.m1[r+1] += -2
		b.m1[r+2] += -2
		b.m2[r+2]++
	}
	for i := range y {
		b.dg[i] = float64(b.dg[i]*lam) + w[i]
		b.m1[i] *= lam
		b.m2[i] *= lam
		b.z[i] = float64(w[i] * float64(y[i]))
	}
}

func baselineAslsSolve(n int, b *baselineBands) error {
	for i := 0; i < n; i++ {
		var d1, d2, l1, l2, prev float64
		if i >= 1 {
			d1 = b.dg[i-1]
			prev = b.m1[i-1]
		}
		if i >= 2 {
			d2 = b.dg[i-2]
			l2 = b.m2[i] / d2
		}
		if i >= 1 {
			l1 = (b.m1[i] - float64(float64(l2*d2)*prev)) / d1
		}
		d := b.dg[i] - float64(float64(l1*l1)*d1) - float64(float64(l2*l2)*d2)
		if d <= 0 || !isFinite(d) {
			return &NoValueError{Reason: "the penalized system is not positive definite in f64"}
		}
		b.m1[i], b.m2[i], b.dg[i] = l1, l2, d
	}
	at := func(s []float64, i int) float64 {
		if i < len(s) {
			return s[i]
		}
		return 0
	}
	for i := 0; i < n; i++ {
		var a, c float64
		if i >= 1 {
			a = float64(b.m1[i] * b.z[i-1])
		}
		if i >= 2 {
			c = float64(b.m2[i] * b.z[i-2])
		}
		b.z[i] += -(a + c)
	}
	for i := 0; i < n; i++ {
		b.z[i] /= b.dg[i]
	}
	for i := n - 1; i >= 0; i-- {
		a := float64(at(b.m1, i+1) * at(b.z, i+1))
		c := float64(at(b.m2, i+2) * at(b.z, i+2))
		b.z[i] += -(a + c)
	}
	return nil
}

func checkBaselineAsls[T Float](y []T, lambda, p T, maxIter uint, tol T, baseline, corrected []T, work []float64) error {
	n := len(y)
	if n < 3 {
		return invalid("y", "needs at least 3 points")
	}
	if err := allFiniteIn(y, "y"); err != nil {
		return err
	}
	if !isFinite(lambda) || lambda <= 0 {
		return invalid("lambda", "must be finite and positive")
	}
	if math.IsNaN(float64(p)) || p <= 0 || p >= 1 {
		return invalid("p", "must be between 0 and 1, ends not included")
	}
	if maxIter == 0 {
		return invalid("max_iter", "must be at least 1")
	}
	if !isFinite(tol) || tol < 0 {
		return invalid("tol", "must be finite and not negative")
	}
	if err := atLeast("baseline", len(baseline), n); err != nil {
		return err
	}
	if err := atLeast("corrected", len(corrected), n); err != nil {
		return err
	}
	need, err := BaselineAslsWorkLen(uint(n))
	if err != nil {
		return err
	}
	if err := atLeast("work", len(work), int(need)); err != nil {
		return err
	}
	return nil
}

// BaselineAsls fits a penalized least-squares baseline with asymmetric weights (lambda is the
// smoothness, p in (0, 1) the weight above the baseline). It returns the number of solves done.
// When the loop does not converge in maxIter solves it returns a NoValueError and leaves the last
// iterate in baseline and corrected. work holds at least BaselineAslsWorkLen(len(y)) values.
func BaselineAsls[T Float](y []T, lambda, p T, maxIter uint, tol T, baseline, corrected []T, work []float64) (uint, error) {
	n := len(y)
	if err := checkBaselineAsls(y, lambda, p, maxIter, tol, baseline, corrected, work); err != nil {
		return 0, err
	}
	pw := float64(p)
	maxAbs := 0.0
	for _, v := range y {
		maxAbs = max(maxAbs, abs(float64(v)))
	}
	limit := float64(tol) * maxAbs
	w, dg, m1, m2 := work[:n], work[n:2*n], work[2*n:3*n], work[3*n:4*n]
	z, zp := work[4*n:5*n], work[5*n:6*n]
	bands := &baselineBands{dg: dg, m1: m1, m2: m2, z: z}
	for i := range w {
		w[i] = 1.0
	}
	var done uint
	converged := false
	for done < maxIter && !converged {
		baselineAslsSystem(float64(lambda), w, y, bands)
		if err := baselineAslsSolve(n, bands); err != nil {
			return 0, err
		}
		done++
		change := 0.0
		for i := range z {
			change = max(change, abs(z[i]-zp[i]))
		}
		converged = done > 1 && change <= limit
		copy(zp, z)
		for i := range w {
			if float64(y[i]) > zp[i] {
				w[i] = pw
			} else {
				w[i] = 1.0 - pw
			}
		}
	}
	for i := range y {
		baseline[i] = T(zp[i])
	}
	baselineFinish(y, baseline, corrected)
	if converged {
		return done, nil
	}
	return done, &NoValueError{Reason: "the weight iteration did not converge"}
}

func checkBaselineBlank[T Float](y, blank []T, scale T, baseline, corrected []T) (int, error) {
	if err := notEmpty("y", len(y)); err != nil {
		return 0, err
	}
	if len(blank) != len(y) {
		return 0, invalid("blank", "must have the length of y")
	}
	if err := allFiniteIn(y, "y"); err != nil {
		return 0, err
	}
	if err := allFiniteIn(blank, "blank"); err != nil {
		return 0, err
	}
	if !isFinite(scale) {
		return 0, invalid("scale", "must be finite")
	}
	if err := atLeast("baseline", len(baseline), len(y)); err != nil {
		return 0, err
	}
	if err := atLeast("corrected", len(corrected), len(y)); err != nil {
		return 0, err
	}
	return len(y), nil
}

// BaselineBlank subtracts scale times a measured blank curve (baseline = scale * blank). It
// returns the number of samples written. The baseline choice changes the peak area.
func BaselineBlank[T Float](y, blank []T, scale T, baseline, corrected []T) (uint, error) {
	n, err := checkBaselineBlank(y, blank, scale, baseline, corrected)
	if err != nil {
		return 0, err
	}
	for i, k := range blank {
		baseline[i] = T(scale * k)
	}
	baselineFinish(y, baseline, corrected)
	return uint(n), nil
}

// BaselineBlankU is BaselineBlank with the standard uncertainty of the corrected curve:
// outStd[i] = sqrt(stdY[i]^2 + scale^2 stdBlank[i]^2). stdY and stdBlank hold one value or one
// value for each sample.
func BaselineBlankU[T Float](y, blank []T, scale T, stdY, stdBlank []T, baseline, corrected, outStd []T) (uint, error) {
	n, err := checkBaselineBlank(y, blank, scale, baseline, corrected)
	if err != nil {
		return 0, err
	}
	for k, s := range [2][]T{stdY, stdBlank} {
		ok := len(s) == 1 || len(s) == n
		for _, v := range s {
			ok = ok && isFinite(v) && v >= 0
		}
		if !ok {
			return 0, invalid([2]string{"std_y", "std_blank"}[k], "must hold 1 or y.len() finite values, not negative")
		}
	}
	if err := atLeast("out_std", len(outStd), n); err != nil {
		return 0, err
	}
	if _, err := BaselineBlank(y, blank, scale, baseline, corrected); err != nil {
		return 0, err
	}
	pick := func(s []T, i int) T {
		if i < len(s) {
			return s[i]
		}
		return s[0]
	}
	for i := 0; i < n; i++ {
		outStd[i] = hypot(pick(stdY, i), T(scale*pick(stdBlank, i)))
	}
	return uint(n), nil
}
