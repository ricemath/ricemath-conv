package conv

import (
	"math"
	"math/bits"
)

const kaiserBetaMax = 100.0

func checkRates(up, down uint) error {
	if up == 0 {
		return invalid("up", "must be at least 1")
	}
	if down == 0 {
		return invalid("down", "must be at least 1")
	}
	return nil
}

func gcdUint(a, b uint) uint {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

func reduceRates(up, down uint) (reducedUp, reducedDown uint) {
	g := gcdUint(up, down)
	return up / g, down / g
}

// mulUint returns a*b and false when the product does not fit in uint.
func mulUint(a, b uint) (uint, bool) {
	hi, lo := bits.Mul(a, b)
	return lo, hi == 0
}

func addUint(a, b uint) (uint, bool) {
	s, c := bits.Add(a, b, 0)
	return s, c == 0
}

func divCeil(a, b uint) uint {
	q := a / b
	if a%b != 0 {
		q++
	}
	return q
}

// UpfirdnLen returns the length of the output of [Upfirdn]: ceil(((nx-1)*up+nh)/down).
func UpfirdnLen(nx, nh, up, down uint) (uint, error) {
	if err := notEmpty("x", int(min(nx, math.MaxInt))); err != nil {
		return 0, err
	}
	if err := notEmpty("h", int(min(nh, math.MaxInt))); err != nil {
		return 0, err
	}
	if err := checkRates(up, down); err != nil {
		return 0, err
	}
	p, ok := mulUint(nx-1, up)
	if ok {
		p, ok = addUint(p, nh)
	}
	if !ok {
		return 0, tooLarge()
	}
	return divCeil(p, down), nil
}

func resampleTaps(t, up, nh, nx int) (lo, hi int) {
	if t >= nh {
		lo = (t-nh)/up + 1
	}
	return lo, min(t/up+1, nx)
}

func upfirdnCore[T Float](x, h []T, up, down, delay int, out []T, nOut int) {
	for n := range nOut {
		t := n*down + delay
		lo, hi := resampleTaps(t, up, len(h), len(x))
		var acc T
		for i := lo; i < hi; i++ {
			if j := t - i*up; j >= 0 && j < len(h) {
				acc += T(x[i] * h[j])
			}
		}
		out[n] = acc
	}
}

// Upfirdn upsamples x by up (zeros between samples), filters with h and keeps every
// down-th sample. It returns the number of values written to out.
func Upfirdn[T Float](x, h []T, up, down uint, out []T) (uint, error) {
	n, err := UpfirdnLen(uint(len(x)), uint(len(h)), up, down)
	if err != nil {
		return 0, err
	}
	if err := atLeast("out", len(out), int(n)); err != nil {
		return 0, err
	}
	upfirdnCore(x, h, int(up), int(down), 0, out, int(n))
	return n, nil
}

func stdAtOf[T Float](s []T, i int) T {
	if len(s) == 1 {
		return s[0]
	}
	if i < len(s) {
		return s[i]
	}
	return 0
}

func checkStd[T Float](stdDev []T, nx int) error {
	if len(stdDev) != 1 && len(stdDev) != nx {
		return invalid("std_dev", "must have length 1 or x.len()")
	}
	for _, s := range stdDev {
		if !isFinite(s) || s < 0 {
			return invalid("std_dev", "must be finite and not negative")
		}
	}
	return nil
}

func upfirdnVar[T Float](h []T, nx, up, down, delay int, stdDev, outStd []T, nOut int) {
	for n := range nOut {
		t := n*down + delay
		lo, hi := resampleTaps(t, up, len(h), nx)
		var acc T
		for i := lo; i < hi; i++ {
			var c T
			if j := t - i*up; j >= 0 && j < len(h) {
				c = T(h[j] * stdAtOf(stdDev, i))
			}
			acc += T(c * c)
		}
		outStd[n] = sqrt(acc)
	}
}

// UpfirdnU is [Upfirdn] with standard deviations of independent errors in x
// (stdDev has length 1 or len(x)). The filter h is treated as exact.
func UpfirdnU[T Float](x, h []T, up, down uint, stdDev, out, outStd []T) (uint, error) {
	n, err := UpfirdnLen(uint(len(x)), uint(len(h)), up, down)
	if err != nil {
		return 0, err
	}
	if err := checkStd(stdDev, len(x)); err != nil {
		return 0, err
	}
	if err := atLeast("out", len(out), int(n)); err != nil {
		return 0, err
	}
	if err := atLeast("out_std", len(outStd), int(n)); err != nil {
		return 0, err
	}
	upfirdnCore(x, h, int(up), int(down), 0, out, int(n))
	upfirdnVar(h, len(x), int(up), int(down), 0, stdDev, outStd, int(n))
	return n, nil
}

// ResamplePolyLen returns ceil(nx*up/down), the length of the output of [ResamplePoly].
func ResamplePolyLen(nx, up, down uint) (uint, error) {
	if err := notEmpty("x", int(min(nx, math.MaxInt))); err != nil {
		return 0, err
	}
	if err := checkRates(up, down); err != nil {
		return 0, err
	}
	p, ok := mulUint(nx, up)
	if !ok {
		return 0, tooLarge()
	}
	return divCeil(p, down), nil
}

// KaiserFilterLen returns 2*halfWidth*max(up,down)+1 for the reduced ratio.
func KaiserFilterLen(up, down, halfWidth uint) (uint, error) {
	if err := checkRates(up, down); err != nil {
		return 0, err
	}
	if halfWidth == 0 {
		return 0, invalid("half_width", "must be at least 1")
	}
	u, d := reduceRates(up, down)
	p, ok := mulUint(max(u, d), halfWidth)
	if ok {
		p, ok = mulUint(p, 2)
	}
	if ok {
		p, ok = addUint(p, 1)
	}
	if !ok {
		return 0, tooLarge()
	}
	return p, nil
}

func besselI0(v float64) float64 {
	q := v * v / 4.0
	term, sum := 1.0, 1.0
	for k := 1.0; k < 1000.0; k++ {
		term *= q / (k * k)
		sum += term
		if term < sum*1e-18 {
			break
		}
	}
	return sum
}

// KaiserLowpass writes a Kaiser-windowed sinc low-pass filter of length
// [KaiserFilterLen] with gain up. beta must be in 0..=100.
func KaiserLowpass[T Float](up, down, halfWidth uint, beta T, h []T) (uint, error) {
	n, err := KaiserFilterLen(up, down, halfWidth)
	if err != nil {
		return 0, err
	}
	b := float64(beta)
	if !isFinite(beta) || b < 0 || b > kaiserBetaMax {
		return 0, invalid("beta", "must be finite and in 0..=100")
	}
	if err := atLeast("h", len(h), int(n)); err != nil {
		return 0, err
	}
	u, d := reduceRates(up, down)
	m := int(max(u, d))
	center := int(halfWidth) * m
	norm := besselI0(b)
	gain := float64(u) / float64(m)
	mf, cf := float64(m), float64(center)
	for j := range int(n) {
		dist := j - center
		if dist < 0 {
			dist = -dist
		}
		off := float64(dist)
		if j < center {
			off = -off
		}
		var sinc float64
		switch {
		case dist == 0:
			sinc = 1.0
		case dist%m == 0:
			sinc = 0.0
		default:
			a := math.Pi * off / mf
			sinc = math.Sin(a) / a
		}
		r := off / cf
		w := besselI0(b*math.Sqrt(math.Max(1.0-r*r, 0.0))) / norm
		h[j] = fromF64[T](gain * sinc * w)
	}
	return n, nil
}

func polyCheck[T Float](nx int, h []T, up, down uint, outLen int) (n, u, d, delay int, err error) {
	nn, err := ResamplePolyLen(uint(nx), up, down)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	if err := notEmpty("h", len(h)); err != nil {
		return 0, 0, 0, 0, err
	}
	if len(h)%2 == 0 {
		return 0, 0, 0, 0, invalid("h", "must have an odd length (a whole-sample delay)")
	}
	if err := atLeast("out", outLen, int(nn)); err != nil {
		return 0, 0, 0, 0, err
	}
	ru, rd := reduceRates(up, down)
	return int(nn), int(ru), int(rd), (len(h) - 1) / 2, nil
}

// ResamplePoly changes the rate by up/down with the odd-length filter h; the delay
// of h is removed. It returns the number of values written to out.
func ResamplePoly[T Float](x []T, up, down uint, h, out []T) (uint, error) {
	n, u, d, delay, err := polyCheck(len(x), h, up, down, len(out))
	if err != nil {
		return 0, err
	}
	upfirdnCore(x, h, u, d, delay, out, n)
	return uint(n), nil
}

// ResamplePolyU is [ResamplePoly] with standard deviations of independent errors in x.
func ResamplePolyU[T Float](x []T, up, down uint, h, stdDev, out, outStd []T) (uint, error) {
	n, u, d, delay, err := polyCheck(len(x), h, up, down, len(out))
	if err != nil {
		return 0, err
	}
	if err := checkStd(stdDev, len(x)); err != nil {
		return 0, err
	}
	if err := atLeast("out_std", len(outStd), n); err != nil {
		return 0, err
	}
	upfirdnCore(x, h, u, d, delay, out, n)
	upfirdnVar(h, len(x), u, d, delay, stdDev, outStd, n)
	return uint(n), nil
}

// ResamplePolyKaiser designs a Kaiser filter into filter and resamples x with it.
func ResamplePolyKaiser[T Float](x []T, up, down, halfWidth uint, beta T, out, filter []T) (uint, error) {
	if _, err := ResamplePolyLen(uint(len(x)), up, down); err != nil {
		return 0, err
	}
	n, err := KaiserLowpass(up, down, halfWidth, beta, filter)
	if err != nil {
		return 0, err
	}
	return ResamplePoly(x, up, down, filter[:n], out)
}

func fourierWeight(n, m, t, j int) float64 {
	nm := min(n, m)
	h := (nm - 1) / 2
	period := n * m
	a, b := t*n, j*m
	var q int
	if a >= b {
		q = (a - b) % period
	} else {
		q = (period - (b-a)%period) % period
	}
	var k float64
	if q == 0 {
		k = float64(2*h + 1)
	} else {
		w := math.Pi * float64(q) / float64(period)
		k = math.Sin(float64(2*h+1)*w) / math.Sin(w)
	}
	if nm%2 == 0 {
		other := max(n, m)
		c := math.Cos(math.Pi * float64(q%(2*other)) / float64(other))
		if m < n {
			k += 2.0 * c
		} else {
			k += c
		}
	}
	return k
}

func fourierCheck(nx, outLen int) error {
	if err := notEmpty("x", nx); err != nil {
		return err
	}
	if err := notEmpty("out", outLen); err != nil {
		return err
	}
	if _, ok := mulUint(uint(nx), uint(outLen)); !ok || nx*outLen < 0 {
		return tooLarge()
	}
	return nil
}

// ResampleFourier resamples x to len(out) values by trigonometric interpolation
// (zero-padding or truncating the spectrum). It returns len(out).
func ResampleFourier[T Float](x, out []T) (uint, error) {
	if err := fourierCheck(len(x), len(out)); err != nil {
		return 0, err
	}
	n, m := len(x), len(out)
	for t := range m {
		acc := 0.0
		for j, v := range x {
			acc += float64(v) * fourierWeight(n, m, t, j)
		}
		out[t] = fromF64[T](acc / float64(n))
	}
	return uint(m), nil
}

// ResampleFourierU is [ResampleFourier] with standard deviations of independent errors in x.
func ResampleFourierU[T Float](x, stdDev, out, outStd []T) (uint, error) {
	if err := fourierCheck(len(x), len(out)); err != nil {
		return 0, err
	}
	if err := checkStd(stdDev, len(x)); err != nil {
		return 0, err
	}
	if err := atLeast("out_std", len(outStd), len(out)); err != nil {
		return 0, err
	}
	if _, err := ResampleFourier(x, out); err != nil {
		return 0, err
	}
	n, m := len(x), len(out)
	for t := range m {
		acc := 0.0
		for j := range n {
			c := fourierWeight(n, m, t, j) * float64(stdAtOf(stdDev, j)) / float64(n)
			acc += c * c
		}
		outStd[t] = fromF64[T](math.Sqrt(acc))
	}
	return uint(m), nil
}
