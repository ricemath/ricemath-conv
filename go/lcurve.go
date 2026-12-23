package conv

import "math"

func lcurveNorms[T Float](a, b []Complex[T], lambda float64) (rho, eta float64, ok bool) {
	for i, p := range a {
		q := b[i]
		yr, yi, kr, ki := float64(p.Re), float64(p.Im), float64(q.Re), float64(q.Im)
		y2 := yr*yr + yi*yi
		s := kr*kr + ki*ki
		d := s + lambda
		r := lambda / d
		rho += y2 * r * r
		eta += y2 * s / (d * d)
	}
	if rho <= 0 || eta <= 0 || math.IsNaN(rho) || math.IsNaN(eta) || math.IsInf(rho, 0) || math.IsInf(eta, 0) {
		return 0, 0, false
	}
	return 0.5 * math.Log(rho), 0.5 * math.Log(eta), true
}

func lcurveCurvature(p [3][2]float64, h float64) float64 {
	dl, de := (p[2][0]-p[0][0])/(2*h), (p[2][1]-p[0][1])/(2*h)
	ddl, dde := (p[2][0]-2*p[1][0]+p[0][0])/(h*h), (p[2][1]-2*p[1][1]+p[0][1])/(h*h)
	den := dl*dl + de*de
	return (dl*dde - ddl*de) / (den * math.Sqrt(den))
}
func noCorner() error { return invalid("y", "the L-curve has no corner") }

func lcurveCorner[T Float](a, b []Complex[T]) (T, error) {
	smax := 0.0
	for _, q := range b {
		r, i := float64(q.Re), float64(q.Im)
		smax = math.Max(smax, r*r+i*i)
	}
	if smax <= 0 || math.IsNaN(smax) || math.IsInf(smax, 0) {
		return 0, noCorner()
	}
	lo, h := math.Log(smax)-14*math.Log(10), 16*math.Log(10)/320
	var pts [3][2]float64
	ks := [3]float64{math.NaN(), math.NaN(), math.NaN()}
	best, maxAll, bestAt := math.Inf(-1), math.Inf(-1), 0
	var bestKs [3]float64
	for i := range 321 {
		r, e, ok := lcurveNorms(a, b, math.Exp(lo+h*float64(i)))
		if !ok {
			return 0, noCorner()
		}
		pts = [3][2]float64{pts[1], pts[2], {r, e}}
		if i < 2 {
			continue
		}
		curvature := lcurveCurvature(pts, h)
		if math.IsNaN(curvature) || math.IsInf(curvature, 0) {
			return 0, noCorner()
		}
		ks = [3]float64{ks[1], ks[2], curvature}
		maxAll = math.Max(maxAll, curvature)
		if i >= 3 && ks[1] > best {
			best, bestKs, bestAt = ks[1], ks, i-1
		}
	}
	if best <= 0 || best < maxAll {
		return 0, noCorner()
	}
	ka, kb, kc := bestKs[0], bestKs[1], bestKs[2]
	den, delta := ka-2*kb+kc, 0.0
	if den < 0 {
		delta = math.Max(-1, math.Min(1, 0.5*(ka-kc)/den))
	}
	return T(math.Exp(lo + h*(float64(bestAt)+delta))), nil
}

func lcurveChoose[T Float, S Sample[T, S]](y, k []S, scratch []Complex[T]) (T, error) {
	a, b, _, err := wienerPrepare(y, k, "", true, -1, scratch)
	if err != nil {
		return 0, err
	}
	return lcurveCorner(a, b)
}

// TikhonovLcurve chooses a positive strength at the L-curve corner and writes
// the WienerDeconvolve estimate with snr=1/strength. Returns strength (k² units),
// preserving the output tail. It samples 321 log strengths from 1e-14 to 1e2
// times max |K|², uses central-difference curvature of (ln residual,ln solution),
// then parabolic refinement. Scratch needs WienerScratchLen(len(y)).
// Errors: power-of-two y, nonempty k no longer than y, scratch, no positive
// interior corner (y: zero/nonfinite norms or kernel), then short out.
func TikhonovLcurve[T Float, S Sample[T, S]](y, k []S, out []S, scratch []Complex[T]) (T, error) {
	lambda, err := lcurveChoose(y, k, scratch)
	if err != nil {
		return 0, err
	}
	if err = atLeast("out", len(out), len(y)); err != nil {
		return 0, err
	}
	_, err = WienerDeconvolve(y, k, T(1)/lambda, out, scratch)
	return lambda, err
}

// TikhonovLcurveU adds uncertainty to TikhonovLcurve, preserving its strength
// and output bits. Propagation treats the selected strength as fixed and does
// not include how the corner changes with y. The kernel is fixed. stdDev is
// scalar or per sample; work needs 2*len(y), outStd needs len(y). Errors:
// TikhonovLcurve, std_dev, out_std, work. See WienerDeconvolveU for the variance.
func TikhonovLcurveU[T Float](y, k, stdDev, out, outStd, work []Real[T], scratch []Complex[T]) (T, error) {
	lambda, err := lcurveChoose(y, k, scratch)
	if err != nil {
		return 0, err
	}
	_, err = WienerDeconvolveU(y, k, T(1)/lambda, stdDev, out, outStd, work, scratch)
	return lambda, err
}
