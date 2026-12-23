package conv

import (
	"errors"
	"math"
	"testing"
)

func realsOf(n int, f func(i int) float64) []Real[float64] {
	v := make([]Real[float64], n)
	for i := range v {
		v[i] = Real[float64]{Value: f(i)}
	}
	return v
}

func uErrName(t *testing.T, err error) string {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) {
		t.Fatalf("want InvalidInputError, got %v", err)
	}
	return e.Name
}

// directVar is the direct variance sum of full output t (route P).
func directVar(x, k, sx, sk []float64, t int) float64 {
	v := 0.0
	for j := range k {
		i := t - j
		if i < 0 || i >= len(x) {
			continue
		}
		v += k[j]*k[j]*sx[i]*sx[i] + x[i]*x[i]*sk[j]*sk[j] + sx[i]*sx[i]*sk[j]*sk[j]
	}
	return v
}

func TestUncertaintyMatchesDirectSumAndKeepsValues(t *testing.T) {
	x := realsOf(40, func(i int) float64 { return math.Sin(float64(i)) })
	k := realsOf(5, func(i int) float64 { return 1 / float64(i+1) })
	sx := realsOf(40, func(i int) float64 { return 0.01 * float64(i%3+1) })
	sk := realsOf(1, func(int) float64 { return 0.02 })
	sd := StdDevs[float64]{StdDev: sx, StdDevK: sk}
	n, err := OutputLen(40, 5, ModeFull)
	if err != nil {
		t.Fatal(err)
	}
	want := make([]Real[float64], n)
	if _, err := Convolve[float64](x, k, ModeFull, want); err != nil {
		t.Fatal(err)
	}
	wl, err := UWorkLen(40, 5, ModeFull)
	if err != nil {
		t.Fatal(err)
	}
	sl, err := FftScratchLen(40, 5)
	if err != nil {
		t.Fatal(err)
	}
	ol, err := OaScratchLen(40, 5)
	if err != nil {
		t.Fatal(err)
	}
	scratch := make([]Complex[float64], max(sl, ol))
	run := map[string]func(o, s, w []Real[float64]) (uint, error){
		"direct": func(o, s, w []Real[float64]) (uint, error) { return ConvolveU[float64](x, k, sd, ModeFull, o, s, w) },
		"fft":    func(o, s, w []Real[float64]) (uint, error) { return FftconvolveU(x, k, sd, ModeFull, o, s, w, scratch) },
		"oa":     func(o, s, w []Real[float64]) (uint, error) { return OaconvolveU(x, k, sd, ModeFull, o, s, w, scratch) },
	}
	fx := make([]float64, 40)
	fsx := make([]float64, 40)
	for i := range fx {
		fx[i], fsx[i] = x[i].Value, sx[i].Value
	}
	fk := make([]float64, 5)
	fsk := make([]float64, 5)
	for i := range fk {
		fk[i], fsk[i] = k[i].Value, 0.02
	}
	for name, f := range run {
		out, std, work := make([]Real[float64], n), make([]Real[float64], n), make([]Real[float64], wl)
		if _, err := f(out, std, work); err != nil {
			t.Fatal(name, err)
		}
		for i := range n {
			if name == "direct" && out[i] != want[i] {
				t.Fatalf("%s value %d differs", name, i)
			}
			if d := directVar(fx, fk, fsx, fsk, int(i)); math.Abs(std[i].Value-math.Sqrt(d)) > 1e-9 {
				t.Fatalf("%s std %d: %g vs %g", name, i, std[i].Value, math.Sqrt(d))
			}
		}
	}
	// zero std_dev gives zero uncertainty
	zero := StdDevs[float64]{StdDev: realsOf(1, func(int) float64 { return 0 }), StdDevK: realsOf(1, func(int) float64 { return 0 })}
	out, std, work := make([]Real[float64], n), make([]Real[float64], n), make([]Real[float64], wl)
	if _, err := ConvolveU[float64](x, k, zero, ModeFull, out, std, work); err != nil {
		t.Fatal(err)
	}
	for i := range std {
		if std[i].Value != 0 {
			t.Fatal("zero std_dev must give zero")
		}
	}
}

func TestUncertaintyCorrelateAndCircular(t *testing.T) {
	x := realsOf(8, func(i int) float64 { return float64(i + 1) })
	k := realsOf(3, func(i int) float64 { return float64(i) - 1 })
	sd := StdDevs[float64]{StdDev: realsOf(1, func(int) float64 { return 0.1 }), StdDevK: realsOf(3, func(int) float64 { return 0.2 })}
	out, std, work := make([]Real[float64], 10), make([]Real[float64], 10), make([]Real[float64], 40)
	if _, err := CorrelateU[float64](x, k, sd, ModeFull, out, std, work); err != nil {
		t.Fatal(err)
	}
	if _, err := CircularConvolveU[float64](x, k, sd, out, std, work); err != nil {
		t.Fatal(err)
	}
	if _, err := CircularCorrelateU[float64](x, k, sd, out, std, work); err != nil {
		t.Fatal(err)
	}
	for _, s := range std[:8] {
		if s.Value <= 0 {
			t.Fatal("expected positive uncertainty")
		}
	}
}

func TestInvalidStdDevNamed(t *testing.T) {
	x := realsOf(4, func(_ int) float64 { return 1 })
	k := realsOf(2, func(_ int) float64 { return 1 })
	ok := realsOf(1, func(int) float64 { return 0.1 })
	bad := [][]Real[float64]{
		realsOf(1, func(int) float64 { return -1 }),
		realsOf(1, func(int) float64 { return math.NaN() }),
		realsOf(1, func(int) float64 { return math.Inf(1) }),
		realsOf(3, func(int) float64 { return 0.1 }),
	}
	out, std, work := make([]Real[float64], 5), make([]Real[float64], 5), make([]Real[float64], 30)
	for _, b := range bad {
		_, err := ConvolveU[float64](x, k, StdDevs[float64]{StdDev: b, StdDevK: ok}, ModeFull, out, std, work)
		if uErrName(t, err) != "std_dev" {
			t.Fatal("want std_dev")
		}
		_, err = CircularCorrelateU[float64](x, k, StdDevs[float64]{StdDev: ok, StdDevK: b}, out, std, work)
		if uErrName(t, err) != "std_dev_k" {
			t.Fatal("want std_dev_k")
		}
	}
}

func TestAmplitudePhaseZero(t *testing.T) {
	z := NewComplex(3.0, 4.0)
	amp, ph, as, ps, flag := AmplitudePhase(z, ComplexVariance[float64]{VarRe: 1, VarIm: 1})
	if flag || amp != 5 || math.Abs(ph-math.Atan2(4, 3)) > 1e-15 || math.Abs(as-1) > 1e-12 || math.Abs(ps-0.2) > 1e-12 {
		t.Fatalf("got %v %v %v %v %v", amp, ph, as, ps, flag)
	}
	_, _, as, ps, flag = AmplitudePhase(NewComplex(0.0, 0.0), ComplexVariance[float64]{VarRe: 1, VarIm: 1})
	if !flag || !math.IsNaN(as) || !math.IsNaN(ps) {
		t.Fatal("zero output must flag")
	}
}

func TestConvolveExactBoundaries(t *testing.T) {
	out := make([]Int128, 4)
	n, err := ConvolveExact([]int64{1, 2, 3}, []int64{4, -5}, out, nil)
	if err != nil || n != 4 {
		t.Fatal(n, err)
	}
	want := []int64{4, 3, 2, -15}
	for i, w := range want {
		if out[i].Big().Int64() != w {
			t.Fatalf("out[%d]=%v", i, out[i].Big())
		}
	}
	if _, err = ConvolveExact(nil, []int64{1}, out, nil); uErrName(t, err) != "x" {
		t.Fatal("x")
	}
	if _, err = ConvolveExact([]int64{1}, nil, out, nil); uErrName(t, err) != "k" {
		t.Fatal("k")
	}
	if _, err = ConvolveExact([]int64{1, 2}, []int64{1, 2}, out[:2], nil); uErrName(t, err) != "out" {
		t.Fatal("out")
	}
	big := []int64{math.MinInt64, math.MinInt64}
	if _, err = ConvolveExact(big, big, out, nil); uErrName(t, err) != "x" {
		t.Fatal("bound")
	}
	if l, e := ExactScratchLen(3, 3); l != 0 || e != nil {
		t.Fatal(l, e)
	}
	if _, err = ExactScratchLen(0, 3); uErrName(t, err) != "x" {
		t.Fatal("len x")
	}
	long := make([]int64, 40)
	l, err := ExactScratchLen(40, 40)
	if err != nil || l != 2*128+5*79 {
		t.Fatal(l, err)
	}
	if _, err := ConvolveExact(long, long, make([]Int128, 79), make([]uint64, 10)); uErrName(t, err) != "scratch" {
		t.Fatal("scratch")
	}
	if _, err := ExactScratchLen(1<<23, 1<<23); !errors.Is(err, ErrNoValue) {
		t.Fatal("2^23 limit", err)
	}
	neg := Int128{}
	r := make([]Int128, 1)
	if _, err := ConvolveExact([]int64{-7}, []int64{math.MaxInt64}, r, nil); err != nil {
		t.Fatal(err)
	}
	neg = r[0]
	if neg.Big().Sign() >= 0 {
		t.Fatal("sign")
	}
}
