package conv

import "testing"

func replayPart5[T Float](t *testing.T) {
	for _, c := range []struct {
		name     string
		rows, xr int
		r        linearFn[T, Real[T]]
		z        linearFn[T, Complex[T]]
	}{
		{"oaconvolve", 77, 72, withScratch(Oaconvolve[T, Real[T]]), withScratch(Oaconvolve[T, Complex[T]])},
		{"oacorrelate", 75, 70, withScratch(Oacorrelate[T, Real[T]]), withScratch(Oacorrelate[T, Complex[T]])},
		{"convolve_auto", 81, 76, withScratch(ConvolveAuto[T, Real[T]]), withScratch(ConvolveAuto[T, Complex[T]])},
		{"correlate_auto", 77, 72, withScratch(CorrelateAuto[T, Real[T]]), withScratch(CorrelateAuto[T, Complex[T]])},
	} {
		replayLinear(t, c.name, [3]int{c.rows, 5, c.xr}, c.r, c.z)
	}
}

func TestOaconvolveOacorrelateConvolveAutoCorrelateAutoReplays(t *testing.T) {
	replayPart5[float64](t)
	replayPart5[float32](t)
}
