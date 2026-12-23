package conv

import "math"

// StdDevs holds the standard uncertainties of the signal and of the kernel,
// each in the unit of its samples: one value for all samples (length 1) or
// one value for each sample. Each value is finite and not negative.
type StdDevs[T Float] struct {
	// StdDev is the standard uncertainty of the signal samples.
	StdDev []Real[T]
	// StdDevK is the standard uncertainty of the kernel samples.
	StdDevK []Real[T]
}

// UWorkLen returns the length of the work slice of the _u functions,
// 2*nx + 2*nk + OutputLen(nx, nk, mode), in samples. Errors: those of OutputLen.
func UWorkLen(nx, nk uint, mode Mode) (uint, error) {
	n, err := OutputLen(nx, nk, mode)
	if err != nil {
		return 0, err
	}
	return 2*nx + 2*nk + n, nil
}

// checkSd validates one std_dev slice: length 1 or n, values finite and not
// negative. The error names the parameter.
func checkSd[T Float](name string, sd []Real[T], n int) error {
	if len(sd) != 1 && len(sd) != n {
		return invalid(name, "needs one value or one value for each sample")
	}
	for _, v := range sd {
		if !isFinite(v.Value) || v.Value < 0 {
			return invalid(name, "values must be finite and not negative")
		}
	}
	return nil
}

func sdAt[T Float](sd []Real[T], i int) T {
	if len(sd) == 1 {
		return sd[0].Value
	}
	return sd[i].Value
}

// variance is the shared core: op is the direct or FFT form (convolution or
// correlation) applied to the squares.
func variance[T Float](x, k []Real[T], sd StdDevs[T], nout int, outStd, work []Real[T],
	op func(a, b, o []Real[T]) (uint, error),
) (uint, error) {
	if err := checkSd("std_dev", sd.StdDev, len(x)); err != nil {
		return 0, err
	}
	if err := checkSd("std_dev_k", sd.StdDevK, len(k)); err != nil {
		return 0, err
	}
	if err := atLeast("out_std", len(outStd), nout); err != nil {
		return 0, err
	}
	if err := atLeast("work", len(work), 2*len(x)+2*len(k)+nout); err != nil {
		return 0, err
	}
	nx, nk := len(x), len(k)
	a1, a2 := work[:nx], work[nx:2*nx]
	b1, b2 := work[2*nx:2*nx+nk], work[2*nx+nk:2*nx+2*nk]
	t := work[2*nx+2*nk : 2*nx+2*nk+nout]
	for i, v := range x {
		s := sdAt(sd.StdDev, i)
		a1[i] = Real[T]{Value: T(s * s)}
		a2[i] = Real[T]{Value: T(v.Value * v.Value)}
	}
	for i, v := range k {
		s := sdAt(sd.StdDevK, i)
		b2[i] = Real[T]{Value: T(s * s)}
		b1[i] = Real[T]{Value: T(v.Value*v.Value) + T(s*s)}
	}
	if _, err := op(a1, b1, t); err != nil {
		return 0, err
	}
	if _, err := op(a2, b2, outStd); err != nil {
		return 0, err
	}
	for i := range nout {
		v := outStd[i].Value + t[i].Value
		if v > 0 {
			outStd[i] = Real[T]{Value: sqrt(v)}
		} else {
			outStd[i] = Real[T]{}
		}
	}
	return uint(nout), nil
}

// ConvolveU is Convolve and the output standard uncertainty out_std, from
// var = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2). The value part has the bits
// of Convolve; zero std_dev gives zero uncertainty. work needs UWorkLen.
// Errors: those of Convolve, then std_dev, std_dev_k, out_std, work.
func ConvolveU[T Float](x, k []Real[T], sd StdDevs[T], mode Mode, out, outStd, work []Real[T]) (uint, error) {
	n, err := Convolve[T](x, k, mode, out)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) {
		return Convolve[T](a, b, mode, o)
	})
}

// CorrelateU is Correlate and its output standard uncertainty; see ConvolveU.
func CorrelateU[T Float](x, k []Real[T], sd StdDevs[T], mode Mode, out, outStd, work []Real[T]) (uint, error) {
	n, err := Correlate[T](x, k, mode, out)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) {
		return Correlate[T](a, b, mode, o)
	})
}

// FftconvolveU is Fftconvolve and its output standard uncertainty.
func FftconvolveU[T Float](x, k []Real[T], sd StdDevs[T], mode Mode, out, outStd, work []Real[T], scratch []Complex[T]) (uint, error) {
	n, err := Fftconvolve(x, k, mode, out, scratch)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) {
		return Fftconvolve(a, b, mode, o, scratch)
	})
}

// FftcorrelateU is Fftcorrelate and its output standard uncertainty.
func FftcorrelateU[T Float](x, k []Real[T], sd StdDevs[T], mode Mode, out, outStd, work []Real[T], scratch []Complex[T]) (uint, error) {
	n, err := Fftcorrelate(x, k, mode, out, scratch)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) {
		return Fftcorrelate(a, b, mode, o, scratch)
	})
}

// OaconvolveU is Oaconvolve and its output standard uncertainty.
func OaconvolveU[T Float](x, k []Real[T], sd StdDevs[T], mode Mode, out, outStd, work []Real[T], scratch []Complex[T]) (uint, error) {
	n, err := Oaconvolve(x, k, mode, out, scratch)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) {
		return Oaconvolve(a, b, mode, o, scratch)
	})
}

// OacorrelateU is Oacorrelate and its output standard uncertainty.
func OacorrelateU[T Float](x, k []Real[T], sd StdDevs[T], mode Mode, out, outStd, work []Real[T], scratch []Complex[T]) (uint, error) {
	n, err := Oacorrelate(x, k, mode, out, scratch)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) {
		return Oacorrelate(a, b, mode, o, scratch)
	})
}

// CircularConvolveU is CircularConvolve and its output standard uncertainty;
// work needs 3*len(x) + 2*len(k) samples.
func CircularConvolveU[T Float](x, k []Real[T], sd StdDevs[T], out, outStd, work []Real[T]) (uint, error) {
	n, err := CircularConvolve[T](x, k, out)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) {
		return CircularConvolve[T](a, b, o)
	})
}

// CircularCorrelateU is CircularCorrelate and its output standard uncertainty.
func CircularCorrelateU[T Float](x, k []Real[T], sd StdDevs[T], out, outStd, work []Real[T]) (uint, error) {
	n, err := CircularCorrelate[T](x, k, out)
	if err != nil {
		return 0, err
	}
	return variance(x, k, sd, int(n), outStd, work, func(a, b, o []Real[T]) (uint, error) {
		return CircularCorrelate[T](a, b, o)
	})
}

// ComplexVariance is the uncertainty of one complex output: the variance of
// the real part, of the imaginary part and their covariance, in squared
// sample units. VarRe and VarIm are not negative; Cov*Cov <= VarRe*VarIm.
type ComplexVariance[T Float] struct {
	// VarRe is the variance of the real part.
	VarRe T
	// VarIm is the variance of the imaginary part.
	VarIm T
	// Cov is the covariance of the real and imaginary parts.
	Cov T
}

// AmplitudePhase converts the complex value z and its ComplexVariance v to the
// amplitude |z| and phase atan2(Im, Re), and their standard uncertainties, by
// first-order propagation:
// var(amp) = (a^2 VarRe + b^2 VarIm + 2ab Cov)/amp^2,
// var(phase) = (b^2 VarRe + a^2 VarIm - 2ab Cov)/amp^4, with z = a + ib.
// flag is true, and the uncertainties are NaN, when the amplitude is no
// larger than its standard uncertainty, the covariance is invalid, or any
// input is not finite. In that region first-order phase propagation is not
// reliable. Zero amplitude always flags. The amplitude and phase are returned
// in every case. Scaling by the amplitude avoids squaring extreme magnitudes.
func AmplitudePhase[T Float](z Complex[T], v ComplexVariance[T]) (amp, phase, ampStd, phaseStd T, flag bool) {
	a, b := float64(z.Re), float64(z.Im)
	amp = z.Abs()
	phase = T(math.Atan2(b, a))
	vr, vi, c := float64(v.VarRe), float64(v.VarIm), float64(v.Cov)
	if !z.IsFinite() || !isFinite(amp) || !isFinite(v.VarRe) || !isFinite(v.VarIm) || !isFinite(v.Cov) || vr < 0 || vi < 0 || amp == 0 {
		return amp, phase, nan[T](), nan[T](), true
	}
	sr, si := math.Sqrt(vr), math.Sqrt(vi)
	// Divide before multiplying to avoid overflow in the covariance check.
	rho := 0.0
	if sr == 0 || si == 0 {
		if c != 0 {
			return amp, phase, nan[T](), nan[T](), true
		}
	} else {
		rho = (c / sr) / si
		if math.Abs(rho) > 1 {
			return amp, phase, nan[T](), nan[T](), true
		}
	}
	ar, ai := a/float64(amp), b/float64(amp)
	// Factoring the positive semidefinite form avoids cancellation at |rho|=1.
	residual := math.Sqrt(math.Max(0, (1-rho)*(1+rho)))
	ampStd = T(math.Hypot(ar*sr+ai*si*rho, ai*si*residual))
	phaseStd = T(math.Hypot(ai*sr-ar*si*rho, ar*si*residual) / float64(amp))
	if amp <= ampStd || !isFinite(ampStd) || !isFinite(phaseStd) {
		return amp, phase, nan[T](), nan[T](), true
	}
	return amp, phase, ampStd, phaseStd, false
}
