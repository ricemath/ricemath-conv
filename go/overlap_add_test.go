package conv

import "testing"

func replayPart5[T Float](t *testing.T) {
	for _, c := range []struct {
		name     string
		rows, xr int
		corr, oa bool
	}{{"oaconvolve", 77, 72, false, true}, {"oacorrelate", 75, 70, true, true}, {"convolve_auto", 81, 76, false, false}, {"correlate_auto", 77, 72, true, false}} {
		r, z := autoRun[T, Real[T]], autoRun[T, Complex[T]]
		if c.oa {
			r, z = oaRun[T, Real[T]], oaRun[T, Complex[T]]
		}
		fr := func(x, k []Real[T], m Mode, out []Real[T], s []Complex[T]) (uint, error) {
			return r(x, k, m, out, s, c.corr)
		}
		fc := func(x, k []Complex[T], m Mode, out []Complex[T], s []Complex[T]) (uint, error) {
			return z(x, k, m, out, s, c.corr)
		}
		replayLinear(t, c.name, [3]int{c.rows, 5, c.xr}, withScratch(fr), withScratch(fc))
	}
}

func TestOaconvolveOacorrelateConvolveAutoCorrelateAutoReplays(t *testing.T) {
	replayPart5[float64](t)
	replayPart5[float32](t)
}
