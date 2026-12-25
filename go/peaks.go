package conv

import "math"

// Peak describes one peak found by FindPeaks. Positions, widths and distances have the unit of x;
// heights and prominences have the unit of y.
type Peak[T Float] struct {
	Index      uint
	Position   T
	Height     T
	FitHeight  T
	Prominence T
	LeftBase   uint
	RightBase  uint
	Width      T
	LeftX      T
	RightX     T
}

// PeakLimits holds the limits of FindPeaks. A nil pointer sets no limit. WidthFraction is the
// fraction of the prominence below the top at which the width is measured (0.5 is the half height).
type PeakLimits[T Float] struct {
	MinHeight     *T
	MinProminence *T
	MinDistance   *T
	MinWidth      *T
	WidthFraction T
}

// DefaultPeakLimits sets no limit and the half height.
func DefaultPeakLimits[T Float]() PeakLimits[T] { return PeakLimits[T]{WidthFraction: fromF64[T](0.5)} }

func pkCheckCurve[T Float](x, y []T) (int, error) {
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
	for i := 1; i < len(x); i++ {
		if math.IsNaN(float64(x[i-1])) || math.IsNaN(float64(x[i])) || x[i-1] >= x[i] {
			return 0, invalid("x", "must be strictly increasing")
		}
	}
	return len(x), nil
}

func pkCheckLimit[T Float](v *T, name string, notNegative bool) error {
	if v == nil {
		return nil
	}
	if !isFinite(*v) {
		if notNegative {
			return invalid(name, "must be finite and not negative")
		}
		return invalid(name, "must be finite")
	}
	if notNegative && *v < 0 {
		return invalid(name, "must be finite and not negative")
	}
	return nil
}

// FindPeaksWorkLen returns the work length of FindPeaks for n points (2 n).
func FindPeaksWorkLen(n uint) (uint, error) {
	if n > ^uint(0)/2 {
		return 0, tooLarge()
	}
	return n * 2, nil
}

func pkPlateau[T Float](y []T, m int) (first, last int) {
	h := y[m]
	first := m
	for first > 0 && y[first-1] == h {
		first--
	}
	last := m
	for last+1 < len(y) && y[last+1] == h {
		last++
	}
	return first, last
}

func pkVertex[T Float](x, y []T, m int) (px, py T) {
	xm, h := x[m], y[m]
	u, v := x[m-1]-xm, x[m+1]-xm
	d1, d2 := y[m-1]-h, y[m+1]-h
	b := (T(d1*v*v) - T(d2*u*u)) / T(u*v*(v-u))
	c := (d1 - T(b*u)) / T(u*u)
	if c < 0 {
		return xm - b/T(2*c), h - T(b*b)/T(4*c)
	}
	return xm, h
}

func pkSideMin[T Float](y []T, start int, h T, left bool) (minimum T, index int) {
	low, atLow, k := h, start, start
	for {
		if left {
			k--
			if k < 0 {
				break
			}
		} else {
			k++
			if k >= len(y) {
				break
			}
		}
		v := y[k]
		if v > h {
			break
		}
		if v < low {
			low, atLow = v, k
		}
	}
	return low, atLow
}

func pkCrossing[T Float](x, y []T, start int, level T, left bool) T {
	k := start
	for {
		j := k + 1
		if left {
			j = k - 1
		}
		if j < 0 || j >= len(y) {
			return x[k]
		}
		if y[j] <= level {
			xa, xb, ya, yb := x[j], x[k], y[j], y[k]
			return xa + T(T(level-ya)*(xb-xa))/(yb-ya)
		}
		k = j
	}
}

func pkMeasure[T Float](x, y []T, m int, fraction T) Peak[T] {
	first, last := pkPlateau(y, m)
	h := y[m]
	lmin, leftBase := pkSideMin(y, first, h, true)
	rmin, rightBase := pkSideMin(y, last, h, false)
	prominence := h - rmin
	if lmin > rmin {
		prominence = h - lmin
	}
	level := h - T(fraction*prominence)
	leftX := pkCrossing(x, y, first, level, true)
	rightX := pkCrossing(x, y, last, level, false)
	var position, fit T
	if first < last {
		position, fit = (x[first]+x[last])/2, h
	} else {
		position, fit = pkVertex(x, y, m)
	}
	return Peak[T]{
		Index: uint(m), Position: position, Height: h, FitHeight: fit, Prominence: prominence,
		LeftBase: uint(leftBase), RightBase: uint(rightBase), Width: rightX - leftX, LeftX: leftX, RightX: rightX,
	}
}

func pkCandidates[T Float](y []T, cand []uint) int {
	n, m, i := len(y), 0, 1
	for i+1 < n {
		if y[i] > y[i-1] {
			_, last := pkPlateau(y, i)
			if last+1 < n && y[last+1] < y[i] {
				cand[m] = uint(i + (last-i)/2)
				m++
			}
			i = last + 1
		} else {
			i++
		}
	}
	return m
}

func pkPasses[T Float](p *Peak[T], lim *PeakLimits[T]) bool {
	return (lim.MinHeight == nil || p.Height >= *lim.MinHeight) &&
		(lim.MinProminence == nil || p.Prominence >= *lim.MinProminence) &&
		(lim.MinWidth == nil || p.Width >= *lim.MinWidth)
}

func pkThin[T Float](x, y []T, cand, flag []uint, dist T) {
	for {
		best := -1
		for c := range flag {
			if flag[c] == 0 && (best < 0 || y[cand[c]] > y[cand[best]]) {
				best = c
			}
		}
		if best < 0 {
			return
		}
		xb := x[cand[best]]
		for c := range flag {
			if flag[c] != 0 {
				continue
			}
			switch {
			case c == best:
				flag[c] = 1
			case abs(x[cand[c]]-xb) < dist:
				flag[c] = 2
			}
		}
	}
}

// FindPeaks finds the peaks of y(x) and measures each one. x must increase strictly. peaks
// receives the peaks in order of x; work holds at least FindPeaksWorkLen(len(x)) values. It
// returns the number of peaks written.
func FindPeaks[T Float](x, y []T, limits *PeakLimits[T], peaks []Peak[T], work []uint) (uint, error) {
	n, err := pkCheckCurve(x, y)
	if err != nil {
		return 0, err
	}
	for _, c := range []struct {
		v    *T
		name string
		nn   bool
	}{
		{limits.MinHeight, "min_height", false},
		{limits.MinProminence, "min_prominence", true},
		{limits.MinDistance, "min_distance", true},
		{limits.MinWidth, "min_width", true},
	} {
		if err2 := pkCheckLimit(c.v, c.name, c.nn); err2 != nil {
			return 0, err2
		}
	}
	f := limits.WidthFraction
	if math.IsNaN(float64(f)) || f <= 0 || f > 1 {
		return 0, invalid("width_fraction", "must be in (0, 1]")
	}
	need, err := FindPeaksWorkLen(uint(n))
	if err != nil {
		return 0, err
	}
	if err := atLeast("work", len(work), int(need)); err != nil {
		return 0, err
	}
	cand, flag := work[:n], work[n:2*n]
	m := pkCandidates(y, cand)
	cand, flag = cand[:m], flag[:m]
	for i, c := range cand {
		pk := pkMeasure(x, y, int(c), f)
		if pkPasses(&pk, limits) {
			flag[i] = 0
		} else {
			flag[i] = 2
		}
	}
	var dist T
	if limits.MinDistance != nil {
		dist = *limits.MinDistance
	}
	pkThin(x, y, cand, flag, dist)
	count := 0
	for _, v := range flag {
		if v == 1 {
			count++
		}
	}
	if err := atLeast("peaks", len(peaks), count); err != nil {
		return 0, err
	}
	slot := 0
	for i, c := range cand {
		if flag[i] == 1 {
			peaks[slot] = pkMeasure(x, y, int(c), f)
			slot++
		}
	}
	return uint(count), nil
}

func pkCheckArea[T Float](x, y []T, lo, hi T) (int, error) {
	n, err := pkCheckCurve(x, y)
	if err != nil {
		return 0, err
	}
	if !isFinite(lo) || lo < x[0] || lo >= hi {
		return 0, invalid("lo", "must be finite, at least x[0] and below hi")
	}
	if !isFinite(hi) || hi > x[n-1] {
		return 0, invalid("hi", "must be finite and at most the last x")
	}
	return n, nil
}

func pkAlpha[T Float](xa, xb, p T) T { return (p - xa) / (xb - xa) }

func pkLocate[T Float](x []T, p T) (index int, frac T) {
	for j := 0; j+1 < len(x); j++ {
		if p <= x[j+1] {
			return j, pkAlpha(x[j], x[j+1], p)
		}
	}
	return 0, 0
}

func pkSegmentWeights[T Float](x []T, j int, lo, hi T) (wLo, wHi T) {
	if j+1 >= len(x) {
		return 0, 0
	}
	xa, xb := x[j], x[j+1]
	s, t := max(xa, lo), min(xb, hi)
	if s >= t {
		return 0, 0
	}
	a, b := pkAlpha(xa, xb, s), pkAlpha(xa, xb, t)
	half := (t - s) / 2
	return T(half * ((1 - a) + (1 - b))), T(half * (a + b))
}

func pkAreaValue[T Float](x, y []T, lo, hi T) T {
	var sum T
	for j := 0; j+1 < len(y); j++ {
		wl, wr := pkSegmentWeights(x, j, lo, hi)
		sum = T(sum+T(wl*y[j])) + T(wr*y[j+1])
	}
	return sum
}

func pkValueAt[T Float](x, y []T, p T) T {
	j, a := pkLocate(x, p)
	return T(y[j]*(1-a)) + T(y[j+1]*a)
}

func pkBaselineValue[T Float](x, y []T, lo, hi T) T {
	return T((hi-lo)*(pkValueAt(x, y, lo)+pkValueAt(x, y, hi))) / 2
}

// PeakArea returns the area under y(x) from lo to hi (trapezoid rule on the piecewise-linear
// curve, cut at lo and hi by interpolation). The unit is the x unit times the y unit.
func PeakArea[T Float](x, y []T, lo, hi T) (T, error) {
	if _, err := pkCheckArea(x, y, lo, hi); err != nil {
		return 0, err
	}
	return pkAreaValue(x, y, lo, hi), nil
}

// PeakAreaBaseline is PeakArea minus the area under the chord between the curve values at lo and hi.
func PeakAreaBaseline[T Float](x, y []T, lo, hi T) (T, error) {
	if _, err := pkCheckArea(x, y, lo, hi); err != nil {
		return 0, err
	}
	return pkAreaValue(x, y, lo, hi) - pkBaselineValue(x, y, lo, hi), nil
}

func pkCheckStd[T Float](s []T, n int) error {
	ok := len(s) == 1 || len(s) == n
	for _, v := range s {
		ok = ok && isFinite(v) && v >= 0
	}
	if !ok {
		return invalid("std_y", "must hold 1 or y.len() finite values, not negative")
	}
	return nil
}

func pkAreaStd[T Float](x, stdY []T, lo, hi T, baseline bool) T {
	jl, al := pkLocate(x, lo)
	jh, ah := pkLocate(x, hi)
	half := (hi - lo) / 2
	point := func(k, j int, a T) T {
		switch k {
		case j:
			return 1 - a
		case j + 1:
			return a
		}
		return 0
	}
	var variance T
	for k := range x {
		var left T
		if k >= 1 {
			_, left = pkSegmentWeights(x, k-1, lo, hi)
		}
		wk, _ := pkSegmentWeights(x, k, lo, hi)
		w := left + wk
		if baseline {
			w -= T(half * (point(k, jl, al) + point(k, jh, ah)))
		}
		s := stdY[0]
		if k < len(stdY) {
			s = stdY[k]
		}
		variance += T(T(w*s) * T(w*s))
	}
	return sqrt(variance)
}

// PeakAreaU is PeakArea with its standard uncertainty. stdY holds one value or one value for each sample.
func PeakAreaU[T Float](x, y, stdY []T, lo, hi T) (area, std T, err error) {
	n, err := pkCheckArea(x, y, lo, hi)
	if err != nil {
		return 0, 0, err
	}
	if err := pkCheckStd(stdY, n); err != nil {
		return 0, 0, err
	}
	return pkAreaValue(x, y, lo, hi), pkAreaStd(x, stdY, lo, hi, false), nil
}

// PeakAreaBaselineU is PeakAreaBaseline with its standard uncertainty.
func PeakAreaBaselineU[T Float](x, y, stdY []T, lo, hi T) (area, std T, err error) {
	n, err := pkCheckArea(x, y, lo, hi)
	if err != nil {
		return 0, 0, err
	}
	if err := pkCheckStd(stdY, n); err != nil {
		return 0, 0, err
	}
	area := pkAreaValue(x, y, lo, hi) - pkBaselineValue(x, y, lo, hi)
	return area, pkAreaStd(x, stdY, lo, hi, true), nil
}

func pkCheckPair[T Float](a, b *Peak[T]) error {
	for k, p := range []*Peak[T]{a, b} {
		if p.Width <= 0 || !isFinite(p.Width) || !isFinite(p.Position) {
			return invalid([2]string{"a", "b"}[k], "must have a finite position and a width above 0")
		}
	}
	return nil
}

// PeakResolution returns |x_b - x_a| / ((w_a + w_b) / 2) of two peaks. It has no unit.
func PeakResolution[T Float](a, b *Peak[T]) (T, error) {
	if err := pkCheckPair(a, b); err != nil {
		return 0, err
	}
	return abs(b.Position-a.Position) / ((a.Width + b.Width) / 2), nil
}

// PeakResolutionU is PeakResolution with its standard uncertainty from the position and width errors of both peaks.
func PeakResolutionU[T Float](a, b *Peak[T], stdPosition, stdWidth [2]T) (value, std T, err error) {
	if err := pkCheckPair(a, b); err != nil {
		return 0, 0, err
	}
	for k, s := range [2][2]T{stdPosition, stdWidth} {
		for _, v := range s {
			if !isFinite(v) || v < 0 {
				return 0, 0, invalid([2]string{"std_position", "std_width"}[k], "must be finite and not negative")
			}
		}
	}
	r, err := PeakResolution(a, b)
	if err != nil {
		return 0, 0, err
	}
	w := a.Width + b.Width
	dx, dw := 2/w, r/w
	variance := T(T(dx*dx)*T(T(stdPosition[0]*stdPosition[0])+T(stdPosition[1]*stdPosition[1]))) +
		T(T(dw*dw)*T(T(stdWidth[0]*stdWidth[0])+T(stdWidth[1]*stdWidth[1])))
	return r, sqrt(variance), nil
}

// NoiseStd returns the sample standard deviation of y (divisor n - 1), for a stretch with no peak.
func NoiseStd[T Float](y []T) (T, error) {
	if len(y) < 2 {
		return 0, invalid("y", "needs at least 2 samples")
	}
	if err := allFiniteIn(y, "y"); err != nil {
		return 0, err
	}
	n := fromF64[T](indexF64(len(y)))
	var sum T
	for _, v := range y {
		sum += v
	}
	mean := sum / n
	var ss T
	for _, v := range y {
		ss += T((v - mean) * (v - mean))
	}
	return sqrt(ss / (n - 1)), nil
}

func pkCheckNoise[T Float](noise T) error {
	if isFinite(noise) && noise > 0 {
		return nil
	}
	return invalid("noise", "must be finite and above 0")
}

// PeakSnr returns the signal-to-noise ratio prominence / noise of a peak. It has no unit.
func PeakSnr[T Float](peak *Peak[T], noise T) (T, error) {
	if err := pkCheckNoise(noise); err != nil {
		return 0, err
	}
	return peak.Prominence / noise, nil
}

// PeakSnrU is PeakSnr with its standard uncertainty.
func PeakSnrU[T Float](peak *Peak[T], noise, stdProminence, stdNoise T) (value, std T, err error) {
	if err := pkCheckNoise(noise); err != nil {
		return 0, 0, err
	}
	for k, s := range [2]T{stdProminence, stdNoise} {
		if !isFinite(s) || s < 0 {
			return 0, 0, invalid([2]string{"std_prominence", "std_noise"}[k], "must be finite and not negative")
		}
	}
	r := peak.Prominence / noise
	a, b := stdProminence/noise, T(r*stdNoise)/noise
	return r, sqrt(T(a*a) + T(b*b)), nil
}
