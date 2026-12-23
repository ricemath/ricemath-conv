package conv

import (
	"math"
	"testing"
)

func advancedData[T Float]() (y, k []Real[T]) {
	k = make([]Real[T], 5)
	total := 0.0
	for i := range k {
		d := float64(i) - 2
		k[i].Value = T(math.Exp(-d * d / 2))
		total += float64(k[i].Value)
	}
	for i := range k {
		k[i].Value /= T(total)
	}
	x := make([]T, 64)
	for i := range x {
		x[i] = T(0.5 * math.Sin(0.2*float64(i)))
		if i >= 20 && i < 30 {
			x[i]++
		}
	}
	y = make([]Real[T], 64)
	for i := range y {
		for j, v := range k {
			y[i].Value += T(v.Value * x[(i+64-j)%64])
		}
		y[i].Value += T(0.02 * math.Sin(2.9*float64(i*i)))
	}
	return
}

type advancedForm[T Float] struct {
	name     string
	plain    func([]Real[T], []Real[T], []Real[T], []Complex[T]) (T, error)
	measured func([]Real[T], []Real[T], []Real[T], []Real[T], []Real[T], []Real[T], []Complex[T]) (T, error)
}

func advancedForms[T Float]() []advancedForm[T] {
	nsr := make([]T, 64)
	for i := range nsr {
		nsr[i] = T(0.03) + T(i%3)/100
	}
	return []advancedForm[T]{
		{"wiener", func(y, k, o []Real[T], s []Complex[T]) (T, error) {
			_, e := WienerDeconvolve(y, k, T(20), o, s)
			return 0, e
		}, func(y, k, sd, o, u, w []Real[T], s []Complex[T]) (T, error) {
			_, e := WienerDeconvolveU(y, k, T(20), sd, o, u, w, s)
			return 0, e
		}},
		{"nsr", func(y, k, o []Real[T], s []Complex[T]) (T, error) {
			_, e := WienerDeconvolveNsr(y, k, nsr, o, s)
			return 0, e
		}, func(y, k, sd, o, u, w []Real[T], s []Complex[T]) (T, error) {
			_, e := WienerDeconvolveNsrU(y, k, nsr, sd, o, u, w, s)
			return 0, e
		}},
		{"lcurve", TikhonovLcurve[T, Real[T]], TikhonovLcurveU[T]},
	}
}

// Given scalar/per-sample uncertainties, preserve ordinary bits, match column variance and reject bad inputs.
func checkAdvanced[T Float](t *testing.T) {
	t.Helper()
	y, k := advancedData[T]()
	scratch := make([]Complex[T], must(WienerScratchLen(64)))
	for _, f := range advancedForms[T]() {
		t.Run(f.name, func(t *testing.T) {
			plain, out, std, work := make([]Real[T], 65), make([]Real[T], 65), make([]Real[T], 65), make([]Real[T], 128)
			out[64].Value, std[64].Value = 99, 99
			p := must(f.plain(y, k, plain, scratch))
			for _, scalar := range []bool{false, true} {
				sd := make([]Real[T], 64)
				for i := range sd {
					sd[i].Value = T(0.001 * float64(i%4+1))
				}
				if scalar {
					sd = sd[:1]
				}
				q, err := f.measured(y, k, sd, out, std, work, scratch)
				if err != nil || p != q {
					t.Fatal(q, p, err)
				}
				checkAdvancedColumns(t, f, k, sd, plain, out, std, p, scratch)
			}
			_, err := f.measured(y, k, []Real[T]{{}}, out, std, work, scratch)
			if err != nil {
				t.Fatal(err)
			}
			for _, v := range std[:64] {
				if v.Value != 0 {
					t.Fatal("zero std")
				}
			}
			if out[64].Value != 99 || std[64].Value != 99 {
				t.Fatal("tail")
			}
			for _, bad := range [][]Real[T]{nil, make([]Real[T], 2), {{Value: -1}}, {{Value: T(math.NaN())}}, {{Value: T(math.Inf(1))}}} {
				_, err := f.measured(y, k, bad, out, std, work, scratch)
				if uErrName(t, err) != "std_dev" {
					t.Fatal(err)
				}
			}
			for _, tc := range []struct {
				name    string
				o, u, w []Real[T]
				s       []Complex[T]
			}{{"out", out[:63], std, work, scratch}, {"out_std", out, std[:63], work, scratch}, {"work", out, std, work[:127], scratch}, {"scratch", out, std, work, scratch[:1]}} {
				_, err := f.measured(y, k, []Real[T]{{}}, tc.o, tc.u, tc.w, tc.s)
				if uErrName(t, err) != tc.name {
					t.Fatal(tc.name, err)
				}
			}
		})
	}
	checkAdvancedGcv(t, y, k, scratch)
}
func TestAdvancedDeconvolutionFloat64(t *testing.T) { checkAdvanced[float64](t) }
func TestAdvancedDeconvolutionFloat32(t *testing.T) { checkAdvanced[float32](t) }

// Given small independent Gaussian sample errors, first-derivative GCV variance
// matches 6000 fixed-seed draws to 6% (over three standard errors of sample variance).
func TestAdvancedGcvMonteCarlo(t *testing.T) {
	y, k := advancedData[float64]()
	sc := make([]Complex[float64], must(WienerScratchLen(64)))
	work := make([]Real[float64], 128)
	g, u, err := TikhonovGcvU(y, k, 0.1, reals(0.0001), work, sc)
	if err != nil {
		t.Fatal(err)
	}
	rng := uint64(1234567)
	perturbed := make([]Real[float64], 64)
	var sum, sum2 float64
	const draws = 6000
	for range draws {
		for i, v := range y {
			perturbed[i].Value = v.Value + 0.0001*normalDraw(&rng)
		}
		d := must(TikhonovGcv(perturbed, k, 0.1, sc)) - g
		sum += d
		sum2 += d * d
	}
	variance := (sum2 - sum*sum/draws) / (draws - 1)
	if math.Abs(variance/(u*u)-1) > 0.06 {
		t.Fatal(variance, u*u)
	}
	// Independent central difference gradient, with the regularization fixed.
	var want float64
	for i := range y {
		yp, ym := append([]rf{}, y...), append([]rf{}, y...)
		yp[i].Value += 1e-5
		ym[i].Value -= 1e-5
		d := (must(TikhonovGcv(yp, k, 0.1, sc)) - must(TikhonovGcv(ym, k, 0.1, sc))) / 2e-5
		want += d * d * 1e-8
	}
	if math.Abs(want/(u*u)-1) > 1e-7 {
		t.Fatal(want, u*u)
	}
}

func checkAdvancedColumns[T Float](t *testing.T, f advancedForm[T], k, sd, plain, out, std []Real[T], p T, scratch []Complex[T]) {
	t.Helper()
	var err error
	v := make([]float64, 64)
	for j := range 64 {
		e, col := make([]Real[T], 64), make([]Real[T], 64)
		e[j].Value = 1
		if f.name == "lcurve" {
			_, err = WienerDeconvolve(e, k, T(1)/p, col, scratch)
		} else {
			_, err = f.plain(e, k, col, scratch)
		}
		if err != nil {
			t.Fatal(err)
		}
		for i, c := range col {
			d := float64(c.Value) * float64(sdAt(sd, j))
			v[i] += d * d
		}
	}
	for i := range 64 {
		if math.Float64bits(float64(out[i].Value)) != math.Float64bits(float64(plain[i].Value)) {
			t.Fatal("bits", i)
		}
		if math.Abs(float64(std[i].Value)-math.Sqrt(v[i])) > 3e-7 {
			t.Fatal("variance", i, std[i], v[i])
		}
	}
}

// A fixed-seed LCG and Box-Muller transform supply reproducible test noise.
func normalDraw(state *uint64) float64 {
	uniform := func() float64 {
		*state = *state*6364136223846793005 + 1
		return (float64(*state>>12) + 0.5) / 4503599627370496
	}
	return math.Sqrt(-2*math.Log(uniform())) * math.Cos(2*math.Pi*uniform())
}

func checkAdvancedGcv[T Float](t *testing.T, y, k []Real[T], scratch []Complex[T]) {
	t.Helper()
	score := must(TikhonovGcv(y, k, T(0.1), scratch))
	sd, work := []Real[T]{{Value: T(0.001)}}, make([]Real[T], 128)
	g, u, err := TikhonovGcvU(y, k, T(0.1), sd, work, scratch)
	if err != nil || g != score || u <= 0 {
		t.Fatal(g, score, u, err)
	}
	_, z, err := TikhonovGcvU(y, k, T(0.1), []Real[T]{{}}, work, scratch)
	if err != nil || z != 0 {
		t.Fatal(z, err)
	}
	for _, bad := range [][]Real[T]{nil, make([]Real[T], 2), {{Value: -1}}, {{Value: T(math.NaN())}}, {{Value: T(math.Inf(1))}}} {
		_, _, err := TikhonovGcvU(y, k, T(0.1), bad, work, scratch)
		if uErrName(t, err) != "std_dev" {
			t.Fatal(err)
		}
	}
}

func TestAdvancedLcurveLimits(t *testing.T) {
	y, k := advancedData[float64]()
	out, sc := make([]rf, 64), make([]Complex[float64], must(WienerScratchLen(64)))
	for _, tc := range []struct {
		y, k []rf
		name string
	}{{y[:3], k, "y"}, {y, nil, "k"}, {make([]rf, 64), k, "y"}, {y, reals(0), "y"}, {reals(math.NaN(), 0, 0, 0), reals(1), "y"}} {
		_, err := TikhonovLcurve(tc.y, tc.k, out, sc)
		if uErrName(t, err) != tc.name {
			t.Fatal(err)
		}
	}
	if _, _, err := TikhonovGcvU(y, k, 0.1, reals(0.1), make([]rf, 127), sc); uErrName(t, err) != "work" {
		t.Fatal(err)
	}
}
